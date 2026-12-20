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
// From third_party/fuzztest/src/fuzztest/internal/type_support.cc, third_party/fuzztest/src/fuzztest/internal/type_support.h

use crate::lib::math::isfinite;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::type_traits::integral_constant;
#[cfg(feature = "unittests")]
use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, EdgeKind, ModuleGraphSpec, OpKind, SyntheticModuleKind, ThenSettleKind,
    WrapperKind,
};
#[cfg(feature = "unittests")]
use crate::imports::symbolize;
#[cfg(feature = "unittests")]
use crate::lib::absl::strings::match_::str_contains_i8;
#[cfg(feature = "unittests")]
use crate::lib::absl::strings::str_format::{format, str_format_3};
#[cfg(feature = "unittests")]
use crate::lib::absl::strings::strip::consume_suffix;
#[cfg(feature = "unittests")]
use crate::lib::json::value::Value;
#[cfg(feature = "unittests")]
use crate::lib::limits::numeric_limits;
#[cfg(feature = "unittests")]
use crate::lib::map::MapValueString;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    TupleCopyableAnyTuple, TupleEdgeSpecSequenceContainerOfImpl, TupleElementOfImplCorpusTypeCopyableAnyTuple,
    TupleElementOfImplCorpusTypeElementOfImplCorpusType,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
    TupleElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeVariantList, TupleElementOfImplU32,
    TupleFuzzExtMulPairwiseOp, TupleGenericKind, TupleI32ArbitraryImplBool, TupleI32ArbitraryImplI32,
    TupleI32ArbitraryImplI32ArbitraryImpl, TupleI32InRangeImpl, TupleI8Variant, TuplePatternNodeU16,
    TuplePatternNodeU8, TupleSimd128AggregateOfImpl, TupleSimd128Array, TupleSimd128ArraySimd128,
    TupleSimd128DomainDomain, TupleSimd128DomainDomainDomain, TupleThenSettleKind, TupleU8List, TupleU8ListTuple,
    TupleU8ListTupleU8, TupleU8ListU8, TupleWasmOpcodeBool, TupleWasmOpcodeBoolSimd128,
    TupleWasmOpcodeElementOfImplBool, TupleWasmOpcodeElementOfImplFuzzBinopOp, TupleWasmOpcodeElementOfImplSimd128,
    TupleWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl,
    TupleWasmOpcodeFuzzBinopOp, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128,
    TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcode, TupleWasmOpcodeWasmOpcodeSimd128, TupleWrapperKind,
    get_copy_u8, get_copy_variant,
};
#[cfg(feature = "unittests")]
use crate::lib::variant::{
    CopyAssignmentElementOfImplCorpusTypeTuple, CopyConstructorStringTuple, TraitsString,
    VariantElementOfImplCorpusType, VariantVariant,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate0;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::absl::strings::str_format::{
    format_format_raw_sink, format_str_format_raw_sink, format_str_string_view, format_string,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleConstructorOfClosureOneOfImpl, TupleCopyableAny, TupleCopyableAnyCopyableAny,
    TupleElementOfImplCorpusTypeTuple, TupleElementOfImplCorpusTypeVariantVariant, TupleFlagBitFlagCombinationOfImpl,
    TupleFnMapImpl, TupleI32Set, TupleI32VectorI32, TupleI8, TupleI8InRangeImpl, TupleModule, TupleModuleGraphSpec,
    TupleSimd128Domain, TupleStringArbitraryImplString, TupleStringArbitraryImplValue,
    TupleStringBasicStringCopyableAny, TupleStringBasicStringI8, TupleStringBasicStringString, TupleStringMap,
    TupleU8ArbitraryImpl, TupleU8Tuple, TupleValueDomain, TupleWasmOpcode, TupleWasmOpcodeElementOfImplFloat32,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplU8InRangeImplSourceModuleSpec, AggregateOfImplU8InRangeImplU8,
    AggregateOfImplWasmOpcodeElementOfImplSimd128, AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImplGenericKind, ElementOfImplWasmOpcode,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplI32, OneOfImplI8, OneOfImplU32,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode, AggregatePrinterPrintCorpusValueClosureU8,
    AggregatePrinterPrintCorpusValueClosureU8AggregateOfImpl,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::json::json_unittest::ArbitraryJsonPrimitiveClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::regexp::regexp_fuzzer::ArbitraryBytesClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    ArbitraryBinopStructureClosure, ArbitrarySimdClosure, ExtMulPairwiseTreeClosure, FuzzBinopOp, FuzzExtMulPairwiseOp,
    FuzzExtMulPairwiseTree,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, Module, NumType, RecursionGroup, RefType, StructType, SubType,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    ConstructorOfClosureFuzzBinopOp, ConstructorOfClosureRefType,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::{meta, printer};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl3, AggregateOfImplConstructorOfClosure, AggregateOfImplDriverActionKind,
    AggregateOfImplDriverActionSpec, AggregateOfImplFieldType, AggregateOfImplFloat32, AggregateOfImplFn,
    AggregateOfImplI32, AggregateOfImplI32ArbitraryImpl, AggregateOfImplI32InRangeImplSimd128,
    AggregateOfImplI32InRangeImplWasmOpcode, AggregateOfImplI32Set, AggregateOfImplModule,
    AggregateOfImplModuleGraphSpec, AggregateOfImplOpKind, AggregateOfImplRecursionGroup, AggregateOfImplSimd128,
    AggregateOfImplSimd128DomainFuzzBinopOp, AggregateOfImplSimd128DomainSimd128,
    AggregateOfImplSimd128DomainSimd128Domain, AggregateOfImplStringStringBasicString,
    AggregateOfImplStringStringSequenceContainerOfImpl, AggregateOfImplStringValue, AggregateOfImplSubType,
    AggregateOfImplU16, AggregateOfImplU8, AggregateOfImplU8ArbitraryImpl, AggregateOfImplU8Domain,
    AggregateOfImplU8SequenceContainerOfImplBool, AggregateOfImplU8SequenceContainerOfImplI32, AggregateOfImplValType,
    AggregateOfImplWasmOpcode, AggregateOfImplYes, AggregateOfImpl_2,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{ArbitraryImpl, ArbitraryImplBool};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, SequenceContainerOfImplConstructorOfClosureSubType,
    SequenceContainerOfImplDriverActionSpec, SequenceContainerOfImplEdgeSpec, SequenceContainerOfImplFieldType,
    SequenceContainerOfImplI8InRangeImpl, SequenceContainerOfImplModule, SequenceContainerOfImplRecursionGroup,
    SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplStmtSpec,
    SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplU8, SequenceContainerOfImplValue,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{Domain, GenericPrinter};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{PrintUserValueI32, PrintUserValueI8};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    GetPrinter, PrintFormattedAggregateValue, PrintValue, PrintValueI32,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    CallWithBits, CallWithVal, MapImpl, MapImplStringMap, MapImplValueVector,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers::{
    ApplyIndex, ApplyIndexUpdateMemoryDictionaryClosure,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::VariantOfImplFunctionType;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    CallWith11I, CallWith12I, CallWith12I_2, CallWith15I, CallWith2I, CallWith3I_2, CallWith4I, CallWith6I, CallWith8I,
    CallWithI, CallWithI_2, CallWithIsAndIs, Call_2, Call_4, Call_6, Call_7, SwitchClosure, apply_index_1,
    apply_index_1_2, apply_index_print_corpus_value_closure_1, apply_index_print_formatted_aggregate_value_closure_1,
    apply_index_print_formatted_aggregate_value_closure_2, apply_index_print_formatted_aggregate_value_closure_2_2,
    switch,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::printer::{
    PrintCorpusValue, PrintCorpusValueCopyableAny, PrintCorpusValueWithVal, PrintMode, print_value, print_value_2,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::functional::function_ref;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::functional::function_ref::FunctionRef;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::numeric::int128::{Int128, Uint128};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::array::array;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::ctype::{isdigit, isprint};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::list::{__list_const_iterator, list, ne_list_const_iterator};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::math::{isfinite_f64, isfinite_rtf80, isnan_f64};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::{__optional_destruct_base, __optional_move_base, optional_2};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::set::SetI32Allocator;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::{
    TupleAggregateOfImpl, TupleArray, TupleElementOfImplArbitraryImpl, TupleI32I32, TupleI32I32U8,
    TupleI32I32U8Allocator, TupleInRangeImpl, TupleList, TupleListList, TupleOneOfImpl, TupleSequenceContainerOfImpl,
    TupleStringBasicStringFlagsU16, TupleStringBasicStringFlagsU8, TupleTuple, TupleVector, get_copy, get_copy_0_4,
    get_copy_0_tuple_2, get_copy_1_tuple, get_copy_1_tuple_2, get_copy_2_3, get_copy_3, get_copy_4,
    get_copy_list_tuple, get_copy_one_of_impl, get_copy_tuple, get_mut_0_4, get_mut_1_3, get_mut_1_4, get_mut_2_3,
    get_mut_3_tuple_2, get_mut_5, get_mut_6, get_mut_7, get_mut_tuple_ref_2, tuple, tuple_1, tuple_13, tuple_16,
    tuple_1_3, tuple_1_4, tuple_2_2, tuple_4,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::pair;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::vector;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::template_utils;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::flags::Flags;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::template_utils::GetOperation;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_weak_refs;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{aggregate_of_impl, domain_base};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl, AggregateOfImpl1, AggregateOfImpl4, BindAggregate, BindAggregateElementOfImplCorpusType,
    GetElementOfImplCorpusTypeMut, GetI32, GetI32Array, GetTupleMut, GetTupleMut_2, GetTupleMut_3, GetU8Tuple,
    RequireCustomCorpusType,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::DomainBase;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::strings::str_format;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::strings::internal::str_format::arg::{FormatArgImpl, Init};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::strings::internal::str_format::bind::{FormatSpecTemplate, FormatSpecTemplate2, FormatSpecTemplate3};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::strings::str_format::{FormatRawSink, format_conversion_char_set};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::variant::{
    AccessBase, GetAlt, GetAltVariant, UnionAvailable, UnionElementOfImplCorpusTypeI32,
    UnionElementOfImplCorpusTypeU32, UnionFlag, UnionI8, ValuelessByException, __copy_assignment, __copy_assignment_2,
    __copy_constructor, __impl, __traits_2, __traits_4, __union_1, __variant, get, get_2, variant, variant_2,
    variant_3,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::simd128::Simd128;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::assembler;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::lib::vector::VectorBool;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::regexp::regexp_flags::Flag;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::utils::boxed_float::Float32;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::value_type::{Nullability, ValueType};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_opcodes::WasmOpcode;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::domain_core::{ConstructorOfClosure, ConstructorOfClosureValType};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    ContainerOfImplBase, GetValue, SequenceContainerOfImpl,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::Index;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry,
};

/// Destroys `target` and constructs a new object of type `T` in place with
/// `args`. This is useful for re-constructing objects in place when `T` is not
/// assignable (e.g. tuples or variants containing non-assignable types).
pub unsafe fn reconstruct_in_place<T: Copy>(target: *mut T, value: T) { rt::new_at(target, value); }

/// If `prefix` is present in `name`, consume everything until the rightmost
/// occurrence of `prefix` and return true. Otherwise, return false.
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn consume_prefix_until(name: *mut string_view, prefix: string_view) -> bool {
    let pos = (*name).rfind(prefix, usize::MAX);
    if usize::MAX == pos {
        return false;
    }
    string_view::remove_prefix(name, pos.wrapping_add(prefix.size()));
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn consume_unnecessary_namespace_prefix(name: *mut string_view) -> bool {
    let mut begin = array::<*const i8, 4>::begin(CONSUME_UNNECESSARY_NAMESPACE_PREFIX_PREFIXES.p());
    let end = array::<*const i8, 4>::end(CONSUME_UNNECESSARY_NAMESPACE_PREFIX_PREFIXES.p());
    while !eq_wrap_iter_wrap_iter::<*const i8>(begin, end) {
        let p = string_view::from_s(*begin.deref());
        if consume_prefix_until(name, p) {
            return true;
        }
        __wrap_iter::<*const *const i8>::inc(&raw mut begin);
    }
    false
}

#[cfg(feature = "unittests")]
pub static CONSUME_UNNECESSARY_NAMESPACE_PREFIX_PREFIXES: rt::Const<array<*const i8, 4>> =
    rt::Const::new(array::<*const i8, 4> {
        __elems: [
            c"()::".as_ptr(),
            c"{anonymous}::".as_ptr(),
            c"(anonymous namespace)::".as_ptr(),
            c"<unnamed>::".as_ptr(),
        ],
    });

/// Use a dedicated namespace so that GCC 12+'s __PRETTY_FUNCTION__ does not
/// omit the `fuzztest::internal::` prefix for types defined in
/// `fuzztest::internal`.
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn get_type_name() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::InRangeImpl<char>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn get_type_name_2() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegralPrinter {
    pub _empty: u8,
}

#[cfg(not(feature = "libv8.so"))]
impl IntegralPrinter {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_user_value<T: Copy, U: Copy>(this: *const Self, v: T, out: FormatRawSink, mode: PrintMode)
    where
        Self: PrintUserValue<U>,
        U: New<T>,
    {
        // Cast to [u]int128 to cover all integral types.
        <Self as PrintUserValue<U>>::print_user_value(this, <U as New<T>>::new(v), out, mode);
    }
}

#[cfg(feature = "unittests")]
pub trait PrintUserValue<T>: Sized {
    unsafe fn print_user_value(this: *const IntegralPrinter, v: T, out: FormatRawSink, p3: PrintMode);
}

pub trait New<T>: Sized {
    unsafe fn new(v: T) -> Self;
}

#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValueI32<i32>: print_user_value(this: *const Self, v: i32, out: FormatRawSink, mode: PrintMode) = Self::print_user_value::<i32, Int128>);
#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValueI32<u32>: print_user_value(this: *const Self, v: u32, out: FormatRawSink, mode: PrintMode) = Self::print_user_value::<u32, Uint128>);
#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValueI32<u8>: print_user_value(this: *const Self, v: u8, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_u8);
#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValueI32<u16>: print_user_value(this: *const Self, v: u16, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_u16);
#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValueI32<DefaultExportKind>: print_user_value(this: *const Self, v: DefaultExportKind, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_default_export_kind);
#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValueI32<DriverActionKind>: print_user_value(this: *const Self, v: DriverActionKind, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_driver_action_kind);
#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValueI32<EdgeKind>: print_user_value(this: *const Self, v: EdgeKind, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_edge_kind);
#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValueI32<OpKind>: print_user_value(this: *const Self, v: OpKind, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_op_kind);
#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValueI32<SyntheticModuleKind>: print_user_value(this: *const Self, v: SyntheticModuleKind, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_synthetic_module_kind);
#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValueI32<ThenSettleKind>: print_user_value(this: *const Self, v: ThenSettleKind, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_then_settle_kind);
#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValueI32<WrapperKind>: print_user_value(this: *const Self, v: WrapperKind, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_wrapper_kind);
#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValueI32<Nullability>: print_user_value(this: *const Self, v: Nullability, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_nullability);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatingPrinter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringPrinter {
    pub _empty: u8,
}

impl StringPrinter {
    pub const MAX_STRING_SIZE: i32 = 1000;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomPrinter {
    pub _empty: u8,
}

#[cfg(not(feature = "libv8.so"))]
impl CustomPrinter {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_user_value<T: Copy>(this: *mut Self, v: *const T, out: FormatRawSink, mode: PrintMode)
    where
        FormatArgImpl: Init<T>,
    {
        if matches!(mode, PrintMode::HumanReadable) {
            // Prefer AbslStringify, fall back on source code printer.
            format::<{ format_conversion_char_set::V }, T>(
                out,
                &FormatSpecTemplate::<{ format_conversion_char_set::V }>::new(c"%v".as_ptr()),
                v,
            );
        } else {
            // Prefer source code printer, fall back on AbslStringify.
            format::<{ format_conversion_char_set::V }, T>(
                out,
                &FormatSpecTemplate::<{ format_conversion_char_set::V }>::new(c"%v".as_ptr()),
                v,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter<DomainT, T> {
    pub domain: *const DomainT,
    pub inner: *const T,
    pub type_name: string_view,
}

#[cfg(feature = "unittests")]
pub type AggregatePrinterDriverActionSpec = AggregatePrinter<
    AggregateOfImplDriverActionKind,
    TupleElementOfImplArbitraryImpl<ElementOfImpl<DriverActionKind>, ArbitraryImpl<u8>>,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterModuleGraphSpec = AggregatePrinter<
    AggregateOfImplDriverActionSpec,
    tuple<
        SequenceContainerOfImplSourceModuleSpec,
        SequenceContainerOfImplSyntheticModuleKind,
        SequenceContainerOfImplDriverActionSpec,
    >,
>;

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, U: Copy>
    AggregatePrinter<
        AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
        tuple_4<Inner0, Inner1, Inner2, Inner3>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_corpus_value<V: Copy, W: Copy, X: Copy, Y: Copy, const N: usize>(
        this: *const Self,
        v: *const U,
        out: FormatRawSink,
        mode: PrintMode,
    ) where
        *const U: BindAggregate<tuple_4<*const V, *const W, *const X, *const Y>>,
        FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: function_ref::New<
                *mut AggregatePrinterPrintCorpusValueClosureNo_2<
                    AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
                    Inner0,
                    Inner1,
                    Inner2,
                    Inner3,
                >,
                AggregatePrinterPrintCorpusValueClosureNo_2<
                    AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
                    Inner0,
                    Inner1,
                    Inner2,
                    Inner3,
                >,
            >,
        AggregatePrinterPrintFormattedAggregateValueClosure_2<
            AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
            tuple_4<Inner0, Inner1, Inner2, Inner3>,
            tuple_4<*const V, *const W, *const X, *const Y>,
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
                N,
            >,
    {
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::print_formatted_aggregate_value::<U, tuple_4<*const V, *const W, *const X, *const Y>, 4, (), (), 0, N>(
            this,
            v,
            out,
            mode,
            string_view::of(c"{"),
            string_view::of(c"}"),
            FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new::<
                *mut AggregatePrinterPrintCorpusValueClosureNo_2<
                    AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
                    Inner0,
                    Inner1,
                    Inner2,
                    Inner3,
                >,
                AggregatePrinterPrintCorpusValueClosureNo_2<
                    AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
                    Inner0,
                    Inner1,
                    Inner2,
                    Inner3,
                >,
            >(&mut AggregatePrinterPrintCorpusValueClosureNo_2::<
                AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
                Inner0,
                Inner1,
                Inner2,
                Inner3,
            > {
                _empty: 0,
                _of: std::marker::PhantomData,
            }),
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    AggregatePrinter<AggregateOfImpl<T, N, Inner0, Inner1, U, V>, V>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_corpus_value<W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *const Self,
        v: *const U,
        out: FormatRawSink,
        mode: PrintMode,
    ) where
        *const U: BindAggregate<tuple_2_2<*const W, *const X>>,
        FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: function_ref::New<
                *mut AggregatePrinterPrintCorpusValueClosure<
                    AggregateOfImpl<T, N, Inner0, Inner1, U, V>,
                    Inner0,
                    Inner1,
                >,
                AggregatePrinterPrintCorpusValueClosure<AggregateOfImpl<T, N, Inner0, Inner1, U, V>, Inner0, Inner1>,
            >,
        *const Inner0: PrintValue<W, Y, (), 0>,
        *const V: GetI32<Inner0, 0, Inner0, Inner1> + GetI32<Inner1, 1, Inner0, Inner1>,
        *const Inner1: PrintValue<X, Z, (), 0>,
    {
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::print_formatted_aggregate_value::<U, tuple_2_2<*const W, *const X>, 2, Y, Z, 0, 0>(
            this,
            v,
            out,
            mode,
            string_view::of(c"{"),
            string_view::of(c"}"),
            FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new::<
                *mut AggregatePrinterPrintCorpusValueClosure<
                    AggregateOfImpl<T, N, Inner0, Inner1, U, V>,
                    Inner0,
                    Inner1,
                >,
                AggregatePrinterPrintCorpusValueClosure<AggregateOfImpl<T, N, Inner0, Inner1, U, V>, Inner0, Inner1>,
            >(&mut AggregatePrinterPrintCorpusValueClosure::<
                AggregateOfImpl<T, N, Inner0, Inner1, U, V>,
                Inner0,
                Inner1,
            > {
                _empty: 0,
                _of: std::marker::PhantomData,
            }),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_corpus_value_3<W: Copy, X: Copy, Y: Copy, const M: usize>(
        this: *const Self,
        v: *const U,
        out: FormatRawSink,
        mode: PrintMode,
    ) where
        *const U: BindAggregate<tuple_2_2<*const W, *const X>>,
        *const Inner0: PrintValue<W, Y, (), M>,
        *const V: GetI32<Inner0, 0, Inner0, Inner1> + GetI32<Inner1, 1, Inner0, Inner1>,
        *const Inner1: PrintValueI32<X>,
        FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: function_ref::New<
                *mut AggregatePrinterPrintCorpusValueClosure<
                    AggregateOfImpl<T, N, Inner0, Inner1, U, V>,
                    Inner0,
                    Inner1,
                >,
                AggregatePrinterPrintCorpusValueClosure<AggregateOfImpl<T, N, Inner0, Inner1, U, V>, Inner0, Inner1>,
            >,
    {
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::print_formatted_aggregate_value_tuple::<W, X, Y, M>(
            this,
            v,
            out,
            mode,
            string_view::of(c"{"),
            string_view::of(c"}"),
            FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new::<
                *mut AggregatePrinterPrintCorpusValueClosure<
                    AggregateOfImpl<T, N, Inner0, Inner1, U, V>,
                    Inner0,
                    Inner1,
                >,
                AggregatePrinterPrintCorpusValueClosure<AggregateOfImpl<T, N, Inner0, Inner1, U, V>, Inner0, Inner1>,
            >(&mut AggregatePrinterPrintCorpusValueClosure::<
                AggregateOfImpl<T, N, Inner0, Inner1, U, V>,
                Inner0,
                Inner1,
            > {
                _empty: 0,
                _of: std::marker::PhantomData,
            }),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_tuple<W: Copy, X: Copy, Y: Copy, const M: usize>(
        this: *const Self,
        v: *const U,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) where
        *const U: BindAggregate<tuple_2_2<*const W, *const X>>,
        *const Inner0: PrintValue<W, Y, (), M>,
        *const V: GetI32<Inner0, 0, Inner0, Inner1> + GetI32<Inner1, 1, Inner0, Inner1>,
        *const Inner1: PrintValueI32<X>,
    {
        let mut bound = <*const U as BindAggregate<tuple_2_2<*const W, *const X>>>::bind_aggregate(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImpl<T, N, Inner0, Inner1, U, V>,
            V,
            tuple_2_2<*const W, *const X>,
        > {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const prefix);
        apply_index_print_formatted_aggregate_value_closure_2::<T, N, Inner0, Inner1, U, V, W, X, Y, M>(
            AggregatePrinterPrintFormattedAggregateValueClosure_2::<
                AggregateOfImpl<T, N, Inner0, Inner1, U, V>,
                V,
                tuple_2_2<*const W, *const X>,
            > {
                print_one: &raw const print_one,
            },
        );
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const suffix);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, const N: i32, Inner0: Copy, U: Copy, V: Copy> AggregatePrinter<AggregateOfImpl1<T, N, Inner0, U, V>, V> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_corpus_value_3<W: Copy>(this: *const Self, v: *const U, out: FormatRawSink, mode: PrintMode)
    where
        *const U: BindAggregate<tuple_1<*const W>>,
        *const Inner0: PrintValueI32<W>,
        *const V: GetI32Array<Inner0>,
        FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: function_ref::New<
                *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl1<T, N, Inner0, U, V>, Inner0>,
                AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl1<T, N, Inner0, U, V>, Inner0>,
            >,
    {
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::print_formatted_aggregate_value_tuple::<W>(
            this,
            v,
            out,
            mode,
            string_view::of(c"{"),
            string_view::of(c"}"),
            FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new::<
                *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl1<T, N, Inner0, U, V>, Inner0>,
                AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl1<T, N, Inner0, U, V>, Inner0>,
            >(&mut AggregatePrinterPrintCorpusValueClosure_2::<
                AggregateOfImpl1<T, N, Inner0, U, V>,
                Inner0,
            > {
                _empty: 0,
                _of: std::marker::PhantomData,
            }),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_corpus_value(this: *const Self, v: *const U, out: FormatRawSink, mode: PrintMode)
    where
        Self: PrintFormattedAggregateValue<U, (), 0, 0>,
        FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: function_ref::New<
                *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl1<T, N, Inner0, U, V>, Inner0>,
                AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl1<T, N, Inner0, U, V>, Inner0>,
            >,
    {
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        <Self as PrintFormattedAggregateValue<U, (), 0, 0>>::print_formatted_aggregate_value(
            this,
            v,
            out,
            mode,
            string_view::of(c"{"),
            string_view::of(c"}"),
            FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new::<
                *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl1<T, N, Inner0, U, V>, Inner0>,
                AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl1<T, N, Inner0, U, V>, Inner0>,
            >(&mut AggregatePrinterPrintCorpusValueClosure_2::<
                AggregateOfImpl1<T, N, Inner0, U, V>,
                Inner0,
            > {
                _empty: 0,
                _of: std::marker::PhantomData,
            }),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_tuple<W: Copy>(
        this: *const Self,
        v: *const U,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) where
        *const U: BindAggregate<tuple_1<*const W>>,
        *const Inner0: PrintValueI32<W>,
        *const V: GetI32Array<Inner0>,
    {
        let mut bound = <*const U as BindAggregate<tuple_1<*const W>>>::bind_aggregate(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImpl1<T, N, Inner0, U, V>,
            V,
            tuple_1<*const W>,
        > {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const prefix);
        apply_index_print_formatted_aggregate_value_closure_1::<T, N, Inner0, U, V, W>(
            AggregatePrinterPrintFormattedAggregateValueClosure_2::<
                AggregateOfImpl1<T, N, Inner0, U, V>,
                V,
                tuple_1<*const W>,
            > {
                print_one: &raw const print_one,
            },
        );
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const suffix);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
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
    >
{
    #[inline]
    pub unsafe fn print_corpus_value(
        this: *const Self,
        v: *const tuple<ASTNode, CopyableAny, CopyableAny>,
        out: FormatRawSink,
        mode: PrintMode,
    ) where
        Self: PrintFormattedAggregateValue<tuple<ASTNode, CopyableAny, CopyableAny>, (), 0, 0>,
        FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: function_ref::New<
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
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        <Self as PrintFormattedAggregateValue<tuple<ASTNode, CopyableAny, CopyableAny>, (), 0, 0>>::print_formatted_aggregate_value(this, v, out, mode, string_view::of(c"{"), string_view::of(c"}"), FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new::<*mut AggregatePrinterPrintCorpusValueClosureNo<AggregateOfImpl3<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>, { RequireCustomCorpusType::No as i32 }, InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>, ASTNode>, InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>, AggregatePrinterPrintCorpusValueClosureNo<AggregateOfImpl3<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>, { RequireCustomCorpusType::No as i32 }, InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>, ASTNode>, InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>>(&mut AggregatePrinterPrintCorpusValueClosureNo::<AggregateOfImpl3<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>, { RequireCustomCorpusType::No as i32 }, InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>, ASTNode>, InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>> { _empty: 0, _of: std::marker::PhantomData }));
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<DomainT: Copy, T: Copy> AggregatePrinter<DomainT, T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_corpus_value_2<U: Copy, V: Copy>(
        this: *const Self,
        v: *const U,
        out: FormatRawSink,
        mode: PrintMode,
    ) where
        FormatArgImpl: Init<V>,
        DomainT: GetValue<U, V, ()>,
    {
        // Prefer the custom printer if there is one.
        CustomPrinter::print_user_value::<V>(
            &mut CustomPrinter { _empty: 0 },
            &<DomainT as GetValue<U, V, ()>>::get_value((*this).domain, v),
            out,
            mode,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_corpus_value_list<U: Copy, V: Copy>(
        this: *const Self,
        v: *const U,
        out: FormatRawSink,
        mode: PrintMode,
    ) where
        V: rt::Destroy,
        FormatArgImpl: Init<V>,
        DomainT: aggregate_of_impl::GetValue<V, U, ()>,
    {
        // Prefer the custom printer if there is one.
        {
            rt::temp!(t, V);
            CustomPrinter::print_user_value::<V>(
                &mut CustomPrinter { _empty: 0 },
                {
                    <DomainT as aggregate_of_impl::GetValue<V, U, ()>>::get_value(t.p(), (*this).domain, v);
                    t.live()
                },
                out,
                mode,
            );
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_formatted_aggregate_value<
        U: Copy,
        V: Copy,
        const N: usize,
        W: Copy,
        X: Copy,
        const M: usize,
        const K: usize,
    >(
        this: *const Self,
        v: *const U,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) where
        *const U: BindAggregate<V>,
        AggregatePrinterPrintFormattedAggregateValueClosure_2<DomainT, T, V>: ApplyIndexUpdateMemoryDictionaryClosure<
                N,
                W,
                X,
                M,
                (),
                (),
                (),
                (),
                0,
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
                K,
            >,
    {
        let mut bound = <*const U as BindAggregate<V>>::bind_aggregate(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosure::<DomainT, T, V> {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const prefix);
        <AggregatePrinterPrintFormattedAggregateValueClosure_2<DomainT, T, V> as ApplyIndexUpdateMemoryDictionaryClosure<N, W, X, M, (), (), (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), K>>::apply_index(AggregatePrinterPrintFormattedAggregateValueClosure_2::<DomainT, T, V> { print_one: &raw const print_one });
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const suffix);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintCorpusValueClosure_2<DomainT, Inner0> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(DomainT, Inner0)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintCorpusValueClosureNo_2<DomainT, Inner0, Inner1, Inner2, Inner3> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(DomainT, Inner0, Inner1, Inner2, Inner3)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintCorpusValueClosure<DomainT, Inner0, Inner1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(DomainT, Inner0, Inner1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintCorpusValueClosureNo<DomainT, Inner0, Inner1, Inner2> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(DomainT, Inner0, Inner1, Inner2)>,
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, U: Copy>
    AggregatePrinterPrintCorpusValueClosureNo_2<
        AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
        Inner0,
        Inner1,
        Inner2,
        Inner3,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            format_format_raw_sink(out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const element);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    AggregatePrinterPrintCorpusValueClosure<AggregateOfImpl<T, N, Inner0, Inner1, U, V>, Inner0, Inner1>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            format_format_raw_sink(out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const element);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy>
    AggregatePrinterPrintCorpusValueClosureNo<
        AggregateOfImpl3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
        Inner0,
        Inner1,
        Inner2,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            format_format_raw_sink(out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const element);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, const N: i32, Inner0: Copy, U: Copy, V: Copy>
    AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl1<T, N, Inner0, U, V>, Inner0>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            format_format_raw_sink(out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const element);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    AggregatePrinter<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>, V>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_tuple_2<W: Copy, X: Copy>(
        this: *const Self,
        v: *const U,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) where
        *const U: BindAggregateElementOfImplCorpusType<W, X>,
        *const Inner0: PrintValueI32<W>,
        *const V: GetI32<Inner0, 0, Inner0, Inner1> + GetI32<Inner1, 1, Inner0, Inner1>,
        *const Inner1: PrintValueI32<X>,
    {
        let mut bound = <*const U as BindAggregateElementOfImplCorpusType<W, X>>::bind_aggregate(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
            V,
            tuple_2_2<*const W, *const X>,
        > {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const prefix);
        apply_index_print_formatted_aggregate_value_closure_2_2::<T, Inner0, Inner1, U, V, W, X>(
            AggregatePrinterPrintFormattedAggregateValueClosure_2::<
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
                V,
                tuple_2_2<*const W, *const X>,
            > {
                print_one: &raw const print_one,
            },
        );
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const suffix);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintFormattedAggregateValueClosure<DomainT, T, U> {
    pub this_: *const AggregatePrinter<DomainT, T>,
    pub bound: *mut U,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    pub out: *mut FormatRawSink,
}

#[cfg(feature = "unittests")]
impl<
    T: Copy,
    const N: i32,
    Inner0: Copy,
    Inner1: Copy,
    Inner2: Copy,
    Inner3: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
>
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImpl4<T, N, Inner0, Inner1, Inner2, Inner3, U>,
        tuple_4<Inner0, Inner1, Inner2, Inner3>,
        tuple_4<*const V, *const W, *const X, *const Y>,
    >
{
    #[inline]
    pub unsafe fn call<Z: Copy, T2: Copy, const M: usize, const K: usize>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        *const Z: PrintValueI32<T2>,
        *const tuple_4<Inner0, Inner1, Inner2, Inner3>:
            template_utils::Get<*const Z, M, Inner0, Inner1, Inner2, Inner3, K>,
        *mut tuple_4<*const V, *const W, *const X, *const Y>: GetTupleMut<*const T2, M>,
    {
        rt::scoped!(string, str_out = string::new());
        <*const Z as PrintValueI32<T2>>::print_value(
            <*const tuple_4<Inner0, Inner1, Inner2, Inner3> as template_utils::Get<
                *const Z,
                M,
                Inner0,
                Inner1,
                Inner2,
                Inner3,
                K,
            >>::get((*(*this).this_).inner),
            *<*mut tuple_4<*const V, *const W, *const X, *const Y> as GetTupleMut<*const T2, M>>::get((*this).bound),
            FormatRawSink::new::<string>(&raw mut str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<M>(),
            string::to_string_view(&raw const str_out),
        );
    }
}

#[cfg(feature = "unittests")]
impl AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl {
    #[inline]
    pub unsafe fn call<const N: usize, const M: usize, const K: usize>(this: *const Self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value::<InRangeImpl<u8>, u8>(
            get_copy_u8::<N, M>((*(*this).this_).inner),
            *get_mut_7::<*const u8, N, K>((*this).bound),
            FormatRawSink::new::<string>(&raw mut str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<N>(),
            string::to_string_view(&raw const str_out),
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImpl<T, N, Inner0, Inner1, U, V>,
        V,
        tuple_2_2<*const W, *const X>,
    >
{
    #[inline]
    pub unsafe fn call<Y: Copy, Z: Copy, const M: usize, T2: Copy, const K: usize>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        *const Y: PrintValue<Z, T2, (), K>,
        *const V: GetI32<Y, M, Inner0, Inner1>,
        *mut tuple_2_2<*const W, *const X>: GetTupleMut_2<Z, M>,
    {
        rt::scoped!(string, str_out = string::new());
        <*const Y as PrintValue<Z, T2, (), K>>::print_value(
            <*const V as GetI32<Y, M, Inner0, Inner1>>::get((*(*this).this_).inner),
            <*mut tuple_2_2<*const W, *const X> as GetTupleMut_2<Z, M>>::get((*this).bound),
            FormatRawSink::new::<string>(&raw mut str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<M>(),
            string::to_string_view(&raw const str_out),
        );
    }

    #[inline]
    pub unsafe fn call_2<Y: Copy, Z: Copy, const M: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *const Y: PrintValueI32<Z>,
        *const V: GetI32<Y, M, Inner0, Inner1>,
        *mut tuple_2_2<*const W, *const X>: GetTupleMut_2<Z, M>,
    {
        rt::scoped!(string, str_out = string::new());
        <*const Y as PrintValueI32<Z>>::print_value(
            <*const V as GetI32<Y, M, Inner0, Inner1>>::get((*(*this).this_).inner),
            *<*mut tuple_2_2<*const W, *const X> as GetTupleMut_2<Z, M>>::get((*this).bound),
            FormatRawSink::new::<string>(&raw mut str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<M>(),
            string::to_string_view(&raw const str_out),
        );
    }
}

#[cfg(feature = "unittests")]
impl AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainArray {
    #[inline]
    pub unsafe fn call_2<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *const TupleSimd128DomainDomain:
            assembler::Get<*const Domain<Simd128>, N, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>,
        *mut tuple<*const CopyableAny, *const CopyableAny, *const CopyableAny>: GetTupleMut_3<*const CopyableAny, N>,
    {
        rt::scoped!(string, str_out = string::new());
        print_value_2::<Domain<Simd128>, CopyableAny, GenericPrinter, (), (), (), (), 0, (), ()>(
            <*const TupleSimd128DomainDomain as assembler::Get<
                *const Domain<Simd128>,
                N,
                Domain<Simd128>,
                Domain<Simd128>,
                Domain<Simd128>,
            >>::get((*(*this).this_).inner),
            <*mut tuple<*const CopyableAny, *const CopyableAny, *const CopyableAny> as GetTupleMut_3<
                *const CopyableAny,
                N,
            >>::get((*this).bound),
            FormatRawSink::new::<string>(&raw mut str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<N>(),
            string::to_string_view(&raw const str_out),
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImpl4<
            T,
            { RequireCustomCorpusType::No as i32 },
            Inner0,
            Inner1,
            Inner2,
            Inner3,
            tuple_4<U, V, W, X>,
        >,
        tuple_4<Inner0, Inner1, Inner2, Inner3>,
        tuple_4<*const U, *const V, *const W, *const X>,
    >
{
    #[inline]
    pub unsafe fn call_2<Y: Copy, Z: Copy, const N: usize, const M: usize>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        *const Y: PrintValue<Z, (), (), 0>,
        *const tuple_4<Inner0, Inner1, Inner2, Inner3>:
            template_utils::Get<*const Y, N, Inner0, Inner1, Inner2, Inner3, M>,
        *mut tuple_4<*const U, *const V, *const W, *const X>: GetTupleMut<*const Z, N>,
    {
        rt::scoped!(string, str_out = string::new());
        <*const Y as PrintValue<Z, (), (), 0>>::print_value(
            <*const tuple_4<Inner0, Inner1, Inner2, Inner3> as template_utils::Get<
                *const Y,
                N,
                Inner0,
                Inner1,
                Inner2,
                Inner3,
                M,
            >>::get((*(*this).this_).inner),
            <*mut tuple_4<*const U, *const V, *const W, *const X> as GetTupleMut<*const Z, N>>::get((*this).bound),
            FormatRawSink::new::<string>(&raw mut str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<N>(),
            string::to_string_view(&raw const str_out),
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImpl3<T, N, Inner0, Inner1, Inner2, U, V, W>,
        tuple<Inner0, Inner1, Inner2>,
        tuple<*const U, *const V, *const W>,
    >
{
    #[inline]
    pub unsafe fn call_3(this: *const Self, i: integral_constant<usize>)
    where
        *const Inner0: PrintValueI32<U>,
    {
        rt::scoped!(string, str_out = string::new());
        <*const Inner0 as PrintValueI32<U>>::print_value(
            get_copy_0_tuple_2::<Inner0, Inner1, Inner2>((*(*this).this_).inner),
            *get_mut_0_4::<*const U, *const V, *const W>((*this).bound),
            FormatRawSink::new::<string>(&raw mut str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<0>(),
            string::to_string_view(&raw const str_out),
        );
    }

    #[inline]
    pub unsafe fn call<const M: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *const Inner2: PrintValue<W, (), (), 0>,
    {
        rt::scoped!(string, str_out = string::new());
        <*const Inner2 as PrintValue<W, (), (), 0>>::print_value(
            get_copy_2_3::<Inner0, Inner1, Inner2, M>((*(*this).this_).inner),
            get_mut_2_3::<*const U, *const V, *const W>((*this).bound),
            FormatRawSink::new::<string>(&raw mut str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<2>(),
            string::to_string_view(&raw const str_out),
        );
    }

    #[inline]
    pub unsafe fn call_6(this: *const Self, i: integral_constant<usize>)
    where
        *const Inner0: PrintValue<U, (), (), 0>,
    {
        rt::scoped!(string, str_out = string::new());
        <*const Inner0 as PrintValue<U, (), (), 0>>::print_value(
            get_copy_0_tuple_2::<Inner0, Inner1, Inner2>((*(*this).this_).inner),
            get_mut_0_4::<*const U, *const V, *const W>((*this).bound),
            FormatRawSink::new::<string>(&raw mut str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<0>(),
            string::to_string_view(&raw const str_out),
        );
    }

    #[inline]
    pub unsafe fn call_4(this: *const Self, i: integral_constant<usize>)
    where
        *const Inner1: PrintValue<V, (), (), 0>,
    {
        rt::scoped!(string, str_out = string::new());
        <*const Inner1 as PrintValue<V, (), (), 0>>::print_value(
            get_copy_1_tuple_2::<Inner0, Inner1, Inner2>((*(*this).this_).inner),
            get_mut_1_4::<*const U, *const V, *const W>((*this).bound),
            FormatRawSink::new::<string>(&raw mut str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<1>(),
            string::to_string_view(&raw const str_out),
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImpl3<T, N, Inner0, Inner1, Inner2, U, U, V>,
        tuple<Inner0, Inner1, Inner2>,
        tuple<*const U, *const U, *const V>,
    >
{
    #[inline]
    pub unsafe fn call_5(this: *const Self, i: integral_constant<usize>)
    where
        *const Inner1: PrintValueI32<U>,
    {
        rt::scoped!(string, str_out = string::new());
        <*const Inner1 as PrintValueI32<U>>::print_value(
            get_copy_1_tuple_2::<Inner0, Inner1, Inner2>((*(*this).this_).inner),
            *get_mut_1_4::<*const U, *const U, *const V>((*this).bound),
            FormatRawSink::new::<string>(&raw mut str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<1>(),
            string::to_string_view(&raw const str_out),
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, Inner0: Copy, U: Copy, V: Copy, W: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure<AggregateOfImpl1<T, N, Inner0, U, V>, V, tuple_1<*const W>>
{
    #[inline]
    pub unsafe fn call_2(this: *const Self, i: integral_constant<usize>)
    where
        *const Inner0: PrintValueI32<W>,
        *const V: GetI32Array<Inner0>,
    {
        rt::scoped!(string, str_out = string::new());
        <*const Inner0 as PrintValueI32<W>>::print_value(
            <*const V as GetI32Array<Inner0>>::get((*(*this).this_).inner),
            *get_mut_tuple_ref_2::<W>((*this).bound),
            FormatRawSink::new::<string>(&raw mut str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<0>(),
            string::to_string_view(&raw const str_out),
        );
    }

    #[inline]
    pub unsafe fn call<X: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        *const Inner0: PrintValue<W, X, (), 0>,
        *const V: GetI32Array<Inner0>,
    {
        rt::scoped!(string, str_out = string::new());
        <*const Inner0 as PrintValue<W, X, (), 0>>::print_value(
            <*const V as GetI32Array<Inner0>>::get((*(*this).this_).inner),
            get_mut_tuple_ref_2::<W>((*this).bound),
            FormatRawSink::new::<string>(&raw mut str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<0>(),
            string::to_string_view(&raw const str_out),
        );
    }
}

#[cfg(feature = "unittests")]
impl
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplWasmOpcodeElementOfImplSimd128,
        TupleWasmOpcodeElementOfImplSimd128,
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8,
    >
{
    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy, const N: usize, const M: usize, const K: usize>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        *const T: PrintValueI32<U>,
    {
        rt::scoped!(string, str_out = string::new());
        <*const T as PrintValueI32<U>>::print_value(
            get_copy_3::<
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128DomainSimd128Domain,
                AggregateOfImplU8InRangeImplU8,
                InRangeImpl<i32>,
                ArbitraryImplBool,
                T,
                N,
                M,
            >((*(*this).this_).inner),
            *get_mut_5::<
                *const ElementOfImplCorpusType,
                *const tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                *const array<u8, 16>,
                *const i32,
                *const bool,
                *const U,
                N,
                K,
            >((*this).bound),
            FormatRawSink::new::<string>(&raw mut str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<N>(),
            string::to_string_view(&raw const str_out),
        );
    }

    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy, W: Copy, const N: usize, const M: usize, const K: usize>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        T: GetPrinter<AggregatePrinter<T, V>>,
        AggregatePrinter<T, V>: PrintCorpusValue<U, W, W, W, W, 0>,
    {
        rt::scoped!(string, str_out = string::new());
        print_value_2::<T, U, AggregatePrinter<T, V>, W, W, W, W, 0, W, W>(
            get_copy_3::<
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128DomainSimd128Domain,
                AggregateOfImplU8InRangeImplU8,
                InRangeImpl<i32>,
                ArbitraryImplBool,
                T,
                N,
                M,
            >((*(*this).this_).inner),
            get_mut_5::<
                *const ElementOfImplCorpusType,
                *const tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                *const array<u8, 16>,
                *const i32,
                *const bool,
                *const U,
                N,
                K,
            >((*this).bound),
            FormatRawSink::new::<string>(&raw mut str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<N>(),
            string::to_string_view(&raw const str_out),
        );
    }
}

#[cfg(feature = "unittests")]
impl
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
        TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl,
        TupleElementOfImplCorpusTypeElementOfImplCorpusType,
    >
{
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, const N: usize, const M: usize, const K: usize>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        *const T: PrintValueI32<U>,
    {
        rt::scoped!(string, str_out = string::new());
        <*const T as PrintValueI32<U>>::print_value(
            get_copy_4::<
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128,
                OneOfImplI32,
                InRangeImpl<u8>,
                InRangeImpl<i32>,
                ArbitraryImplBool,
                T,
                N,
                M,
            >((*(*this).this_).inner),
            *get_mut_6::<
                *const ElementOfImplCorpusType,
                *const TupleCopyableAnyCopyableAny,
                *const variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                *const u8,
                *const i32,
                *const bool,
                *const U,
                N,
                K,
            >((*this).bound),
            FormatRawSink::new::<string>(&raw mut str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<N>(),
            string::to_string_view(&raw const str_out),
        );
    }

    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy, V: Copy, const N: usize, const M: usize, const K: usize>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        *const T: PrintValue<U, V, (), 0>,
    {
        rt::scoped!(string, str_out = string::new());
        <*const T as PrintValue<U, V, (), 0>>::print_value(
            get_copy_4::<
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128,
                OneOfImplI32,
                InRangeImpl<u8>,
                InRangeImpl<i32>,
                ArbitraryImplBool,
                T,
                N,
                M,
            >((*(*this).this_).inner),
            get_mut_6::<
                *const ElementOfImplCorpusType,
                *const TupleCopyableAnyCopyableAny,
                *const variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                *const u8,
                *const i32,
                *const bool,
                *const U,
                N,
                K,
            >((*this).bound),
            FormatRawSink::new::<string>(&raw mut str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<N>(),
            string::to_string_view(&raw const str_out),
        );
    }
}

#[cfg(feature = "unittests")]
impl
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplU8InRangeImplSourceModuleSpec,
        TupleEdgeSpecSequenceContainerOfImpl,
        TupleU8List,
    >
{
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, const N: usize, const M: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *const T: PrintValue<U, (), (), 0>,
        *mut TupleU8List: GetU8Tuple<*const U, N>,
    {
        rt::scoped!(string, str_out = string::new());
        <*const T as PrintValue<U, (), (), 0>>::print_value(
            get_copy_tuple::<
                SequenceContainerOfImplEdgeSpec,
                ElementOfImpl<DefaultExportKind>,
                InRangeImpl<u8>,
                AggregateOfImplU8ArbitraryImpl,
                SequenceContainerOfImplStmtSpec,
                T,
                N,
                M,
            >((*(*this).this_).inner),
            <*mut TupleU8List as GetU8Tuple<*const U, N>>::get((*this).bound),
            FormatRawSink::new::<string>(&raw mut str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<N>(),
            string::to_string_view(&raw const str_out),
        );
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintFormattedAggregateValueClosure_2<DomainT, T, U> {
    pub print_one: *const AggregatePrinterPrintFormattedAggregateValueClosure<DomainT, T, U>,
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy, W: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImpl4<T, N, Inner0, Inner1, Inner1, ArbitraryImpl<U>, V>,
        tuple_4<Inner0, Inner1, Inner1, ArbitraryImpl<U>>,
        tuple_4<*const W, *const W, *const W, *const U>,
    >
{
    #[inline]
    pub unsafe fn call<const M: usize, const K: usize>(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) where
        *const Inner0: PrintValueI32<W>,
        *const tuple_4<Inner0, Inner1, Inner1, ArbitraryImpl<U>>: template_utils::Get<*const Inner0, 0, Inner0, Inner1, Inner1, ArbitraryImpl<U>, 0>
            + template_utils::Get<*const Inner1, 1, Inner0, Inner1, Inner1, ArbitraryImpl<U>, 0>
            + template_utils::Get<*const Inner1, 2, Inner0, Inner1, Inner1, ArbitraryImpl<U>, M>
            + template_utils::Get<*const ArbitraryImpl<U>, 3, Inner0, Inner1, Inner1, ArbitraryImpl<U>, K>,
        *const Inner1: PrintValueI32<W>,
        *const ArbitraryImpl<U>: PrintValueI32<U>,
    {
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImpl4<T, N, Inner0, Inner1, Inner1, ArbitraryImpl<U>, V>,
            tuple_4<Inner0, Inner1, Inner1, ArbitraryImpl<U>>,
            tuple_4<*const W, *const W, *const W, *const U>,
        >::call::<Inner0, W, 0, 0>((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImpl4<T, N, Inner0, Inner1, Inner1, ArbitraryImpl<U>, V>,
            tuple_4<Inner0, Inner1, Inner1, ArbitraryImpl<U>>,
            tuple_4<*const W, *const W, *const W, *const U>,
        >::call::<Inner1, W, 1, 0>((*this).print_one, is_2);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImpl4<T, N, Inner0, Inner1, Inner1, ArbitraryImpl<U>, V>,
            tuple_4<Inner0, Inner1, Inner1, ArbitraryImpl<U>>,
            tuple_4<*const W, *const W, *const W, *const U>,
        >::call::<Inner1, W, 2, M>((*this).print_one, is_3);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImpl4<T, N, Inner0, Inner1, Inner1, ArbitraryImpl<U>, V>,
            tuple_4<Inner0, Inner1, Inner1, ArbitraryImpl<U>>,
            tuple_4<*const W, *const W, *const W, *const U>,
        >::call::<ArbitraryImpl<U>, U, 3, K>((*this).print_one, is_4);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImpl<T, N, Inner0, Inner1, U, V>,
        V,
        tuple_2_2<*const W, *const X>,
    >
{
    #[inline]
    pub unsafe fn call<Y: Copy, Z: Copy>(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
    ) where
        *const Inner0: PrintValue<W, Y, (), 0>,
        *const V: GetI32<Inner0, 0, Inner0, Inner1> + GetI32<Inner1, 1, Inner0, Inner1>,
        *const Inner1: PrintValue<X, Z, (), 0>,
    {
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImpl<T, N, Inner0, Inner1, U, V>,
            V,
            tuple_2_2<*const W, *const X>,
        >::call::<Inner0, W, 0, Y, 0>((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImpl<T, N, Inner0, Inner1, U, V>,
            V,
            tuple_2_2<*const W, *const X>,
        >::call::<Inner1, X, 1, Z, 0>((*this).print_one, is_2);
    }

    #[inline]
    pub unsafe fn call_usize<Y: Copy, const M: usize>(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
    ) where
        *const Inner0: PrintValue<W, Y, (), M>,
        *const V: GetI32<Inner0, 0, Inner0, Inner1> + GetI32<Inner1, 1, Inner0, Inner1>,
        *const Inner1: PrintValueI32<X>,
    {
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImpl<T, N, Inner0, Inner1, U, V>,
            V,
            tuple_2_2<*const W, *const X>,
        >::call::<Inner0, W, 0, Y, M>((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImpl<T, N, Inner0, Inner1, U, V>,
            V,
            tuple_2_2<*const W, *const X>,
        >::call_2::<Inner1, X, 1>((*this).print_one, is_2);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, Inner0: Copy, U: Copy, V: Copy, W: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure_2<AggregateOfImpl1<T, N, Inner0, U, V>, V, tuple_1<*const W>>
{
    #[inline]
    pub unsafe fn call_2(this: *const Self, is: integral_constant<usize>)
    where
        *const Inner0: PrintValueI32<W>,
        *const V: GetI32Array<Inner0>,
    {
        AggregatePrinterPrintFormattedAggregateValueClosure::<AggregateOfImpl1<T, N, Inner0, U, V>, V, tuple_1<*const W>>::call_2((*this).print_one, is);
    }

    #[inline]
    pub unsafe fn call<X: Copy>(this: *const Self, is: integral_constant<usize>)
    where
        *const Inner0: PrintValue<W, X, (), 0>,
        *const V: GetI32Array<Inner0>,
    {
        AggregatePrinterPrintFormattedAggregateValueClosure::<AggregateOfImpl1<T, N, Inner0, U, V>, V, tuple_1<*const W>>::call::<X>((*this).print_one, is);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImpl3<T, N, Inner0, Inner1, Inner2, U, V, W>,
        tuple<Inner0, Inner1, Inner2>,
        tuple<*const U, *const V, *const W>,
    >
{
    #[inline]
    pub unsafe fn call<const M: usize>(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) where
        *const Inner0: PrintValue<U, (), (), 0>,
        *const Inner1: PrintValue<V, (), (), 0>,
        *const Inner2: PrintValue<W, (), (), 0>,
    {
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImpl3<T, N, Inner0, Inner1, Inner2, U, V, W>,
            tuple<Inner0, Inner1, Inner2>,
            tuple<*const U, *const V, *const W>,
        >::call_6((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImpl3<T, N, Inner0, Inner1, Inner2, U, V, W>,
            tuple<Inner0, Inner1, Inner2>,
            tuple<*const U, *const V, *const W>,
        >::call_4((*this).print_one, is_2);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImpl3<T, N, Inner0, Inner1, Inner2, U, V, W>,
            tuple<Inner0, Inner1, Inner2>,
            tuple<*const U, *const V, *const W>,
        >::call::<M>((*this).print_one, is_3);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
        V,
        tuple_2_2<*const W, *const X>,
    >
{
    #[inline]
    pub unsafe fn call_usize_2(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>)
    where
        *const Inner0: PrintValueI32<W>,
        *const V: GetI32<Inner0, 0, Inner0, Inner1> + GetI32<Inner1, 1, Inner0, Inner1>,
        *const Inner1: PrintValueI32<X>,
    {
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
            V,
            tuple_2_2<*const W, *const X>,
        >::call_2::<Inner0, W, 0>((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
            V,
            tuple_2_2<*const W, *const X>,
        >::call_2::<Inner1, X, 1>((*this).print_one, is_2);
    }
}

#[cfg(feature = "unittests")]
impl<
    U: Copy,
    T: Copy,
    Inner0: Copy,
    Inner1: Copy,
    Inner2: Copy,
    Inner3: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    const N: usize,
> PrintCorpusValue<U, V, W, X, Y, N>
    for AggregatePrinter<
        AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
        tuple_4<Inner0, Inner1, Inner2, Inner3>,
    >
where
    *const U: BindAggregate<tuple_4<*const V, *const W, *const X, *const Y>>,
    FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: function_ref::New<
            *mut AggregatePrinterPrintCorpusValueClosureNo_2<
                AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
                Inner0,
                Inner1,
                Inner2,
                Inner3,
            >,
            AggregatePrinterPrintCorpusValueClosureNo_2<
                AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
                Inner0,
                Inner1,
                Inner2,
                Inner3,
            >,
        >,
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
        tuple_4<Inner0, Inner1, Inner2, Inner3>,
        tuple_4<*const V, *const W, *const X, *const Y>,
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
            N,
        >,
{
    #[inline(always)]
    unsafe fn print_corpus_value(this: *const Self, v: *const U, out: FormatRawSink, mode: PrintMode) {
        AggregatePrinter::<
            AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
            tuple_4<Inner0, Inner1, Inner2, Inner3>,
        >::print_corpus_value::<V, W, X, Y, N>(this, v, out, mode)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplU8InRangeImplU8, tuple_16<InRangeImpl<u8>>> as PrintCorpusValue<array<u8, 16>, (), (), (), (), 0>: print_corpus_value(this: *const Self, v: *const array<u8, 16>, out: FormatRawSink, mode: PrintMode) = AggregatePrinter::<AggregateOfImplU8InRangeImplU8, tuple_16<InRangeImpl<u8>>>::print_corpus_value);

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    PrintCorpusValue<U, W, X, Y, Z, 0> for AggregatePrinter<AggregateOfImpl<T, N, Inner0, Inner1, U, V>, V>
where
    *const U: BindAggregate<tuple_2_2<*const W, *const X>>,
    FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: function_ref::New<
            *mut AggregatePrinterPrintCorpusValueClosure<AggregateOfImpl<T, N, Inner0, Inner1, U, V>, Inner0, Inner1>,
            AggregatePrinterPrintCorpusValueClosure<AggregateOfImpl<T, N, Inner0, Inner1, U, V>, Inner0, Inner1>,
        >,
    *const Inner0: PrintValue<W, Y, (), 0>,
    *const V: GetI32<Inner0, 0, Inner0, Inner1> + GetI32<Inner1, 1, Inner0, Inner1>,
    *const Inner1: PrintValue<X, Z, (), 0>,
{
    #[inline(always)]
    unsafe fn print_corpus_value(this: *const Self, v: *const U, out: FormatRawSink, mode: PrintMode) {
        AggregatePrinter::<AggregateOfImpl<T, N, Inner0, Inner1, U, V>, V>::print_corpus_value::<W, X, Y, Z>(
            this, v, out, mode,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplSimd128DomainSimd128, TupleSimd128DomainDomain> as PrintCorpusValue<tuple<CopyableAny, CopyableAny, CopyableAny>, (), (), (), (), 0>: print_corpus_value(this: *const Self, v: *const tuple<CopyableAny, CopyableAny, CopyableAny>, out: FormatRawSink, mode: PrintMode) = AggregatePrinter::<AggregateOfImplSimd128DomainSimd128, TupleSimd128DomainDomain>::print_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplU8SequenceContainerOfImplI32, TupleI32ArbitraryImplI32> as PrintCorpusValue<TupleI32I32U8, (), (), (), (), 0>: print_corpus_value(this: *const Self, v: *const TupleI32I32U8, out: FormatRawSink, mode: PrintMode) = AggregatePrinter::<AggregateOfImplU8SequenceContainerOfImplI32, TupleI32ArbitraryImplI32>::print_corpus_value);

#[cfg(feature = "unittests")]
impl<T: Copy> PrintCorpusValue<tuple<ASTNode, CopyableAny, CopyableAny>, (), (), (), (), 0>
    for AggregatePrinter<
        AggregateOfImpl3<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >,
        tuple<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>,
    >
where
    Self: PrintFormattedAggregateValue<tuple<ASTNode, CopyableAny, CopyableAny>, (), 0, 0>,
    FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: function_ref::New<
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
    unsafe fn print_corpus_value(
        this: *const Self,
        v: *const tuple<ASTNode, CopyableAny, CopyableAny>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        AggregatePrinter::<
            AggregateOfImpl3<
                tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                { RequireCustomCorpusType::No as i32 },
                InGrammarImpl,
                Domain<Flags<i32, i32, i32>>,
                Domain<vector<T, allocator<T>>>,
                ASTNode,
            >,
            tuple<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>,
        >::print_corpus_value(this, v, out, mode)
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy, const N: i32, Inner0: Copy, V: Copy> PrintCorpusValue<U, (), (), (), (), 0>
    for AggregatePrinter<AggregateOfImpl1<T, N, Inner0, U, V>, V>
where
    Self: PrintFormattedAggregateValue<U, (), 0, 0>,
    FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: function_ref::New<
            *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl1<T, N, Inner0, U, V>, Inner0>,
            AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl1<T, N, Inner0, U, V>, Inner0>,
        >,
{
    #[inline(always)]
    unsafe fn print_corpus_value(this: *const Self, v: *const U, out: FormatRawSink, mode: PrintMode) {
        AggregatePrinter::<AggregateOfImpl1<T, N, Inner0, U, V>, V>::print_corpus_value(this, v, out, mode)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeElementOfImplSimd128> as PrintCorpusValue<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, (), (), (), (), 0>: print_corpus_value(this: *const Self, v: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, out: FormatRawSink, mode: PrintMode) = AggregatePrinter::<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeElementOfImplSimd128>::print_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl> as PrintCorpusValue<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny, (), (), (), (), 0>: print_corpus_value(this: *const Self, v: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny, out: FormatRawSink, mode: PrintMode) = AggregatePrinter::<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl>::print_corpus_value);

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintCorpusValueClosureSimd128DomainDomain = AggregatePrinterPrintCorpusValueClosureNo_2<
    AggregateOfImplSimd128DomainSimd128Domain,
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintCorpusValueClosureI32InRangeImplI32 = AggregatePrinterPrintCorpusValueClosure<
    AggregateOfImplI32Set,
    AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>,
    AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintCorpusValueClosureSimd128 =
    AggregatePrinterPrintCorpusValueClosure<AggregateOfImplSimd128, Domain<Simd128>, Domain<Simd128>>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintCorpusValueClosureFuzzExtMulPairwiseTree = AggregatePrinterPrintCorpusValueClosureNo_2<
    AggregateOfImplI32InRangeImplSimd128,
    AggregateOfImplSimd128DomainSimd128Domain,
    Domain<FuzzExtMulPairwiseTree>,
    InRangeImpl<i32>,
    ArbitraryImplBool,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintCorpusValueClosureSimd128DomainArray = AggregatePrinterPrintCorpusValueClosureNo<
    AggregateOfImplSimd128DomainSimd128,
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintCorpusValueClosureWasmOpcode = AggregatePrinterPrintCorpusValueClosureNo_2<
    AggregateOfImplSimd128DomainFuzzBinopOp,
    ElementOfImplWasmOpcode,
    ElementOfImplWasmOpcode,
    Domain<Simd128>,
    FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintCorpusValueClosureU8SequenceContainerOfImpl = AggregatePrinterPrintCorpusValueClosureNo<
    AggregateOfImplU8SequenceContainerOfImplI32,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    SequenceContainerOfImplU8,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintCorpusValueClosureU8Domain = AggregatePrinterPrintCorpusValueClosureNo<
    AggregateOfImplU8Domain,
    InGrammarImpl,
    Domain<Flags<i32, i32, i32>>,
    Domain<vector<u8, allocator<u8>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintCorpusValueClosureU16 = AggregatePrinterPrintCorpusValueClosureNo<
    AggregateOfImplU16,
    InGrammarImpl,
    Domain<Flags<i32, i32, i32>>,
    Domain<vector<u16, allocator<u16>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintCorpusValueClosureFloat32 = AggregatePrinterPrintCorpusValueClosureNo<
    AggregateOfImplFloat32,
    ElementOfImplWasmOpcode,
    Domain<Float32>,
    Domain<Float32>,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintCorpusValueClosureSimd128Array = AggregatePrinterPrintCorpusValueClosureNo_2<
    AggregateOfImplI32InRangeImplWasmOpcode,
    ElementOfImplWasmOpcode,
    AggregateOfImplSimd128DomainSimd128,
    InRangeImpl<i32>,
    ArbitraryImplBool,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintCorpusValueClosureI32ArbitraryImplTuple = AggregatePrinterPrintCorpusValueClosureNo_2<
    AggregateOfImplU8SequenceContainerOfImplBool,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    SequenceContainerOfImplU8,
    ArbitraryImplBool,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintCorpusValueClosureI32ArbitraryImplArray = AggregatePrinterPrintCorpusValueClosureNo_2<
    AggregateOfImplI32ArbitraryImpl,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintCorpusValueClosureConstructorOfClosure = AggregatePrinterPrintCorpusValueClosure<
    AggregateOfImplSubType,
    SequenceContainerOfImplConstructorOfClosureSubType,
    ElementOfImpl<bool, VectorBool>,
>;

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, U: Copy>
    js_weak_refs::Call<FormatRawSink, usize, string_view>
    for AggregatePrinterPrintCorpusValueClosureNo_2<
        AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
        Inner0,
        Inner1,
        Inner2,
        Inner3,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        AggregatePrinterPrintCorpusValueClosureNo_2::<
            AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
            Inner0,
            Inner1,
            Inner2,
            Inner3,
        >::call(this, out, idx, element)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintCorpusValueClosureU8 as js_weak_refs::Call<FormatRawSink, usize, string_view>: call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) = Self::call);

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    js_weak_refs::Call<FormatRawSink, usize, string_view>
    for AggregatePrinterPrintCorpusValueClosure<AggregateOfImpl<T, N, Inner0, Inner1, U, V>, Inner0, Inner1>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        AggregatePrinterPrintCorpusValueClosure::<AggregateOfImpl<T, N, Inner0, Inner1, U, V>, Inner0, Inner1>::call(
            this, out, idx, element,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy>
    js_weak_refs::Call<FormatRawSink, usize, string_view>
    for AggregatePrinterPrintCorpusValueClosureNo<
        AggregateOfImpl3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
        Inner0,
        Inner1,
        Inner2,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        AggregatePrinterPrintCorpusValueClosureNo::<
            AggregateOfImpl3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
            Inner0,
            Inner1,
            Inner2,
        >::call(this, out, idx, element)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, Inner0: Copy, U: Copy, V: Copy> js_weak_refs::Call<FormatRawSink, usize, string_view>
    for AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl1<T, N, Inner0, U, V>, Inner0>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        AggregatePrinterPrintCorpusValueClosure_2::<AggregateOfImpl1<T, N, Inner0, U, V>, Inner0>::call(
            this, out, idx, element,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintCorpusValueClosureU8AggregateOfImpl as js_weak_refs::Call<FormatRawSink, usize, string_view>: call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode as js_weak_refs::Call<FormatRawSink, usize, string_view>: call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) = Self::call);

#[cfg(feature = "unittests")]
impl<T: Copy, const N: usize, U: Copy, V: Copy, W: Copy, const M: usize>
    PrintFormattedAggregateValue<array<T, N>, W, M, 0> for AggregatePrinter<U, V>
where
    *const array<T, N>: BindAggregate<W>,
    AggregatePrinterPrintFormattedAggregateValueClosure_2<U, V, W>: ApplyIndexUpdateMemoryDictionaryClosure<
            N,
            (),
            (),
            0,
            (),
            (),
            (),
            (),
            0,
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
            M,
        >,
{
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const array<T, N>,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        AggregatePrinter::<U, V>::print_formatted_aggregate_value::<array<T, N>, W, N, (), (), 0, M>(
            this,
            v,
            out,
            mode,
            prefix,
            suffix,
            element_formatter,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplSimd128, TupleSimd128Domain> as PrintFormattedAggregateValue<TupleCopyableAnyCopyableAny, (), 0, 0>: print_formatted_aggregate_value(this: *const Self, v: *const TupleCopyableAnyCopyableAny, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = Self::print_formatted_aggregate_value::<TupleCopyableAnyCopyableAny, tuple_2_2<*const CopyableAny, *const CopyableAny>, 2, (), (), 0, 0>);

#[cfg(feature = "unittests")]
impl<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    const N: i32,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    const M: usize,
    const K: usize,
> PrintFormattedAggregateValue<tuple_4<T, U, V, W>, (), M, K>
    for AggregatePrinter<AggregateOfImpl4<X, N, Y, Z, T2, T2_2, tuple_4<T, U, V, W>>, tuple_4<Y, Z, T2, T2_2>>
where
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImpl4<X, N, Y, Z, T2, T2_2, tuple_4<T, U, V, W>>,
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
            M,
            K,
        >,
{
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const tuple_4<T, U, V, W>,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        AggregatePrinter::<AggregateOfImpl4<X, N, Y, Z, T2, T2_2, tuple_4<T, U, V, W>>, tuple_4<Y, Z, T2, T2_2>>::print_formatted_aggregate_value::<tuple_4<T, U, V, W>, tuple_4<*const T, *const U, *const V, *const W>, 4, (), (), M, K>(this, v, out, mode, prefix, suffix, element_formatter)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplStringValue, TupleStringArbitraryImplValue> as PrintFormattedAggregateValue<TupleStringBasicStringCopyableAny, (), 0, 0>: print_formatted_aggregate_value(this: *const Self, v: *const TupleStringBasicStringCopyableAny, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = Self::print_formatted_aggregate_value::<TupleStringBasicStringCopyableAny, tuple_2_2<*const string, *const CopyableAny>, 2, ArbitraryImpl<i8>, (), 0, 0>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, const N: i32, V: Copy, W: Copy>
    PrintFormattedAggregateValue<TupleListList<list<T, allocator<T>>>, (), 0, 0>
    for AggregatePrinter<AggregateOfImpl<U, N, V, V, TupleListList<list<T, allocator<T>>>, W>, W>
where
    *const V: PrintValue<list<T, allocator<T>>, (), (), 0>,
    *const W: GetI32<V, 0, V, V> + GetI32<V, 1, V, V>,
{
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const TupleListList<list<T, allocator<T>>>,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        AggregatePrinter::<AggregateOfImpl<U, N, V, V, TupleListList<list<T, allocator<T>>>, W>, W>::print_formatted_aggregate_value::<TupleListList<list<T, allocator<T>>>, tuple_2_2<*const list<T, allocator<T>>, *const list<T, allocator<T>>>, 2, (), (), 0, 0>(this, v, out, mode, prefix, suffix, element_formatter)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplStringStringSequenceContainerOfImpl, TupleSequenceContainerOfImpl<SequenceContainerOfImplI8InRangeImpl>> as PrintFormattedAggregateValue<TupleStringBasicStringString, (), 0, 0>: print_formatted_aggregate_value(this: *const Self, v: *const TupleStringBasicStringString, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = Self::print_formatted_aggregate_value::<TupleStringBasicStringString, tuple_2_2<*const string, *const string>, 2, InRangeImpl<i8>, InRangeImpl<i8>, 0, 0>);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeElementOfImplSimd128> as PrintFormattedAggregateValue<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, (), 0, 0>: print_formatted_aggregate_value(this: *const Self, v: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = Self::print_formatted_aggregate_value::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8, 12, (), (), 0, 0>);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl> as PrintFormattedAggregateValue<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny, (), 0, 0>: print_formatted_aggregate_value(this: *const Self, v: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = Self::print_formatted_aggregate_value::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny, TupleElementOfImplCorpusTypeElementOfImplCorpusType, 9, (), (), 0, 0>);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleEdgeSpecSequenceContainerOfImpl> as PrintFormattedAggregateValue<TupleU8ListU8, (), 0, 0>: print_formatted_aggregate_value(this: *const Self, v: *const TupleU8ListU8, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = Self::print_formatted_aggregate_value::<TupleU8ListU8, TupleU8List, 5, (), (), 0, 0>);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplU8Domain, TuplePatternNodeU8> as PrintFormattedAggregateValue<tuple<ASTNode, CopyableAny, CopyableAny>, (), 0, 0>: print_formatted_aggregate_value(this: *const Self, v: *const tuple<ASTNode, CopyableAny, CopyableAny>, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = AggregatePrinter::<AggregateOfImplU8Domain, TuplePatternNodeU8>::print_formatted_aggregate_value_u8_domain);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplU16, TuplePatternNodeU16> as PrintFormattedAggregateValue<tuple<ASTNode, CopyableAny, CopyableAny>, (), 0, 0>: print_formatted_aggregate_value(this: *const Self, v: *const tuple<ASTNode, CopyableAny, CopyableAny>, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = AggregatePrinter::<AggregateOfImplU16, TuplePatternNodeU16>::print_formatted_aggregate_value_u16);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplStringStringBasicString, TupleStringArbitraryImplString> as PrintFormattedAggregateValue<TupleStringBasicStringI8, (), 0, 0>: print_formatted_aggregate_value(this: *const Self, v: *const TupleStringBasicStringI8, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = AggregatePrinter::<AggregateOfImplStringStringBasicString, TupleStringArbitraryImplString>::print_formatted_aggregate_value_string);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplFn, TupleFnMapImpl> as PrintFormattedAggregateValue<TupleTuple<TupleCopyableAny>, (), 0, 0>: print_formatted_aggregate_value(this: *const Self, v: *const TupleTuple<TupleCopyableAny>, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = AggregatePrinter::<AggregateOfImplFn, TupleFnMapImpl>::print_formatted_aggregate_value_fn);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplModule, TupleVector<SequenceContainerOfImplModule>> as PrintFormattedAggregateValue<TupleList<list<CopyableAny, allocator<CopyableAny>>>, (), 0, 0>: print_formatted_aggregate_value(this: *const Self, v: *const TupleList<list<CopyableAny, allocator<CopyableAny>>>, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = AggregatePrinter::<AggregateOfImplModule, TupleVector<SequenceContainerOfImplModule>>::print_formatted_aggregate_value_module);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplModuleGraphSpec, TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>> as PrintFormattedAggregateValue<TupleU8Tuple, (), 0, 0>: print_formatted_aggregate_value(this: *const Self, v: *const TupleU8Tuple, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = AggregatePrinter::<AggregateOfImplModuleGraphSpec, TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>>::print_formatted_aggregate_value_synthetic_module_kind);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterModuleGraphSpec as PrintFormattedAggregateValue<TupleU8ListTupleU8, (), 0, 0>: print_formatted_aggregate_value(this: *const Self, v: *const TupleU8ListTupleU8, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = Self::print_formatted_aggregate_value_driver_action_spec);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplYes, TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>> as PrintFormattedAggregateValue<TupleElementOfImplCorpusTypeTuple, (), 0, 0>: print_formatted_aggregate_value(this: *const Self, v: *const TupleElementOfImplCorpusTypeTuple, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = AggregatePrinter::<AggregateOfImplYes, TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>>::print_formatted_aggregate_value_bool);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplRecursionGroup, TupleVector<SequenceContainerOfImplRecursionGroup>> as PrintFormattedAggregateValue<TupleList<list<VariantVariant, allocator<VariantVariant>>>, (), 0, 0>: print_formatted_aggregate_value(this: *const Self, v: *const TupleList<list<VariantVariant, allocator<VariantVariant>>>, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = AggregatePrinter::<AggregateOfImplRecursionGroup, TupleVector<SequenceContainerOfImplRecursionGroup>>::print_formatted_aggregate_value_recursion_group);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplFieldType, TupleVector<SequenceContainerOfImplFieldType>> as PrintFormattedAggregateValue<TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>, (), 0, 0>: print_formatted_aggregate_value(this: *const Self, v: *const TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = AggregatePrinter::<AggregateOfImplFieldType, TupleVector<SequenceContainerOfImplFieldType>>::print_formatted_aggregate_value_field_type);

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainDomain =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplSimd128DomainSimd128Domain,
        TupleSimd128DomainDomainDomain,
        tuple_4<*const CopyableAny, *const CopyableAny, *const CopyableAny, *const CopyableAny>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureI32ArbitraryImpl =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplI32ArbitraryImpl,
        TupleI32ArbitraryImplI32ArbitraryImpl,
        tuple_4<*const i32, *const i32, *const i32, *const i32>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcode =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplWasmOpcode,
        TupleWasmOpcodeElementOfImplFloat32,
        tuple_2_2<*const ElementOfImplCorpusType, *const CopyableAny>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureU8 = AggregatePrinterPrintFormattedAggregateValueClosure<
    AggregateOfImplU8,
    TupleU8ArbitraryImpl,
    tuple_2_2<*const u8, *const ElementOfImplCorpusType>,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureFlagsU8 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplU8Domain,
        TuplePatternNodeU8,
        tuple<*const ASTNode, *const CopyableAny, *const CopyableAny>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureModule =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplModule,
        TupleVector<SequenceContainerOfImplModule>,
        tuple_1<*const list<CopyableAny, allocator<CopyableAny>>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureSyntheticModuleKind =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplDriverActionSpec,
        tuple<
            SequenceContainerOfImplSourceModuleSpec,
            SequenceContainerOfImplSyntheticModuleKind,
            SequenceContainerOfImplDriverActionSpec,
        >,
        TupleU8ListTuple,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureSourceModuleSpec =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplModuleGraphSpec,
        TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>,
        tuple_1<*const TupleU8ListTupleU8>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureRecursionGroup =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplRecursionGroup,
        TupleVector<SequenceContainerOfImplRecursionGroup>,
        tuple_1<*const list<VariantVariant, allocator<VariantVariant>>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureConstructorOfClosure =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplConstructorOfClosure,
        TupleConstructorOfClosureOneOfImpl,
        tuple_2_2<*const variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, *const bool>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureConstructorOfClosureOneOfImpl =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplYes,
        TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>,
        tuple_1<*const TupleElementOfImplCorpusTypeVariantVariant>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureFieldType =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplFieldType,
        TupleVector<SequenceContainerOfImplFieldType>,
        tuple_1<
            *const list<
                TupleElementOfImplCorpusTypeVariantVariant,
                allocator<TupleElementOfImplCorpusTypeVariantVariant>,
            >,
        >,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeElementOfImpl =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplSimd128DomainFuzzBinopOp,
        TupleWasmOpcodeElementOfImplFuzzBinopOp,
        tuple_4<*const ElementOfImplCorpusType, *const ElementOfImplCorpusType, *const CopyableAny, *const CopyableAny>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureSimd128 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplSimd128,
        TupleSimd128Domain,
        tuple_2_2<*const CopyableAny, *const CopyableAny>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureStringTuple =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplStringStringSequenceContainerOfImpl,
        TupleSequenceContainerOfImpl<SequenceContainerOfImplI8InRangeImpl>,
        tuple_2_2<*const string, *const string>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureFlagsU16 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplU16,
        TuplePatternNodeU16,
        tuple<*const ASTNode, *const CopyableAny, *const CopyableAny>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureFloat32 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplFloat32,
        TupleWasmOpcodeElementOfImplWasmOpcode,
        tuple<*const ElementOfImplCorpusType, *const CopyableAny, *const CopyableAny>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureDriverActionKind =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplDriverActionKind,
        TupleElementOfImplArbitraryImpl<ElementOfImpl<DriverActionKind>, ArbitraryImpl<u8>>,
        tuple_2_2<*const ElementOfImplCorpusType, *const u8>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureOpKind =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplU8ArbitraryImpl,
        TupleThenSettleKind,
        tuple<*const ElementOfImplCorpusType, *const ElementOfImplCorpusType, *const u8>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureI32 = AggregatePrinterPrintFormattedAggregateValueClosure<
    AggregateOfImplI32,
    TupleInRangeImpl<InRangeImpl<i32>>,
    tuple_1<*const i32>,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureWrapperKind =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplOpKind,
        TupleWrapperKind,
        tuple_4<
            *const ElementOfImplCorpusType,
            *const ElementOfImplCorpusType,
            *const ElementOfImplCorpusType,
            *const u8,
        >,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplU8InRangeImplU8,
        tuple_16<InRangeImpl<u8>>,
        tuple_16<*const u8>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainArray =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplSimd128DomainSimd128,
        TupleSimd128DomainDomain,
        tuple<*const CopyableAny, *const CopyableAny, *const CopyableAny>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureStringPair =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplStringValue,
        TupleStringArbitraryImplValue,
        tuple_2_2<*const string, *const CopyableAny>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureI32ArbitraryImpl_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplI32ArbitraryImpl,
        TupleI32ArbitraryImplI32ArbitraryImpl,
        tuple_4<*const i32, *const i32, *const i32, *const i32>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureSourceModuleSpec_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplModuleGraphSpec,
        TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>,
        tuple_1<*const TupleU8ListTupleU8>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureFloat32_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplFloat32,
        TupleWasmOpcodeElementOfImplWasmOpcode,
        tuple<*const ElementOfImplCorpusType, *const CopyableAny, *const CopyableAny>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureSyntheticModuleKind_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplDriverActionSpec,
        tuple<
            SequenceContainerOfImplSourceModuleSpec,
            SequenceContainerOfImplSyntheticModuleKind,
            SequenceContainerOfImplDriverActionSpec,
        >,
        TupleU8ListTuple,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeElementOfImpl_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplSimd128DomainFuzzBinopOp,
        TupleWasmOpcodeElementOfImplFuzzBinopOp,
        tuple_4<*const ElementOfImplCorpusType, *const ElementOfImplCorpusType, *const CopyableAny, *const CopyableAny>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainArray_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplSimd128DomainSimd128,
        TupleSimd128DomainDomain,
        tuple<*const CopyableAny, *const CopyableAny, *const CopyableAny>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureFlagsU16_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplU16,
        TuplePatternNodeU16,
        tuple<*const ASTNode, *const CopyableAny, *const CopyableAny>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureDriverActionKind_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplDriverActionKind,
        TupleElementOfImplArbitraryImpl<ElementOfImpl<DriverActionKind>, ArbitraryImpl<u8>>,
        tuple_2_2<*const ElementOfImplCorpusType, *const u8>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureFieldType_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplFieldType,
        TupleVector<SequenceContainerOfImplFieldType>,
        tuple_1<
            *const list<
                TupleElementOfImplCorpusTypeVariantVariant,
                allocator<TupleElementOfImplCorpusTypeVariantVariant>,
            >,
        >,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainDomain_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplSimd128DomainSimd128Domain,
        TupleSimd128DomainDomainDomain,
        tuple_4<*const CopyableAny, *const CopyableAny, *const CopyableAny, *const CopyableAny>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureRecursionGroup_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplRecursionGroup,
        TupleVector<SequenceContainerOfImplRecursionGroup>,
        tuple_1<*const list<VariantVariant, allocator<VariantVariant>>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureStringTuple_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplStringStringSequenceContainerOfImpl,
        TupleSequenceContainerOfImpl<SequenceContainerOfImplI8InRangeImpl>,
        tuple_2_2<*const string, *const string>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcode_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplWasmOpcode,
        TupleWasmOpcodeElementOfImplFloat32,
        tuple_2_2<*const ElementOfImplCorpusType, *const CopyableAny>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureI32_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplI32,
        TupleInRangeImpl<InRangeImpl<i32>>,
        tuple_1<*const i32>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureFlagsU8_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplU8Domain,
        TuplePatternNodeU8,
        tuple<*const ASTNode, *const CopyableAny, *const CopyableAny>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureSimd128_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplSimd128,
        TupleSimd128Domain,
        tuple_2_2<*const CopyableAny, *const CopyableAny>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureStringPair_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplStringValue,
        TupleStringArbitraryImplValue,
        tuple_2_2<*const string, *const CopyableAny>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureModule_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplModule,
        TupleVector<SequenceContainerOfImplModule>,
        tuple_1<*const list<CopyableAny, allocator<CopyableAny>>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureWrapperKind_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplOpKind,
        TupleWrapperKind,
        tuple_4<
            *const ElementOfImplCorpusType,
            *const ElementOfImplCorpusType,
            *const ElementOfImplCorpusType,
            *const u8,
        >,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureOpKind_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplU8ArbitraryImpl,
        TupleThenSettleKind,
        tuple<*const ElementOfImplCorpusType, *const ElementOfImplCorpusType, *const u8>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureConstructorOfClosure_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplConstructorOfClosure,
        TupleConstructorOfClosureOneOfImpl,
        tuple_2_2<*const variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, *const bool>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureConstructorOfClosureOneOfImpl_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplYes,
        TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>,
        tuple_1<*const TupleElementOfImplCorpusTypeVariantVariant>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureU8_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplU8,
        TupleU8ArbitraryImpl,
        tuple_2_2<*const u8, *const ElementOfImplCorpusType>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplU8InRangeImplU8,
        tuple_16<InRangeImpl<u8>>,
        tuple_16<*const u8>,
    >;

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy, W: Copy, const M: usize, const K: usize>
    CallWith3I_2<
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
        M,
        K,
    >
    for AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImpl4<T, N, Inner0, Inner1, Inner1, ArbitraryImpl<U>, V>,
        tuple_4<Inner0, Inner1, Inner1, ArbitraryImpl<U>>,
        tuple_4<*const W, *const W, *const W, *const U>,
    >
where
    *const Inner0: PrintValueI32<W>,
    *const tuple_4<Inner0, Inner1, Inner1, ArbitraryImpl<U>>: template_utils::Get<*const Inner0, 0, Inner0, Inner1, Inner1, ArbitraryImpl<U>, 0>
        + template_utils::Get<*const Inner1, 1, Inner0, Inner1, Inner1, ArbitraryImpl<U>, 0>
        + template_utils::Get<*const Inner1, 2, Inner0, Inner1, Inner1, ArbitraryImpl<U>, M>
        + template_utils::Get<*const ArbitraryImpl<U>, 3, Inner0, Inner1, Inner1, ArbitraryImpl<U>, K>,
    *const Inner1: PrintValueI32<W>,
    *const ArbitraryImpl<U>: PrintValueI32<U>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosure_2::<
            AggregateOfImpl4<T, N, Inner0, Inner1, Inner1, ArbitraryImpl<U>, V>,
            tuple_4<Inner0, Inner1, Inner1, ArbitraryImpl<U>>,
            tuple_4<*const W, *const W, *const W, *const U>,
        >::call::<M, K>(this, is, is_2, is_3, is_4)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl_2 as CallWith15I: call(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>, is_5: integral_constant<usize>, is_6: integral_constant<usize>, is_7: integral_constant<usize>, is_8: integral_constant<usize>, is_9: integral_constant<usize>, is_10: integral_constant<usize>, is_11: integral_constant<usize>, is_12: integral_constant<usize>, is_13: integral_constant<usize>, is_14: integral_constant<usize>, is_15: integral_constant<usize>, is_16: integral_constant<usize>) = Self::call);

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    CallWithI_2<
        Y,
        Z,
        (),
        (),
        0,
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
    >
    for AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImpl<T, N, Inner0, Inner1, U, V>,
        V,
        tuple_2_2<*const W, *const X>,
    >
where
    *const Inner0: PrintValue<W, Y, (), 0>,
    *const V: GetI32<Inner0, 0, Inner0, Inner1> + GetI32<Inner1, 1, Inner0, Inner1>,
    *const Inner1: PrintValue<X, Z, (), 0>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>) {
        AggregatePrinterPrintFormattedAggregateValueClosure_2::<
            AggregateOfImpl<T, N, Inner0, Inner1, U, V>,
            V,
            tuple_2_2<*const W, *const X>,
        >::call::<Y, Z>(this, is, is_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainDomain_2 as CallWith3I_2<(), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0, 0>: call(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosure_2<AggregateOfImplU8SequenceContainerOfImplBool, TupleI32ArbitraryImplBool, TupleI32I32> as CallWith3I_2<(), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0, 0>: call(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = AggregatePrinterPrintFormattedAggregateValueClosure_2::<AggregateOfImplU8SequenceContainerOfImplBool, TupleI32ArbitraryImplBool, TupleI32I32>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosure_2<AggregateOfImplI32InRangeImplSimd128, TupleSimd128AggregateOfImpl, TupleCopyableAnyTuple> as CallWith3I_2<(), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0, 0>: call(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = AggregatePrinterPrintFormattedAggregateValueClosure_2::<AggregateOfImplI32InRangeImplSimd128, TupleSimd128AggregateOfImpl, TupleCopyableAnyTuple>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosure_2<AggregateOfImplI32InRangeImplWasmOpcode, TupleWasmOpcodeElementOfImplBool, TupleElementOfImplCorpusTypeCopyableAnyTuple> as CallWith3I_2<(), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0, 0>: call(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = AggregatePrinterPrintFormattedAggregateValueClosure_2::<AggregateOfImplI32InRangeImplWasmOpcode, TupleWasmOpcodeElementOfImplBool, TupleElementOfImplCorpusTypeCopyableAnyTuple>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeElementOfImpl_2 as CallWith3I_2<(), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0, 0>: call(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosure_2<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeElementOfImplSimd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8> as CallWith11I: call(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>, is_5: integral_constant<usize>, is_6: integral_constant<usize>, is_7: integral_constant<usize>, is_8: integral_constant<usize>, is_9: integral_constant<usize>, is_10: integral_constant<usize>, is_11: integral_constant<usize>, is_12: integral_constant<usize>) = AggregatePrinterPrintFormattedAggregateValueClosure_2::<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeElementOfImplSimd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosure_2<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl, TupleElementOfImplCorpusTypeElementOfImplCorpusType> as CallWith8I: call(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>, is_5: integral_constant<usize>, is_6: integral_constant<usize>, is_7: integral_constant<usize>, is_8: integral_constant<usize>, is_9: integral_constant<usize>) = AggregatePrinterPrintFormattedAggregateValueClosure_2::<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl, TupleElementOfImplCorpusTypeElementOfImplCorpusType>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosure_2<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleEdgeSpecSequenceContainerOfImpl, TupleU8List> as CallWith4I: call(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>, is_5: integral_constant<usize>) = AggregatePrinterPrintFormattedAggregateValueClosure_2::<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleEdgeSpecSequenceContainerOfImpl, TupleU8List>::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter<T> {
    pub inner: *const T,
}

#[cfg(feature = "unittests")]
pub type VariantPrinterValue = VariantPrinter<tuple<Domain<Value>, MapImplValueVector, MapImplStringMap>>;

#[cfg(feature = "unittests")]
pub type VariantPrinterI32 = VariantPrinter<TupleElementOfImplArbitraryImpl<ElementOfImpl<i32>, ArbitraryImpl<i32>>>;

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> VariantPrinter<T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_corpus_value<U: Copy, const N: usize>(
        this: *const Self,
        v: *const U,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) where
        SwitchClosure<N, VariantPrinterPrintCorpusValueClosure<T, U>>: ApplyIndex<
                *const Option<unsafe fn(*mut VariantPrinterPrintCorpusValueClosure<T, U>)>,
                N,
                (),
                (),
                (),
                (),
                (),
            >,
        U: Index,
    {
        // The source code version will work as long as the types are unambiguous.
        // Printing the whole variant type to call the explicit constructor might be
        // an issue.
        switch::<VariantPrinterPrintCorpusValueClosure<T, U>, N>(
            <U as Index>::index(v),
            VariantPrinterPrintCorpusValueClosure::<T, U> { this_: this, v, out: &raw mut out, mode: &raw mut mode },
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_corpus_value_2<U: Copy, V: Copy, W: Copy>(
        this: *const Self,
        v: *const variant_2<__traits_2<U, V>, W>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) where
        SwitchClosure<2, VariantPrinterPrintCorpusValueClosure<T, variant_2<__traits_2<U, V>, W>>>: CallWithI<
                *const Option<unsafe fn(*mut VariantPrinterPrintCorpusValueClosure<T, variant_2<__traits_2<U, V>, W>>)>,
                (),
                (),
                (),
                (),
                (),
            >,
    {
        // The source code version will work as long as the types are unambiguous.
        // Printing the whole variant type to call the explicit constructor might be
        // an issue.
        switch::<VariantPrinterPrintCorpusValueClosure<T, variant_2<__traits_2<U, V>, W>>, 2>(
            (*v).index(),
            VariantPrinterPrintCorpusValueClosure::<T, variant_2<__traits_2<U, V>, W>> {
                this_: this,
                v,
                out: &raw mut out,
                mode: &raw mut mode,
            },
        );
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinterPrintCorpusValueClosure<T, U> {
    pub this_: *const VariantPrinter<T>,
    pub v: *const U,
    pub out: *mut FormatRawSink,
    pub mode: *mut PrintMode,
}

#[cfg(feature = "unittests")]
impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    VariantPrinterPrintCorpusValueClosure<
        tuple_4<Inner0, Inner1, Inner2, Inner3>,
        variant<__traits_4<T, U, V, W>, __copy_constructor<__traits_4<T, U, V, W>, X>>,
    >
{
    #[inline]
    pub unsafe fn call<Y: Copy, Z: Copy, const N: usize, const M: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *const Y: PrintValue<Z, (), (), 0>,
        *const tuple_4<Inner0, Inner1, Inner2, Inner3>:
            template_utils::Get<*const Y, N, Inner0, Inner1, Inner2, Inner3, M>,
        AccessBase: GetAlt<
                __copy_assignment<__traits_4<T, U, V, W>, __copy_constructor<__traits_4<T, U, V, W>, X>>,
                N,
                Z,
                *const __impl<__copy_assignment<__traits_4<T, U, V, W>, __copy_constructor<__traits_4<T, U, V, W>, X>>>,
            >,
    {
        <*const Y as PrintValue<Z, (), (), 0>>::print_value(
            <*const tuple_4<Inner0, Inner1, Inner2, Inner3> as template_utils::Get<
                *const Y,
                N,
                Inner0,
                Inner1,
                Inner2,
                Inner3,
                M,
            >>::get((*(*this).this_).inner),
            get::<variant<__traits_4<T, U, V, W>, __copy_constructor<__traits_4<T, U, V, W>, X>>, Z, N>((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy>
    VariantPrinterPrintCorpusValueClosure<tuple<Inner0, Inner1, Inner2>, T>
{
    #[inline]
    pub unsafe fn call_usize_3<U: Copy, V: Copy, W: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        Inner0: GetPrinter<V>,
        V: PrintCorpusValue<U, W, W, (), (), 0>,
        T: Index + ValuelessByException,
        __variant: GetAltVariant<T, 0, U, *const T>,
    {
        print_value_2::<Inner0, U, V, W, W, (), (), 0, (), ()>(
            get_copy_0_tuple_2::<Inner0, Inner1, Inner2>((*(*this).this_).inner),
            get::<T, U, 0>((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_usize_4<U: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        *const Inner1: PrintValue<TupleList<list<U, allocator<U>>>, (), (), 0>,
        T: Index + ValuelessByException,
        __variant: GetAltVariant<T, 1, TupleList<list<U, allocator<U>>>, *const T>,
    {
        <*const Inner1 as PrintValue<TupleList<list<U, allocator<U>>>, (), (), 0>>::print_value(
            get_copy_1_tuple_2::<Inner0, Inner1, Inner2>((*(*this).this_).inner),
            get::<T, TupleList<list<U, allocator<U>>>, 1>((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_usize_2<U: Copy, const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *const Inner2: PrintValue<U, (), (), 0>,
        T: Index + ValuelessByException,
        __variant: GetAltVariant<T, 2, U, *const T>,
    {
        <*const Inner2 as PrintValue<U, (), (), 0>>::print_value(
            get_copy_2_3::<Inner0, Inner1, Inner2, N>((*(*this).this_).inner),
            get::<T, U, 2>((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, T_2: Copy> VariantPrinterPrintCorpusValueClosure<T, T_2> {
    #[inline]
    pub unsafe fn call_usize<U: Copy, V: Copy, const N: usize, Inner0: Copy, Inner1: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        *const U: PrintValue<V, (), (), 0>,
        *const T: one_of_impl::Get<U, N, Inner0, Inner1>,
        T_2: Index + ValuelessByException,
        __variant: GetAltVariant<T_2, N, V, *const T_2>,
    {
        <*const U as PrintValue<V, (), (), 0>>::print_value(
            <*const T as one_of_impl::Get<U, N, Inner0, Inner1>>::get((*(*this).this_).inner),
            get::<T_2, V, N>((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy> VariantPrinterPrintCorpusValueClosure<T, variant_2<__traits_2<U, V>, W>> {
    #[inline]
    pub unsafe fn call<X: Copy, Y: Copy, const N: usize, Inner0: Copy, Inner1: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        *const X: PrintValueI32<Y>,
        *const T: GetI32<X, N, Inner0, Inner1>,
        AccessBase: GetAlt<
                __copy_assignment_2<__traits_2<U, V>, W>,
                N,
                Y,
                *const __impl<__copy_assignment_2<__traits_2<U, V>, W>>,
            >,
    {
        <*const X as PrintValueI32<Y>>::print_value(
            <*const T as GetI32<X, N, Inner0, Inner1>>::get((*(*this).this_).inner),
            *get_2::<__traits_2<U, V>, W, Y, N>((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    VariantPrinterPrintCorpusValueClosure<
        tuple_4<
            ElementOfImpl<vector<T, allocator<T>>>,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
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
        >,
        variant<
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn call_usize_2(this: *const Self, i: integral_constant<usize>)
    where
        *const ElementOfImpl<vector<T, allocator<T>>>: PrintValueI32<ElementOfImplCorpusType>,
    {
        <*const ElementOfImpl<vector<T, allocator<T>>> as PrintValueI32<ElementOfImplCorpusType>>::print_value(
            get_copy_0_4::<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        TupleI8Variant,
                        TupleOneOfImpl<OneOfImplI8>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        InRangeImpl<i8>,
                        T,
                        TupleI8,
                        TupleInRangeImpl<InRangeImpl<i8>>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8, allocator<TupleI8>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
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
            >((*(*this).this_).inner),
            *get::<
                variant<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
                ElementOfImplCorpusType,
                0,
            >((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy, const N: usize> PrintCorpusValueCopyableAny<U, N, (), ()> for VariantPrinter<T>
where
    SwitchClosure<N, VariantPrinterPrintCorpusValueClosure<T, U>>:
        ApplyIndex<*const Option<unsafe fn(*mut VariantPrinterPrintCorpusValueClosure<T, U>)>, N, (), (), (), (), ()>,
    U: Index,
{
    #[inline(always)]
    unsafe fn print_corpus_value(this: *const Self, v: *const U, out: FormatRawSink, mode: PrintMode) {
        VariantPrinter::<T>::print_corpus_value::<U, N>(this, v, out, mode)
    }
}

#[cfg(feature = "unittests")]
pub type VariantPrinterPrintCorpusValueClosureI8 = VariantPrinterPrintCorpusValueClosure<
    TupleI8InRangeImpl,
    variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>,
>;

#[cfg(feature = "unittests")]
pub type VariantPrinterPrintCorpusValueClosureFunctionType = VariantPrinterPrintCorpusValueClosure<
    tuple<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>,
    VariantElementOfImplCorpusType,
>;

#[cfg(feature = "unittests")]
pub type VariantPrinterPrintCorpusValueClosureI32 = VariantPrinterPrintCorpusValueClosure<
    TupleElementOfImplArbitraryImpl<ElementOfImpl<i32>, ArbitraryImpl<i32>>,
    variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
>;

#[cfg(feature = "unittests")]
pub type VariantPrinterPrintCorpusValueClosureFlag = VariantPrinterPrintCorpusValueClosure<
    TupleFlagBitFlagCombinationOfImpl,
    variant_2<__traits_2<Flag, Flag>, UnionFlag>,
>;

#[cfg(feature = "unittests")]
pub type VariantPrinterPrintCorpusValueClosureGenericKind = VariantPrinterPrintCorpusValueClosure<
    TupleElementOfImplU32<ElementOfImplGenericKind>,
    variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

#[cfg(feature = "unittests")]
pub type VariantPrinterPrintCorpusValueClosureU32 = VariantPrinterPrintCorpusValueClosure<
    TupleElementOfImplU32<ElementOfImpl<u32>>,
    variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

#[cfg(feature = "unittests")]
pub type VariantPrinterPrintCorpusValueClosureValue = VariantPrinterPrintCorpusValueClosure<
    tuple<Domain<Value>, MapImplValueVector, MapImplStringMap>,
    variant<TraitsString, CopyConstructorStringTuple>,
>;

#[cfg(feature = "unittests")]
impl<
    Inner0: Copy,
    Inner1: Copy,
    Inner2: Copy,
    Inner3: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    const N: usize,
    const M: usize,
> Call_7<Y, Z, (), N, M, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), ()>
    for VariantPrinterPrintCorpusValueClosure<
        tuple_4<Inner0, Inner1, Inner2, Inner3>,
        variant<__traits_4<T, U, V, W>, __copy_constructor<__traits_4<T, U, V, W>, X>>,
    >
where
    *const Y: PrintValue<Z, (), (), 0>,
    *const tuple_4<Inner0, Inner1, Inner2, Inner3>: template_utils::Get<*const Y, N, Inner0, Inner1, Inner2, Inner3, M>,
    AccessBase: GetAlt<
            __copy_assignment<__traits_4<T, U, V, W>, __copy_constructor<__traits_4<T, U, V, W>, X>>,
            N,
            Z,
            *const __impl<__copy_assignment<__traits_4<T, U, V, W>, __copy_constructor<__traits_4<T, U, V, W>, X>>>,
        >,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        VariantPrinterPrintCorpusValueClosure::<
            tuple_4<Inner0, Inner1, Inner2, Inner3>,
            variant<__traits_4<T, U, V, W>, __copy_constructor<__traits_4<T, U, V, W>, X>>,
        >::call::<Y, Z, N, M>(this, i)
    }
}

#[cfg(feature = "unittests")]
impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, const N: usize> Call_6<U, (), (), (), 0, (), (), (), N>
    for VariantPrinterPrintCorpusValueClosure<tuple<Inner0, Inner1, Inner2>, T>
where
    *const Inner2: PrintValue<U, (), (), 0>,
    T: Index + ValuelessByException,
    __variant: GetAltVariant<T, 2, U, *const T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        VariantPrinterPrintCorpusValueClosure::<tuple<Inner0, Inner1, Inner2>, T>::call_usize_2::<U, N>(this, i)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, const N: usize, Inner0: Copy, Inner1: Copy>
    Call_4<X, Y, Inner0, Inner1, 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), N>
    for VariantPrinterPrintCorpusValueClosure<T, variant_2<__traits_2<U, V>, W>>
where
    *const X: PrintValueI32<Y>,
    *const T: GetI32<X, N, Inner0, Inner1>,
    AccessBase:
        GetAlt<__copy_assignment_2<__traits_2<U, V>, W>, N, Y, *const __impl<__copy_assignment_2<__traits_2<U, V>, W>>>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        VariantPrinterPrintCorpusValueClosure::<T, variant_2<__traits_2<U, V>, W>>::call::<X, Y, N, Inner0, Inner1>(
            this, i,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerPrinter<Domain, Inner> {
    pub inner_domain: *const Inner,
    pub _of: std::marker::PhantomData<Domain>,
}

#[cfg(feature = "unittests")]
pub type ContainerPrinterI32 =
    ContainerPrinter<AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>, InRangeImpl<i32>>;

#[cfg(not(feature = "libv8.so"))]
impl<Domain: Copy, Inner: Copy> ContainerPrinter<Domain, Inner> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_corpus_value<T: Copy, U: Copy, const N: usize>(
        this: *const Self,
        val: *const list<T, allocator<T>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) where
        *const Inner: PrintValue<T, U, (), N>,
    {
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"{".as_ptr()));
        let mut first = true;
        let mut begin = list::<T, allocator<T>>::begin(val);
        let end = list::<T, allocator<T>>::end(val);
        while ne_list_const_iterator::<T>(begin, end) {
            let v = begin.deref();
            if !first {
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c", ".as_ptr()));
            }
            first = false;
            <*const Inner as PrintValue<T, U, (), N>>::print_value((*this).inner_domain, v, out, mode);
            __list_const_iterator::<T>::inc(&raw mut begin);
        }
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_corpus_value_list<T: Copy>(
        this: *const Self,
        val: *const list<T, allocator<T>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) where
        *const Inner: PrintValueI32<T>,
    {
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"{".as_ptr()));
        let mut first = true;
        let mut begin = list::<T, allocator<T>>::begin(val);
        let end = list::<T, allocator<T>>::end(val);
        while ne_list_const_iterator::<T>(begin, end) {
            let v = begin.deref();
            if !first {
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c", ".as_ptr()));
            }
            first = false;
            <*const Inner as PrintValueI32<T>>::print_value((*this).inner_domain, *v, out, mode);
            __list_const_iterator::<T>::inc(&raw mut begin);
        }
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, Inner: Copy>
    ContainerPrinter<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            Inner,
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
        Inner,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_corpus_value_vector(
        this: *const Self,
        val: *const vector<T, allocator<T>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) where
        Inner: printer::GetPrinter<IntegralPrinter>,
        IntegralPrinter: PrintUserValueI32<T>,
    {
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"{".as_ptr()));
        let mut first = true;
        for v in rt::each(vector::<T, allocator<T>>::begin(val).__i, vector::<T, allocator<T>>::end(val).__i) {
            if !first {
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c", ".as_ptr()));
            }
            first = false;
            print_value::<Inner, T>((*this).inner_domain, *v, out, mode);
        }
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Domain: Copy, Inner: Copy, U: Copy, const N: usize> PrintCorpusValueWithVal<list<T, allocator<T>>, U, N>
    for ContainerPrinter<Domain, Inner>
where
    *const Inner: PrintValue<T, U, (), N>,
{
    #[inline(always)]
    unsafe fn print_corpus_value(
        this: *const Self,
        val: *const list<T, allocator<T>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        ContainerPrinter::<Domain, Inner>::print_corpus_value::<T, U, N>(this, val, out, mode)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner: Copy> PrintCorpusValueWithVal<vector<T, allocator<T>>, (), 0>
    for ContainerPrinter<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            Inner,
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
        Inner,
    >
where
    Inner: printer::GetPrinter<IntegralPrinter>,
    IntegralPrinter: PrintUserValueI32<T>,
{
    #[inline(always)]
    unsafe fn print_corpus_value(
        this: *const Self,
        val: *const vector<T, allocator<T>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        ContainerPrinter::<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                Inner,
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
            Inner,
        >::print_corpus_value_vector(this, val, out, mode)
    }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn consume_file_and_line_number(v: *mut string_view) {
    // We're essentially matching the regexp "[^:]\:\d+ ", but manually since we
    // don't want to introduce a dependency on RE2.
    let mut pos: usize = 0;
    while pos < (*v).size() {
        pos = (*v).find_i8(b':' as i8, pos);
        if pos == usize::MAX {
            return;
        }
        // Skip the colon.
        pos += 1;
        if pos >= (*v).size() || isdigit(*(*v).index(pos) as i32) == 0 {
            // Colon not followed by a digit. Skip any subsequent colons and continue.
            while pos < (*v).size() && *(*v).index(pos) as u8 == b':' {
                pos += 1;
            }
            continue;
        }
        // Skip the digits.
        pos += 1;
        while pos < (*v).size() && isdigit(*(*v).index(pos) as i32) != 0 {
            pos += 1;
        }
        if pos >= (*v).size() || *(*v).index(pos) as u8 != b' ' {
            continue;
        }
        // Skip the space.
        pos += 1;
        string_view::remove_prefix(v, pos);
        return;
    }
}

pub unsafe fn get_function_name<F: Copy>(ret: *mut string, f: *const F, default_name: string_view) {
    *ret = string::with_t(default_name, rt::zeroed!(allocator<i8>));
}

#[cfg(feature = "unittests")]
pub unsafe fn get_function_name_fn<T: Copy, U: Copy>(
    ret: *mut string,
    f: Option<unsafe fn(*mut T, *const U)>,
    default_name: string_view,
) {
    {
        rt::local!(buffer, [i8; 1024]);
        if symbolize(rt::fn_address(f) as *const rt::c_void, buffer as *mut i8, rt::len(buffer) as i32) {
            let mut v = string_view::from_s(buffer as *const i8);
            consume_suffix(&raw mut v, string_view::of(c"()"));
            consume_file_and_line_number(&raw mut v);
            consume_unnecessary_namespace_prefix(&raw mut v);
            *ret = string::with_t(v, rt::zeroed!(allocator<i8>));
            return;
        }
    }
    *ret = string::with_t(default_name, rt::zeroed!(allocator<i8>));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter<Mapper, T> {
    pub mapper: *const Mapper,
    pub inner: *const T,
    pub map_fn_name: string_view,
}

#[cfg(feature = "unittests")]
pub type MappedPrinterArbitraryBytesClosure =
    MappedPrinter<ArbitraryBytesClosure<u8>, TupleInRangeImpl<InRangeImpl<i8>>>;

#[cfg(feature = "unittests")]
pub type MappedPrinterArbitraryBytesClosure_2 =
    MappedPrinter<ArbitraryBytesClosure<u16>, TupleInRangeImpl<InRangeImpl<i8>>>;

#[cfg(feature = "unittests")]
pub type MappedPrinterExtMulPairwiseTreeClosure =
    MappedPrinter<ExtMulPairwiseTreeClosure, tuple_13<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>>;

#[cfg(feature = "unittests")]
pub type MappedPrinterConstructorOfClosure = MappedPrinter<
    ConstructorOfClosure<SubType, VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>,
    tuple<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterFn = MappedPrinter<
    Option<unsafe fn(*mut Value, *const vector<Value, allocator<Value>>)>,
    TupleVector<SequenceContainerOfImplValue>,
>;

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> MappedPrinter<ArbitraryJsonPrimitiveClosure<T>, U> {
    #[inline]
    pub unsafe fn print_corpus_value<CorpusT: Copy, Inner0: Copy, V: Copy>(
        this: *const Self,
        corpus_value: *const CorpusT,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) where
        ArbitraryJsonPrimitiveClosure<T>: CallWithVal<T>,
        *const U: GetI32Array<Inner0>,
        *const CorpusT: GetOperation<*const T, T>,
        *const Inner0: PrintValueI32<T>,
    {
        let mut value = rt::room!(Value);
        apply_index_1_2::<
            Value,
            MappedPrinterPrintCorpusValueClosure_2<ArbitraryJsonPrimitiveClosure<T>, U, CorpusT>,
            Inner0,
            V,
            (),
        >(
            &raw mut value,
            MappedPrinterPrintCorpusValueClosure_2::<ArbitraryJsonPrimitiveClosure<T>, U, CorpusT> {
                this_: this,
                corpus_value,
            },
        );
        let _value = rt::guard(&raw mut value);
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                UnknownPrinter::print_user_value::<Value>(
                    &mut autodetect_type_printer_2(),
                    &raw const value,
                    out,
                    mode,
                );
            }
            PrintMode::SourceCode => {
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: string_view = if (*this).map_fn_name.empty() {
                    string_view::of(c"<MAPPING_FUNCTION>")
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t, string);
                    format::<524292, string>(out, &FormatSpecTemplate::<524292>::new(c"%s(".as_ptr()), {
                        get_function_name::<ArbitraryJsonPrimitiveClosure<T>>(t.p(), (*this).mapper, default_name);
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosure_3::<ArbitraryJsonPrimitiveClosure<T>, U, CorpusT> {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                apply_index_print_corpus_value_closure_1::<ArbitraryJsonPrimitiveClosure<T>, U, CorpusT, Inner0, T>(
                    MappedPrinterPrintCorpusValueClosure::<ArbitraryJsonPrimitiveClosure<T>, U, CorpusT> {
                        print_one: &raw const print_one,
                    },
                );
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c")".as_ptr()));
            }
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> MappedPrinter<ArbitraryBytesClosure<T>, TupleInRangeImpl<InRangeImpl<i8>>> {
    #[inline]
    pub unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const TupleI8,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) where
        IntegralPrinter: PrintUserValueI32<T>,
        ArbitraryBytesClosure<T>: map_impl::Call<i8, T>,
    {
        let value = apply_index_1::<
            MappedPrinterPrintCorpusValueClosure_2<
                ArbitraryBytesClosure<T>,
                TupleInRangeImpl<InRangeImpl<i8>>,
                TupleI8,
            >,
            T,
            i8,
            InRangeImpl<i8>,
        >(MappedPrinterPrintCorpusValueClosure_2::<
            ArbitraryBytesClosure<T>,
            TupleInRangeImpl<InRangeImpl<i8>>,
            TupleI8,
        > {
            this_: this,
            corpus_value,
        });
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                <IntegralPrinter as PrintUserValueI32<T>>::print_user_value(
                    &autodetect_type_printer(),
                    value,
                    out,
                    mode,
                );
            }
            PrintMode::SourceCode => 'switch: {
                if (*this).map_fn_name.empty() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    <IntegralPrinter as PrintUserValueI32<T>>::print_user_value(
                        &autodetect_type_printer(),
                        value,
                        out,
                        mode,
                    );
                    break 'switch;
                }
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: string_view = if (*this).map_fn_name.empty() {
                    string_view::of(c"<MAPPING_FUNCTION>")
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t, string);
                    format::<524292, string>(out, &FormatSpecTemplate::<524292>::new(c"%s(".as_ptr()), {
                        get_function_name::<ArbitraryBytesClosure<T>>(t.p(), (*this).mapper, default_name);
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosure_3::<
                    ArbitraryBytesClosure<T>,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    TupleI8,
                > {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                apply_index_print_corpus_value_closure_1::<
                    ArbitraryBytesClosure<T>,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    TupleI8,
                    InRangeImpl<i8>,
                    i8,
                >(MappedPrinterPrintCorpusValueClosure::<
                    ArbitraryBytesClosure<T>,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    TupleI8,
                > {
                    print_one: &raw const print_one,
                });
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c")".as_ptr()));
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinterPrintCorpusValueClosure_2<Mapper, T, U> {
    pub this_: *const MappedPrinter<Mapper, T>,
    pub corpus_value: *const U,
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, CorpusT: Copy>
    MappedPrinterPrintCorpusValueClosure_2<ArbitraryJsonPrimitiveClosure<T>, U, CorpusT>
{
    #[inline]
    pub unsafe fn call_2<Inner0: Copy, V: Copy>(ret: *mut Value, this: *const Self, i: integral_constant<usize>)
    where
        ArbitraryJsonPrimitiveClosure<T>: CallWithVal<T>,
        *const U: GetI32Array<Inner0>,
        *const CorpusT: GetOperation<*const T, T>,
    {
        <ArbitraryJsonPrimitiveClosure<T> as CallWithVal<T>>::call(
            ret,
            (*(*this).this_).mapper,
            DomainBase::<Inner0, T, T, V, V>::get_value(
                <*const U as GetI32Array<Inner0>>::get((*(*this).this_).inner) as *const DomainBase<Inner0, T, T, V, V>,
                *<*const CorpusT as GetOperation<*const T, T>>::get((*this).corpus_value),
            ),
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<Mapper: Copy, T: Copy, CorpusT: Copy> MappedPrinterPrintCorpusValueClosure_2<Mapper, T, CorpusT> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_3<U: Copy, V: Copy, Inner0: Copy, W: Copy>(this: *const Self, i: integral_constant<usize>) -> U
    where
        Mapper: CallWithBits<V, U>,
        Inner0: GetValue<W, V, ()>,
        *const T: GetI32Array<Inner0>,
        *const CorpusT: GetOperation<*const W, W>,
    {
        <Mapper as CallWithBits<V, U>>::call(
            (*(*this).this_).mapper,
            <Inner0 as GetValue<W, V, ()>>::get_value(
                <*const T as GetI32Array<Inner0>>::get((*(*this).this_).inner),
                <*const CorpusT as GetOperation<*const W, W>>::get((*this).corpus_value),
            ),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call<U: Copy, V: Copy, Inner0: Copy>(this: *const Self, i: integral_constant<usize>) -> U
    where
        Mapper: map_impl::Call<V, U>,
        *const T: GetI32Array<Inner0>,
        *const CorpusT: GetOperation<*const V, V>,
    {
        <Mapper as map_impl::Call<V, U>>::call(
            (*(*this).this_).mapper,
            DomainBase::<Inner0, V, V, vector<V, allocator<V>>, vector<V, allocator<V>>>::get_value(
                <*const T as GetI32Array<Inner0>>::get((*(*this).this_).inner)
                    as *const DomainBase<Inner0, V, V, vector<V, allocator<V>>, vector<V, allocator<V>>>,
                *<*const CorpusT as GetOperation<*const V, V>>::get((*this).corpus_value),
            ),
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    MappedPrinterPrintCorpusValueClosure_2<ArbitraryBytesClosure<T>, TupleOneOfImpl<OneOfImplI8>, TupleI8Variant>
{
    #[inline]
    pub unsafe fn call_2(this: *const Self, i: integral_constant<usize>) -> T
    where
        ArbitraryBytesClosure<T>: map_impl::Call<i8, T>,
    {
        <ArbitraryBytesClosure<T> as map_impl::Call<i8, T>>::call(
            (*(*this).this_).mapper,
            OneOfImplI8::get_value(
                get_copy_one_of_impl::<OneOfImplI8>((*(*this).this_).inner),
                get_copy_variant::<i8, ElementOfImplCorpusType, UnionI8>((*this).corpus_value),
            ),
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy>
    MappedPrinterPrintCorpusValueClosure_2<Option<unsafe fn(*mut Value, *const T)>, U, TupleList<list<V, allocator<V>>>>
{
    #[inline]
    pub unsafe fn call_2<Inner0: Copy, W: Copy>(ret: *mut Value, this: *const Self, i: integral_constant<usize>)
    where
        T: rt::Destroy,
        ContainerOfImplBase<Inner0, T, W, list<V, allocator<V>>>: domain_base::GetValue<T, list<V, allocator<V>>>,
        *const U: GetI32Array<Inner0>,
    {
        {
            rt::temp!(t, T);
            rt::known(*(*(*this).this_).mapper)(ret, {
                <ContainerOfImplBase<Inner0, T, W, list<V, allocator<V>>> as domain_base::GetValue<
                    T,
                    list<V, allocator<V>>,
                >>::get_value(
                    t.p(),
                    <*const U as GetI32Array<Inner0>>::get((*(*this).this_).inner)
                        as *const ContainerOfImplBase<Inner0, T, W, list<V, allocator<V>>>,
                    get_copy_list_tuple::<V>((*this).corpus_value),
                );
                t.live()
            });
        }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinterPrintCorpusValueClosure_3<Mapper, T, U> {
    pub out: *mut FormatRawSink,
    pub this_: *const MappedPrinter<Mapper, T>,
    pub corpus_value: *const U,
    pub mode: *mut PrintMode,
}

#[cfg(feature = "unittests")]
impl<Mapper: Copy, T: Copy, CorpusT: Copy> MappedPrinterPrintCorpusValueClosure_3<Mapper, T, CorpusT> {
    #[inline]
    pub unsafe fn call_usize_2<Inner0: Copy, U: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        *const Inner0: PrintValueI32<U>,
        *const T: GetI32Array<Inner0>,
        *const CorpusT: GetOperation<*const U, U>,
    {
        if i.to_usize::<0>() != 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        <*const Inner0 as PrintValueI32<U>>::print_value(
            <*const T as GetI32Array<Inner0>>::get((*(*this).this_).inner),
            *<*const CorpusT as GetOperation<*const U, U>>::get((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_usize<Inner0: Copy, U: Copy, V: Copy, W: Copy, const N: usize, const M: usize>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        *const Inner0: PrintValue<U, V, W, M>,
        *const T: GetI32Array<Inner0>,
        *const CorpusT: GetOperation<*const U, U>,
    {
        if i.to_usize::<0>() != 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        <*const Inner0 as PrintValue<U, V, W, M>>::print_value(
            <*const T as GetI32Array<Inner0>>::get((*(*this).this_).inner),
            <*const CorpusT as GetOperation<*const U, U>>::get((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl MappedPrinterPrintCorpusValueClosureWasmOpcode_2 {
    #[inline]
    pub unsafe fn call<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        *const T: PrintValueI32<U>,
    {
        if i.to_usize::<N>() != 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        <*const T as PrintValueI32<U>>::print_value(
            get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, T, N, M>((*(*this).this_).inner),
            *get_copy::<ElementOfImplCorpusType, u8, bool, U, N, K>((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy>
    MappedPrinterPrintCorpusValueClosure_3<
        ConstructorOfClosure<T, Inner0, Inner1, Inner2>,
        tuple<Inner0, Inner1, Inner2>,
        tuple<U, V, W>,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>)
    where
        *const Inner1: PrintValueI32<V>,
    {
        if i.to_usize::<1>() != 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        <*const Inner1 as PrintValueI32<V>>::print_value(
            get_copy_1_tuple_2::<Inner0, Inner1, Inner2>((*(*this).this_).inner),
            *get_copy_1_tuple::<U, V, W>((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinterPrintCorpusValueClosure<Mapper, T, U> {
    pub print_one: *const MappedPrinterPrintCorpusValueClosure_3<Mapper, T, U>,
}

#[cfg(feature = "unittests")]
impl<Mapper: Copy, T: Copy, CorpusT: Copy> MappedPrinterPrintCorpusValueClosure<Mapper, T, CorpusT> {
    #[inline]
    pub unsafe fn call_2<Inner0: Copy, U: Copy>(this: *const Self, is: integral_constant<usize>)
    where
        *const Inner0: PrintValueI32<U>,
        *const T: GetI32Array<Inner0>,
        *const CorpusT: GetOperation<*const U, U>,
    {
        MappedPrinterPrintCorpusValueClosure_3::<Mapper, T, CorpusT>::call_usize_2::<Inner0, U>((*this).print_one, is);
    }

    #[inline]
    pub unsafe fn call<Inner0: Copy, U: Copy, V: Copy, W: Copy, const N: usize, const M: usize>(
        this: *const Self,
        is: integral_constant<usize>,
    ) where
        *const Inner0: PrintValue<U, V, W, M>,
        *const T: GetI32Array<Inner0>,
        *const CorpusT: GetOperation<*const U, U>,
    {
        MappedPrinterPrintCorpusValueClosure_3::<Mapper, T, CorpusT>::call_usize::<Inner0, U, V, W, N, M>(
            (*this).print_one,
            is,
        );
    }
}

#[cfg(feature = "unittests")]
impl<CorpusT: Copy, T: Copy, U: Copy, Inner0: Copy, V: Copy> PrintCorpusValueCopyableAny<CorpusT, 0, Inner0, V>
    for MappedPrinter<ArbitraryJsonPrimitiveClosure<T>, U>
where
    ArbitraryJsonPrimitiveClosure<T>: CallWithVal<T>,
    *const U: GetI32Array<Inner0>,
    *const CorpusT: GetOperation<*const T, T>,
    *const Inner0: PrintValueI32<T>,
{
    #[inline(always)]
    unsafe fn print_corpus_value(this: *const Self, corpus_value: *const CorpusT, out: FormatRawSink, mode: PrintMode) {
        MappedPrinter::<ArbitraryJsonPrimitiveClosure<T>, U>::print_corpus_value::<CorpusT, Inner0, V>(
            this,
            corpus_value,
            out,
            mode,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MappedPrinterConstructorOfClosure as PrintCorpusValueCopyableAny<TupleElementOfImplCorpusTypeVariantList, 0, (), ()>: print_corpus_value(this: *const Self, corpus_value: *const TupleElementOfImplCorpusTypeVariantList, out: FormatRawSink, mode: PrintMode) = Self::print_corpus_value);

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI8Variant_2 =
    MappedPrinterPrintCorpusValueClosure_2<ArbitraryBytesClosure<u16>, TupleOneOfImpl<OneOfImplI8>, TupleI8Variant>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI8Variant =
    MappedPrinterPrintCorpusValueClosure_2<ArbitraryBytesClosure<u8>, TupleOneOfImpl<OneOfImplI8>, TupleI8Variant>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI8_2 =
    MappedPrinterPrintCorpusValueClosure_2<ArbitraryBytesClosure<u8>, TupleInRangeImpl<InRangeImpl<i8>>, TupleI8>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI8 =
    MappedPrinterPrintCorpusValueClosure_2<ArbitraryBytesClosure<u16>, TupleInRangeImpl<InRangeImpl<i8>>, TupleI8>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureWasmOpcode = MappedPrinterPrintCorpusValueClosure_2<
    ExtMulPairwiseTreeClosure,
    tuple_13<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>,
    tuple_13<ElementOfImplCorpusType, u8, bool>,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureString = MappedPrinterPrintCorpusValueClosure_2<
    Option<unsafe fn(*mut Value, *const MapValueString)>,
    TupleStringMap,
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureElementOfImplCorpusType = MappedPrinterPrintCorpusValueClosure_2<
    ConstructorOfClosureValType<AggregateOfImpl_2>,
    TupleAggregateOfImpl<AggregateOfImpl_2>,
    TupleTuple<tuple_1_4>,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureCopyableAny = MappedPrinterPrintCorpusValueClosure_2<
    Option<unsafe fn(*mut Value, *const vector<Value, allocator<Value>>)>,
    TupleVector<SequenceContainerOfImplValue>,
    TupleList<list<CopyableAny, allocator<CopyableAny>>>,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI32 = MappedPrinterPrintCorpusValueClosure_2<
    ArbitraryBinopStructureClosure,
    TupleInRangeImpl<InRangeImpl<i32>>,
    tuple_1_3,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureBool = MappedPrinterPrintCorpusValueClosure_2<
    ConstructorOfClosure<SubType, VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>,
    tuple<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>,
    TupleElementOfImplCorpusTypeVariantList,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI32InRangeImpl = MappedPrinterPrintCorpusValueClosure_2<
    ConstructorOfClosureFuzzBinopOp,
    TupleI32InRangeImpl,
    tuple<i32, i32, tuple_1_3>,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI32Array = MappedPrinterPrintCorpusValueClosure_2<
    ArbitrarySimdClosure,
    TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>,
    TupleArray<array<i32, 4>>,
>;

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, CorpusT: Copy, Inner0: Copy, V: Copy> Call_2<Value, Inner0, V, ()>
    for MappedPrinterPrintCorpusValueClosure_2<ArbitraryJsonPrimitiveClosure<T>, U, CorpusT>
where
    ArbitraryJsonPrimitiveClosure<T>: CallWithVal<T>,
    *const U: GetI32Array<Inner0>,
    *const CorpusT: GetOperation<*const T, T>,
{
    #[inline(always)]
    unsafe fn call(ret: *mut Value, this: *const Self, i: integral_constant<usize>) {
        MappedPrinterPrintCorpusValueClosure_2::<ArbitraryJsonPrimitiveClosure<T>, U, CorpusT>::call_2::<Inner0, V>(
            ret, this, i,
        )
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, Mapper: Copy, T: Copy, CorpusT: Copy, V: Copy, Inner0: Copy> meta::Call<U, V, Inner0>
    for MappedPrinterPrintCorpusValueClosure_2<Mapper, T, CorpusT>
where
    Mapper: map_impl::Call<V, U>,
    *const T: GetI32Array<Inner0>,
    *const CorpusT: GetOperation<*const V, V>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> U {
        MappedPrinterPrintCorpusValueClosure_2::<Mapper, T, CorpusT>::call::<U, V, Inner0>(this, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MappedPrinterPrintCorpusValueClosureWasmOpcode as CallWith12I_2<FuzzExtMulPairwiseTree>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>, i_6: integral_constant<usize>, i_7: integral_constant<usize>, i_8: integral_constant<usize>, i_9: integral_constant<usize>, i_10: integral_constant<usize>, i_11: integral_constant<usize>, i_12: integral_constant<usize>, i_13: integral_constant<usize>) -> FuzzExtMulPairwiseTree = Self::call_usize);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinterPrintCorpusValueClosureI32InRangeImpl as CallWith2I<FuzzBinopOp>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) -> FuzzBinopOp = Self::call_i32_tuple);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinterPrintCorpusValueClosure_2<ConstructorOfClosureRefType, TupleGenericKind, TupleElementOfImplCorpusTypeVariant> as CallWith2I<RefType>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) -> RefType = MappedPrinterPrintCorpusValueClosure_2::<ConstructorOfClosureRefType, TupleGenericKind, TupleElementOfImplCorpusTypeVariant>::call_element_of_impl_corpus_type);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinterPrintCorpusValueClosureBool as CallWithIsAndIs<SubType>: call(ret: *mut SubType, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call_tuple);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, Inner0: Copy, W: Copy> Call_2<Value, Inner0, W, ()>
    for MappedPrinterPrintCorpusValueClosure_2<
        Option<unsafe fn(*mut Value, *const T)>,
        U,
        TupleList<list<V, allocator<V>>>,
    >
where
    T: rt::Destroy,
    ContainerOfImplBase<Inner0, T, W, list<V, allocator<V>>>: domain_base::GetValue<T, list<V, allocator<V>>>,
    *const U: GetI32Array<Inner0>,
{
    #[inline(always)]
    unsafe fn call(ret: *mut Value, this: *const Self, i: integral_constant<usize>) {
        MappedPrinterPrintCorpusValueClosure_2::<
            Option<unsafe fn(*mut Value, *const T)>,
            U,
            TupleList<list<V, allocator<V>>>,
        >::call_2::<Inner0, W>(ret, this, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MappedPrinterPrintCorpusValueClosure_2<Option<unsafe fn(*mut string, *const Value)>, TupleValueDomain, TupleCopyableAny> as Call_2<string, (), (), ()>: call(ret: *mut string, this: *const Self, i: integral_constant<usize>) = MappedPrinterPrintCorpusValueClosure_2::<Option<unsafe fn(*mut string, *const Value)>, TupleValueDomain, TupleCopyableAny>::call_value);

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI8Variant_4 =
    MappedPrinterPrintCorpusValueClosure_3<ArbitraryBytesClosure<u16>, TupleOneOfImpl<OneOfImplI8>, TupleI8Variant>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI8Variant_3 =
    MappedPrinterPrintCorpusValueClosure_3<ArbitraryBytesClosure<u8>, TupleOneOfImpl<OneOfImplI8>, TupleI8Variant>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI8_3 =
    MappedPrinterPrintCorpusValueClosure_3<ArbitraryBytesClosure<u8>, TupleInRangeImpl<InRangeImpl<i8>>, TupleI8>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI8_4 =
    MappedPrinterPrintCorpusValueClosure_3<ArbitraryBytesClosure<u16>, TupleInRangeImpl<InRangeImpl<i8>>, TupleI8>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureWasmOpcode_2 = MappedPrinterPrintCorpusValueClosure_3<
    ExtMulPairwiseTreeClosure,
    tuple_13<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>,
    tuple_13<ElementOfImplCorpusType, u8, bool>,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureString_2 = MappedPrinterPrintCorpusValueClosure_3<
    Option<unsafe fn(*mut Value, *const MapValueString)>,
    TupleStringMap,
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureElementOfImplCorpusType_2 = MappedPrinterPrintCorpusValueClosure_3<
    ConstructorOfClosureValType<AggregateOfImpl_2>,
    TupleAggregateOfImpl<AggregateOfImpl_2>,
    TupleTuple<tuple_1_4>,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureCopyableAny_2 = MappedPrinterPrintCorpusValueClosure_3<
    Option<unsafe fn(*mut Value, *const vector<Value, allocator<Value>>)>,
    TupleVector<SequenceContainerOfImplValue>,
    TupleList<list<CopyableAny, allocator<CopyableAny>>>,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI32_2 = MappedPrinterPrintCorpusValueClosure_3<
    ArbitraryBinopStructureClosure,
    TupleInRangeImpl<InRangeImpl<i32>>,
    tuple_1_3,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureBool_2 = MappedPrinterPrintCorpusValueClosure_3<
    ConstructorOfClosure<SubType, VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>,
    tuple<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>,
    TupleElementOfImplCorpusTypeVariantList,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI32InRangeImpl_2 = MappedPrinterPrintCorpusValueClosure_3<
    ConstructorOfClosureFuzzBinopOp,
    TupleI32InRangeImpl,
    tuple<i32, i32, tuple_1_3>,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI32Array_2 = MappedPrinterPrintCorpusValueClosure_3<
    ArbitrarySimdClosure,
    TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>,
    TupleArray<array<i32, 4>>,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI8_5 =
    MappedPrinterPrintCorpusValueClosure<ArbitraryBytesClosure<u8>, TupleInRangeImpl<InRangeImpl<i8>>, TupleI8>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureString_3 = MappedPrinterPrintCorpusValueClosure<
    Option<unsafe fn(*mut Value, *const MapValueString)>,
    TupleStringMap,
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI32InRangeImpl_3 = MappedPrinterPrintCorpusValueClosure<
    ConstructorOfClosureFuzzBinopOp,
    TupleI32InRangeImpl,
    tuple<i32, i32, tuple_1_3>,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureCopyableAny_3 = MappedPrinterPrintCorpusValueClosure<
    Option<unsafe fn(*mut Value, *const vector<Value, allocator<Value>>)>,
    TupleVector<SequenceContainerOfImplValue>,
    TupleList<list<CopyableAny, allocator<CopyableAny>>>,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI32_3 =
    MappedPrinterPrintCorpusValueClosure<ArbitraryBinopStructureClosure, TupleInRangeImpl<InRangeImpl<i32>>, tuple_1_3>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI8Variant_5 =
    MappedPrinterPrintCorpusValueClosure<ArbitraryBytesClosure<u8>, TupleOneOfImpl<OneOfImplI8>, TupleI8Variant>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI8_6 =
    MappedPrinterPrintCorpusValueClosure<ArbitraryBytesClosure<u16>, TupleInRangeImpl<InRangeImpl<i8>>, TupleI8>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI32Array_3 = MappedPrinterPrintCorpusValueClosure<
    ArbitrarySimdClosure,
    TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>,
    TupleArray<array<i32, 4>>,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureElementOfImplCorpusType_3 = MappedPrinterPrintCorpusValueClosure<
    ConstructorOfClosureValType<AggregateOfImpl_2>,
    TupleAggregateOfImpl<AggregateOfImpl_2>,
    TupleTuple<tuple_1_4>,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI8Variant_6 =
    MappedPrinterPrintCorpusValueClosure<ArbitraryBytesClosure<u16>, TupleOneOfImpl<OneOfImplI8>, TupleI8Variant>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureBool_3 = MappedPrinterPrintCorpusValueClosure<
    ConstructorOfClosure<SubType, VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>,
    tuple<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>,
    TupleElementOfImplCorpusTypeVariantList,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureWasmOpcode_3 = MappedPrinterPrintCorpusValueClosure<
    ExtMulPairwiseTreeClosure,
    tuple_13<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>,
    tuple_13<ElementOfImplCorpusType, u8, bool>,
>;

#[cfg(feature = "unittests")]
rt::forward!(MappedPrinterPrintCorpusValueClosureWasmOpcode_3 as CallWith12I: call(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>, is_5: integral_constant<usize>, is_6: integral_constant<usize>, is_7: integral_constant<usize>, is_8: integral_constant<usize>, is_9: integral_constant<usize>, is_10: integral_constant<usize>, is_11: integral_constant<usize>, is_12: integral_constant<usize>, is_13: integral_constant<usize>) = Self::call_usize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinterPrintUserValueClosure<T, U> {
    pub out: *mut FormatRawSink,
    pub bound: *mut U,
    pub mode: *mut PrintMode,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure<T, tuple_4<*const U, *const V, *const W, *const X>>
{
    #[inline]
    pub unsafe fn call<const N: usize, Y: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        IntegralPrinter: PrintUserValueI32<Y>,
        *mut tuple_4<*const U, *const V, *const W, *const X>: GetTupleMut<*const Y, N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        <IntegralPrinter as PrintUserValueI32<Y>>::print_user_value(
            &autodetect_type_printer(),
            *<*mut tuple_4<*const U, *const V, *const W, *const X> as GetTupleMut<*const Y, N>>::get((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl AutodetectAggregatePrinterPrintUserValueClosureU8 {
    #[inline]
    pub unsafe fn call<const N: usize, const M: usize>(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_u8(
            &autodetect_type_printer(),
            *get_mut_7::<*const u8, N, M>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> AutodetectAggregatePrinterPrintUserValueClosure<T, tuple_2_2<*const U, *const V>> {
    #[inline]
    pub unsafe fn call_usize<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        FormatArgImpl: Init<V>,
        *mut tuple_2_2<*const U, *const V>: GetTupleMut_2<V, N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        CustomPrinter::print_user_value::<V>(
            &mut autodetect_type_printer_4(),
            <*mut tuple_2_2<*const U, *const V> as GetTupleMut_2<V, N>>::get((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call<const N: usize, W: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        *mut tuple_2_2<*const U, *const V>: GetTupleMut_2<W, N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        UnknownPrinter::print_user_value::<W>(
            &mut autodetect_type_printer_2(),
            <*mut tuple_2_2<*const U, *const V> as GetTupleMut_2<W, N>>::get((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure<T, tuple<*const U, *const V, *const V>>
{
    #[inline]
    pub unsafe fn call<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        FormatArgImpl: Init<V>,
        *mut tuple<*const U, *const V, *const V>: GetTupleMut_3<*const V, N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        CustomPrinter::print_user_value::<V>(
            &mut autodetect_type_printer_4(),
            <*mut tuple<*const U, *const V, *const V> as GetTupleMut_3<*const V, N>>::get((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure<T, tuple_4<*const U, *const U, *const Simd128, *const V>>
{
    #[inline]
    pub unsafe fn call_usize<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *mut tuple_4<*const U, *const U, *const Simd128, *const V>: GetTupleMut<*const Simd128, N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        CustomPrinter::print_user_value::<Simd128>(
            &mut autodetect_type_printer_4(),
            <*mut tuple_4<*const U, *const U, *const Simd128, *const V> as GetTupleMut<*const Simd128, N>>::get(
                (*this).bound,
            ),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> AutodetectAggregatePrinterPrintUserValueClosure<T, tuple_2_2<*const string, *const U>> {
    #[inline]
    pub unsafe fn call_usize_2<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *mut tuple_2_2<*const string, *const U>: GetTupleMut_2<string, N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        autodetect_type_printer_5().print_user_value_string(
            <*mut tuple_2_2<*const string, *const U> as GetTupleMut_2<string, N>>::get((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure<
        tuple_4<T, T, U, V>,
        tuple_4<*const T, *const T, *const U, *const V>,
    >
{
    #[inline]
    pub unsafe fn call_usize_4<const N: usize, W: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        *mut tuple_4<*const T, *const T, *const U, *const V>: GetTupleMut<*const vector<W, allocator<W>>, N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        UnknownPrinter::print_user_value::<vector<W, allocator<W>>>(&mut autodetect_type_printer_2(), <*mut tuple_4<*const T, *const T, *const U, *const V> as GetTupleMut<*const vector<W, allocator<W>>, N>>::get((*this).bound), *(*this).out, *(*this).mode);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure<
        tuple_4<T, U, V, bool>,
        tuple_4<*const T, *const U, *const V, *const bool>,
    >
{
    #[inline]
    pub unsafe fn call_usize_3(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<3>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_bool(
            &autodetect_type_printer(),
            *get_mut_3_tuple_2::<*const T, *const U, *const V, *const bool>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure<T, tuple<*const U, *const U, *const V>>
{
    #[inline]
    pub unsafe fn call_usize<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        IntegralPrinter: PrintUserValueI32<U>,
        *mut tuple<*const U, *const U, *const V>: GetTupleMut_3<*const U, N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        <IntegralPrinter as PrintUserValueI32<U>>::print_user_value(
            &autodetect_type_printer(),
            *<*mut tuple<*const U, *const U, *const V> as GetTupleMut_3<*const U, N>>::get((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure<
        tuple<T, U, vector<V, allocator<V>>>,
        tuple<*const T, *const U, *const vector<V, allocator<V>>>,
    >
{
    #[inline]
    pub unsafe fn call_usize_2<const N: usize, W: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        *mut tuple<*const T, *const U, *const vector<V, allocator<V>>>: GetTupleMut_3<*const W, N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        UnknownPrinter::print_user_value::<W>(
            &mut autodetect_type_printer_2(),
            <*mut tuple<*const T, *const U, *const vector<V, allocator<V>>> as GetTupleMut_3<*const W, N>>::get(
                (*this).bound,
            ),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure<
        tuple_4<T, U, i32, bool>,
        tuple_4<*const T, *const U, *const i32, *const bool>,
    >
{
    #[inline]
    pub unsafe fn call_usize<const N: usize, V: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        AutodetectAggregatePrinter: domain_base::PrintUserValue<V>,
        *mut tuple_4<*const T, *const U, *const i32, *const bool>: GetTupleMut<*const V, N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        <AutodetectAggregatePrinter as domain_base::PrintUserValue<V>>::print_user_value(
            &mut autodetect_type_printer_3(),
            <*mut tuple_4<*const T, *const U, *const i32, *const bool> as GetTupleMut<*const V, N>>::get((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure<
        tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        tuple<*const string, *const Flags<i32, i32, i32>, *const vector<T, allocator<T>>>,
    >
{
    #[inline]
    pub unsafe fn call_usize_3(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<0>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        autodetect_type_printer_5().print_user_value_string(
            get_mut_0_4::<*const string, *const Flags<i32, i32, i32>, *const vector<T, allocator<T>>>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> AutodetectAggregatePrinterPrintUserValueClosure<T, tuple_1<*const vector<U, allocator<U>>>> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<0>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        UnknownPrinter::print_user_value::<vector<U, allocator<U>>>(
            &mut autodetect_type_printer_2(),
            get_mut_tuple_ref_2::<vector<U, allocator<U>>>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure<T, tuple_4<*const WasmOpcode, *const U, *const V, *const W>>
{
    #[inline]
    pub unsafe fn call_usize_2<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *mut tuple_4<*const WasmOpcode, *const U, *const V, *const W>: GetTupleMut<*const WasmOpcode, N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_wasm_opcode(
            &autodetect_type_printer(),
            *<*mut tuple_4<*const WasmOpcode, *const U, *const V, *const W> as GetTupleMut<*const WasmOpcode, N>>::get(
                (*this).bound,
            ),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl AutodetectAggregatePrinterPrintUserValueClosure<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128> {
    #[inline]
    pub unsafe fn call<const N: usize, T: Copy, const M: usize, const K: usize>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        AutodetectAggregatePrinter: domain_base::PrintUserValue<array<T, M>>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        <AutodetectAggregatePrinter as domain_base::PrintUserValue<array<T, M>>>::print_user_value(
            &mut autodetect_type_printer_3(),
            get_mut_5::<
                *const WasmOpcode,
                *const array<Simd128, 4>,
                *const array<u8, 16>,
                *const i32,
                *const bool,
                *const array<T, M>,
                N,
                K,
            >((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl AutodetectAggregatePrinterPrintUserValueClosure<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode> {
    #[inline]
    pub unsafe fn call<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *mut TupleWasmOpcodeWasmOpcode: GetElementOfImplCorpusTypeMut<*const WasmOpcode, N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_wasm_opcode(
            &autodetect_type_printer(),
            *<*mut TupleWasmOpcodeWasmOpcode as GetElementOfImplCorpusTypeMut<*const WasmOpcode, N>>::get(
                (*this).bound,
            ),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_usize<const N: usize, T: Copy, const M: usize>(this: *const Self, i: integral_constant<usize>)
    where
        IntegralPrinter: PrintUserValueI32<T>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        <IntegralPrinter as PrintUserValueI32<T>>::print_user_value(
            &autodetect_type_printer(),
            *get_mut_6::<
                *const WasmOpcode,
                *const array<Simd128, 2>,
                *const i32,
                *const u8,
                *const i32,
                *const bool,
                *const T,
                N,
                M,
            >((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl AutodetectAggregatePrinterPrintUserValueClosure<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp> {
    #[inline]
    pub unsafe fn call<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *mut TupleFuzzExtMulPairwiseOp: Get<N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::print_user_value_fuzz_ext_mul_pairwise_op(
            &mut autodetect_type_printer_3(),
            <*mut TupleFuzzExtMulPairwiseOp as Get<N>>::get((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_usize<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *mut TupleFuzzExtMulPairwiseOp: Get_2<N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_wasm_opcode(
            &autodetect_type_printer(),
            *<*mut TupleFuzzExtMulPairwiseOp as Get_2<N>>::get((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_usize_2<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *mut TupleFuzzExtMulPairwiseOp: Get_3<N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_bool(
            &autodetect_type_printer(),
            *<*mut TupleFuzzExtMulPairwiseOp as Get_3<N>>::get((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> AutodetectAggregatePrinterPrintUserValueClosure<T, tuple_1<*const U>> {
    #[inline]
    pub unsafe fn call_usize(this: *const Self, i: integral_constant<usize>)
    where
        AutodetectAggregatePrinter: domain_base::PrintUserValue<U>,
    {
        if i.to_usize::<0>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        <AutodetectAggregatePrinter as domain_base::PrintUserValue<U>>::print_user_value(
            &mut autodetect_type_printer_3(),
            get_mut_tuple_ref_2::<U>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> AutodetectAggregatePrinterPrintUserValueClosure<T, tuple_2_2<*const U, *const bool>> {
    #[inline]
    pub unsafe fn call_usize_3(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<1>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_bool(
            &autodetect_type_printer(),
            *get_mut_1_3::<U, bool>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinterPrintUserValueClosure_2<T, U> {
    pub print_one: *const AutodetectAggregatePrinterPrintUserValueClosure<T, U>,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple_1<*const U>> {
    #[inline]
    pub unsafe fn call(this: *const Self, is: integral_constant<usize>)
    where
        AutodetectAggregatePrinterPrintUserValueClosure<T, tuple_1<*const U>>: Call,
    {
        <AutodetectAggregatePrinterPrintUserValueClosure<T, tuple_1<*const U>> as Call>::call((*this).print_one, is);
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self, is: integral_constant<usize>)
    where
        AutodetectAggregatePrinter: domain_base::PrintUserValue<U>,
    {
        AutodetectAggregatePrinterPrintUserValueClosure::<T, tuple_1<*const U>>::call_usize((*this).print_one, is);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple_2_2<*const U, *const U>> {
    #[inline]
    pub unsafe fn call(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>) {
        AutodetectAggregatePrinterPrintUserValueClosure::<T, tuple_2_2<*const U, *const U>>::call::<0, U>(
            (*this).print_one,
            is,
        );
        AutodetectAggregatePrinterPrintUserValueClosure::<T, tuple_2_2<*const U, *const U>>::call::<1, U>(
            (*this).print_one,
            is_2,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure_2<
        tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        tuple<*const string, *const Flags<i32, i32, i32>, *const vector<T, allocator<T>>>,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosure::<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            tuple<*const string, *const Flags<i32, i32, i32>, *const vector<T, allocator<T>>>,
        >::call_usize_3((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosure::<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            tuple<*const string, *const Flags<i32, i32, i32>, *const vector<T, allocator<T>>>,
        >::call_usize_2::<1, Flags<i32, i32, i32>>((*this).print_one, is_2);
        AutodetectAggregatePrinterPrintUserValueClosure::<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            tuple<*const string, *const Flags<i32, i32, i32>, *const vector<T, allocator<T>>>,
        >::call_usize_2::<2, vector<T, allocator<T>>>((*this).print_one, is_3);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple_2_2<*const U, *const bool>> {
    #[inline]
    pub unsafe fn call_usize(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>) {
        AutodetectAggregatePrinterPrintUserValueClosure::<T, tuple_2_2<*const U, *const bool>>::call::<0, U>(
            (*this).print_one,
            is,
        );
        AutodetectAggregatePrinterPrintUserValueClosure::<T, tuple_2_2<*const U, *const bool>>::call_usize_3(
            (*this).print_one,
            is_2,
        );
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<array<i32, 4>>: print_user_value(this: *mut Self, v: *const array<i32, 4>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_i32_array);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<array<u8, 16>>: print_user_value(this: *mut Self, v: *const array<u8, 16>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_u8);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<array<Simd128, 2>>: print_user_value(this: *mut Self, v: *const array<Simd128, 2>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_simd128);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<array<Simd128, 3>>: print_user_value(this: *mut Self, v: *const array<Simd128, 3>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_simd128_2);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<array<Simd128, 4>>: print_user_value(this: *mut Self, v: *const array<Simd128, 4>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_simd128_3);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<pair<string, Value>>: print_user_value(this: *mut Self, v: *const pair<string, Value>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_string_pair);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleI32I32U8Allocator>: print_user_value(this: *mut Self, v: *const TupleI32I32U8Allocator, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_i32_tuple);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleI32I32U8>: print_user_value(this: *mut Self, v: *const TupleI32I32U8, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_i32_tuple_2);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<tuple_1_3>: print_user_value(this: *mut Self, v: *const tuple_1_3, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_i32_tuple_3);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleSimd128ArraySimd128>: print_user_value(this: *mut Self, v: *const TupleSimd128ArraySimd128, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_simd128_tuple);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleI32Set>: print_user_value(this: *mut Self, v: *const TupleI32Set, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_i32_set);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleStringBasicStringString>: print_user_value(this: *mut Self, v: *const TupleStringBasicStringString, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_string_tuple);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleStringBasicStringFlagsU8>: print_user_value(this: *mut Self, v: *const TupleStringBasicStringFlagsU8, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_string_tuple_2);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleStringBasicStringFlagsU16>: print_user_value(this: *mut Self, v: *const TupleStringBasicStringFlagsU16, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_string_tuple_3);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleStringBasicStringI8>: print_user_value(this: *mut Self, v: *const TupleStringBasicStringI8, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_string_tuple_4);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleI32VectorI32>: print_user_value(this: *mut Self, v: *const TupleI32VectorI32, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_i32_vector);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleModule>: print_user_value(this: *mut Self, v: *const TupleModule, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_module_vector);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleModuleGraphSpec>: print_user_value(this: *mut Self, v: *const TupleModuleGraphSpec, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_module_graph_spec);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleWasmOpcodeBoolSimd128>: print_user_value(this: *mut Self, v: *const TupleWasmOpcodeBoolSimd128, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_wasm_opcode);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<tuple<WasmOpcode, Float32, Float32>>: print_user_value(this: *mut Self, v: *const tuple<WasmOpcode, Float32, Float32>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_wasm_opcode_2);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleWasmOpcode>: print_user_value(this: *mut Self, v: *const TupleWasmOpcode, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_wasm_opcode_3);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>: print_user_value(this: *mut Self, v: *const TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_wasm_opcode_4);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleWasmOpcodeSimd128Simd128>: print_user_value(this: *mut Self, v: *const TupleWasmOpcodeSimd128Simd128, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_wasm_opcode_5);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleWasmOpcodeWasmOpcodeSimd128>: print_user_value(this: *mut Self, v: *const TupleWasmOpcodeWasmOpcodeSimd128, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_wasm_opcode_6);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<FuzzBinopOp>: print_user_value(this: *mut Self, v: *const FuzzBinopOp, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_fuzz_binop_op);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<FuzzExtMulPairwiseTree>: print_user_value(this: *mut Self, v: *const FuzzExtMulPairwiseTree, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_fuzz_ext_mul_pairwise_tree);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<ValueType>: print_user_value(this: *mut Self, v: *const ValueType, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_value_type);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<ArrayType>: print_user_value(this: *mut Self, v: *const ArrayType, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_array_type);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<FieldType>: print_user_value(this: *mut Self, v: *const FieldType, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_field_type);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<FunctionType>: print_user_value(this: *mut Self, v: *const FunctionType, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_function_type);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<Module>: print_user_value(this: *mut Self, v: *const Module, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_module);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<NumType>: print_user_value(this: *mut Self, v: *const NumType, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_num_type);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<RecursionGroup>: print_user_value(this: *mut Self, v: *const RecursionGroup, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_recursion_group);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<StructType>: print_user_value(this: *mut Self, v: *const StructType, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_struct_type);

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureU8 =
    AutodetectAggregatePrinterPrintUserValueClosure<array<u8, 16>, tuple_16<*const u8>>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureStructType = AutodetectAggregatePrinterPrintUserValueClosure<
    StructType,
    tuple_1<*const vector<FieldType, allocator<FieldType>>>,
>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureModule = AutodetectAggregatePrinterPrintUserValueClosure<
    Module,
    tuple_1<*const vector<RecursionGroup, allocator<RecursionGroup>>>,
>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureSimd128_4 = AutodetectAggregatePrinterPrintUserValueClosure<
    array<Simd128, 4>,
    tuple_4<*const Simd128, *const Simd128, *const Simd128, *const Simd128>,
>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureString =
    AutodetectAggregatePrinterPrintUserValueClosure<pair<string, Value>, tuple_2_2<*const string, *const Value>>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureSimd128_3 = AutodetectAggregatePrinterPrintUserValueClosure<
    array<Simd128, 3>,
    tuple<*const Simd128, *const Simd128, *const Simd128>,
>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureFuzzBinopOp =
    AutodetectAggregatePrinterPrintUserValueClosure<FuzzBinopOp, tuple<*const u8, *const u8, *const bool>>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureI32 = AutodetectAggregatePrinterPrintUserValueClosure<
    array<i32, 4>,
    tuple_4<*const i32, *const i32, *const i32, *const i32>,
>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureSimd128_2 =
    AutodetectAggregatePrinterPrintUserValueClosure<array<Simd128, 2>, tuple_2_2<*const Simd128, *const Simd128>>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureModuleVector =
    AutodetectAggregatePrinterPrintUserValueClosure<TupleModule, tuple_1<*const vector<Module, allocator<Module>>>>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureFuzzExtMulPairwiseOp =
    AutodetectAggregatePrinterPrintUserValueClosure<
        FuzzExtMulPairwiseOp,
        tuple_4<*const WasmOpcode, *const WasmOpcode, *const u8, *const u8>,
    >;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureWasmOpcode = AutodetectAggregatePrinterPrintUserValueClosure<
    tuple<WasmOpcode, Float32, Float32>,
    tuple<*const WasmOpcode, *const Float32, *const Float32>,
>;

#[cfg(feature = "unittests")]
pub trait Get<const IP: usize>: Sized {
    unsafe fn get(__t: *mut TupleFuzzExtMulPairwiseOp) -> *const FuzzExtMulPairwiseOp;
}

#[cfg(feature = "unittests")]
pub trait Get_2<const IP: usize>: Sized {
    unsafe fn get(__t: *mut TupleFuzzExtMulPairwiseOp) -> *const WasmOpcode;
}

#[cfg(feature = "unittests")]
pub trait Get_3<const IP: usize>: Sized {
    unsafe fn get(__t: *mut TupleFuzzExtMulPairwiseOp) -> *const bool;
}

#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosure<tuple_1_3, tuple_1<*const i32>> as Call: call(this: *const Self, i: integral_constant<usize>) = AutodetectAggregatePrinterPrintUserValueClosure::<tuple_1_3, tuple_1<*const i32>>::call);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosure<TupleStringBasicStringI8, tuple_1<*const string>> as Call: call(this: *const Self, i: integral_constant<usize>) = AutodetectAggregatePrinterPrintUserValueClosure::<TupleStringBasicStringI8, tuple_1<*const string>>::call);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Call
    for AutodetectAggregatePrinterPrintUserValueClosure<T, tuple_1<*const vector<U, allocator<U>>>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        AutodetectAggregatePrinterPrintUserValueClosure::<T, tuple_1<*const vector<U, allocator<U>>>>::call(this, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosure<TupleModuleGraphSpec, tuple_1<*const ModuleGraphSpec>> as Call: call(this: *const Self, i: integral_constant<usize>) = AutodetectAggregatePrinterPrintUserValueClosure::<TupleModuleGraphSpec, tuple_1<*const ModuleGraphSpec>>::call);

pub trait Call: Sized {
    unsafe fn call(this: *const Self, i: integral_constant<usize>);
}

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureModuleVector_2 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<TupleModule, tuple_1<*const vector<Module, allocator<Module>>>>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureFuzzBinopOp_2 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<FuzzBinopOp, tuple<*const u8, *const u8, *const bool>>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureModule_2 = AutodetectAggregatePrinterPrintUserValueClosure_2<
    Module,
    tuple_1<*const vector<RecursionGroup, allocator<RecursionGroup>>>,
>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureSimd128_3_2 = AutodetectAggregatePrinterPrintUserValueClosure_2<
    array<Simd128, 3>,
    tuple<*const Simd128, *const Simd128, *const Simd128>,
>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureU8_2 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<array<u8, 16>, tuple_16<*const u8>>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureSimd128_4_2 = AutodetectAggregatePrinterPrintUserValueClosure_2<
    array<Simd128, 4>,
    tuple_4<*const Simd128, *const Simd128, *const Simd128, *const Simd128>,
>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureString_2 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<pair<string, Value>, tuple_2_2<*const string, *const Value>>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureFuzzExtMulPairwiseOp_2 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<
        FuzzExtMulPairwiseOp,
        tuple_4<*const WasmOpcode, *const WasmOpcode, *const u8, *const u8>,
    >;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureI32_2 = AutodetectAggregatePrinterPrintUserValueClosure_2<
    array<i32, 4>,
    tuple_4<*const i32, *const i32, *const i32, *const i32>,
>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureSimd128_2_2 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<array<Simd128, 2>, tuple_2_2<*const Simd128, *const Simd128>>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureWasmOpcode_2 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<
        tuple<WasmOpcode, Float32, Float32>,
        tuple<*const WasmOpcode, *const Float32, *const Float32>,
    >;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureStructType_2 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<
        StructType,
        tuple_1<*const vector<FieldType, allocator<FieldType>>>,
    >;

#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosureI32_2 as CallWith3I_2<(), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0, 0>: call(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosureU8_2 as CallWith15I: call(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>, is_5: integral_constant<usize>, is_6: integral_constant<usize>, is_7: integral_constant<usize>, is_8: integral_constant<usize>, is_9: integral_constant<usize>, is_10: integral_constant<usize>, is_11: integral_constant<usize>, is_12: integral_constant<usize>, is_13: integral_constant<usize>, is_14: integral_constant<usize>, is_15: integral_constant<usize>, is_16: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosureSimd128_4_2 as CallWith3I_2<(), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0, 0>: call(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosure_2<TupleI32I32U8Allocator, TupleI32I32> as CallWith3I_2<(), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0, 0>: call(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = AutodetectAggregatePrinterPrintUserValueClosure_2::<TupleI32I32U8Allocator, TupleI32I32>::call);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosure_2<TupleSimd128ArraySimd128, TupleSimd128Array> as CallWith3I_2<(), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0, 0>: call(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = AutodetectAggregatePrinterPrintUserValueClosure_2::<TupleSimd128ArraySimd128, TupleSimd128Array>::call);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy>
    CallWithI_2<
        (),
        (),
        (),
        (),
        0,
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
    > for AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple_2_2<*const U, *const U>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>) {
        AutodetectAggregatePrinterPrintUserValueClosure_2::<T, tuple_2_2<*const U, *const U>>::call(this, is, is_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosure_2<TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeBool> as CallWith3I_2<(), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0, 0>: call(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = AutodetectAggregatePrinterPrintUserValueClosure_2::<TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeBool>::call);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosure_2<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeFuzzBinopOp> as CallWith3I_2<(), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0, 0>: call(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = AutodetectAggregatePrinterPrintUserValueClosure_2::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeFuzzBinopOp>::call);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosure_2<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128> as CallWith11I: call(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>, is_5: integral_constant<usize>, is_6: integral_constant<usize>, is_7: integral_constant<usize>, is_8: integral_constant<usize>, is_9: integral_constant<usize>, is_10: integral_constant<usize>, is_11: integral_constant<usize>, is_12: integral_constant<usize>) = AutodetectAggregatePrinterPrintUserValueClosure_2::<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128>::call);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosure_2<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode> as CallWith8I: call(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>, is_5: integral_constant<usize>, is_6: integral_constant<usize>, is_7: integral_constant<usize>, is_8: integral_constant<usize>, is_9: integral_constant<usize>) = AutodetectAggregatePrinterPrintUserValueClosure_2::<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode>::call);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosureFuzzExtMulPairwiseOp_2 as CallWith3I_2<(), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0, 0>: call(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosure_2<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp> as CallWith6I: call(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>, is_5: integral_constant<usize>, is_6: integral_constant<usize>, is_7: integral_constant<usize>) = AutodetectAggregatePrinterPrintUserValueClosure_2::<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp>::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnknownPrinter {
    pub _empty: u8,
}

#[cfg(not(feature = "libv8.so"))]
impl UnknownPrinter {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_user_value<T: Copy>(this: *mut Self, v: *const T, out: FormatRawSink, mode: PrintMode) {
        if matches!(mode, PrintMode::HumanReadable) {
            // Some standard types have operator<<.
        }
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"<unprintable value>".as_ptr()));
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> domain_base::PrintUserValue<T> for UnknownPrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *mut Self, v: *const T, out: FormatRawSink, mode: PrintMode) {
        UnknownPrinter::print_user_value::<T>(this, v, out, mode)
    }
}

/// Return a best effort printer for type `T`.
/// This is useful for cases where the domain can't figure out how to print the
/// value.
/// It implements a good printer for common known types and fallbacks to an
/// "unknown" printer to prevent compile time errors.
pub unsafe fn autodetect_type_printer_2() -> UnknownPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    UnknownPrinter { _empty: 0 }
}

pub unsafe fn autodetect_type_printer() -> IntegralPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    IntegralPrinter { _empty: 0 }
}

pub unsafe fn autodetect_type_printer_3() -> AutodetectAggregatePrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    AutodetectAggregatePrinter { _empty: 0 }
}

pub unsafe fn autodetect_type_printer_5() -> StringPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    StringPrinter { _empty: 0 }
}

pub unsafe fn autodetect_type_printer_4() -> CustomPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    CustomPrinter { _empty: 0 }
}

#[cfg(feature = "unittests")]
pub unsafe fn print_floating_point_literal<T: Copy>(v: T, out: FormatRawSink, suffix: string_view)
where
    FormatArgImpl: Init<T>,
    numeric_limits<T>: MaxDigits10,
    T: Isfinite,
{
    // "%#.*gf" would get us a valid literal, but the result would be unreasonably
    // long. Unfortunately, both the retention of a decimal point and the
    // retention of trailing zeros are controlled by that flag for g, and that
    // format specifier is needed to reasonably choose between decimal and
    // exponential notation.
    let mut num_string = rt::room!(string);
    str_format_3::<655355, 0x9fe00, i32, T>(
        &raw mut num_string,
        &FormatSpecTemplate2::<655355, 0x9fe00>::new(c"%.*g".as_ptr()),
        <numeric_limits<T> as MaxDigits10>::value().p(),
        &raw const v,
    );
    let _num_string = rt::guard(&raw mut num_string);
    let needs_decimal = <T as Isfinite>::isfinite(v)
        && !str_contains_i8(string::to_string_view(&raw const num_string), b'.' as i8)
        && !str_contains_i8(string::to_string_view(&raw const num_string), b'e' as i8);
    let needs_suffix = <T as Isfinite>::isfinite(v);
    format_string(
        out,
        &FormatSpecTemplate3::<524292, 262148, 524292>::new(c"%s%s%s".as_ptr()),
        &raw const num_string,
        if needs_decimal { c".".as_ptr() } else { rt::EMPTY.as_ptr() },
        &if needs_suffix {
            suffix
        } else {
            string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData }
        },
    );
}

pub trait Isfinite: Sized {
    unsafe fn isfinite(__x: Self) -> bool;
}

pub trait MaxDigits10: Sized {
    unsafe fn value() -> &'static rt::Const<i32>;
}

#[cfg(not(feature = "libv8.so"))]
impl IntegralPrinter {
    #[cfg(feature = "unittests")]
    pub unsafe fn print_user_value_bool(this: *const Self, v: bool, out: FormatRawSink, p3: PrintMode) {
        format_str_format_raw_sink(
            out,
            &FormatSpecTemplate::<262148>::new(c"%s".as_ptr()),
            if v { c"true".as_ptr() } else { c"false".as_ptr() },
        );
    }
}

#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValueI8<bool>: print_user_value(this: *const Self, v: bool, out: FormatRawSink, p3: PrintMode) = Self::print_user_value_bool);

#[cfg(not(feature = "libv8.so"))]
impl IntegralPrinter {
    #[cfg(feature = "unittests")]
    pub unsafe fn print_user_value_uint128(this: *const Self, v: Uint128, out: FormatRawSink, p3: PrintMode) {
        format::<655355, Uint128>(out, &FormatSpecTemplate::<655355>::new(c"%d".as_ptr()), &raw const v);
    }
}

#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValue<Uint128>: print_user_value(this: *const Self, v: Uint128, out: FormatRawSink, p3: PrintMode) = Self::print_user_value_uint128);

#[cfg(not(feature = "libv8.so"))]
impl IntegralPrinter {
    #[cfg(feature = "unittests")]
    pub unsafe fn print_user_value_int128(this: *const Self, v: Int128, out: FormatRawSink, p3: PrintMode) {
        format::<655355, Int128>(out, &FormatSpecTemplate::<655355>::new(c"%d".as_ptr()), &raw const v);
    }
}

#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValue<Int128>: print_user_value(this: *const Self, v: Int128, out: FormatRawSink, p3: PrintMode) = Self::print_user_value_int128);

#[cfg(not(feature = "libv8.so"))]
impl IntegralPrinter {
    #[cfg(feature = "unittests")]
    pub unsafe fn print_user_value_i8(this: *const Self, v: i8, out: FormatRawSink, mode: PrintMode) {
        let unsigned_v = v as u8;
        match mode {
            PrintMode::HumanReadable => {
                if isprint(v as i32) != 0 {
                    str_format::format_format_raw_sink::<0x1fffb, 0x1fffb, i8, i8>(
                        out,
                        &FormatSpecTemplate2::<0x1fffb, 0x1fffb>::new(c"'%c' (%d)".as_ptr()),
                        &raw const v,
                        &raw const v,
                    );
                } else {
                    str_format::format_format_raw_sink::<655355, 655355, u8, u8>(
                        out,
                        &FormatSpecTemplate2::<655355, 655355>::new(c"0x%02x (%u)".as_ptr()),
                        &raw const unsigned_v,
                        &raw const unsigned_v,
                    );
                }
            }
            PrintMode::SourceCode => {
                if isprint(v as i32) != 0 {
                    format::<0x1fffb, i8>(out, &FormatSpecTemplate::<0x1fffb>::new(c"'%c'".as_ptr()), &raw const v);
                } else {
                    format::<655355, u8>(
                        out,
                        &FormatSpecTemplate::<655355>::new(c"'\\%03o'".as_ptr()),
                        &raw const unsigned_v,
                    );
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValueI8<i8>: print_user_value(this: *const Self, v: i8, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_i8);

#[cfg(feature = "unittests")]
pub unsafe fn print_non_finite(v: f64, nan: string_view, type_: string_view, out: FormatRawSink) {
    if isnan_f64(v) {
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"std::%s(\"\")".as_ptr()),
            &raw const nan,
        );
    } else {
        format_str_string_view(
            out,
            &FormatSpecTemplate2::<262148, 524292>::new(c"%sstd::numeric_limits<%s>::infinity()".as_ptr()),
            if v > 0.0 { rt::EMPTY.as_ptr() } else { c"-".as_ptr() },
            &raw const type_,
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
impl FloatingPrinter {
    #[cfg(feature = "unittests")]
    pub unsafe fn print_user_value(this: *const Self, v: f32, out: FormatRawSink, mode: PrintMode) {
        if matches!(mode, PrintMode::SourceCode) && !isfinite(v) {
            print_non_finite(v as f64, string_view::of(c"nanf"), string_view::of(c"float"), out);
            return;
        }
        print_floating_point_literal::<f32>(v, out, string_view::of(c"f"));
    }

    #[cfg(feature = "unittests")]
    pub unsafe fn print_user_value_f64(this: *const Self, v: f64, out: FormatRawSink, mode: PrintMode) {
        if matches!(mode, PrintMode::SourceCode) && !isfinite_f64(v) {
            print_non_finite(v, string_view::of(c"nan"), string_view::of(c"double"), out);
            return;
        }
        print_floating_point_literal::<f64>(
            v,
            out,
            string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
        );
    }
}

#[cfg(feature = "unittests")]
rt::forward!(FloatingPrinter as PrintUserValueI8<f64>: print_user_value(this: *const Self, v: f64, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_f64);

#[cfg(not(feature = "libv8.so"))]
impl FloatingPrinter {
    #[cfg(feature = "unittests")]
    pub unsafe fn print_user_value_rtf80(this: *const Self, v: rt::f80, out: FormatRawSink, mode: PrintMode) {
        if matches!(mode, PrintMode::SourceCode) && !isfinite_rtf80(v) {
            print_non_finite(rt::f80_to_f64(v), string_view::of(c"nanl"), string_view::of(c"long double"), out);
            return;
        }
        print_floating_point_literal::<rt::f80>(v, out, string_view::of(c"L"));
    }
}
