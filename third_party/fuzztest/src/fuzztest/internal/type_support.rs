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
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "tests")]
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::ArbitraryFloat32Closure;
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
use crate::lib::absl::strings::str_format::{format_with_2_args, format_with_arg, str_format_with_2_args};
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
    TupleElementOfImplCorpusTypeElementOfImplCorpusType, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8,
    TupleElementOfImplCorpusTypeVariantList, TupleElementOfImplU32, TupleFlagVariant, TupleFuzzExtMulPairwiseOp,
    TupleGenericKind, TupleI32ArbitraryImplBool, TupleI32ArbitraryImplI32, TupleI32ArbitraryImplI32ArbitraryImpl,
    TupleI32InRangeImpl, TupleI8Variant, TuplePatternNodeU16, TuplePatternNodeU8, TupleSimd128AggregateOfImpl,
    TupleSimd128Array, TupleSimd128ArraySimd128, TupleSimd128DomainDomain, TupleSimd128DomainDomainDomain,
    TupleThenSettleKind, TupleTuple_2, TupleU8List, TupleU8ListTuple, TupleU8ListTupleU8, TupleU8ListU8, TupleValType,
    TupleValueDomainDomain, TupleWasmOpcodeBool, TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeElementOfImplBool,
    TupleWasmOpcodeElementOfImplFuzzBinopOp, TupleWasmOpcodeElementOfImplSimd128,
    TupleWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl,
    TupleWasmOpcodeFuzzBinopOp, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128,
    TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcode, TupleWasmOpcodeWasmOpcodeSimd128, TupleWrapperKind,
    get_copy_in_range_impl, get_copy_u8, get_copy_variant,
};
#[cfg(feature = "unittests")]
use crate::lib::variant::{
    CopyAssignmentCopyableAny, CopyAssignmentElementOfImplCorpusTypeTuple, CopyAssignmentVariant,
    CopyConstructorStringTuple, TraitsString, VariantCopyableAny, VariantElementOfImplCorpusType, VariantVariant,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate0;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::absl::strings::str_format::{
    format_format_raw_sink, format_str_format_raw_sink, format_str_string_view, format_string,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleBoolArbitraryImpl, TupleConstructorOfClosureOneOfImpl, TupleCopyableAny, TupleCopyableAnyCopyableAny,
    TupleElementOfImplCorpusTypeCopyableAny, TupleElementOfImplCorpusTypeTuple, TupleElementOfImplCorpusTypeU8,
    TupleElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeVariantVariant, TupleF64, TupleF64ArbitraryImpl,
    TupleFlagBitFlagCombinationOfImpl, TupleFnMapImpl, TupleI32Set, TupleI32SetAssociativeContainerOfImpl,
    TupleI32VectorI32, TupleI32VectorSequenceContainerOfImpl, TupleI8, TupleI8InRangeImpl, TupleModule,
    TupleModuleGraphSpec, TupleNumTypeVariant, TupleRecursionGroup, TupleSimd128Domain, TupleStringArbitraryImplString,
    TupleStringArbitraryImplValue, TupleStringBasicStringCopyableAny, TupleStringBasicStringI8,
    TupleStringBasicStringString, TupleStringMap, TupleSubTypeSequenceContainerOfImpl, TupleU32ArbitraryImpl,
    TupleU8ArbitraryImpl, TupleU8ElementOfImplCorpusType, TupleU8Tuple, TupleValueDomain, TupleValueTypeElementOfImpl,
    TupleVariant, TupleWasmOpcode, TupleWasmOpcodeElementOfImplFloat32, get_copy_i8_tuple,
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
    OneOfImplFlag, OneOfImplI8, OneOfImplU32,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::json::json_unittest::ArbitraryJsonPrimitiveClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::regexp::regexp_fuzzer::{ArbitraryBytesClosure, ArbitraryFlagsClosure_2};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    ArbitraryBinopStructureClosure, ArbitrarySimdClosure, ExtMulPairwiseTreeClosure, FuzzBinopOp, FuzzExtMulPairwiseOp,
    FuzzExtMulPairwiseTree,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, Module, NumType, RecursionGroup, RefType, StructType, SubType, ValType,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    ConstructorOfClosure, ConstructorOfClosureFuzzBinopOp, ConstructorOfClosureRefType, ConstructorOfClosureValType,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{domain_base, map_impl, serialization_helpers};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl, AggregateOfImpl1, AggregateOfImpl3, AggregateOfImpl4, AggregateOfImplConstructorOfClosure,
    AggregateOfImplDriverActionKind, AggregateOfImplDriverActionSpec, AggregateOfImplFieldType, AggregateOfImplFloat32,
    AggregateOfImplFn, AggregateOfImplI32, AggregateOfImplI32ArbitraryImpl, AggregateOfImplI32InRangeImplSimd128,
    AggregateOfImplI32InRangeImplWasmOpcode, AggregateOfImplI32Set, AggregateOfImplI32Vector, AggregateOfImplModule,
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
    AssociativeContainerOfImpl, ContainerOfImplBase, SequenceContainerOfImpl,
    SequenceContainerOfImplConstructorOfClosureSubType, SequenceContainerOfImplConstructorOfClosureValType,
    SequenceContainerOfImplDriverActionSpec, SequenceContainerOfImplFieldType, SequenceContainerOfImplI8InRangeImpl,
    SequenceContainerOfImplModule, SequenceContainerOfImplRecursionGroup, SequenceContainerOfImplSourceModuleSpec,
    SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplU8, SequenceContainerOfImplValue,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    GetValue, PrintUserValueI32, PrintUserValueI8, PrintUserValueString,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    PrintFormattedAggregateValue, PrintFormattedAggregateValueI32, PrintValue, PrintValueI32,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl, MapImplStringMap, MapImplValueVector,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers::{
    ApplyIndex, ApplyIndexUpdateMemoryDictionaryClosure,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImplFunctionType, VariantOfImplNumType,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    CallWith2Values_18, CallWithIsAnd2Is, CallWithIsAnd2Is_3, CallWithIsAnd2Is_4, CallWithIsAnd3Is, CallWithIsAnd3Is_3,
    CallWithIsAndIs_2, CallWithIsAndIs_3, CallWithUsize, CallWithUsize_2, Call_19, Call_30, Call_48, Call_8,
    SwitchClosure, switch,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::printer::{
    PrintCorpusValue, PrintCorpusValueElementOfImplCorpusType, PrintCorpusValueU32, PrintCorpusValueWithVal,
    PrintCorpusValueWithValue, PrintCorpusValueWithValueI32, PrintCorpusValueWithValue_2, PrintMode,
    print_value_domain, print_value_in_range_impl,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry,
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
use crate::lib::iterator::eq_wrap_iter;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::list::{list, ne_list_const_iterator};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::math::{isfinite_f64, isfinite_rtf80, isnan_f64};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::{__optional_destruct_base, __optional_move_base, optional};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::set::SetI32AllocatorI32;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::{
    TupleAggregateOfImpl, TupleArray, TupleElementOfImplArbitraryImpl, TupleI32I32, TupleI32I32U8,
    TupleI32I32U8Allocator, TupleI32I32_2, TupleI32List, TupleI32Vector, TupleInRangeImpl, TupleList, TupleListList,
    TupleOneOfImpl, TupleSequenceContainerOfImpl, TupleStringBasicStringFlagsU16, TupleStringBasicStringFlagsU8,
    TupleTuple, TupleVector, get_copy, get_copy_0_3, get_copy_0_tuple_2, get_copy_1_3, get_copy_1_tuple,
    get_copy_1_tuple_2, get_copy_2, get_copy_2_3, get_copy_3, get_copy_4, get_copy_list_tuple, get_copy_one_of_impl,
    get_copy_tuple, get_mut_0_4, get_mut_0_tuple_2, get_mut_1_2, get_mut_1_4, get_mut_1_tuple_2, get_mut_2_4,
    get_mut_2_tuple_2, get_mut_3, get_mut_3_tuple_2, get_mut_6, get_mut_7, get_mut_tuple_ref_2, tuple, tuple_1,
    tuple_13, tuple_16, tuple_1_2, tuple_1_3, tuple_1_4, tuple_2, tuple_4,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::pair;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::vector;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::flags::Flags;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::fast_hash;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplGetValueClosure, BindAggregate, GetElementOfImplCorpusType, GetElementOfImplCorpusType_2, GetI32,
    GetString, GetTuple, GetTuple_2, GetU8Tuple, RequireCustomCorpusType,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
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
    AccessBase, GenericGet, GetAlt, GetAltVariant, UnionAvailable, UnionElementOfImplCorpusTypeI32,
    UnionElementOfImplCorpusTypeU32, UnionFlag, UnionI8, __copy_assignment, __copy_assignment_2, __copy_constructor,
    __copy_constructor_2, __impl, __traits, __traits_2, __union_1, __variant, get, variant, variant_2, variant_3,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::simd128::Simd128;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::lib::tuple::TupleBool;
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
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{GetBool, GetNumType, Index};

/// Destroys `target` and constructs a new object of type `T` in place with
/// `args`. This is useful for re-constructing objects in place when `T` is not
/// assignable (e.g. tuples or variants containing non-assignable types).
pub unsafe fn reconstruct_in_place<T: Copy>(target: Ptr<T>, value: T) { rt::new_at(target, value); }

/// If `prefix` is present in `name`, consume everything until the rightmost
/// occurrence of `prefix` and return true. Otherwise, return false.
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn consume_prefix_until(name: Ptr<string_view>, prefix: string_view) -> bool {
    let pos = name.rfind(prefix, usize::MAX);
    if usize::MAX == pos {
        return false;
    }
    name.remove_prefix(pos.wrapping_add(prefix.size()));
    true
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn consume_unnecessary_namespace_prefix(name: Ptr<string_view>) -> bool {
    let begin = CONSUME_UNNECESSARY_NAMESPACE_PREFIX_PREFIXES.p().begin();
    let end = CONSUME_UNNECESSARY_NAMESPACE_PREFIX_PREFIXES.p().end();
    while !eq_wrap_iter(begin, end) {
        let p = string_view::from_value(*begin.deref());
        if consume_prefix_until(name, p) {
            return true;
        }
        begin.inc();
    }
    false
}

#[cfg(feature = "unittests")]
pub static CONSUME_UNNECESSARY_NAMESPACE_PREFIX_PREFIXES: rt::Const<array<Ptr<i8>, 4>> =
    rt::Const::new(array::<Ptr<i8>, 4> {
        __elems: [
            Ptr::new(c"()::".as_ptr()),
            Ptr::new(c"{anonymous}::".as_ptr()),
            Ptr::new(c"(anonymous namespace)::".as_ptr()),
            Ptr::new(c"<unnamed>::".as_ptr()),
        ],
    });

/// Use a dedicated namespace so that GCC 12+'s __PRETTY_FUNCTION__ does not
/// omit the `fuzztest::internal::` prefix for types defined in
/// `fuzztest::internal`.
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn get_type_name() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::InRangeImpl<char>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn get_type_name_2() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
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
    pub unsafe fn print_user_value<T: Copy, U: Copy>(&self, v: T, out: FormatRawSink, mode: PrintMode)
    where
        Self: PrintUserValue<U>,
        U: New<T>,
    {
        // Cast to [u]int128 to cover all integral types.
        <Self as PrintUserValue<U>>::print_user_value(self, <U as New<T>>::new(v), out, mode);
    }
}

#[cfg(feature = "unittests")]
pub trait PrintUserValue<T>: Sized {
    unsafe fn print_user_value(&self, v: T, out: FormatRawSink, p3: PrintMode);
}

pub trait New<T>: Sized {
    unsafe fn new(v: T) -> Self;
}

#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValueI32<i32>: print_user_value(&self, v: i32, out: FormatRawSink, mode: PrintMode) = Self::print_user_value::<i32, Int128>);
#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValueI32<u32>: print_user_value(&self, v: u32, out: FormatRawSink, mode: PrintMode) = Self::print_user_value::<u32, Uint128>);
#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValueI32<u8>: print_user_value(&self, v: u8, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_u8);
#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValueI32<u16>: print_user_value(&self, v: u16, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_u16);
#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValueI32<DefaultExportKind>: print_user_value(&self, v: DefaultExportKind, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_default_export_kind);
#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValueI32<DriverActionKind>: print_user_value(&self, v: DriverActionKind, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_driver_action_kind);
#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValueI32<EdgeKind>: print_user_value(&self, v: EdgeKind, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_edge_kind);
#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValueI32<OpKind>: print_user_value(&self, v: OpKind, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_op_kind);
#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValueI32<SyntheticModuleKind>: print_user_value(&self, v: SyntheticModuleKind, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_synthetic_module_kind);
#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValueI32<ThenSettleKind>: print_user_value(&self, v: ThenSettleKind, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_then_settle_kind);
#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValueI32<WrapperKind>: print_user_value(&self, v: WrapperKind, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_wrapper_kind);
#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValueI32<Nullability>: print_user_value(&self, v: Nullability, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_nullability);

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

#[cfg(feature = "unittests")]
rt::forward!(StringPrinter as PrintUserValueString<string>: print_user_value(self, v: Ptr<string>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_string);
#[cfg(feature = "unittests")]
rt::forward!(StringPrinter as PrintUserValueString<vector<u8, allocator<u8>>>: print_user_value(self, v: Ptr<vector<u8, allocator<u8>>>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_u8);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomPrinter {
    pub _empty: u8,
}

#[cfg(not(feature = "libv8.so"))]
impl CustomPrinter {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_user_value<T: Copy>(&self, v: Ptr<T>, out: FormatRawSink, mode: PrintMode)
    where
        FormatArgImpl: Init<T>,
    {
        if matches!(mode, PrintMode::HumanReadable) {
            // Prefer AbslStringify, fall back on source code printer.
            format_with_arg(
                out,
                Ptr::to(&mut FormatSpecTemplate::<{ format_conversion_char_set::V }>::new(c"%v".p())),
                v,
            );
        } else {
            // Prefer source code printer, fall back on AbslStringify.
            format_with_arg(
                out,
                Ptr::to(&mut FormatSpecTemplate::<{ format_conversion_char_set::V }>::new(c"%v".p())),
                v,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter<DomainT, T> {
    pub domain: Ptr<DomainT>,
    pub inner: Ptr<T>,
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

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, U: Copy>
    AggregatePrinter<
        AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
        tuple_4<Inner0, Inner1, Inner2, Inner3>,
    >
{
    #[inline]
    pub unsafe fn print_corpus_value<V: Copy, W: Copy, X: Copy, Y: Copy, const N: usize, const M: usize>(
        &self,
        v: Ptr<U>,
        out: FormatRawSink,
        mode: PrintMode,
    ) where
        Ptr<U>: BindAggregate<tuple_4<Ptr<V>, Ptr<W>, Ptr<X>, Ptr<Y>>>,
        AggregatePrinterPrintFormattedAggregateValueClosure<
            AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
            tuple_4<Inner0, Inner1, Inner2, Inner3>,
            tuple_4<Ptr<V>, Ptr<W>, Ptr<X>, Ptr<Y>>,
        >: CallWithIsAnd3Is<N, M>,
        FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: function_ref::New<
                AggregatePrinterPrintCorpusValueClosureNo<
                    AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
                    Inner0,
                    Inner1,
                    Inner2,
                    Inner3,
                >,
                AggregatePrinterPrintCorpusValueClosureNo<
                    AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
                    Inner0,
                    Inner1,
                    Inner2,
                    Inner3,
                >,
            >,
    {
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), self.type_name.p());
        self.print_formatted_aggregate_value::<_, tuple_4<Ptr<V>, Ptr<W>, Ptr<X>, Ptr<Y>>, 4, N, M>(
            v,
            out,
            mode,
            string_view::of(c"{"),
            string_view::of(c"}"),
            FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new::<
                AggregatePrinterPrintCorpusValueClosureNo<
                    AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
                    Inner0,
                    Inner1,
                    Inner2,
                    Inner3,
                >,
                AggregatePrinterPrintCorpusValueClosureNo<
                    AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
                    Inner0,
                    Inner1,
                    Inner2,
                    Inner3,
                >,
            >(Ptr::to(&mut AggregatePrinterPrintCorpusValueClosureNo::<
                AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
                Inner0,
                Inner1,
                Inner2,
                Inner3,
            > {
                _empty: 0,
                _of: PhantomData,
            })),
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    AggregatePrinter<AggregateOfImpl<T, N, Inner0, Inner1, U, V>, V>
{
    #[inline]
    pub unsafe fn print_corpus_value(&self, v: Ptr<U>, out: FormatRawSink, mode: PrintMode)
    where
        Self: PrintFormattedAggregateValue<U>,
        FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: function_ref::New<
                AggregatePrinterPrintCorpusValueClosure<AggregateOfImpl<T, N, Inner0, Inner1, U, V>, Inner0, Inner1>,
                AggregatePrinterPrintCorpusValueClosure<AggregateOfImpl<T, N, Inner0, Inner1, U, V>, Inner0, Inner1>,
            >,
    {
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), self.type_name.p());
        <Self as PrintFormattedAggregateValue<U>>::print_formatted_aggregate_value(
            self,
            v,
            out,
            mode,
            string_view::of(c"{"),
            string_view::of(c"}"),
            FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new::<
                AggregatePrinterPrintCorpusValueClosure<AggregateOfImpl<T, N, Inner0, Inner1, U, V>, Inner0, Inner1>,
                AggregatePrinterPrintCorpusValueClosure<AggregateOfImpl<T, N, Inner0, Inner1, U, V>, Inner0, Inner1>,
            >(Ptr::to(&mut AggregatePrinterPrintCorpusValueClosure::<
                AggregateOfImpl<T, N, Inner0, Inner1, U, V>,
                Inner0,
                Inner1,
            > {
                _empty: 0,
                _of: PhantomData,
            })),
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy>
    AggregatePrinter<
        AggregateOfImpl3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
        tuple<Inner0, Inner1, Inner2>,
    >
{
    #[inline]
    pub unsafe fn print_corpus_value(&self, v: Ptr<tuple<U, V, W>>, out: FormatRawSink, mode: PrintMode)
    where
        AggregatePrinterPrintFormattedAggregateValueClosure<
            AggregateOfImpl3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
            tuple<Inner0, Inner1, Inner2>,
            tuple<Ptr<U>, Ptr<V>, Ptr<W>>,
        >: CallWithIsAnd2Is,
        FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: function_ref::New<
                AggregatePrinterPrintCorpusValueClosureNo_2<
                    AggregateOfImpl3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
                    Inner0,
                    Inner1,
                    Inner2,
                >,
                AggregatePrinterPrintCorpusValueClosureNo_2<
                    AggregateOfImpl3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
                    Inner0,
                    Inner1,
                    Inner2,
                >,
            >,
    {
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), self.type_name.p());
        self.print_formatted_aggregate_value::<_, _, 3, 0, 0>(
            v,
            out,
            mode,
            string_view::of(c"{"),
            string_view::of(c"}"),
            FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new::<
                AggregatePrinterPrintCorpusValueClosureNo_2<
                    AggregateOfImpl3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
                    Inner0,
                    Inner1,
                    Inner2,
                >,
                AggregatePrinterPrintCorpusValueClosureNo_2<
                    AggregateOfImpl3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
                    Inner0,
                    Inner1,
                    Inner2,
                >,
            >(Ptr::to(&mut AggregatePrinterPrintCorpusValueClosureNo_2::<
                AggregateOfImpl3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
                Inner0,
                Inner1,
                Inner2,
            > {
                _empty: 0,
                _of: PhantomData,
            })),
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, Inner0: Copy, U: Copy, V: Copy> AggregatePrinter<AggregateOfImpl1<T, N, Inner0, U, V>, V> {
    #[inline]
    pub unsafe fn print_corpus_value(&self, v: Ptr<U>, out: FormatRawSink, mode: PrintMode)
    where
        Self: PrintFormattedAggregateValueI32<U>,
        FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: function_ref::New<
                AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl1<T, N, Inner0, U, V>, Inner0>,
                AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl1<T, N, Inner0, U, V>, Inner0>,
            >,
    {
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), self.type_name.p());
        <Self as PrintFormattedAggregateValueI32<U>>::print_formatted_aggregate_value(
            self,
            v,
            out,
            mode,
            string_view::of(c"{"),
            string_view::of(c"}"),
            FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new::<
                AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl1<T, N, Inner0, U, V>, Inner0>,
                AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl1<T, N, Inner0, U, V>, Inner0>,
            >(Ptr::to(&mut AggregatePrinterPrintCorpusValueClosure_2::<
                AggregateOfImpl1<T, N, Inner0, U, V>,
                Inner0,
            > {
                _empty: 0,
                _of: PhantomData,
            })),
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    AggregatePrinter<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>, V>
{
    #[inline]
    pub unsafe fn print_corpus_value_tuple(&self, v: Ptr<U>, out: FormatRawSink, mode: PrintMode)
    where
        FormatArgImpl: Init<T>,
        AggregateOfImplGetValueClosure<
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
            U,
        >: CallWithUsize_2<T>,
    {
        // Prefer the custom printer if there is one.
        Ptr::to(&mut CustomPrinter { _empty: 0 }).print_user_value(Ptr::to(&mut self.domain.get_value_2(v)), out, mode);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintCorpusValueClosure_2<DomainT, Inner0> {
    pub _empty: u8,
    pub _of: PhantomData<(DomainT, Inner0)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintCorpusValueClosureNo<DomainT, Inner0, Inner1, Inner2, Inner3> {
    pub _empty: u8,
    pub _of: PhantomData<(DomainT, Inner0, Inner1, Inner2, Inner3)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintCorpusValueClosure<DomainT, Inner0, Inner1> {
    pub _empty: u8,
    pub _of: PhantomData<(DomainT, Inner0, Inner1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintCorpusValueClosureNo_2<DomainT, Inner0, Inner1, Inner2> {
    pub _empty: u8,
    pub _of: PhantomData<(DomainT, Inner0, Inner1, Inner2)>,
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, U: Copy>
    AggregatePrinterPrintCorpusValueClosureNo<
        AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
        Inner0,
        Inner1,
        Inner2,
        Inner3,
    >
{
    #[inline]
    pub unsafe fn call(&self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), element.p());
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    AggregatePrinterPrintCorpusValueClosure<AggregateOfImpl<T, N, Inner0, Inner1, U, V>, Inner0, Inner1>
{
    #[inline]
    pub unsafe fn call(&self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), element.p());
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy>
    AggregatePrinterPrintCorpusValueClosureNo_2<
        AggregateOfImpl3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
        Inner0,
        Inner1,
        Inner2,
    >
{
    #[inline]
    pub unsafe fn call(&self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), element.p());
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, Inner0: Copy, U: Copy, V: Copy>
    AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl1<T, N, Inner0, U, V>, Inner0>
{
    #[inline]
    pub unsafe fn call(&self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), element.p());
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<DomainT: Copy, T: Copy> AggregatePrinter<DomainT, T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_formatted_aggregate_value<U: Copy, V: Copy, const N: usize, const M: usize, const K: usize>(
        &self,
        v: Ptr<U>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) where
        Ptr<U>: BindAggregate<V>,
        AggregatePrinterPrintFormattedAggregateValueClosure<DomainT, T, V>: ApplyIndexUpdateMemoryDictionaryClosure<
                N,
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
                M,
                K,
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
            >,
    {
        let mut bound =
            <Ptr<U> as BindAggregate<V>>::bind_aggregate(v, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosure_2::<DomainT, T, V> {
            this_: self.p(),
            bound: bound.p(),
            mode: mode.p(),
            element_formatter: element_formatter.p(),
            out: out.p(),
        };
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), prefix.p());
        <AggregatePrinterPrintFormattedAggregateValueClosure<DomainT, T, V> as ApplyIndexUpdateMemoryDictionaryClosure<N, (), (), (), 0, (), (), (), (), (), (), (), (), (), (), (), M, K, (), (), (), (), (), (), (), (), (), (), (), (), (), (), ()>>::apply_index(AggregatePrinterPrintFormattedAggregateValueClosure::<DomainT, T, V> { print_one: print_one.p() });
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), suffix.p());
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintFormattedAggregateValueClosure_2<DomainT, T, U> {
    pub this_: Ptr<AggregatePrinter<DomainT, T>>,
    pub bound: Ptr<U>,
    pub mode: Ptr<PrintMode>,
    pub element_formatter: Ptr<FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>>,
    pub out: Ptr<FormatRawSink>,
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
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImpl4<T, N, Inner0, Inner1, Inner2, Inner3, U>,
        tuple_4<Inner0, Inner1, Inner2, Inner3>,
        tuple_4<Ptr<V>, Ptr<W>, Ptr<X>, Ptr<Y>>,
    >
{
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>)
    where
        Ptr<Inner0>: PrintValueI32<V>,
    {
        rt::scoped!(string, str_out = string::new());
        <Ptr<Inner0> as PrintValueI32<V>>::print_value(
            get_copy_0_3(self.this_.inner),
            *get_mut_0_tuple_2(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<0>(), str_out.to_basic_string_view());
    }

    #[inline]
    pub unsafe fn call_4<const M: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<Inner2>: PrintValueI32<X>,
    {
        rt::scoped!(string, str_out = string::new());
        <Ptr<Inner2> as PrintValueI32<X>>::print_value(
            get_copy_2::<2, _, _, _, _, Inner2, M>(self.this_.inner),
            *get_mut_2_tuple_2(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<2>(), str_out.to_basic_string_view());
    }

    #[inline]
    pub unsafe fn call_2<const M: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<Inner3>: PrintValueI32<Y>,
    {
        rt::scoped!(string, str_out = string::new());
        <Ptr<Inner3> as PrintValueI32<Y>>::print_value(
            get_copy_2::<3, _, _, _, _, Inner3, M>(self.this_.inner),
            *get_mut_3_tuple_2(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<3>(), str_out.to_basic_string_view());
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImpl4<T, N, Inner0, Inner1, Inner2, Inner3, U>,
        tuple_4<Inner0, Inner1, Inner2, Inner3>,
        tuple_4<Ptr<V>, Ptr<V>, Ptr<W>, Ptr<X>>,
    >
{
    #[inline]
    pub unsafe fn call_3(&self, i: integral_constant<usize>)
    where
        Ptr<Inner1>: PrintValueI32<V>,
    {
        rt::scoped!(string, str_out = string::new());
        <Ptr<Inner1> as PrintValueI32<V>>::print_value(
            get_copy_1_3(self.this_.inner),
            *get_mut_1_tuple_2(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<1>(), str_out.to_basic_string_view());
    }
}

#[cfg(feature = "unittests")]
impl AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl {
    #[inline]
    pub unsafe fn call<const N: usize, const M: usize, const K: usize>(&self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value_in_range_impl(
            get_copy_u8::<M, N>(self.this_.inner),
            *get_mut_7::<M, K>(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<M>(), str_out.to_basic_string_view());
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImpl<T, N, Inner0, Inner1, U, V>,
        V,
        tuple_2<Ptr<W>, Ptr<X>>,
    >
{
    #[inline]
    pub unsafe fn call<Y: Copy, Z: Copy, const M: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<Y>: PrintValue<Z, (), (), (), (), 0, 0>,
        Ptr<V>: GetString<Y, M, Inner0, Inner1>,
        Ptr<tuple_2<Ptr<W>, Ptr<X>>>: GetTuple<Z, M, Ptr<W>, Ptr<X>>,
    {
        rt::scoped!(string, str_out = string::new());
        <Ptr<Y> as PrintValue<Z, (), (), (), (), 0, 0>>::print_value(
            <Ptr<V> as GetString<Y, M, Inner0, Inner1>>::get(self.this_.inner),
            <Ptr<tuple_2<Ptr<W>, Ptr<X>>> as GetTuple<Z, M, Ptr<W>, Ptr<X>>>::get(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<M>(), str_out.to_basic_string_view());
    }

    #[inline]
    pub unsafe fn call_2<Y: Copy, Z: Copy, const M: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<Y>: PrintValueI32<Z>,
        Ptr<V>: one_of_impl::Get<Y, M, Inner0, Inner1>,
        Ptr<tuple_2<Ptr<W>, Ptr<X>>>: GetTuple<Z, M, Ptr<W>, Ptr<X>>,
    {
        rt::scoped!(string, str_out = string::new());
        <Ptr<Y> as PrintValueI32<Z>>::print_value(
            <Ptr<V> as one_of_impl::Get<Y, M, Inner0, Inner1>>::get(self.this_.inner),
            *<Ptr<tuple_2<Ptr<W>, Ptr<X>>> as GetTuple<Z, M, Ptr<W>, Ptr<X>>>::get(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<M>(), str_out.to_basic_string_view());
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, Inner0: Copy, Inner2: Copy, Inner3: Copy, W: Copy, X: Copy, Y: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImpl4<
            tuple_4<T, T, U, V>,
            { RequireCustomCorpusType::No as i32 },
            Inner0,
            Inner0,
            Inner2,
            Inner3,
            tuple_4<W, W, X, Y>,
        >,
        tuple_4<Inner0, Inner0, Inner2, Inner3>,
        tuple_4<Ptr<W>, Ptr<W>, Ptr<X>, Ptr<Y>>,
    >
{
    #[inline]
    pub unsafe fn call_5<const N: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<Inner2>: PrintValue<X, (), (), (), (), 0, 0>,
    {
        rt::scoped!(string, str_out = string::new());
        <Ptr<Inner2> as PrintValue<X, (), (), (), (), 0, 0>>::print_value(
            get_copy_2::<2, _, _, _, _, Inner2, N>(self.this_.inner),
            get_mut_2_tuple_2(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<2>(), str_out.to_basic_string_view());
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImpl3<T, N, Inner0, Inner1, Inner2, U, V, W>,
        tuple<Inner0, Inner1, Inner2>,
        tuple<Ptr<U>, Ptr<V>, Ptr<W>>,
    >
{
    #[inline]
    pub unsafe fn call_3(&self, i: integral_constant<usize>)
    where
        Ptr<Inner0>: PrintValueI32<U>,
    {
        rt::scoped!(string, str_out = string::new());
        <Ptr<Inner0> as PrintValueI32<U>>::print_value(
            get_copy_0_tuple_2(self.this_.inner),
            *get_mut_0_4(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<0>(), str_out.to_basic_string_view());
    }

    #[inline]
    pub unsafe fn call<const M: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<Inner2>: PrintValue<W, (), (), (), (), 0, 0>,
    {
        rt::scoped!(string, str_out = string::new());
        <Ptr<Inner2> as PrintValue<W, (), (), (), (), 0, 0>>::print_value(
            get_copy_2_3::<_, _, _, M>(self.this_.inner),
            get_mut_2_4(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<2>(), str_out.to_basic_string_view());
    }

    #[inline]
    pub unsafe fn call_4(&self, i: integral_constant<usize>)
    where
        Ptr<Inner0>: PrintValue<U, (), (), (), (), 0, 0>,
    {
        rt::scoped!(string, str_out = string::new());
        <Ptr<Inner0> as PrintValue<U, (), (), (), (), 0, 0>>::print_value(
            get_copy_0_tuple_2(self.this_.inner),
            get_mut_0_4(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<0>(), str_out.to_basic_string_view());
    }

    #[inline]
    pub unsafe fn call_2(&self, i: integral_constant<usize>)
    where
        Ptr<Inner1>: PrintValue<V, (), (), (), (), 0, 0>,
    {
        rt::scoped!(string, str_out = string::new());
        <Ptr<Inner1> as PrintValue<V, (), (), (), (), 0, 0>>::print_value(
            get_copy_1_tuple_2(self.this_.inner),
            get_mut_1_4(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<1>(), str_out.to_basic_string_view());
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImpl3<T, N, Inner0, Inner1, Inner2, U, U, V>,
        tuple<Inner0, Inner1, Inner2>,
        tuple<Ptr<U>, Ptr<U>, Ptr<V>>,
    >
{
    #[inline]
    pub unsafe fn call_5(&self, i: integral_constant<usize>)
    where
        Ptr<Inner1>: PrintValueI32<U>,
    {
        rt::scoped!(string, str_out = string::new());
        <Ptr<Inner1> as PrintValueI32<U>>::print_value(
            get_copy_1_tuple_2(self.this_.inner),
            *get_mut_1_4(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<1>(), str_out.to_basic_string_view());
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, Inner0: Copy, U: Copy, V: Copy, W: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure_2<AggregateOfImpl1<T, N, Inner0, U, V>, V, tuple_1<Ptr<W>>>
{
    #[inline]
    pub unsafe fn call_2(&self, i: integral_constant<usize>)
    where
        Ptr<Inner0>: PrintValueI32<W>,
        Ptr<V>: serialization_helpers::Get<Inner0>,
    {
        rt::scoped!(string, str_out = string::new());
        <Ptr<Inner0> as PrintValueI32<W>>::print_value(
            <Ptr<V> as serialization_helpers::Get<Inner0>>::get(self.this_.inner),
            *get_mut_tuple_ref_2(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<0>(), str_out.to_basic_string_view());
    }

    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>)
    where
        Ptr<Inner0>: PrintValue<W, (), (), (), (), 0, 0>,
        Ptr<V>: GetI32<Inner0>,
    {
        rt::scoped!(string, str_out = string::new());
        <Ptr<Inner0> as PrintValue<W, (), (), (), (), 0, 0>>::print_value(
            <Ptr<V> as GetI32<Inner0>>::get(self.this_.inner),
            get_mut_tuple_ref_2(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<0>(), str_out.to_basic_string_view());
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, Inner0: Copy, Inner1: Copy, V: Copy, W: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImpl4<
            tuple_4<T, U, i32, bool>,
            { RequireCustomCorpusType::No as i32 },
            Inner0,
            Inner1,
            InRangeImpl<i32>,
            ArbitraryImplBool,
            tuple_4<V, W, i32, bool>,
        >,
        tuple_4<Inner0, Inner1, InRangeImpl<i32>, ArbitraryImplBool>,
        tuple_4<Ptr<V>, Ptr<W>, Ptr<i32>, Ptr<bool>>,
    >
{
    #[inline]
    pub unsafe fn call_6(&self, i: integral_constant<usize>)
    where
        Ptr<Inner1>: PrintValue<W, (), (), (), (), 0, 0>,
    {
        rt::scoped!(string, str_out = string::new());
        <Ptr<Inner1> as PrintValue<W, (), (), (), (), 0, 0>>::print_value(
            get_copy_1_3(self.this_.inner),
            get_mut_1_tuple_2(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<1>(), str_out.to_basic_string_view());
    }
}

#[cfg(feature = "unittests")]
impl
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplWasmOpcodeElementOfImplSimd128,
        TupleWasmOpcodeElementOfImplSimd128,
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8,
    >
{
    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy, const N: usize, const M: usize, const K: usize>(
        &self,
        i: integral_constant<usize>,
    ) where
        Ptr<T>: PrintValueI32<U>,
    {
        rt::scoped!(string, str_out = string::new());
        <Ptr<T> as PrintValueI32<U>>::print_value(
            get_copy_3::<M, _, _, _, _, _, T, N>(self.this_.inner),
            *get_mut_3::<M, _, _, U, K>(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<M>(), str_out.to_basic_string_view());
    }

    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy, const N: usize, const M: usize, const K: usize>(
        &self,
        i: integral_constant<usize>,
    ) where
        Ptr<T>: PrintValue<U, V, V, V, V, 0, 0>,
    {
        rt::scoped!(string, str_out = string::new());
        <Ptr<T> as PrintValue<U, V, V, V, V, 0, 0>>::print_value(
            get_copy_3::<M, _, _, _, _, _, T, N>(self.this_.inner),
            get_mut_3::<M, _, _, U, K>(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<M>(), str_out.to_basic_string_view());
    }
}

#[cfg(feature = "unittests")]
impl
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
        TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl,
        TupleElementOfImplCorpusTypeElementOfImplCorpusType,
    >
{
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, const N: usize, const M: usize, const K: usize>(
        &self,
        i: integral_constant<usize>,
    ) where
        Ptr<T>: PrintValueI32<U>,
    {
        rt::scoped!(string, str_out = string::new());
        <Ptr<T> as PrintValueI32<U>>::print_value(
            get_copy_4::<M, _, _, _, _, _, _, T, N>(self.this_.inner),
            *get_mut_6::<M, _, _, _, U, K>(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<M>(), str_out.to_basic_string_view());
    }

    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy, const N: usize, const M: usize, const K: usize>(
        &self,
        i: integral_constant<usize>,
    ) where
        Ptr<T>: PrintValue<U, (), (), (), (), 0, 0>,
    {
        rt::scoped!(string, str_out = string::new());
        <Ptr<T> as PrintValue<U, (), (), (), (), 0, 0>>::print_value(
            get_copy_4::<M, _, _, _, _, _, _, T, N>(self.this_.inner),
            get_mut_6::<M, _, _, _, U, K>(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<M>(), str_out.to_basic_string_view());
    }
}

#[cfg(feature = "unittests")]
impl
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplU8InRangeImplSourceModuleSpec,
        TupleEdgeSpecSequenceContainerOfImpl,
        TupleU8List,
    >
{
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, const N: usize, const M: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<T>: PrintValue<U, (), (), (), (), 0, 0>,
        Ptr<TupleU8List>: GetU8Tuple<U, M>,
    {
        rt::scoped!(string, str_out = string::new());
        <Ptr<T> as PrintValue<U, (), (), (), (), 0, 0>>::print_value(
            get_copy_tuple::<M, _, _, _, _, _, T, N>(self.this_.inner),
            <Ptr<TupleU8List> as GetU8Tuple<U, M>>::get(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<M>(), str_out.to_basic_string_view());
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintFormattedAggregateValueClosure<DomainT, T, U> {
    pub print_one: Ptr<AggregatePrinterPrintFormattedAggregateValueClosure_2<DomainT, T, U>>,
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy, W: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImpl4<T, N, Inner0, Inner1, Inner1, ArbitraryImpl<U>, V>,
        tuple_4<Inner0, Inner1, Inner1, ArbitraryImpl<U>>,
        tuple_4<Ptr<W>, Ptr<W>, Ptr<W>, Ptr<U>>,
    >
{
    #[inline]
    pub unsafe fn call_with_4_args<const M: usize, const K: usize>(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) where
        Ptr<Inner0>: PrintValueI32<W>,
        Ptr<Inner1>: PrintValueI32<W>,
        Ptr<ArbitraryImpl<U>>: PrintValueI32<U>,
    {
        self.print_one.call(is);
        self.print_one.call_3(is_2);
        self.print_one.call_4::<M>(is_3);
        self.print_one.call_2::<K>(is_4);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImpl<T, N, Inner0, Inner1, U, V>,
        V,
        tuple_2<Ptr<W>, Ptr<X>>,
    >
{
    #[inline]
    pub unsafe fn call_with_2_args(&self, is: integral_constant<usize>, is_2: integral_constant<usize>)
    where
        Ptr<Inner0>: PrintValue<W, (), (), (), (), 0, 0>,
        Ptr<V>: GetString<Inner0, 0, Inner0, Inner1> + GetString<Inner1, 1, Inner0, Inner1>,
        Ptr<Inner1>: PrintValue<X, (), (), (), (), 0, 0>,
    {
        self.print_one.call::<Inner0, W, 0>(is);
        self.print_one.call::<Inner1, X, 1>(is_2);
    }

    #[inline]
    pub unsafe fn call_with_2_args_usize(&self, is: integral_constant<usize>, is_2: integral_constant<usize>)
    where
        Ptr<Inner0>: PrintValue<W, (), (), (), (), 0, 0>,
        Ptr<V>: GetString<Inner0, 0, Inner0, Inner1> + one_of_impl::Get<Inner1, 1, Inner0, Inner1>,
        Ptr<Inner1>: PrintValueI32<X>,
    {
        self.print_one.call::<Inner0, W, 0>(is);
        self.print_one.call_2::<Inner1, X, 1>(is_2);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImpl3<T, N, Inner0, Inner1, Inner2, U, V, W>,
        tuple<Inner0, Inner1, Inner2>,
        tuple<Ptr<U>, Ptr<V>, Ptr<W>>,
    >
{
    #[inline]
    pub unsafe fn call_with_3_args<const M: usize>(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) where
        AggregatePrinterPrintFormattedAggregateValueClosure_2<
            AggregateOfImpl3<T, N, Inner0, Inner1, Inner2, U, V, W>,
            tuple<Inner0, Inner1, Inner2>,
            tuple<Ptr<U>, Ptr<V>, Ptr<W>>,
        >: Call_3 + Call_4 + Call_2<M>,
    {
        <AggregatePrinterPrintFormattedAggregateValueClosure_2<
            AggregateOfImpl3<T, N, Inner0, Inner1, Inner2, U, V, W>,
            tuple<Inner0, Inner1, Inner2>,
            tuple<Ptr<U>, Ptr<V>, Ptr<W>>,
        > as Call_3>::call(&self.print_one, is);
        <AggregatePrinterPrintFormattedAggregateValueClosure_2<
            AggregateOfImpl3<T, N, Inner0, Inner1, Inner2, U, V, W>,
            tuple<Inner0, Inner1, Inner2>,
            tuple<Ptr<U>, Ptr<V>, Ptr<W>>,
        > as Call_4>::call(&self.print_one, is_2);
        <AggregatePrinterPrintFormattedAggregateValueClosure_2<
            AggregateOfImpl3<T, N, Inner0, Inner1, Inner2, U, V, W>,
            tuple<Inner0, Inner1, Inner2>,
            tuple<Ptr<U>, Ptr<V>, Ptr<W>>,
        > as Call_2<M>>::call(&self.print_one, is_3);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, Inner0: Copy, U: Copy, V: Copy, W: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure<AggregateOfImpl1<T, N, Inner0, U, V>, V, tuple_1<Ptr<W>>>
{
    #[inline]
    pub unsafe fn call_with_arg_2(&self, is: integral_constant<usize>)
    where
        Ptr<Inner0>: PrintValueI32<W>,
        Ptr<V>: serialization_helpers::Get<Inner0>,
    {
        self.print_one.call_2(is);
    }

    #[inline]
    pub unsafe fn call_with_arg(&self, is: integral_constant<usize>)
    where
        Ptr<Inner0>: PrintValue<W, (), (), (), (), 0, 0>,
        Ptr<V>: GetI32<Inner0>,
    {
        self.print_one.call(is);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
        V,
        tuple_2<Ptr<W>, Ptr<X>>,
    >
{
    #[inline]
    pub unsafe fn call_with_2_args_usize_2(&self, is: integral_constant<usize>, is_2: integral_constant<usize>)
    where
        Ptr<Inner0>: PrintValueI32<W>,
        Ptr<V>: one_of_impl::Get<Inner0, 0, Inner0, Inner1> + one_of_impl::Get<Inner1, 1, Inner0, Inner1>,
        Ptr<Inner1>: PrintValueI32<X>,
    {
        self.print_one.call_2::<Inner0, W, 0>(is);
        self.print_one.call_2::<Inner1, X, 1>(is_2);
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
    const M: usize,
> PrintCorpusValueWithValueI32<U, V, W, X, Y, N, M>
    for AggregatePrinter<
        AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
        tuple_4<Inner0, Inner1, Inner2, Inner3>,
    >
where
    Ptr<U>: BindAggregate<tuple_4<Ptr<V>, Ptr<W>, Ptr<X>, Ptr<Y>>>,
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
        tuple_4<Inner0, Inner1, Inner2, Inner3>,
        tuple_4<Ptr<V>, Ptr<W>, Ptr<X>, Ptr<Y>>,
    >: CallWithIsAnd3Is<N, M>,
    FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: function_ref::New<
            AggregatePrinterPrintCorpusValueClosureNo<
                AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
                Inner0,
                Inner1,
                Inner2,
                Inner3,
            >,
            AggregatePrinterPrintCorpusValueClosureNo<
                AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
                Inner0,
                Inner1,
                Inner2,
                Inner3,
            >,
        >,
{
    #[inline(always)]
    unsafe fn print_corpus_value(&self, v: Ptr<U>, out: FormatRawSink, mode: PrintMode) {
        AggregatePrinter::<
            AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
            tuple_4<Inner0, Inner1, Inner2, Inner3>,
        >::print_corpus_value::<V, W, X, Y, N, M>(self, v, out, mode)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> PrintCorpusValueWithValue<T>
    for AggregatePrinter<AggregateOfImpl<U, { RequireCustomCorpusType::No as i32 }, V, W, T, X>, X>
where
    Self: PrintFormattedAggregateValue<T>,
    FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: function_ref::New<
            AggregatePrinterPrintCorpusValueClosure<
                AggregateOfImpl<U, { RequireCustomCorpusType::No as i32 }, V, W, T, X>,
                V,
                W,
            >,
            AggregatePrinterPrintCorpusValueClosure<
                AggregateOfImpl<U, { RequireCustomCorpusType::No as i32 }, V, W, T, X>,
                V,
                W,
            >,
        >,
{
    #[inline(always)]
    unsafe fn print_corpus_value(&self, v: Ptr<T>, out: FormatRawSink, mode: PrintMode) {
        AggregatePrinter::<AggregateOfImpl<U, { RequireCustomCorpusType::No as i32 }, V, W, T, X>, X>::print_corpus_value(self, v, out, mode)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplConstructorOfClosure, TupleConstructorOfClosureOneOfImpl> as PrintCorpusValueWithValue<TupleElementOfImplCorpusTypeVariantVariant>: print_corpus_value(&self, v: Ptr<TupleElementOfImplCorpusTypeVariantVariant>, out: FormatRawSink, mode: PrintMode) = Self::print_corpus_value);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy> PrintCorpusValueWithValue<T>
    for AggregatePrinter<
        AggregateOfImpl<
            U,
            { RequireCustomCorpusType::Yes as i32 },
            SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<X, allocator<X>>>,
            Y,
            T,
            Z,
        >,
        Z,
    >
where
    Self: PrintFormattedAggregateValue<T>,
    FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: function_ref::New<
            AggregatePrinterPrintCorpusValueClosure<
                AggregateOfImpl<
                    U,
                    { RequireCustomCorpusType::Yes as i32 },
                    SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<X, allocator<X>>>,
                    Y,
                    T,
                    Z,
                >,
                SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<X, allocator<X>>>,
                Y,
            >,
            AggregatePrinterPrintCorpusValueClosure<
                AggregateOfImpl<
                    U,
                    { RequireCustomCorpusType::Yes as i32 },
                    SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<X, allocator<X>>>,
                    Y,
                    T,
                    Z,
                >,
                SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<X, allocator<X>>>,
                Y,
            >,
        >,
{
    #[inline(always)]
    unsafe fn print_corpus_value(&self, v: Ptr<T>, out: FormatRawSink, mode: PrintMode) {
        AggregatePrinter::<
            AggregateOfImpl<
                U,
                { RequireCustomCorpusType::Yes as i32 },
                SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<X, allocator<X>>>,
                Y,
                T,
                Z,
            >,
            Z,
        >::print_corpus_value(self, v, out, mode)
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, V: Copy, W: Copy, T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy> PrintCorpusValueWithValue_2<U, V, W>
    for AggregatePrinter<
        AggregateOfImpl3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
        tuple<Inner0, Inner1, Inner2>,
    >
where
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImpl3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
        tuple<Inner0, Inner1, Inner2>,
        tuple<Ptr<U>, Ptr<V>, Ptr<W>>,
    >: CallWithIsAnd2Is,
    FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>: function_ref::New<
            AggregatePrinterPrintCorpusValueClosureNo_2<
                AggregateOfImpl3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
                Inner0,
                Inner1,
                Inner2,
            >,
            AggregatePrinterPrintCorpusValueClosureNo_2<
                AggregateOfImpl3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
                Inner0,
                Inner1,
                Inner2,
            >,
        >,
{
    #[inline(always)]
    unsafe fn print_corpus_value(&self, v: Ptr<tuple<U, V, W>>, out: FormatRawSink, mode: PrintMode) {
        AggregatePrinter::<
            AggregateOfImpl3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
            tuple<Inner0, Inner1, Inner2>,
        >::print_corpus_value(self, v, out, mode)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterDriverActionSpec as PrintCorpusValueWithValue<TupleElementOfImplCorpusTypeU8>: print_corpus_value(&self, v: Ptr<TupleElementOfImplCorpusTypeU8>, out: FormatRawSink, mode: PrintMode) = Self::print_corpus_value_tuple);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplU8, TupleU8ArbitraryImpl> as PrintCorpusValueWithValue<TupleU8ElementOfImplCorpusType>: print_corpus_value(&self, v: Ptr<TupleU8ElementOfImplCorpusType>, out: FormatRawSink, mode: PrintMode) = Self::print_corpus_value_tuple);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterModuleGraphSpec as PrintCorpusValueWithValue_2<list<TupleU8ListU8, allocator<TupleU8ListU8>>, list<ElementOfImplCorpusType, allocator<usize>>, list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>: print_corpus_value(&self, v: Ptr<TupleU8ListTupleU8>, out: FormatRawSink, mode: PrintMode) = Self::print_corpus_value_module_graph_spec);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplOpKind, TupleWrapperKind> as PrintCorpusValueWithValueI32<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, (), (), (), (), 0, 0>: print_corpus_value(&self, v: Ptr<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>, out: FormatRawSink, mode: PrintMode) = Self::print_corpus_value_stmt_spec);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplU8ArbitraryImpl, TupleThenSettleKind> as PrintCorpusValueWithValue_2<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>: print_corpus_value(&self, v: Ptr<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>, out: FormatRawSink, mode: PrintMode) = Self::print_corpus_value_then_export_spec);

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintCorpusValueClosureSimd128DomainDomain = AggregatePrinterPrintCorpusValueClosureNo<
    AggregateOfImplSimd128DomainSimd128Domain,
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintCorpusValueClosureI32InRangeImplI32 = AggregatePrinterPrintCorpusValueClosure<
    AggregateOfImplI32Set,
    AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>,
    AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintCorpusValueClosureSimd128 =
    AggregatePrinterPrintCorpusValueClosure<AggregateOfImplSimd128, Domain<Simd128>, Domain<Simd128>>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintCorpusValueClosureFuzzExtMulPairwiseTree = AggregatePrinterPrintCorpusValueClosureNo<
    AggregateOfImplI32InRangeImplSimd128,
    AggregateOfImplSimd128DomainSimd128Domain,
    Domain<FuzzExtMulPairwiseTree>,
    InRangeImpl<i32>,
    ArbitraryImplBool,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintCorpusValueClosureSimd128DomainArray = AggregatePrinterPrintCorpusValueClosureNo_2<
    AggregateOfImplSimd128DomainSimd128,
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintCorpusValueClosureWasmOpcode = AggregatePrinterPrintCorpusValueClosureNo<
    AggregateOfImplSimd128DomainFuzzBinopOp,
    ElementOfImplWasmOpcode,
    ElementOfImplWasmOpcode,
    Domain<Simd128>,
    FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintCorpusValueClosureU8SequenceContainerOfImpl = AggregatePrinterPrintCorpusValueClosureNo_2<
    AggregateOfImplU8SequenceContainerOfImplI32,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    SequenceContainerOfImplU8,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintCorpusValueClosureU8Domain = AggregatePrinterPrintCorpusValueClosureNo_2<
    AggregateOfImplU8Domain,
    InGrammarImpl,
    Domain<Flags<i32, i32, i32>>,
    Domain<vector<u8, allocator<u8>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintCorpusValueClosureU16 = AggregatePrinterPrintCorpusValueClosureNo_2<
    AggregateOfImplU16,
    InGrammarImpl,
    Domain<Flags<i32, i32, i32>>,
    Domain<vector<u16, allocator<u16>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintCorpusValueClosureFloat32 = AggregatePrinterPrintCorpusValueClosureNo_2<
    AggregateOfImplFloat32,
    ElementOfImplWasmOpcode,
    Domain<Float32>,
    Domain<Float32>,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintCorpusValueClosureSimd128Array = AggregatePrinterPrintCorpusValueClosureNo<
    AggregateOfImplI32InRangeImplWasmOpcode,
    ElementOfImplWasmOpcode,
    AggregateOfImplSimd128DomainSimd128,
    InRangeImpl<i32>,
    ArbitraryImplBool,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintCorpusValueClosureI32ArbitraryImplTuple = AggregatePrinterPrintCorpusValueClosureNo<
    AggregateOfImplU8SequenceContainerOfImplBool,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    SequenceContainerOfImplU8,
    ArbitraryImplBool,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintCorpusValueClosureI32ArbitraryImplArray = AggregatePrinterPrintCorpusValueClosureNo<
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
rt::forward!(AggregatePrinter<AggregateOfImplSimd128, TupleSimd128Domain> as PrintFormattedAggregateValue<TupleCopyableAnyCopyableAny>: print_formatted_aggregate_value(&self, v: Ptr<TupleCopyableAnyCopyableAny>, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = Self::print_formatted_aggregate_value_simd128);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplStringValue, TupleStringArbitraryImplValue> as PrintFormattedAggregateValue<TupleStringBasicStringCopyableAny>: print_formatted_aggregate_value(&self, v: Ptr<TupleStringBasicStringCopyableAny>, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = Self::print_formatted_aggregate_value_string_arbitrary_impl);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplI32, TupleInRangeImpl<InRangeImpl<i32>>> as PrintFormattedAggregateValueI32<tuple_1_2>: print_formatted_aggregate_value(&self, v: Ptr<tuple_1_2>, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = Self::print_formatted_aggregate_value_i32);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplI32Set, TupleI32SetAssociativeContainerOfImpl> as PrintFormattedAggregateValue<TupleListList<list<i32, allocator<i32>>>>: print_formatted_aggregate_value(&self, v: Ptr<TupleListList<list<i32, allocator<i32>>>>, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = Self::print_formatted_aggregate_value_i32_set);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplStringStringSequenceContainerOfImpl, TupleSequenceContainerOfImpl<SequenceContainerOfImplI8InRangeImpl>> as PrintFormattedAggregateValue<TupleStringBasicStringString>: print_formatted_aggregate_value(&self, v: Ptr<TupleStringBasicStringString>, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = Self::print_formatted_aggregate_value_string_sequence_container_of_impl);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplStringStringBasicString, TupleStringArbitraryImplString> as PrintFormattedAggregateValueI32<TupleStringBasicStringI8>: print_formatted_aggregate_value(&self, v: Ptr<TupleStringBasicStringI8>, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = Self::print_formatted_aggregate_value_string_basic_string);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplFn, TupleFnMapImpl> as PrintFormattedAggregateValueI32<TupleTuple<TupleCopyableAny>>: print_formatted_aggregate_value(&self, v: Ptr<TupleTuple<TupleCopyableAny>>, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = Self::print_formatted_aggregate_value_fn);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplI32Vector, TupleI32VectorSequenceContainerOfImpl> as PrintFormattedAggregateValue<TupleI32VectorI32>: print_formatted_aggregate_value(&self, v: Ptr<TupleI32VectorI32>, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = Self::print_formatted_aggregate_value_i32_vector);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplModule, TupleVector<SequenceContainerOfImplModule>> as PrintFormattedAggregateValueI32<TupleList<list<CopyableAny, allocator<CopyableAny>>>>: print_formatted_aggregate_value(&self, v: Ptr<TupleList<list<CopyableAny, allocator<CopyableAny>>>>, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = Self::print_formatted_aggregate_value_module);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplModuleGraphSpec, TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>> as PrintFormattedAggregateValueI32<TupleU8Tuple>: print_formatted_aggregate_value(&self, v: Ptr<TupleU8Tuple>, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = Self::print_formatted_aggregate_value_module_graph_spec);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplWasmOpcode, TupleWasmOpcodeElementOfImplFloat32> as PrintFormattedAggregateValue<TupleElementOfImplCorpusTypeCopyableAny>: print_formatted_aggregate_value(&self, v: Ptr<TupleElementOfImplCorpusTypeCopyableAny>, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = Self::print_formatted_aggregate_value_wasm_opcode);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterDriverActionSpec as PrintFormattedAggregateValue<TupleElementOfImplCorpusTypeU8>: print_formatted_aggregate_value(&self, v: Ptr<TupleElementOfImplCorpusTypeU8>, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = Self::print_formatted_aggregate_value_driver_action_kind);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplU8, TupleU8ArbitraryImpl> as PrintFormattedAggregateValue<TupleU8ElementOfImplCorpusType>: print_formatted_aggregate_value(&self, v: Ptr<TupleU8ElementOfImplCorpusType>, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = Self::print_formatted_aggregate_value_u8);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplYes, TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>> as PrintFormattedAggregateValueI32<TupleElementOfImplCorpusTypeTuple>: print_formatted_aggregate_value(&self, v: Ptr<TupleElementOfImplCorpusTypeTuple>, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = Self::print_formatted_aggregate_value_field_type);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplConstructorOfClosure, TupleConstructorOfClosureOneOfImpl> as PrintFormattedAggregateValue<TupleElementOfImplCorpusTypeVariantVariant>: print_formatted_aggregate_value(&self, v: Ptr<TupleElementOfImplCorpusTypeVariantVariant>, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = Self::print_formatted_aggregate_value_constructor_of_closure);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplValType, TupleSequenceContainerOfImpl<SequenceContainerOfImplConstructorOfClosureValType>> as PrintFormattedAggregateValue<TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>>: print_formatted_aggregate_value(&self, v: Ptr<TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>>, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = Self::print_formatted_aggregate_value_val_type);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplRecursionGroup, TupleVector<SequenceContainerOfImplRecursionGroup>> as PrintFormattedAggregateValueI32<TupleList<list<VariantVariant, allocator<VariantVariant>>>>: print_formatted_aggregate_value(&self, v: Ptr<TupleList<list<VariantVariant, allocator<VariantVariant>>>>, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = Self::print_formatted_aggregate_value_recursion_group);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImpl_2, TupleValueTypeElementOfImpl> as PrintFormattedAggregateValueI32<tuple_1_3>: print_formatted_aggregate_value(&self, v: Ptr<tuple_1_3>, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = Self::print_formatted_aggregate_value_value_type);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplSubType, TupleSubTypeSequenceContainerOfImpl> as PrintFormattedAggregateValue<TupleVariant>: print_formatted_aggregate_value(&self, v: Ptr<TupleVariant>, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = Self::print_formatted_aggregate_value_sub_type);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinter<AggregateOfImplFieldType, TupleVector<SequenceContainerOfImplFieldType>> as PrintFormattedAggregateValueI32<TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>>: print_formatted_aggregate_value(&self, v: Ptr<TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>>, out: FormatRawSink, mode: PrintMode, prefix: string_view, suffix: string_view, element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>) = Self::print_formatted_aggregate_value_field_type_vector);

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainDomain =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplSimd128DomainSimd128Domain,
        TupleSimd128DomainDomainDomain,
        tuple_4<Ptr<CopyableAny>, Ptr<CopyableAny>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureI32ArbitraryImpl =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplI32ArbitraryImpl,
        TupleI32ArbitraryImplI32ArbitraryImpl,
        tuple_4<Ptr<i32>, Ptr<i32>, Ptr<i32>, Ptr<i32>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcode =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplWasmOpcode,
        TupleWasmOpcodeElementOfImplFloat32,
        tuple_2<Ptr<usize>, Ptr<CopyableAny>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureU8 = AggregatePrinterPrintFormattedAggregateValueClosure_2<
    AggregateOfImplU8,
    TupleU8ArbitraryImpl,
    tuple_2<Ptr<u8>, Ptr<usize>>,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureFlagsU8 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplU8Domain,
        TuplePatternNodeU8,
        tuple<Ptr<ASTNode>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureModule =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplModule,
        TupleVector<SequenceContainerOfImplModule>,
        tuple_1<Ptr<list<CopyableAny, allocator<CopyableAny>>>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureSyntheticModuleKind =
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
pub type AggregatePrinterPrintFormattedAggregateValueClosureSourceModuleSpec =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplModuleGraphSpec,
        TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>,
        tuple_1<Ptr<TupleU8ListTupleU8>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureRecursionGroup =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplRecursionGroup,
        TupleVector<SequenceContainerOfImplRecursionGroup>,
        tuple_1<Ptr<list<VariantVariant, allocator<VariantVariant>>>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureConstructorOfClosure =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplConstructorOfClosure,
        TupleConstructorOfClosureOneOfImpl,
        tuple_2<Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>, Ptr<bool>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureConstructorOfClosureOneOfImpl =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplYes,
        TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>,
        tuple_1<Ptr<TupleElementOfImplCorpusTypeVariantVariant>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureFieldType =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplFieldType,
        TupleVector<SequenceContainerOfImplFieldType>,
        tuple_1<
            Ptr<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >,
        >,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeElementOfImpl =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplSimd128DomainFuzzBinopOp,
        TupleWasmOpcodeElementOfImplFuzzBinopOp,
        tuple_4<Ptr<usize>, Ptr<usize>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureSimd128 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplSimd128,
        TupleSimd128Domain,
        tuple_2<Ptr<CopyableAny>, Ptr<CopyableAny>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureStringTuple =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplStringStringSequenceContainerOfImpl,
        TupleSequenceContainerOfImpl<SequenceContainerOfImplI8InRangeImpl>,
        tuple_2<Ptr<string>, Ptr<string>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureFlagsU16 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplU16,
        TuplePatternNodeU16,
        tuple<Ptr<ASTNode>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureFloat32 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplFloat32,
        TupleWasmOpcodeElementOfImplWasmOpcode,
        tuple<Ptr<usize>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureDriverActionKind =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplDriverActionKind,
        TupleElementOfImplArbitraryImpl<ElementOfImpl<DriverActionKind>, ArbitraryImpl<u8>>,
        tuple_2<Ptr<usize>, Ptr<u8>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureOpKind =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplU8ArbitraryImpl,
        TupleThenSettleKind,
        tuple<Ptr<usize>, Ptr<usize>, Ptr<u8>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureI32 = AggregatePrinterPrintFormattedAggregateValueClosure_2<
    AggregateOfImplI32,
    TupleInRangeImpl<InRangeImpl<i32>>,
    tuple_1<Ptr<i32>>,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureWrapperKind =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplOpKind,
        TupleWrapperKind,
        tuple_4<Ptr<usize>, Ptr<usize>, Ptr<usize>, Ptr<u8>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplU8InRangeImplU8,
        tuple_16<InRangeImpl<u8>>,
        tuple_16<Ptr<u8>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainArray =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplSimd128DomainSimd128,
        TupleSimd128DomainDomain,
        tuple<Ptr<CopyableAny>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureStringPair =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplStringValue,
        TupleStringArbitraryImplValue,
        tuple_2<Ptr<string>, Ptr<CopyableAny>>,
    >;

#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainArray as Call_3: call(&self, i: integral_constant<usize>) = Self::call_simd128_array);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainArray as Call_4: call(&self, i: integral_constant<usize>) = Self::call_simd128_array_2);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainArray as Call_2<0>: call(&self, i: integral_constant<usize>) = Self::call_simd128_array_3);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, const N: usize> Call_2<N>
    for AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImpl3<tuple<T, U, V>, { RequireCustomCorpusType::No as i32 }, W, X, Y, Z, T2, T2_2>,
        tuple<W, X, Y>,
        tuple<Ptr<Z>, Ptr<T2>, Ptr<T2_2>>,
    >
where
    Ptr<Y>: PrintValue<T2_2, (), (), (), (), 0, 0>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        AggregatePrinterPrintFormattedAggregateValueClosure_2::<
            AggregateOfImpl3<tuple<T, U, V>, { RequireCustomCorpusType::No as i32 }, W, X, Y, Z, T2, T2_2>,
            tuple<W, X, Y>,
            tuple<Ptr<Z>, Ptr<T2>, Ptr<T2_2>>,
        >::call::<N>(self, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosureSyntheticModuleKind as Call_2<0>: call(&self, i: integral_constant<usize>) = Self::call::<1880>);

#[cfg(feature = "unittests")]
impl<T: Copy> Call_3
    for AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImpl3<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >,
        tuple<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>,
        tuple<Ptr<ASTNode>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
    >
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        AggregatePrinterPrintFormattedAggregateValueClosure_2::<
            AggregateOfImpl3<
                tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                { RequireCustomCorpusType::No as i32 },
                InGrammarImpl,
                Domain<Flags<i32, i32, i32>>,
                Domain<vector<T, allocator<T>>>,
                ASTNode,
            >,
            tuple<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>,
            tuple<Ptr<ASTNode>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
        >::call_4(self, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosureSyntheticModuleKind as Call_3: call(&self, i: integral_constant<usize>) = Self::call_4);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> Call_4
    for AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImpl3<tuple<T, U, V>, { RequireCustomCorpusType::No as i32 }, W, Domain<U>, Domain<V>, X>,
        tuple<W, Domain<U>, Domain<V>>,
        tuple<Ptr<X>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
    >
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        AggregatePrinterPrintFormattedAggregateValueClosure_2::<
            AggregateOfImpl3<tuple<T, U, V>, { RequireCustomCorpusType::No as i32 }, W, Domain<U>, Domain<V>, X>,
            tuple<W, Domain<U>, Domain<V>>,
            tuple<Ptr<X>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
        >::call_2(self, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosureSyntheticModuleKind as Call_4: call(&self, i: integral_constant<usize>) = Self::call_2);

pub trait Call_3: Sized {
    unsafe fn call(&self, i: integral_constant<usize>);
}

pub trait Call_4: Sized {
    unsafe fn call(&self, i: integral_constant<usize>);
}

pub trait Call_2<const N: usize>: Sized {
    unsafe fn call(&self, i: integral_constant<usize>);
}

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureI32ArbitraryImpl_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplI32ArbitraryImpl,
        TupleI32ArbitraryImplI32ArbitraryImpl,
        tuple_4<Ptr<i32>, Ptr<i32>, Ptr<i32>, Ptr<i32>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureSourceModuleSpec_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplModuleGraphSpec,
        TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>,
        tuple_1<Ptr<TupleU8ListTupleU8>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureFloat32_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplFloat32,
        TupleWasmOpcodeElementOfImplWasmOpcode,
        tuple<Ptr<usize>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureSyntheticModuleKind_2 =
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
pub type AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeElementOfImpl_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplSimd128DomainFuzzBinopOp,
        TupleWasmOpcodeElementOfImplFuzzBinopOp,
        tuple_4<Ptr<usize>, Ptr<usize>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainArray_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplSimd128DomainSimd128,
        TupleSimd128DomainDomain,
        tuple<Ptr<CopyableAny>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureFlagsU16_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplU16,
        TuplePatternNodeU16,
        tuple<Ptr<ASTNode>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureDriverActionKind_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplDriverActionKind,
        TupleElementOfImplArbitraryImpl<ElementOfImpl<DriverActionKind>, ArbitraryImpl<u8>>,
        tuple_2<Ptr<usize>, Ptr<u8>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureFieldType_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplFieldType,
        TupleVector<SequenceContainerOfImplFieldType>,
        tuple_1<
            Ptr<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >,
        >,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainDomain_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplSimd128DomainSimd128Domain,
        TupleSimd128DomainDomainDomain,
        tuple_4<Ptr<CopyableAny>, Ptr<CopyableAny>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureRecursionGroup_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplRecursionGroup,
        TupleVector<SequenceContainerOfImplRecursionGroup>,
        tuple_1<Ptr<list<VariantVariant, allocator<VariantVariant>>>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureStringTuple_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplStringStringSequenceContainerOfImpl,
        TupleSequenceContainerOfImpl<SequenceContainerOfImplI8InRangeImpl>,
        tuple_2<Ptr<string>, Ptr<string>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcode_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplWasmOpcode,
        TupleWasmOpcodeElementOfImplFloat32,
        tuple_2<Ptr<usize>, Ptr<CopyableAny>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureI32_2 = AggregatePrinterPrintFormattedAggregateValueClosure<
    AggregateOfImplI32,
    TupleInRangeImpl<InRangeImpl<i32>>,
    tuple_1<Ptr<i32>>,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureFlagsU8_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplU8Domain,
        TuplePatternNodeU8,
        tuple<Ptr<ASTNode>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureSimd128_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplSimd128,
        TupleSimd128Domain,
        tuple_2<Ptr<CopyableAny>, Ptr<CopyableAny>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureStringPair_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplStringValue,
        TupleStringArbitraryImplValue,
        tuple_2<Ptr<string>, Ptr<CopyableAny>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureModule_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplModule,
        TupleVector<SequenceContainerOfImplModule>,
        tuple_1<Ptr<list<CopyableAny, allocator<CopyableAny>>>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureWrapperKind_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplOpKind,
        TupleWrapperKind,
        tuple_4<Ptr<usize>, Ptr<usize>, Ptr<usize>, Ptr<u8>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureOpKind_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplU8ArbitraryImpl,
        TupleThenSettleKind,
        tuple<Ptr<usize>, Ptr<usize>, Ptr<u8>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureConstructorOfClosure_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplConstructorOfClosure,
        TupleConstructorOfClosureOneOfImpl,
        tuple_2<Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>, Ptr<bool>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureConstructorOfClosureOneOfImpl_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplYes,
        TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>,
        tuple_1<Ptr<TupleElementOfImplCorpusTypeVariantVariant>>,
    >;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureU8_2 = AggregatePrinterPrintFormattedAggregateValueClosure<
    AggregateOfImplU8,
    TupleU8ArbitraryImpl,
    tuple_2<Ptr<u8>, Ptr<usize>>,
>;

#[cfg(feature = "unittests")]
pub type AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplU8InRangeImplU8,
        tuple_16<InRangeImpl<u8>>,
        tuple_16<Ptr<u8>>,
    >;

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy, W: Copy, const M: usize, const K: usize>
    CallWithIsAnd3Is<M, K>
    for AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImpl4<T, N, Inner0, Inner1, Inner1, ArbitraryImpl<U>, V>,
        tuple_4<Inner0, Inner1, Inner1, ArbitraryImpl<U>>,
        tuple_4<Ptr<W>, Ptr<W>, Ptr<W>, Ptr<U>>,
    >
where
    Ptr<Inner0>: PrintValueI32<W>,
    Ptr<Inner1>: PrintValueI32<W>,
    Ptr<ArbitraryImpl<U>>: PrintValueI32<U>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImpl4<T, N, Inner0, Inner1, Inner1, ArbitraryImpl<U>, V>,
            tuple_4<Inner0, Inner1, Inner1, ArbitraryImpl<U>>,
            tuple_4<Ptr<W>, Ptr<W>, Ptr<W>, Ptr<U>>,
        >::call_with_4_args::<M, K>(self, is, is_2, is_3, is_4)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosureSimd128_2 as CallWithIsAndIs_2: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>) = Self::call_with_2_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosureStringPair_2 as CallWithIsAndIs_2: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>) = Self::call_with_2_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosure<AggregateOfImplI32Set, TupleI32SetAssociativeContainerOfImpl, TupleI32List> as CallWithIsAndIs_2: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>) = Self::call_with_2_args);

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy> CallWithIsAndIs_2
    for AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImpl<
            T,
            N,
            SequenceContainerOfImpl<U, V, W, X, Y>,
            SequenceContainerOfImpl<U, V, W, X, Y>,
            Z,
            TupleSequenceContainerOfImpl<SequenceContainerOfImpl<U, V, W, X, Y>>,
        >,
        TupleSequenceContainerOfImpl<SequenceContainerOfImpl<U, V, W, X, Y>>,
        tuple_2<Ptr<W>, Ptr<W>>,
    >
where
    Ptr<SequenceContainerOfImpl<U, V, W, X, Y>>: PrintValue<W, (), (), (), (), 0, 0>,
{
    #[inline(always)]
    unsafe fn call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>) {
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImpl<
                T,
                N,
                SequenceContainerOfImpl<U, V, W, X, Y>,
                SequenceContainerOfImpl<U, V, W, X, Y>,
                Z,
                TupleSequenceContainerOfImpl<SequenceContainerOfImpl<U, V, W, X, Y>>,
            >,
            TupleSequenceContainerOfImpl<SequenceContainerOfImpl<U, V, W, X, Y>>,
            tuple_2<Ptr<W>, Ptr<W>>,
        >::call_with_2_args(self, is, is_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainArray_2 as CallWithIsAnd2Is: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>) = Self::call_with_3_args::<0>);

#[cfg(feature = "unittests")]
impl<T: Copy> CallWithIsAnd2Is
    for AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImpl3<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >,
        tuple<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>,
        tuple<Ptr<ASTNode>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
    >
{
    #[inline(always)]
    unsafe fn call(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImpl3<
                tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                { RequireCustomCorpusType::No as i32 },
                InGrammarImpl,
                Domain<Flags<i32, i32, i32>>,
                Domain<vector<T, allocator<T>>>,
                ASTNode,
            >,
            tuple<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>,
            tuple<Ptr<ASTNode>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
        >::call_with_3_args::<64>(self, is, is_2, is_3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosureSyntheticModuleKind_2 as CallWithIsAnd2Is: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>) = Self::call_with_3_args::<0>);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainDomain_2 as CallWithIsAnd3Is<0, 0>: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = Self::call_with_4_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosure<AggregateOfImplU8SequenceContainerOfImplBool, TupleI32ArbitraryImplBool, TupleI32I32> as CallWithIsAnd3Is<0, 0>: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = Self::call_with_4_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosure<AggregateOfImplU8SequenceContainerOfImplI32, TupleI32ArbitraryImplI32, TupleI32I32_2> as CallWithIsAnd2Is: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>) = Self::call_with_3_args_i32);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosure<AggregateOfImplI32InRangeImplSimd128, TupleSimd128AggregateOfImpl, TupleCopyableAnyTuple> as CallWithIsAnd3Is<0, 0>: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = Self::call_with_4_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosure<AggregateOfImplI32Vector, TupleI32VectorSequenceContainerOfImpl, TupleI32Vector> as CallWithIsAndIs_2: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>) = Self::call_with_2_args_usize);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosureConstructorOfClosure_2 as CallWithIsAndIs_2: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>) = Self::call_with_2_args_usize);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosure<AggregateOfImplSubType, TupleSubTypeSequenceContainerOfImpl, TupleTuple_2> as CallWithIsAndIs_2: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>) = Self::call_with_2_args_usize);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosure<AggregateOfImplI32InRangeImplWasmOpcode, TupleWasmOpcodeElementOfImplBool, TupleElementOfImplCorpusTypeCopyableAnyTuple> as CallWithIsAnd3Is<0, 0>: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = Self::call_with_4_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosureFloat32_2 as CallWithIsAnd2Is: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>) = Self::call_with_3_args_wasm_opcode);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcode_2 as CallWithIsAndIs_2: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>) = Self::call_with_2_args_wasm_opcode);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeElementOfImpl_2 as CallWithIsAnd3Is<0, 0>: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = Self::call_with_4_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosureDriverActionKind_2 as CallWithIsAndIs_2: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>) = Self::call_with_2_args_usize_2);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosureU8_2 as CallWithIsAndIs_2: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>) = Self::call_with_2_args_usize_2);
#[cfg(feature = "unittests")]
rt::forward!(AggregatePrinterPrintFormattedAggregateValueClosureOpKind_2 as CallWithIsAnd2Is: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>) = Self::call_with_3_args_then_export_spec);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter<T> {
    pub inner: Ptr<T>,
}

#[cfg(feature = "unittests")]
pub type VariantPrinterValue = VariantPrinter<tuple<Domain<Value>, MapImplValueVector, MapImplStringMap>>;

#[cfg(feature = "unittests")]
pub type VariantPrinterI32 = VariantPrinter<TupleElementOfImplArbitraryImpl<ElementOfImpl<i32>, ArbitraryImpl<i32>>>;

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> VariantPrinter<T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_corpus_value_variant<U: Copy, V: Copy, const N: usize>(
        &self,
        v: Ptr<variant<U, V>>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) where
        SwitchClosure<N, VariantPrinterPrintCorpusValueClosure<T, variant<U, V>>>:
            ApplyIndex<Ptr<Option<unsafe fn(*mut VariantPrinterPrintCorpusValueClosure<T, variant<U, V>>)>>, N>,
        variant<U, V>: Index,
    {
        // The source code version will work as long as the types are unambiguous.
        // Printing the whole variant type to call the explicit constructor might be
        // an issue.
        switch::<N, _>(
            <variant<U, V> as Index>::index(&v),
            VariantPrinterPrintCorpusValueClosure::<T, variant<U, V>> {
                this_: self.p(),
                v,
                out: out.p(),
                mode: mode.p(),
            },
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_corpus_value_tuple<U: Copy, V: Copy, const N: usize>(
        &self,
        v: Ptr<variant_2<8, __copy_assignment<U, V>>>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) where
        SwitchClosure<N, VariantPrinterPrintCorpusValueClosure<T, variant_2<8, __copy_assignment<U, V>>>>: ApplyIndex<
                Ptr<
                    Option<
                        unsafe fn(*mut VariantPrinterPrintCorpusValueClosure<T, variant_2<8, __copy_assignment<U, V>>>),
                    >,
                >,
                N,
            >,
        variant_2<8, __copy_assignment<U, V>>: serialization_helpers::Index,
    {
        // The source code version will work as long as the types are unambiguous.
        // Printing the whole variant type to call the explicit constructor might be
        // an issue.
        switch::<N, _>(
            <variant_2<8, __copy_assignment<U, V>> as serialization_helpers::Index>::index(&v),
            VariantPrinterPrintCorpusValueClosure::<T, variant_2<8, __copy_assignment<U, V>>> {
                this_: self.p(),
                v,
                out: out.p(),
                mode: mode.p(),
            },
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_corpus_value<U: Copy, V: Copy, W: Copy>(
        &self,
        v: Ptr<variant_3<__traits_2<U, V>, W>>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) where
        SwitchClosure<2, VariantPrinterPrintCorpusValueClosure<T, variant_3<__traits_2<U, V>, W>>>:
            CallWithUsize<unsafe fn(*mut VariantPrinterPrintCorpusValueClosure<T, variant_3<__traits_2<U, V>, W>>)>,
    {
        // The source code version will work as long as the types are unambiguous.
        // Printing the whole variant type to call the explicit constructor might be
        // an issue.
        switch::<2, _>(
            v.index(),
            VariantPrinterPrintCorpusValueClosure::<T, variant_3<__traits_2<U, V>, W>> {
                this_: self.p(),
                v,
                out: out.p(),
                mode: mode.p(),
            },
        );
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinterPrintCorpusValueClosure<T, U> {
    pub this_: Ptr<VariantPrinter<T>>,
    pub v: Ptr<U>,
    pub out: Ptr<FormatRawSink>,
    pub mode: Ptr<PrintMode>,
}

#[cfg(feature = "unittests")]
impl VariantPrinterPrintCorpusValueClosure<TupleValueDomainDomain, VariantCopyableAny> {
    #[inline]
    pub unsafe fn call_usize<const N: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<TupleValueDomainDomain>: GetBool<Domain<Value>, N>,
        AccessBase: GetAlt<CopyAssignmentCopyableAny, N, CopyableAny, Ptr<__impl<CopyAssignmentCopyableAny>>, ()>,
    {
        print_value_domain(
            <Ptr<TupleValueDomainDomain> as GetBool<Domain<Value>, N>>::get(self.this_.inner),
            get::<N, _, CopyableAny, ()>(self.v),
            *self.out,
            *self.mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy>
    VariantPrinterPrintCorpusValueClosure<tuple<Inner0, Inner1, Inner2>, T>
{
    #[inline]
    pub unsafe fn call_usize_3<U: Copy>(&self, i: integral_constant<usize>)
    where
        Ptr<Inner0>: PrintValue<U, (), (), (), (), 0, 0>,
        Ptr<T>: GenericGet<U, 0, Ptr<T>, ()>,
    {
        <Ptr<Inner0> as PrintValue<U, (), (), (), (), 0, 0>>::print_value(
            get_copy_0_tuple_2(self.this_.inner),
            get::<0, _, U, ()>(self.v),
            *self.out,
            *self.mode,
        );
    }

    #[inline]
    pub unsafe fn call_usize_4<U: Copy, V: Copy>(&self, i: integral_constant<usize>)
    where
        Ptr<Inner1>: PrintValue<TupleList<list<U, allocator<U>>>, (), (), (), (), 0, 0>,
        Ptr<T>: GenericGet<TupleList<list<U, allocator<U>>>, 1, Ptr<T>, V>,
    {
        <Ptr<Inner1> as PrintValue<TupleList<list<U, allocator<U>>>, (), (), (), (), 0, 0>>::print_value(
            get_copy_1_tuple_2(self.this_.inner),
            get::<1, _, TupleList<list<U, allocator<U>>>, V>(self.v),
            *self.out,
            *self.mode,
        );
    }

    #[inline]
    pub unsafe fn call_usize_2<U: Copy, const N: usize, V: Copy>(&self, i: integral_constant<usize>)
    where
        Ptr<Inner2>: PrintValue<U, (), (), (), (), 0, 0>,
        Ptr<T>: GenericGet<U, 2, Ptr<T>, V>,
    {
        <Ptr<Inner2> as PrintValue<U, (), (), (), (), 0, 0>>::print_value(
            get_copy_2_3::<_, _, _, N>(self.this_.inner),
            get::<2, _, U, V>(self.v),
            *self.out,
            *self.mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, T_2: Copy> VariantPrinterPrintCorpusValueClosure<T, T_2> {
    #[inline]
    pub unsafe fn call<Inner0: Copy, Inner1: Copy, U: Copy, V: Copy, const N: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<U>: PrintValue<V, (), (), (), (), 0, 0>,
        Ptr<T>: GetNumType<U, N, Inner0, Inner1>,
        Ptr<T_2>: GenericGet<V, N, Ptr<T_2>, ()>,
    {
        <Ptr<U> as PrintValue<V, (), (), (), (), 0, 0>>::print_value(
            <Ptr<T> as GetNumType<U, N, Inner0, Inner1>>::get(self.this_.inner),
            get::<N, _, V, ()>(self.v),
            *self.out,
            *self.mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy> VariantPrinterPrintCorpusValueClosure<T, variant_3<__traits_2<U, V>, W>> {
    #[inline]
    pub unsafe fn call_usize<Inner0: Copy, Inner1: Copy, X: Copy, Y: Copy, const N: usize, Z: Copy>(
        &self,
        i: integral_constant<usize>,
    ) where
        Ptr<X>: PrintValueI32<Y>,
        Ptr<T>: one_of_impl::Get<X, N, Inner0, Inner1>,
        AccessBase: GetAlt<
                __copy_assignment_2<__traits_2<U, V>, W>,
                N,
                Y,
                Ptr<__impl<__copy_assignment_2<__traits_2<U, V>, W>>>,
                Z,
            >,
    {
        <Ptr<X> as PrintValueI32<Y>>::print_value(
            <Ptr<T> as one_of_impl::Get<X, N, Inner0, Inner1>>::get(self.this_.inner),
            *get::<N, _, Y, Z>(self.v),
            *self.out,
            *self.mode,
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
                optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
        >,
        variant<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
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
    pub unsafe fn call_usize_2(&self, i: integral_constant<usize>)
    where
        Ptr<ElementOfImpl<vector<T, allocator<T>>>>: PrintValueI32<ElementOfImplCorpusType>,
    {
        <Ptr<ElementOfImpl<vector<T, allocator<T>>>> as PrintValueI32<ElementOfImplCorpusType>>::print_value(
            get_copy_0_3(self.this_.inner),
            *get::<0, _, ElementOfImplCorpusType, ()>(self.v),
            *self.out,
            *self.mode,
        );
    }

    #[inline]
    pub unsafe fn call_usize_3(&self, i: integral_constant<usize>)
    where
        Ptr<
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
        >: PrintValue<list<TupleI8Variant, allocator<TupleI8Variant>>, (), (), (), (), 0, 0>,
    {
        <Ptr<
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
        > as PrintValue<list<TupleI8Variant, allocator<TupleI8Variant>>, (), (), (), (), 0, 0>>::print_value(
            get_copy_1_3(self.this_.inner),
            get::<
                1,
                _,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                Ptr<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                >,
            >(self.v),
            *self.out,
            *self.mode,
        );
    }

    #[inline]
    pub unsafe fn call_usize<U: Copy, V: Copy, W: Copy, X: Copy, const N: usize, const M: usize, Y: Copy>(
        &self,
        i: integral_constant<usize>,
    ) where
        Ptr<SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>>: PrintValue<V, (), (), (), (), 0, 0>,
        AccessBase: GetAlt<
                __copy_assignment<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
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
                M,
                V,
                Ptr<
                    __impl<
                        __copy_assignment<
                            __traits<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits<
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
                    >,
                >,
                Y,
            >,
    {
        <Ptr<SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>> as PrintValue<V, (), (), (), (), 0, 0>>::print_value(get_copy_2::<M, _, _, _, _, SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>, N>(self.this_.inner), get::<M, _, V, Y>(self.v), *self.out, *self.mode);
    }
}

#[cfg(feature = "unittests")]
pub type VariantPrinterPrintCorpusValueClosureI8 = VariantPrinterPrintCorpusValueClosure<
    TupleI8InRangeImpl,
    variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>,
>;

#[cfg(feature = "unittests")]
pub type VariantPrinterPrintCorpusValueClosureFunctionType = VariantPrinterPrintCorpusValueClosure<
    tuple<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>,
    VariantElementOfImplCorpusType,
>;

#[cfg(feature = "unittests")]
pub type VariantPrinterPrintCorpusValueClosureI32 = VariantPrinterPrintCorpusValueClosure<
    TupleElementOfImplArbitraryImpl<ElementOfImpl<i32>, ArbitraryImpl<i32>>,
    variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
>;

#[cfg(feature = "unittests")]
pub type VariantPrinterPrintCorpusValueClosureFlag = VariantPrinterPrintCorpusValueClosure<
    TupleFlagBitFlagCombinationOfImpl,
    variant_3<__traits_2<Flag, Flag>, UnionFlag>,
>;

#[cfg(feature = "unittests")]
pub type VariantPrinterPrintCorpusValueClosureGenericKind = VariantPrinterPrintCorpusValueClosure<
    TupleElementOfImplU32<ElementOfImplGenericKind>,
    variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

#[cfg(feature = "unittests")]
pub type VariantPrinterPrintCorpusValueClosureU32 = VariantPrinterPrintCorpusValueClosure<
    TupleElementOfImplU32<ElementOfImpl<u32>>,
    variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

#[cfg(feature = "unittests")]
pub type VariantPrinterPrintCorpusValueClosureValue = VariantPrinterPrintCorpusValueClosure<
    tuple<Domain<Value>, MapImplValueVector, MapImplStringMap>,
    variant<TraitsString, CopyConstructorStringTuple>,
>;

#[cfg(feature = "unittests")]
impl<const N: usize> Call_48<(), (), (), (), N, 0, ()>
    for VariantPrinterPrintCorpusValueClosure<TupleValueDomainDomain, VariantCopyableAny>
where
    Ptr<TupleValueDomainDomain>: GetBool<Domain<Value>, N>,
    AccessBase: GetAlt<CopyAssignmentCopyableAny, N, CopyableAny, Ptr<__impl<CopyAssignmentCopyableAny>>, ()>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        VariantPrinterPrintCorpusValueClosure::<TupleValueDomainDomain, VariantCopyableAny>::call_usize::<N>(self, i)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, const N: usize, Z: Copy, T2: Copy>
    Call_30<X, Y, N, Z, T2, ()>
    for VariantPrinterPrintCorpusValueClosure<
        T,
        variant_2<8, __copy_assignment<__traits_2<U, V>, __copy_constructor_2<__traits_2<U, V>, W>>>,
    >
where
    Ptr<X>: PrintValue<Y, (), (), (), (), 0, 0>,
    Ptr<T>: GetNumType<X, N, Z, T2>,
    __variant: GetAltVariant<
            variant_2<8, __copy_assignment<__traits_2<U, V>, __copy_constructor_2<__traits_2<U, V>, W>>>,
            N,
            Y,
            Ptr<variant_2<8, __copy_assignment<__traits_2<U, V>, __copy_constructor_2<__traits_2<U, V>, W>>>>,
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        VariantPrinterPrintCorpusValueClosure::<
            T,
            variant_2<8, __copy_assignment<__traits_2<U, V>, __copy_constructor_2<__traits_2<U, V>, W>>>,
        >::call::<Z, T2, X, Y, N>(self, i)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> Call_30<(), (), N, (), (), ()>
    for VariantPrinterPrintCorpusValueClosure<TupleRecursionGroup, VariantVariant>
where
    Ptr<TupleRecursionGroup>: GetNumType<AggregateOfImplSubType, N, AggregateOfImplSubType, AggregateOfImplSubType>,
    AccessBase: GetAlt<CopyAssignmentVariant, N, TupleVariant, Ptr<__impl<CopyAssignmentVariant>>, ()>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        VariantPrinterPrintCorpusValueClosure::<TupleRecursionGroup, VariantVariant>::call::<
            AggregateOfImplSubType,
            AggregateOfImplSubType,
            AggregateOfImplSubType,
            TupleVariant,
            N,
        >(self, i)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, const N: usize, Inner0: Copy, Inner1: Copy, Z: Copy>
    Call_30<X, Y, N, Inner0, Inner1, Z> for VariantPrinterPrintCorpusValueClosure<T, variant_3<__traits_2<U, V>, W>>
where
    Ptr<X>: PrintValueI32<Y>,
    Ptr<T>: one_of_impl::Get<X, N, Inner0, Inner1>,
    AccessBase: GetAlt<__copy_assignment_2<__traits_2<U, V>, W>, N, Y, Ptr<__impl<__copy_assignment_2<__traits_2<U, V>, W>>>, Z>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        VariantPrinterPrintCorpusValueClosure::<T, variant_3<__traits_2<U, V>, W>>::call_usize::<
            Inner0,
            Inner1,
            X,
            Y,
            N,
            Z,
        >(self, i)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const N: usize, const M: usize, Y: Copy> Call_48<U, V, W, X, N, M, Y>
    for VariantPrinterPrintCorpusValueClosure<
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
                optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
        >,
        variant<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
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
where
    Ptr<SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>>: PrintValue<V, (), (), (), (), 0, 0>,
    AccessBase: GetAlt<
            __copy_assignment<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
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
            M,
            V,
            Ptr<
                __impl<
                    __copy_assignment<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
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
                >,
            >,
            Y,
        >,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        VariantPrinterPrintCorpusValueClosure::<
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
                    optional<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
            >,
            variant<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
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
        >::call_usize::<U, V, W, X, N, M, Y>(self, i)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerPrinter<Domain, Inner> {
    pub inner_domain: Ptr<Inner>,
    pub _of: PhantomData<Domain>,
}

#[cfg(feature = "unittests")]
pub type ContainerPrinterI32 =
    ContainerPrinter<AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>, InRangeImpl<i32>>;

#[cfg(not(feature = "libv8.so"))]
impl<Domain: Copy, Inner: Copy> ContainerPrinter<Domain, Inner> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_corpus_value<T: Copy>(
        &self,
        val: Ptr<list<T, allocator<T>>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) where
        Ptr<Inner>: PrintValue<T, (), (), (), (), 0, 0>,
    {
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"{".p())));
        let mut first = true;
        let begin = val.begin();
        let end = val.end();
        while ne_list_const_iterator(begin, end) {
            let v = begin.deref();
            if !first {
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
            }
            first = false;
            <Ptr<Inner> as PrintValue<T, (), (), (), (), 0, 0>>::print_value(self.inner_domain, v, out, mode);
            begin.inc();
        }
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_corpus_value_list<T: Copy>(
        &self,
        val: Ptr<list<T, allocator<T>>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) where
        Ptr<Inner>: PrintValueI32<T>,
    {
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"{".p())));
        let mut first = true;
        let begin = val.begin();
        let end = val.end();
        while ne_list_const_iterator(begin, end) {
            let v = begin.deref();
            if !first {
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
            }
            first = false;
            <Ptr<Inner> as PrintValueI32<T>>::print_value(self.inner_domain, *v, out, mode);
            begin.inc();
        }
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner: Copy>
    ContainerPrinter<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            Inner,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional<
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
    #[inline]
    pub unsafe fn print_corpus_value_vector(
        &self,
        val: Ptr<vector<T, allocator<T>>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) where
        Ptr<Inner>: PrintValueI32<T>,
    {
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"{".p())));
        let mut first = true;
        for v in rt::each(val.begin().__i, val.end().__i) {
            if !first {
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
            }
            first = false;
            <Ptr<Inner> as PrintValueI32<T>>::print_value(self.inner_domain, *v, out, mode);
        }
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Domain: Copy, Inner: Copy> PrintCorpusValueWithVal<list<T, allocator<T>>>
    for ContainerPrinter<Domain, Inner>
where
    Ptr<Inner>: PrintValue<T, (), (), (), (), 0, 0>,
{
    #[inline(always)]
    unsafe fn print_corpus_value(&self, val: Ptr<list<T, allocator<T>>>, out: FormatRawSink, mode: PrintMode) {
        ContainerPrinter::<Domain, Inner>::print_corpus_value::<T>(self, val, out, mode)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner: Copy> PrintCorpusValueWithVal<vector<T, allocator<T>>>
    for ContainerPrinter<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            Inner,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional<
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
    Ptr<Inner>: PrintValueI32<T>,
{
    #[inline(always)]
    unsafe fn print_corpus_value(&self, val: Ptr<vector<T, allocator<T>>>, out: FormatRawSink, mode: PrintMode) {
        ContainerPrinter::<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                Inner,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            Inner,
        >::print_corpus_value_vector(self, val, out, mode)
    }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn consume_file_and_line_number(v: Ptr<string_view>) {
    // We're essentially matching the regexp "[^:]\:\d+ ", but manually since we
    // don't want to introduce a dependency on RE2.
    let mut pos: usize = 0;
    while pos < v.size() {
        pos = v.find_i8(b':' as i8, pos);
        if pos == usize::MAX {
            return;
        }
        // Skip the colon.
        pos += 1;
        if pos >= v.size() || isdigit(*v.index(pos) as i32) == 0 {
            // Colon not followed by a digit. Skip any subsequent colons and continue.
            while pos < v.size() && *v.index(pos) as u8 == b':' {
                pos += 1;
            }
            continue;
        }
        // Skip the digits.
        pos += 1;
        while pos < v.size() && isdigit(*v.index(pos) as i32) != 0 {
            pos += 1;
        }
        if pos >= v.size() || *v.index(pos) as u8 != b' ' {
            continue;
        }
        // Skip the space.
        pos += 1;
        v.remove_prefix(pos);
        return;
    }
}

pub unsafe fn get_function_name<F: Copy>(ret: Ptr<string>, f: Ptr<F>, default_name: string_view) {
    *ret.m() = string::with_string_view(default_name, rt::zeroed!(allocator<i8>));
}

#[cfg(feature = "unittests")]
pub unsafe fn get_function_name_fn<T: Copy, U: Copy>(
    ret: Ptr<string>,
    f: Option<unsafe fn(*mut T, *const U)>,
    default_name: string_view,
) {
    {
        rt::local!(buffer, [i8; 1024]);
        if symbolize(
            Ptr::new(rt::fn_address(f) as *mut rt::c_void).raw(),
            buffer.raw() as *mut i8,
            rt::len(buffer) as i32,
        ) {
            let mut v = string_view::from_value(buffer.cast());
            consume_suffix(v.p(), string_view::of(c"()"));
            consume_file_and_line_number(v.p());
            consume_unnecessary_namespace_prefix(v.p());
            *ret.m() = string::with_string_view(v, rt::zeroed!(allocator<i8>));
            return;
        }
    }
    *ret.m() = string::with_string_view(default_name, rt::zeroed!(allocator<i8>));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter<Mapper, T> {
    pub mapper: Ptr<Mapper>,
    pub inner: Ptr<T>,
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

#[cfg(not(feature = "libv8.so"))]
impl<Mapper: Copy, T: Copy> MappedPrinter<Mapper, T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_corpus_value<U: Copy, V: Copy, const N: usize>(
        &self,
        corpus_value: Ptr<U>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) where
        MappedPrinterPrintCorpusValueClosure<Mapper, T, U>: ApplyIndex<V, N>,
        AutodetectAggregatePrinter: domain_base::PrintUserValue<V>,
        MappedPrinterPrintCorpusValueClosure_2<Mapper, T, U>: ApplyIndexUpdateMemoryDictionaryClosure<
                N,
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
                0,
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
            >,
    {
        let value = <MappedPrinterPrintCorpusValueClosure<Mapper, T, U> as ApplyIndex<V, N>>::apply_index(
            MappedPrinterPrintCorpusValueClosure::<Mapper, T, U> { this_: self.p(), corpus_value },
        );
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                <AutodetectAggregatePrinter as domain_base::PrintUserValue<V>>::print_user_value(
                    &Ptr::to(&mut autodetect_type_printer_4()),
                    value.p(),
                    out,
                    mode,
                );
            }
            PrintMode::SourceCode => 'switch: {
                if self.map_fn_name.empty() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    <AutodetectAggregatePrinter as domain_base::PrintUserValue<V>>::print_user_value(
                        &Ptr::to(&mut autodetect_type_printer_4()),
                        value.p(),
                        out,
                        mode,
                    );
                    break 'switch;
                }
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: string_view =
                    if self.map_fn_name.empty() { string_view::of(c"<MAPPING_FUNCTION>") } else { self.map_fn_name };
                {
                    rt::temp!(t, string);
                    format_with_arg::<string, _>(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s(".p())), {
                        get_function_name(t.p(), self.mapper, default_name);
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosure_3::<Mapper, T, U> {
                    out: out.p(),
                    this_: self.p(),
                    corpus_value,
                    mode: mode.p(),
                };
                <MappedPrinterPrintCorpusValueClosure_2<Mapper, T, U> as ApplyIndexUpdateMemoryDictionaryClosure<
                    N,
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
                    0,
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
                >>::apply_index(MappedPrinterPrintCorpusValueClosure_2::<Mapper, T, U> {
                    print_one: print_one.p(),
                });
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinterPrintCorpusValueClosure<Mapper, T, U> {
    pub this_: Ptr<MappedPrinter<Mapper, T>>,
    pub corpus_value: Ptr<U>,
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    MappedPrinterPrintCorpusValueClosure<ArbitraryBytesClosure<T>, TupleInRangeImpl<InRangeImpl<i8>>, TupleI8>
{
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> T
    where
        ArbitraryBytesClosure<T>: map_impl::Call<T>,
    {
        <ArbitraryBytesClosure<T> as map_impl::Call<T>>::call(
            &self.this_.mapper,
            get_copy_in_range_impl(self.this_.inner).get_value(*get_copy_i8_tuple(self.corpus_value)),
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    MappedPrinterPrintCorpusValueClosure<ArbitraryBytesClosure<T>, TupleOneOfImpl<OneOfImplI8>, TupleI8Variant>
{
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> T
    where
        ArbitraryBytesClosure<T>: map_impl::Call<T>,
    {
        <ArbitraryBytesClosure<T> as map_impl::Call<T>>::call(
            &self.this_.mapper,
            get_copy_one_of_impl(self.this_.inner).get_value(get_copy_variant(self.corpus_value)),
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy>
    MappedPrinterPrintCorpusValueClosure<Option<unsafe fn(*mut Value, *const T)>, U, TupleList<list<V, allocator<V>>>>
{
    #[inline]
    pub unsafe fn call<Inner0: Copy, W: Copy>(&self, ret: Ptr<Value>, i: integral_constant<usize>)
    where
        T: rt::Destroy,
        Ptr<U>: GetI32<Inner0>,
        ContainerOfImplBase<Inner0, T, W, list<V, allocator<V>>>: GetValue<T, list<V, allocator<V>>>,
    {
        let a = rt::known(*self.this_.mapper);
        rt::object!(T, t => <ContainerOfImplBase<Inner0, T, W, list<V, allocator<V>>> as GetValue<T, list<V, allocator<V>>>>::get_value(&<Ptr<U> as GetI32<Inner0>>::get(self.this_.inner).cast::<ContainerOfImplBase<Inner0, T, W, list<V, allocator<V>>>>(), t, get_copy_list_tuple(self.corpus_value)));
        a(ret.raw(), t.raw());
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinterPrintCorpusValueClosure_3<Mapper, T, U> {
    pub out: Ptr<FormatRawSink>,
    pub this_: Ptr<MappedPrinter<Mapper, T>>,
    pub corpus_value: Ptr<U>,
    pub mode: Ptr<PrintMode>,
}

#[cfg(feature = "unittests")]
impl<Mapper: Copy, T: Copy, CorpusT: Copy> MappedPrinterPrintCorpusValueClosure_3<Mapper, T, CorpusT> {
    #[inline]
    pub unsafe fn call_usize_2<Inner0: Copy, U: Copy>(&self, i: integral_constant<usize>)
    where
        Ptr<Inner0>: PrintValueI32<U>,
        Ptr<T>: serialization_helpers::Get<Inner0>,
        Ptr<CorpusT>: fast_hash::Get<U, U>,
    {
        if i.to_value_type::<0>() != 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        <Ptr<Inner0> as PrintValueI32<U>>::print_value(
            <Ptr<T> as serialization_helpers::Get<Inner0>>::get(self.this_.inner),
            *<Ptr<CorpusT> as fast_hash::Get<U, U>>::get(self.corpus_value),
            *self.out,
            *self.mode,
        );
    }

    #[inline]
    pub unsafe fn call_usize<Inner0: Copy, U: Copy, V: Copy, const N: usize, const M: usize>(
        &self,
        i: integral_constant<usize>,
    ) where
        Ptr<Inner0>: PrintValue<U, V, V, V, V, N, M>,
        Ptr<T>: GetI32<Inner0>,
        Ptr<CorpusT>: fast_hash::Get<U, U>,
    {
        if i.to_value_type::<0>() != 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        <Ptr<Inner0> as PrintValue<U, V, V, V, V, N, M>>::print_value(
            <Ptr<T> as GetI32<Inner0>>::get(self.this_.inner),
            <Ptr<CorpusT> as fast_hash::Get<U, U>>::get(self.corpus_value),
            *self.out,
            *self.mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl MappedPrinterPrintCorpusValueClosureWasmOpcode_2 {
    #[inline]
    pub unsafe fn call<const N: usize, T: Copy, U: Copy, const M: usize, const K: usize>(
        &self,
        i: integral_constant<usize>,
    ) where
        Ptr<T>: PrintValueI32<U>,
    {
        if i.to_value_type::<N>() != 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        <Ptr<T> as PrintValueI32<U>>::print_value(
            get_copy::<N, _, _, _, T, M>(self.this_.inner),
            *get_copy::<N, _, _, _, U, K>(self.corpus_value),
            *self.out,
            *self.mode,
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
    pub unsafe fn call(&self, i: integral_constant<usize>)
    where
        Ptr<Inner1>: PrintValueI32<V>,
    {
        if i.to_value_type::<1>() != 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        <Ptr<Inner1> as PrintValueI32<V>>::print_value(
            get_copy_1_tuple_2(self.this_.inner),
            *get_copy_1_tuple(self.corpus_value),
            *self.out,
            *self.mode,
        );
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinterPrintCorpusValueClosure_2<Mapper, T, U> {
    pub print_one: Ptr<MappedPrinterPrintCorpusValueClosure_3<Mapper, T, U>>,
}

#[cfg(feature = "unittests")]
impl<Mapper: Copy, T: Copy, CorpusT: Copy> MappedPrinterPrintCorpusValueClosure_2<Mapper, T, CorpusT> {
    #[inline]
    pub unsafe fn call_with_arg_usize<Inner0: Copy, U: Copy>(&self, is: integral_constant<usize>)
    where
        Ptr<Inner0>: PrintValueI32<U>,
        Ptr<T>: serialization_helpers::Get<Inner0>,
        Ptr<CorpusT>: fast_hash::Get<U, U>,
    {
        self.print_one.call_usize_2::<Inner0, U>(is);
    }

    #[inline]
    pub unsafe fn call_with_arg<Inner0: Copy, U: Copy, V: Copy, const N: usize, const M: usize>(
        &self,
        is: integral_constant<usize>,
    ) where
        Ptr<Inner0>: PrintValue<U, V, V, V, V, N, M>,
        Ptr<T>: GetI32<Inner0>,
        Ptr<CorpusT>: fast_hash::Get<U, U>,
    {
        self.print_one.call_usize::<Inner0, U, V, N, M>(is);
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MappedPrinter<ArbitraryJsonPrimitiveClosure<bool>, TupleBoolArbitraryImpl> as PrintCorpusValue<TupleBool>: print_corpus_value(&self, corpus_value: Ptr<TupleBool>, out: FormatRawSink, mode: PrintMode) = Self::print_corpus_value_bool);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinter<ArbitraryJsonPrimitiveClosure<f64>, TupleF64ArbitraryImpl> as PrintCorpusValue<TupleF64>: print_corpus_value(&self, corpus_value: Ptr<TupleF64>, out: FormatRawSink, mode: PrintMode) = Self::print_corpus_value_f64);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinter<ArbitraryJsonPrimitiveClosure<string>, TupleStringArbitraryImplString> as PrintCorpusValue<TupleStringBasicStringI8>: print_corpus_value(&self, corpus_value: Ptr<TupleStringBasicStringI8>, out: FormatRawSink, mode: PrintMode) = Self::print_corpus_value_string);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinter<ArbitraryFlagsClosure_2, TupleOneOfImpl<OneOfImplFlag>> as PrintCorpusValue<TupleFlagVariant>: print_corpus_value(&self, corpus_value: Ptr<TupleFlagVariant>, out: FormatRawSink, mode: PrintMode) = Self::print_corpus_value_flag);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinterArbitraryBytesClosure_2 as PrintCorpusValue<TupleI8>: print_corpus_value(&self, corpus_value: Ptr<TupleI8>, out: FormatRawSink, mode: PrintMode) = Self::print_corpus_value_i8_tuple);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinterArbitraryBytesClosure as PrintCorpusValue<TupleI8>: print_corpus_value(&self, corpus_value: Ptr<TupleI8>, out: FormatRawSink, mode: PrintMode) = Self::print_corpus_value_i8_tuple);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinter<ArbitraryBytesClosure<u16>, TupleOneOfImpl<OneOfImplI8>> as PrintCorpusValue<TupleI8Variant>: print_corpus_value(&self, corpus_value: Ptr<TupleI8Variant>, out: FormatRawSink, mode: PrintMode) = Self::print_corpus_value_i8_variant);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinter<ArbitraryBytesClosure<u8>, TupleOneOfImpl<OneOfImplI8>> as PrintCorpusValue<TupleI8Variant>: print_corpus_value(&self, corpus_value: Ptr<TupleI8Variant>, out: FormatRawSink, mode: PrintMode) = Self::print_corpus_value_i8_variant);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinter<ArbitraryFloat32Closure, TupleU32ArbitraryImpl> as PrintCorpusValueU32<tuple_1_4>: print_corpus_value(&self, corpus_value: Ptr<tuple_1_4>, out: FormatRawSink, mode: PrintMode) = Self::print_corpus_value_u32);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinter<ArbitraryBinopStructureClosure, TupleInRangeImpl<InRangeImpl<i32>>> as PrintCorpusValue<tuple_1_2>: print_corpus_value(&self, corpus_value: Ptr<tuple_1_2>, out: FormatRawSink, mode: PrintMode) = Self::print_corpus_value_i32_tuple);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinter<ArbitrarySimdClosure, TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>> as PrintCorpusValueU32<TupleArray<array<i32, 4>>>: print_corpus_value(&self, corpus_value: Ptr<TupleArray<array<i32, 4>>>, out: FormatRawSink, mode: PrintMode) = Self::print_corpus_value_i32_array);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinterExtMulPairwiseTreeClosure as PrintCorpusValueElementOfImplCorpusType<tuple_13<ElementOfImplCorpusType, u8, bool>>: print_corpus_value(&self, corpus_value: Ptr<tuple_13<ElementOfImplCorpusType, u8, bool>>, out: FormatRawSink, mode: PrintMode) = Self::print_corpus_value::<tuple_13<ElementOfImplCorpusType, u8, bool>, FuzzExtMulPairwiseTree, 13>);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinter<ConstructorOfClosureFuzzBinopOp, TupleI32InRangeImpl> as PrintCorpusValueElementOfImplCorpusType<tuple<i32, i32, tuple_1_2>>: print_corpus_value(&self, corpus_value: Ptr<tuple<i32, i32, tuple_1_2>>, out: FormatRawSink, mode: PrintMode) = Self::print_corpus_value::<tuple<i32, i32, tuple_1_2>, FuzzBinopOp, 3>);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinter<ConstructorOfClosureValType<AggregateOfImpl_2>, TupleAggregateOfImpl<AggregateOfImpl_2>> as PrintCorpusValue<TupleTuple<tuple_1_3>>: print_corpus_value(&self, corpus_value: Ptr<TupleTuple<tuple_1_3>>, out: FormatRawSink, mode: PrintMode) = Self::print_corpus_value_element_of_impl_corpus_type_tuple_tuple);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinter<ConstructorOfClosureRefType, TupleGenericKind> as PrintCorpusValueElementOfImplCorpusType<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>: print_corpus_value(&self, corpus_value: Ptr<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>, out: FormatRawSink, mode: PrintMode) = Self::print_corpus_value_element_of_impl_corpus_type_variant);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinterConstructorOfClosure as PrintCorpusValueElementOfImplCorpusType<TupleElementOfImplCorpusTypeVariantList>: print_corpus_value(&self, corpus_value: Ptr<TupleElementOfImplCorpusTypeVariantList>, out: FormatRawSink, mode: PrintMode) = Self::print_corpus_value_tuple);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinter<ConstructorOfClosureValType<VariantOfImplNumType>, TupleNumTypeVariant> as PrintCorpusValue<TupleElementOfImplCorpusTypeVariant>: print_corpus_value(&self, corpus_value: Ptr<TupleElementOfImplCorpusTypeVariant>, out: FormatRawSink, mode: PrintMode) = Self::print_corpus_value_element_of_impl_corpus_type_tuple_variant);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinter<Option<unsafe fn(*mut Value, *const MapValueString)>, TupleStringMap> as PrintCorpusValue<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>: print_corpus_value(&self, corpus_value: Ptr<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>, out: FormatRawSink, mode: PrintMode) = Self::print_corpus_value_string_list);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinterFn as PrintCorpusValue<TupleList<list<CopyableAny, allocator<CopyableAny>>>>: print_corpus_value(&self, corpus_value: Ptr<TupleList<list<CopyableAny, allocator<CopyableAny>>>>, out: FormatRawSink, mode: PrintMode) = Self::print_corpus_value_copyable_any_list);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinter<Option<unsafe fn(*mut string, *const Value)>, TupleValueDomain> as PrintCorpusValue<TupleCopyableAny>: print_corpus_value(&self, corpus_value: Ptr<TupleCopyableAny>, out: FormatRawSink, mode: PrintMode) = Self::print_corpus_value_copyable_any_tuple);

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI8Variant_2 =
    MappedPrinterPrintCorpusValueClosure<ArbitraryBytesClosure<u16>, TupleOneOfImpl<OneOfImplI8>, TupleI8Variant>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI8Variant =
    MappedPrinterPrintCorpusValueClosure<ArbitraryBytesClosure<u8>, TupleOneOfImpl<OneOfImplI8>, TupleI8Variant>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI8_2 =
    MappedPrinterPrintCorpusValueClosure<ArbitraryBytesClosure<u8>, TupleInRangeImpl<InRangeImpl<i8>>, TupleI8>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI8 =
    MappedPrinterPrintCorpusValueClosure<ArbitraryBytesClosure<u16>, TupleInRangeImpl<InRangeImpl<i8>>, TupleI8>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureWasmOpcode = MappedPrinterPrintCorpusValueClosure<
    ExtMulPairwiseTreeClosure,
    tuple_13<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>,
    tuple_13<ElementOfImplCorpusType, u8, bool>,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureString = MappedPrinterPrintCorpusValueClosure<
    Option<unsafe fn(*mut Value, *const MapValueString)>,
    TupleStringMap,
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureElementOfImplCorpusType = MappedPrinterPrintCorpusValueClosure<
    ConstructorOfClosureValType<AggregateOfImpl_2>,
    TupleAggregateOfImpl<AggregateOfImpl_2>,
    TupleTuple<tuple_1_3>,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureCopyableAny = MappedPrinterPrintCorpusValueClosure<
    Option<unsafe fn(*mut Value, *const vector<Value, allocator<Value>>)>,
    TupleVector<SequenceContainerOfImplValue>,
    TupleList<list<CopyableAny, allocator<CopyableAny>>>,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI32 =
    MappedPrinterPrintCorpusValueClosure<ArbitraryBinopStructureClosure, TupleInRangeImpl<InRangeImpl<i32>>, tuple_1_2>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureBool = MappedPrinterPrintCorpusValueClosure<
    ConstructorOfClosure<SubType, VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>,
    tuple<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>,
    TupleElementOfImplCorpusTypeVariantList,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI32InRangeImpl = MappedPrinterPrintCorpusValueClosure<
    ConstructorOfClosureFuzzBinopOp,
    TupleI32InRangeImpl,
    tuple<i32, i32, tuple_1_2>,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI32Array = MappedPrinterPrintCorpusValueClosure<
    ArbitrarySimdClosure,
    TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>,
    TupleArray<array<i32, 4>>,
>;

#[cfg(feature = "unittests")]
rt::forward!(MappedPrinterPrintCorpusValueClosure<ArbitraryJsonPrimitiveClosure<bool>, TupleBoolArbitraryImpl, TupleBool> as Call_19<Value, (), ()>: call(&self, ret: Ptr<Value>, i: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinterPrintCorpusValueClosure<ArbitraryJsonPrimitiveClosure<f64>, TupleF64ArbitraryImpl, TupleF64> as Call_19<Value, (), ()>: call(&self, ret: Ptr<Value>, i: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinterPrintCorpusValueClosure<ArbitraryJsonPrimitiveClosure<string>, TupleStringArbitraryImplString, TupleStringBasicStringI8> as Call_19<Value, (), ()>: call(&self, ret: Ptr<Value>, i: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinterPrintCorpusValueClosure<ArbitraryFlagsClosure_2, TupleOneOfImpl<OneOfImplFlag>, TupleFlagVariant> as Call_8<Flags<i32, i32, i32>>: call(&self, i: integral_constant<usize>) -> Flags<i32, i32, i32> = Self::call);

#[cfg(feature = "unittests")]
impl<T: Copy> Call_8<T>
    for MappedPrinterPrintCorpusValueClosure<ArbitraryBytesClosure<T>, TupleInRangeImpl<InRangeImpl<i8>>, TupleI8>
where
    ArbitraryBytesClosure<T>: map_impl::Call<T>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) -> T {
        MappedPrinterPrintCorpusValueClosure::<ArbitraryBytesClosure<T>, TupleInRangeImpl<InRangeImpl<i8>>, TupleI8>::call(self, i)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Call_8<T>
    for MappedPrinterPrintCorpusValueClosure<ArbitraryBytesClosure<T>, TupleOneOfImpl<OneOfImplI8>, TupleI8Variant>
where
    ArbitraryBytesClosure<T>: map_impl::Call<T>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) -> T {
        MappedPrinterPrintCorpusValueClosure::<ArbitraryBytesClosure<T>, TupleOneOfImpl<OneOfImplI8>, TupleI8Variant>::call(self, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MappedPrinterPrintCorpusValueClosure<ArbitraryFloat32Closure, TupleU32ArbitraryImpl, tuple_1_4> as Call_8<Float32>: call(&self, i: integral_constant<usize>) -> Float32 = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinterPrintCorpusValueClosureI32 as Call_8<bool>: call(&self, i: integral_constant<usize>) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinterPrintCorpusValueClosureI32Array as Call_8<Simd128>: call(&self, i: integral_constant<usize>) -> Simd128 = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinterPrintCorpusValueClosureElementOfImplCorpusType as Call_8<ValType>: call(&self, i: integral_constant<usize>) -> ValType = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinterPrintCorpusValueClosureI32InRangeImpl as CallWith2Values_18<FuzzBinopOp>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) -> FuzzBinopOp = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinterPrintCorpusValueClosure<ConstructorOfClosureRefType, TupleGenericKind, crate::lib::tuple::TupleElementOfImplCorpusTypeVariant> as CallWith2Values_18<RefType>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) -> RefType = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinterPrintCorpusValueClosure<ConstructorOfClosureValType<VariantOfImplNumType>, TupleNumTypeVariant, TupleElementOfImplCorpusTypeVariant> as Call_8<ValType>: call(&self, i: integral_constant<usize>) -> ValType = Self::call);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, Inner0: Copy, W: Copy> Call_19<Value, Inner0, W>
    for MappedPrinterPrintCorpusValueClosure<
        Option<unsafe fn(*mut Value, *const T)>,
        U,
        TupleList<list<V, allocator<V>>>,
    >
where
    T: rt::Destroy,
    Ptr<U>: GetI32<Inner0>,
    ContainerOfImplBase<Inner0, T, W, list<V, allocator<V>>>: GetValue<T, list<V, allocator<V>>>,
{
    #[inline(always)]
    unsafe fn call(&self, ret: Ptr<Value>, i: integral_constant<usize>) {
        MappedPrinterPrintCorpusValueClosure::<
            Option<unsafe fn(*mut Value, *const T)>,
            U,
            TupleList<list<V, allocator<V>>>,
        >::call::<Inner0, W>(self, ret, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MappedPrinterPrintCorpusValueClosure<Option<unsafe fn(*mut string, *const Value)>, TupleValueDomain, TupleCopyableAny> as Call_19<string, (), ()>: call(&self, ret: Ptr<string>, i: integral_constant<usize>) = Self::call);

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
    TupleTuple<tuple_1_3>,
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
    tuple_1_2,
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
    tuple<i32, i32, tuple_1_2>,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI32Array_2 = MappedPrinterPrintCorpusValueClosure_3<
    ArbitrarySimdClosure,
    TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>,
    TupleArray<array<i32, 4>>,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI8_5 =
    MappedPrinterPrintCorpusValueClosure_2<ArbitraryBytesClosure<u8>, TupleInRangeImpl<InRangeImpl<i8>>, TupleI8>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureString_3 = MappedPrinterPrintCorpusValueClosure_2<
    Option<unsafe fn(*mut Value, *const MapValueString)>,
    TupleStringMap,
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI32InRangeImpl_3 = MappedPrinterPrintCorpusValueClosure_2<
    ConstructorOfClosureFuzzBinopOp,
    TupleI32InRangeImpl,
    tuple<i32, i32, tuple_1_2>,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureCopyableAny_3 = MappedPrinterPrintCorpusValueClosure_2<
    Option<unsafe fn(*mut Value, *const vector<Value, allocator<Value>>)>,
    TupleVector<SequenceContainerOfImplValue>,
    TupleList<list<CopyableAny, allocator<CopyableAny>>>,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI32_3 = MappedPrinterPrintCorpusValueClosure_2<
    ArbitraryBinopStructureClosure,
    TupleInRangeImpl<InRangeImpl<i32>>,
    tuple_1_2,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI8Variant_5 =
    MappedPrinterPrintCorpusValueClosure_2<ArbitraryBytesClosure<u8>, TupleOneOfImpl<OneOfImplI8>, TupleI8Variant>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI8_6 =
    MappedPrinterPrintCorpusValueClosure_2<ArbitraryBytesClosure<u16>, TupleInRangeImpl<InRangeImpl<i8>>, TupleI8>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI32Array_3 = MappedPrinterPrintCorpusValueClosure_2<
    ArbitrarySimdClosure,
    TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>,
    TupleArray<array<i32, 4>>,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureElementOfImplCorpusType_3 = MappedPrinterPrintCorpusValueClosure_2<
    ConstructorOfClosureValType<AggregateOfImpl_2>,
    TupleAggregateOfImpl<AggregateOfImpl_2>,
    TupleTuple<tuple_1_3>,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureI8Variant_6 =
    MappedPrinterPrintCorpusValueClosure_2<ArbitraryBytesClosure<u16>, TupleOneOfImpl<OneOfImplI8>, TupleI8Variant>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureBool_3 = MappedPrinterPrintCorpusValueClosure_2<
    ConstructorOfClosure<SubType, VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>,
    tuple<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>,
    TupleElementOfImplCorpusTypeVariantList,
>;

#[cfg(feature = "unittests")]
pub type MappedPrinterPrintCorpusValueClosureWasmOpcode_3 = MappedPrinterPrintCorpusValueClosure_2<
    ExtMulPairwiseTreeClosure,
    tuple_13<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>,
    tuple_13<ElementOfImplCorpusType, u8, bool>,
>;

#[cfg(feature = "unittests")]
rt::forward!(MappedPrinterPrintCorpusValueClosureI32InRangeImpl_3 as CallWithIsAnd2Is_4: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>) = Self::call_with_3_args);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinterPrintCorpusValueClosure_2<ConstructorOfClosureRefType, TupleGenericKind, crate::lib::tuple::TupleElementOfImplCorpusTypeVariant> as CallWithIsAnd2Is_4: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>) = Self::call_with_3_args);
#[cfg(feature = "unittests")]
rt::forward!(MappedPrinterPrintCorpusValueClosureBool_3 as CallWithIsAnd2Is_4: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>) = Self::call_with_3_args);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinterPrintUserValueClosure_2<T, U> {
    pub out: Ptr<FormatRawSink>,
    pub bound: Ptr<U>,
    pub mode: Ptr<PrintMode>,
    pub _of: PhantomData<T>,
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple_4<Ptr<i32>, Ptr<i32>, Ptr<U>, Ptr<V>>>
{
    #[inline]
    pub unsafe fn call_usize_2(&self, i: integral_constant<usize>) {
        if i.to_value_type::<0>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        autodetect_type_printer().print_user_value::<_, Int128>(*get_mut_0_tuple_2(self.bound), *self.out, *self.mode);
    }

    #[inline]
    pub unsafe fn call_usize_3(&self, i: integral_constant<usize>) {
        if i.to_value_type::<1>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        autodetect_type_printer().print_user_value::<_, Int128>(*get_mut_1_tuple_2(self.bound), *self.out, *self.mode);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple_4<Ptr<U>, Ptr<V>, Ptr<W>, Ptr<X>>>
{
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>)
    where
        IntegralPrinter: PrintUserValueI32<W>,
    {
        if i.to_value_type::<2>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        <IntegralPrinter as PrintUserValueI32<W>>::print_user_value(
            &autodetect_type_printer(),
            *get_mut_2_tuple_2(self.bound),
            *self.out,
            *self.mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple_4<Ptr<U>, Ptr<U>, Ptr<V>, Ptr<V>>>
{
    #[inline]
    pub unsafe fn call_usize_5(&self, i: integral_constant<usize>)
    where
        IntegralPrinter: PrintUserValueI32<V>,
    {
        if i.to_value_type::<3>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        <IntegralPrinter as PrintUserValueI32<V>>::print_user_value(
            &autodetect_type_printer(),
            *get_mut_3_tuple_2(self.bound),
            *self.out,
            *self.mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl AutodetectAggregatePrinterPrintUserValueClosureU8 {
    #[inline]
    pub unsafe fn call<const N: usize, const M: usize>(&self, i: integral_constant<usize>) {
        if i.to_value_type::<N>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        autodetect_type_printer().print_user_value_u8(*get_mut_7::<N, M>(self.bound), *self.out, *self.mode);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple_2<Ptr<U>, Ptr<V>>> {
    #[inline]
    pub unsafe fn call_usize<const N: usize>(&self, i: integral_constant<usize>)
    where
        FormatArgImpl: Init<V>,
        Ptr<tuple_2<Ptr<U>, Ptr<V>>>: GetTuple<V, N, Ptr<U>, Ptr<V>>,
    {
        if i.to_value_type::<N>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        Ptr::to(&mut autodetect_type_printer_3()).print_user_value(
            <Ptr<tuple_2<Ptr<U>, Ptr<V>>> as GetTuple<V, N, Ptr<U>, Ptr<V>>>::get(self.bound),
            *self.out,
            *self.mode,
        );
    }

    #[inline]
    pub unsafe fn call<const N: usize, W: Copy>(&self, i: integral_constant<usize>)
    where
        Ptr<tuple_2<Ptr<U>, Ptr<V>>>: GetTuple<W, N, Ptr<U>, Ptr<V>>,
    {
        if i.to_value_type::<N>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        Ptr::to(&mut autodetect_type_printer_2()).print_user_value(
            <Ptr<tuple_2<Ptr<U>, Ptr<V>>> as GetTuple<W, N, Ptr<U>, Ptr<V>>>::get(self.bound),
            *self.out,
            *self.mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple<Ptr<U>, Ptr<V>, Ptr<V>>> {
    #[inline]
    pub unsafe fn call<const N: usize>(&self, i: integral_constant<usize>)
    where
        FormatArgImpl: Init<V>,
        Ptr<tuple<Ptr<U>, Ptr<V>, Ptr<V>>>: GetTuple_2<V, N>,
    {
        if i.to_value_type::<N>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        Ptr::to(&mut autodetect_type_printer_3()).print_user_value(
            <Ptr<tuple<Ptr<U>, Ptr<V>, Ptr<V>>> as GetTuple_2<V, N>>::get(self.bound),
            *self.out,
            *self.mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple_4<Ptr<U>, Ptr<U>, Ptr<Simd128>, Ptr<V>>>
{
    #[inline]
    pub unsafe fn call_usize_4(&self, i: integral_constant<usize>) {
        if i.to_value_type::<2>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        Ptr::to(&mut autodetect_type_printer_3()).print_user_value(
            get_mut_2_tuple_2(self.bound),
            *self.out,
            *self.mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple_2<Ptr<string>, Ptr<U>>> {
    #[inline]
    pub unsafe fn call_usize_2<const N: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<tuple_2<Ptr<string>, Ptr<U>>>: GetTuple<string, N, Ptr<string>, Ptr<U>>,
    {
        if i.to_value_type::<N>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        autodetect_type_printer_5().print_user_value_string(
            <Ptr<tuple_2<Ptr<string>, Ptr<U>>> as GetTuple<string, N, Ptr<string>, Ptr<U>>>::get(self.bound),
            *self.out,
            *self.mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure_2<
        tuple_4<T, U, V, bool>,
        tuple_4<Ptr<T>, Ptr<U>, Ptr<V>, Ptr<bool>>,
    >
{
    #[inline]
    pub unsafe fn call_usize(&self, i: integral_constant<usize>) {
        if i.to_value_type::<3>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        autodetect_type_printer().print_user_value_bool(*get_mut_3_tuple_2(self.bound), *self.out, *self.mode);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple<Ptr<U>, Ptr<U>, Ptr<V>>> {
    #[inline]
    pub unsafe fn call_usize<const N: usize>(&self, i: integral_constant<usize>)
    where
        IntegralPrinter: PrintUserValueI32<U>,
        Ptr<tuple<Ptr<U>, Ptr<U>, Ptr<V>>>: GetTuple_2<U, N>,
    {
        if i.to_value_type::<N>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        <IntegralPrinter as PrintUserValueI32<U>>::print_user_value(
            &autodetect_type_printer(),
            *<Ptr<tuple<Ptr<U>, Ptr<U>, Ptr<V>>> as GetTuple_2<U, N>>::get(self.bound),
            *self.out,
            *self.mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure_2<
        tuple<T, U, vector<V, allocator<V>>>,
        tuple<Ptr<T>, Ptr<U>, Ptr<vector<V, allocator<V>>>>,
    >
{
    #[inline]
    pub unsafe fn call_usize_2<const N: usize, W: Copy>(&self, i: integral_constant<usize>)
    where
        Ptr<tuple<Ptr<T>, Ptr<U>, Ptr<vector<V, allocator<V>>>>>: GetTuple_2<W, N>,
    {
        if i.to_value_type::<N>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        Ptr::to(&mut autodetect_type_printer_2()).print_user_value(
            <Ptr<tuple<Ptr<T>, Ptr<U>, Ptr<vector<V, allocator<V>>>>> as GetTuple_2<W, N>>::get(self.bound),
            *self.out,
            *self.mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure_2<
        tuple_4<T, U, i32, bool>,
        tuple_4<Ptr<T>, Ptr<U>, Ptr<i32>, Ptr<bool>>,
    >
{
    #[inline]
    pub unsafe fn call_usize_4(&self, i: integral_constant<usize>)
    where
        AutodetectAggregatePrinter: domain_base::PrintUserValue<U>,
    {
        if i.to_value_type::<1>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        <AutodetectAggregatePrinter as domain_base::PrintUserValue<U>>::print_user_value(
            &Ptr::to(&mut autodetect_type_printer_4()),
            get_mut_1_tuple_2(self.bound),
            *self.out,
            *self.mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure_2<
        tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        tuple<Ptr<string>, Ptr<Flags<i32, i32, i32>>, Ptr<vector<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn call_usize_3(&self, i: integral_constant<usize>) {
        if i.to_value_type::<0>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        autodetect_type_printer_5().print_user_value_string(get_mut_0_4(self.bound), *self.out, *self.mode);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple_1<Ptr<vector<U, allocator<U>>>>> {
    #[inline]
    pub unsafe fn call_usize(&self, i: integral_constant<usize>) {
        if i.to_value_type::<0>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        Ptr::to(&mut autodetect_type_printer_2()).print_user_value(
            get_mut_tuple_ref_2(self.bound),
            *self.out,
            *self.mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple_4<Ptr<WasmOpcode>, Ptr<U>, Ptr<V>, Ptr<W>>>
{
    #[inline]
    pub unsafe fn call_usize_2(&self, i: integral_constant<usize>) {
        if i.to_value_type::<0>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        autodetect_type_printer().print_user_value_wasm_opcode(*get_mut_0_tuple_2(self.bound), *self.out, *self.mode);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple_4<Ptr<WasmOpcode>, Ptr<WasmOpcode>, Ptr<U>, Ptr<V>>>
{
    #[inline]
    pub unsafe fn call_usize_3(&self, i: integral_constant<usize>) {
        if i.to_value_type::<1>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        autodetect_type_printer().print_user_value_wasm_opcode(*get_mut_1_tuple_2(self.bound), *self.out, *self.mode);
    }
}

#[cfg(feature = "unittests")]
impl AutodetectAggregatePrinterPrintUserValueClosure_2<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128> {
    #[inline]
    pub unsafe fn call_usize<const N: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<TupleWasmOpcodeSimd128>: GetElementOfImplCorpusType<WasmOpcode, N>,
    {
        if i.to_value_type::<N>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        autodetect_type_printer().print_user_value_wasm_opcode(
            *<Ptr<TupleWasmOpcodeSimd128> as GetElementOfImplCorpusType<WasmOpcode, N>>::get(self.bound),
            *self.out,
            *self.mode,
        );
    }

    #[inline]
    pub unsafe fn call<const N: usize, T: Copy, const M: usize, const K: usize>(&self, i: integral_constant<usize>)
    where
        AutodetectAggregatePrinter: domain_base::PrintUserValue<array<T, M>>,
    {
        if i.to_value_type::<N>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        <AutodetectAggregatePrinter as domain_base::PrintUserValue<array<T, M>>>::print_user_value(
            &Ptr::to(&mut autodetect_type_printer_4()),
            get_mut_3::<N, _, _, array<T, M>, K>(self.bound),
            *self.out,
            *self.mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl AutodetectAggregatePrinterPrintUserValueClosure_2<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode> {
    #[inline]
    pub unsafe fn call<const N: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<TupleWasmOpcodeWasmOpcode>: GetElementOfImplCorpusType_2<WasmOpcode, N>,
    {
        if i.to_value_type::<N>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        autodetect_type_printer().print_user_value_wasm_opcode(
            *<Ptr<TupleWasmOpcodeWasmOpcode> as GetElementOfImplCorpusType_2<WasmOpcode, N>>::get(self.bound),
            *self.out,
            *self.mode,
        );
    }

    #[inline]
    pub unsafe fn call_usize<const N: usize, T: Copy, const M: usize>(&self, i: integral_constant<usize>)
    where
        IntegralPrinter: PrintUserValueI32<T>,
    {
        if i.to_value_type::<N>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        <IntegralPrinter as PrintUserValueI32<T>>::print_user_value(
            &autodetect_type_printer(),
            *get_mut_6::<N, _, _, _, T, M>(self.bound),
            *self.out,
            *self.mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl AutodetectAggregatePrinterPrintUserValueClosure_2<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp> {
    #[inline]
    pub unsafe fn call<const N: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<TupleFuzzExtMulPairwiseOp>: Get<N>,
    {
        if i.to_value_type::<N>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        Ptr::to(&mut autodetect_type_printer_4()).print_user_value_fuzz_ext_mul_pairwise_op(
            <Ptr<TupleFuzzExtMulPairwiseOp> as Get<N>>::get(self.bound),
            *self.out,
            *self.mode,
        );
    }

    #[inline]
    pub unsafe fn call_usize<const N: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<TupleFuzzExtMulPairwiseOp>: Get_2<N>,
    {
        if i.to_value_type::<N>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        autodetect_type_printer().print_user_value_wasm_opcode(
            *<Ptr<TupleFuzzExtMulPairwiseOp> as Get_2<N>>::get(self.bound),
            *self.out,
            *self.mode,
        );
    }

    #[inline]
    pub unsafe fn call_usize_2<const N: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<TupleFuzzExtMulPairwiseOp>: Get_3<N>,
    {
        if i.to_value_type::<N>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        autodetect_type_printer().print_user_value_bool(
            *<Ptr<TupleFuzzExtMulPairwiseOp> as Get_3<N>>::get(self.bound),
            *self.out,
            *self.mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple_1<Ptr<U>>> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>)
    where
        AutodetectAggregatePrinter: domain_base::PrintUserValue<U>,
    {
        if i.to_value_type::<0>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        <AutodetectAggregatePrinter as domain_base::PrintUserValue<U>>::print_user_value(
            &Ptr::to(&mut autodetect_type_printer_4()),
            get_mut_tuple_ref_2(self.bound),
            *self.out,
            *self.mode,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple_2<Ptr<U>, Ptr<bool>>> {
    #[inline]
    pub unsafe fn call_usize_3(&self, i: integral_constant<usize>) {
        if i.to_value_type::<1>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        autodetect_type_printer().print_user_value_bool(*get_mut_1_2(self.bound), *self.out, *self.mode);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinterPrintUserValueClosure<T, U> {
    pub print_one: Ptr<AutodetectAggregatePrinterPrintUserValueClosure_2<T, U>>,
    pub _of: PhantomData<T>,
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure<T, tuple_4<Ptr<U>, Ptr<U>, Ptr<V>, Ptr<V>>>
{
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) where
        AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple_4<Ptr<U>, Ptr<U>, Ptr<V>, Ptr<V>>>: Call_6 + Call_5,
        IntegralPrinter: PrintUserValueI32<V>,
    {
        <AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple_4<Ptr<U>, Ptr<U>, Ptr<V>, Ptr<V>>> as Call_6>::call(
            &self.print_one,
            is,
        );
        <AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple_4<Ptr<U>, Ptr<U>, Ptr<V>, Ptr<V>>> as Call_5>::call(
            &self.print_one,
            is_2,
        );
        self.print_one.call(is_3);
        self.print_one.call_usize_5(is_4);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> AutodetectAggregatePrinterPrintUserValueClosure<T, tuple_1<Ptr<U>>> {
    #[inline]
    pub unsafe fn call_with_arg(&self, is: integral_constant<usize>)
    where
        AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple_1<Ptr<U>>>: Call,
    {
        <AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple_1<Ptr<U>>> as Call>::call(&self.print_one, is);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> AutodetectAggregatePrinterPrintUserValueClosure<T, tuple_2<Ptr<U>, Ptr<U>>> {
    #[inline]
    pub unsafe fn call_with_2_args(&self, is: integral_constant<usize>, is_2: integral_constant<usize>) {
        self.print_one.call::<0, U>(is);
        self.print_one.call::<1, U>(is_2);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure<
        tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        tuple<Ptr<string>, Ptr<Flags<i32, i32, i32>>, Ptr<vector<T, allocator<T>>>>,
    >
{
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        self.print_one.call_usize_3(is);
        self.print_one.call_usize_2::<1, Flags<i32, i32, i32>>(is_2);
        self.print_one.call_usize_2::<2, vector<T, allocator<T>>>(is_3);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> AutodetectAggregatePrinterPrintUserValueClosure<T, tuple_2<Ptr<U>, Ptr<bool>>> {
    #[inline]
    pub unsafe fn call_with_2_args_usize(&self, is: integral_constant<usize>, is_2: integral_constant<usize>) {
        self.print_one.call::<0, U>(is);
        self.print_one.call_usize_3(is_2);
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<array<i32, 4>>: print_user_value(&self, v: Ptr<array<i32, 4>>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_i32_array);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<array<u8, 16>>: print_user_value(&self, v: Ptr<array<u8, 16>>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_u8);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<array<Simd128, 2>>: print_user_value(&self, v: Ptr<array<Simd128, 2>>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_simd128);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<array<Simd128, 3>>: print_user_value(&self, v: Ptr<array<Simd128, 3>>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_simd128_2);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<array<Simd128, 4>>: print_user_value(&self, v: Ptr<array<Simd128, 4>>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_simd128_3);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<pair<string, Value>>: print_user_value(&self, v: Ptr<pair<string, Value>>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_string_pair);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleI32I32U8Allocator>: print_user_value(&self, v: Ptr<TupleI32I32U8Allocator>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_i32_tuple);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleI32I32U8>: print_user_value(&self, v: Ptr<TupleI32I32U8>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_i32_tuple_2);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<tuple_1_2>: print_user_value(&self, v: Ptr<tuple_1_2>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_i32_tuple_3);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleSimd128ArraySimd128>: print_user_value(&self, v: Ptr<TupleSimd128ArraySimd128>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_simd128_tuple);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleI32Set>: print_user_value(&self, v: Ptr<TupleI32Set>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_i32_set);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleStringBasicStringString>: print_user_value(&self, v: Ptr<TupleStringBasicStringString>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_string_tuple);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleStringBasicStringFlagsU8>: print_user_value(&self, v: Ptr<TupleStringBasicStringFlagsU8>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_string_tuple_2);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleStringBasicStringFlagsU16>: print_user_value(&self, v: Ptr<TupleStringBasicStringFlagsU16>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_string_tuple_3);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleStringBasicStringI8>: print_user_value(&self, v: Ptr<TupleStringBasicStringI8>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_string_tuple_4);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleI32VectorI32>: print_user_value(&self, v: Ptr<TupleI32VectorI32>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_i32_vector);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleModule>: print_user_value(&self, v: Ptr<TupleModule>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_module_vector);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleModuleGraphSpec>: print_user_value(&self, v: Ptr<TupleModuleGraphSpec>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_module_graph_spec);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleWasmOpcodeBoolSimd128>: print_user_value(&self, v: Ptr<TupleWasmOpcodeBoolSimd128>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_wasm_opcode);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<tuple<WasmOpcode, Float32, Float32>>: print_user_value(&self, v: Ptr<tuple<WasmOpcode, Float32, Float32>>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_wasm_opcode_2);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleWasmOpcode>: print_user_value(&self, v: Ptr<TupleWasmOpcode>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_wasm_opcode_3);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>: print_user_value(&self, v: Ptr<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_wasm_opcode_4);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleWasmOpcodeSimd128Simd128>: print_user_value(&self, v: Ptr<TupleWasmOpcodeSimd128Simd128>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_wasm_opcode_5);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<TupleWasmOpcodeWasmOpcodeSimd128>: print_user_value(&self, v: Ptr<TupleWasmOpcodeWasmOpcodeSimd128>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_wasm_opcode_6);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<FuzzBinopOp>: print_user_value(&self, v: Ptr<FuzzBinopOp>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_fuzz_binop_op);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<FuzzExtMulPairwiseTree>: print_user_value(&self, v: Ptr<FuzzExtMulPairwiseTree>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_fuzz_ext_mul_pairwise_tree);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<ValueType>: print_user_value(&self, v: Ptr<ValueType>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_value_type);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<ArrayType>: print_user_value(&self, v: Ptr<ArrayType>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_array_type);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<FieldType>: print_user_value(&self, v: Ptr<FieldType>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_field_type);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<FunctionType>: print_user_value(&self, v: Ptr<FunctionType>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_function_type);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<Module>: print_user_value(&self, v: Ptr<Module>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_module);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<NumType>: print_user_value(&self, v: Ptr<NumType>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_num_type);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<RecursionGroup>: print_user_value(&self, v: Ptr<RecursionGroup>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_recursion_group);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinter as domain_base::PrintUserValue<StructType>: print_user_value(&self, v: Ptr<StructType>, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_struct_type);

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureU8 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<array<u8, 16>, tuple_16<Ptr<u8>>>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureStructType = AutodetectAggregatePrinterPrintUserValueClosure_2<
    StructType,
    tuple_1<Ptr<vector<FieldType, allocator<FieldType>>>>,
>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureModule = AutodetectAggregatePrinterPrintUserValueClosure_2<
    Module,
    tuple_1<Ptr<vector<RecursionGroup, allocator<RecursionGroup>>>>,
>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureSimd128_4 = AutodetectAggregatePrinterPrintUserValueClosure_2<
    array<Simd128, 4>,
    tuple_4<Ptr<Simd128>, Ptr<Simd128>, Ptr<Simd128>, Ptr<Simd128>>,
>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureString =
    AutodetectAggregatePrinterPrintUserValueClosure_2<pair<string, Value>, tuple_2<Ptr<string>, Ptr<Value>>>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureSimd128_3 = AutodetectAggregatePrinterPrintUserValueClosure_2<
    array<Simd128, 3>,
    tuple<Ptr<Simd128>, Ptr<Simd128>, Ptr<Simd128>>,
>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureFuzzBinopOp =
    AutodetectAggregatePrinterPrintUserValueClosure_2<FuzzBinopOp, tuple<Ptr<u8>, Ptr<u8>, Ptr<bool>>>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureI32 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<array<i32, 4>, tuple_4<Ptr<i32>, Ptr<i32>, Ptr<i32>, Ptr<i32>>>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureSimd128_2 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<array<Simd128, 2>, tuple_2<Ptr<Simd128>, Ptr<Simd128>>>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureModuleVector =
    AutodetectAggregatePrinterPrintUserValueClosure_2<TupleModule, tuple_1<Ptr<vector<Module, allocator<Module>>>>>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureFuzzExtMulPairwiseOp =
    AutodetectAggregatePrinterPrintUserValueClosure_2<
        FuzzExtMulPairwiseOp,
        tuple_4<Ptr<WasmOpcode>, Ptr<WasmOpcode>, Ptr<u8>, Ptr<u8>>,
    >;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureWasmOpcode = AutodetectAggregatePrinterPrintUserValueClosure_2<
    tuple<WasmOpcode, Float32, Float32>,
    tuple<Ptr<WasmOpcode>, Ptr<Float32>, Ptr<Float32>>,
>;

#[cfg(feature = "unittests")]
pub trait Get<const IP: usize>: Sized {
    unsafe fn get(__t: Ptr<TupleFuzzExtMulPairwiseOp>) -> Ptr<FuzzExtMulPairwiseOp>;
}

#[cfg(feature = "unittests")]
pub trait Get_2<const IP: usize>: Sized {
    unsafe fn get(__t: Ptr<TupleFuzzExtMulPairwiseOp>) -> Ptr<WasmOpcode>;
}

#[cfg(feature = "unittests")]
pub trait Get_3<const IP: usize>: Sized {
    unsafe fn get(__t: Ptr<TupleFuzzExtMulPairwiseOp>) -> Ptr<bool>;
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> Call_6
    for AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple_4<Ptr<i32>, Ptr<i32>, Ptr<U>, Ptr<V>>>
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        AutodetectAggregatePrinterPrintUserValueClosure_2::<T, tuple_4<Ptr<i32>, Ptr<i32>, Ptr<U>, Ptr<V>>>::call_usize_2(self, i)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> Call_5
    for AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple_4<Ptr<i32>, Ptr<i32>, Ptr<U>, Ptr<V>>>
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        AutodetectAggregatePrinterPrintUserValueClosure_2::<T, tuple_4<Ptr<i32>, Ptr<i32>, Ptr<U>, Ptr<V>>>::call_usize_3(self, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosure_2<tuple_1_2, tuple_1<Ptr<i32>>> as Call: call(&self, i: integral_constant<usize>) = Self::call_i32_tuple);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosure_2<TupleStringBasicStringI8, tuple_1<Ptr<string>>> as Call: call(&self, i: integral_constant<usize>) = Self::call_string);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Call
    for AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple_1<Ptr<vector<U, allocator<U>>>>>
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        AutodetectAggregatePrinterPrintUserValueClosure_2::<T, tuple_1<Ptr<vector<U, allocator<U>>>>>::call_usize(
            self, i,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosure_2<TupleModuleGraphSpec, tuple_1<Ptr<ModuleGraphSpec>>> as Call: call(&self, i: integral_constant<usize>) = Self::call_module_graph_spec);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy> Call_6
    for AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple_4<Ptr<WasmOpcode>, Ptr<U>, Ptr<V>, Ptr<W>>>
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        AutodetectAggregatePrinterPrintUserValueClosure_2::<T, tuple_4<Ptr<WasmOpcode>, Ptr<U>, Ptr<V>, Ptr<W>>>::call_usize_2(self, i)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> Call_5
    for AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple_4<Ptr<WasmOpcode>, Ptr<WasmOpcode>, Ptr<U>, Ptr<V>>>
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        AutodetectAggregatePrinterPrintUserValueClosure_2::<T, tuple_4<Ptr<WasmOpcode>, Ptr<WasmOpcode>, Ptr<U>, Ptr<V>>>::call_usize_3(self, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosure_2<ArrayType, tuple_1<Ptr<FieldType>>> as Call: call(&self, i: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosure_2<NumType, tuple_1<Ptr<ValueType>>> as Call: call(&self, i: integral_constant<usize>) = Self::call);

pub trait Call_6: Sized {
    unsafe fn call(&self, i: integral_constant<usize>);
}

pub trait Call_5: Sized {
    unsafe fn call(&self, i: integral_constant<usize>);
}

pub trait Call: Sized {
    unsafe fn call(&self, i: integral_constant<usize>);
}

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureModuleVector_2 =
    AutodetectAggregatePrinterPrintUserValueClosure<TupleModule, tuple_1<Ptr<vector<Module, allocator<Module>>>>>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureFuzzBinopOp_2 =
    AutodetectAggregatePrinterPrintUserValueClosure<FuzzBinopOp, tuple<Ptr<u8>, Ptr<u8>, Ptr<bool>>>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureModule_2 = AutodetectAggregatePrinterPrintUserValueClosure<
    Module,
    tuple_1<Ptr<vector<RecursionGroup, allocator<RecursionGroup>>>>,
>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureSimd128_3_2 =
    AutodetectAggregatePrinterPrintUserValueClosure<array<Simd128, 3>, tuple<Ptr<Simd128>, Ptr<Simd128>, Ptr<Simd128>>>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureU8_2 =
    AutodetectAggregatePrinterPrintUserValueClosure<array<u8, 16>, tuple_16<Ptr<u8>>>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureSimd128_4_2 = AutodetectAggregatePrinterPrintUserValueClosure<
    array<Simd128, 4>,
    tuple_4<Ptr<Simd128>, Ptr<Simd128>, Ptr<Simd128>, Ptr<Simd128>>,
>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureString_2 =
    AutodetectAggregatePrinterPrintUserValueClosure<pair<string, Value>, tuple_2<Ptr<string>, Ptr<Value>>>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureFuzzExtMulPairwiseOp_2 =
    AutodetectAggregatePrinterPrintUserValueClosure<
        FuzzExtMulPairwiseOp,
        tuple_4<Ptr<WasmOpcode>, Ptr<WasmOpcode>, Ptr<u8>, Ptr<u8>>,
    >;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureI32_2 =
    AutodetectAggregatePrinterPrintUserValueClosure<array<i32, 4>, tuple_4<Ptr<i32>, Ptr<i32>, Ptr<i32>, Ptr<i32>>>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureSimd128_2_2 =
    AutodetectAggregatePrinterPrintUserValueClosure<array<Simd128, 2>, tuple_2<Ptr<Simd128>, Ptr<Simd128>>>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureWasmOpcode_2 = AutodetectAggregatePrinterPrintUserValueClosure<
    tuple<WasmOpcode, Float32, Float32>,
    tuple<Ptr<WasmOpcode>, Ptr<Float32>, Ptr<Float32>>,
>;

#[cfg(feature = "unittests")]
pub type AutodetectAggregatePrinterPrintUserValueClosureStructType_2 =
    AutodetectAggregatePrinterPrintUserValueClosure<StructType, tuple_1<Ptr<vector<FieldType, allocator<FieldType>>>>>;

#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosureI32_2 as CallWithIsAnd3Is_3: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = Self::call_with_4_args);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosureFuzzExtMulPairwiseOp_2 as CallWithIsAnd3Is_3: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = Self::call_with_4_args);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosureSimd128_2_2 as CallWithIsAndIs_3: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>) = Self::call_with_2_args_simd128);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosureSimd128_3_2 as CallWithIsAnd2Is_3: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>) = Self::call_with_3_args);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosureSimd128_4_2 as CallWithIsAnd3Is_3: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = Self::call_with_4_args_4);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosureString_2 as CallWithIsAndIs_3: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>) = Self::call_with_2_args_string_pair);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosure<TupleI32I32U8Allocator, TupleI32I32> as CallWithIsAnd3Is_3: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = Self::call_with_4_args_i32);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosure<TupleI32I32U8, TupleI32I32_2> as CallWithIsAnd2Is_3: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>) = Self::call_with_3_args);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosure<TupleSimd128ArraySimd128, TupleSimd128Array> as CallWithIsAnd3Is_3: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = Self::call_with_4_args_fuzz_ext_mul_pairwise_tree);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosure<TupleI32Set, tuple_2<Ptr<SetI32AllocatorI32>, Ptr<SetI32AllocatorI32>>> as CallWithIsAndIs_3: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>) = Self::call_with_2_args);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosure<FunctionType, TupleValType> as CallWithIsAndIs_3: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>) = Self::call_with_2_args);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosure<TupleStringBasicStringString, tuple_2<Ptr<string>, Ptr<string>>> as CallWithIsAndIs_3: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>) = Self::call_with_2_args_string_tuple);

#[cfg(feature = "unittests")]
impl<T: Copy> CallWithIsAnd2Is_3
    for AutodetectAggregatePrinterPrintUserValueClosure<
        tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        tuple<Ptr<string>, Ptr<Flags<i32, i32, i32>>, Ptr<vector<T, allocator<T>>>>,
    >
{
    #[inline(always)]
    unsafe fn call(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosure::<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            tuple<Ptr<string>, Ptr<Flags<i32, i32, i32>>, Ptr<vector<T, allocator<T>>>>,
        >::call_with_3_args(self, is, is_2, is_3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosure<TupleI32VectorI32, TupleI32Vector> as CallWithIsAndIs_3: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>) = Self::call_with_2_args_i32);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosure<TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeBool> as CallWithIsAnd3Is_3: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = Self::call_with_4_args_simd128);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosureWasmOpcode_2 as CallWithIsAnd2Is_3: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>) = Self::call_with_3_args);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosure<TupleWasmOpcode, tuple_2<Ptr<WasmOpcode>, Ptr<Float32>>> as CallWithIsAndIs_3: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>) = Self::call_with_2_args_wasm_opcode);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosure<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeFuzzBinopOp> as CallWithIsAnd3Is_3: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = Self::call_with_4_args_wasm_opcode);
#[cfg(feature = "unittests")]
rt::forward!(AutodetectAggregatePrinterPrintUserValueClosureFuzzBinopOp_2 as CallWithIsAnd2Is_3: call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>) = Self::call_with_3_args);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> CallWithIsAndIs_3
    for AutodetectAggregatePrinterPrintUserValueClosure<T, tuple_2<Ptr<U>, Ptr<bool>>>
{
    #[inline(always)]
    unsafe fn call(&self, is: integral_constant<usize>, is_2: integral_constant<usize>) {
        AutodetectAggregatePrinterPrintUserValueClosure::<T, tuple_2<Ptr<U>, Ptr<bool>>>::call_with_2_args_usize(
            self, is, is_2,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnknownPrinter {
    pub _empty: u8,
}

#[cfg(not(feature = "libv8.so"))]
impl UnknownPrinter {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn print_user_value<T: Copy>(&self, v: Ptr<T>, out: FormatRawSink, mode: PrintMode) {
        if matches!(mode, PrintMode::HumanReadable) {
            // Some standard types have operator<<.
        }
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"<unprintable value>".p())));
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

pub unsafe fn autodetect_type_printer_4() -> AutodetectAggregatePrinter {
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

pub unsafe fn autodetect_type_printer_3() -> CustomPrinter {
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
    rt::object!(string, mut num_string = str_format_with_2_args::<i32, T, 655355, 0x9fe00>(Ptr::to(&mut FormatSpecTemplate2::<655355, 0x9fe00>::new(c"%.*g".p())), <numeric_limits<T> as MaxDigits10>::value().p(), v.p()));
    let needs_decimal = <T as Isfinite>::isfinite(v)
        && !str_contains_i8(num_string.to_basic_string_view(), b'.' as i8)
        && !str_contains_i8(num_string.to_basic_string_view(), b'e' as i8);
    let needs_suffix = <T as Isfinite>::isfinite(v);
    format_string(
        out,
        Ptr::to(&mut FormatSpecTemplate3::<524292, 262148, 524292>::new(c"%s%s%s".p())),
        num_string.p(),
        if needs_decimal { c".".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
        Ptr::to(&mut if needs_suffix {
            suffix
        } else {
            string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData }
        }),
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
    pub unsafe fn print_user_value_bool(&self, v: bool, out: FormatRawSink, p3: PrintMode) {
        format_str_format_raw_sink(
            out,
            Ptr::to(&mut FormatSpecTemplate::<262148>::new(c"%s".p())),
            if v { c"true".p() } else { c"false".p() },
        );
    }
}

#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValueI8<bool>: print_user_value(&self, v: bool, out: FormatRawSink, p3: PrintMode) = Self::print_user_value_bool);

#[cfg(not(feature = "libv8.so"))]
impl IntegralPrinter {
    #[cfg(feature = "unittests")]
    pub unsafe fn print_user_value_uint128(&self, v: Uint128, out: FormatRawSink, p3: PrintMode) {
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<655355>::new(c"%d".p())), v.p());
    }
}

#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValue<Uint128>: print_user_value(&self, v: Uint128, out: FormatRawSink, p3: PrintMode) = Self::print_user_value_uint128);

#[cfg(not(feature = "libv8.so"))]
impl IntegralPrinter {
    #[cfg(feature = "unittests")]
    pub unsafe fn print_user_value_int128(&self, v: Int128, out: FormatRawSink, p3: PrintMode) {
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<655355>::new(c"%d".p())), v.p());
    }
}

#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValue<Int128>: print_user_value(&self, v: Int128, out: FormatRawSink, p3: PrintMode) = Self::print_user_value_int128);

#[cfg(not(feature = "libv8.so"))]
impl IntegralPrinter {
    #[cfg(feature = "unittests")]
    pub unsafe fn print_user_value_i8(&self, v: i8, out: FormatRawSink, mode: PrintMode) {
        let unsigned_v = v as u8;
        match mode {
            PrintMode::HumanReadable => {
                if isprint(v as i32) != 0 {
                    format_with_2_args(
                        out,
                        Ptr::to(&mut FormatSpecTemplate2::<0x1fffb, 0x1fffb>::new(c"'%c' (%d)".p())),
                        v.p(),
                        v.p(),
                    );
                } else {
                    format_with_2_args(
                        out,
                        Ptr::to(&mut FormatSpecTemplate2::<655355, 655355>::new(c"0x%02x (%u)".p())),
                        unsigned_v.p(),
                        unsigned_v.p(),
                    );
                }
            }
            PrintMode::SourceCode => {
                if isprint(v as i32) != 0 {
                    format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<0x1fffb>::new(c"'%c'".p())), v.p());
                } else {
                    format_with_arg(
                        out,
                        Ptr::to(&mut FormatSpecTemplate::<655355>::new(c"'\\%03o'".p())),
                        unsigned_v.p(),
                    );
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
rt::forward!(IntegralPrinter as PrintUserValueI8<i8>: print_user_value(&self, v: i8, out: FormatRawSink, mode: PrintMode) = Self::print_user_value_i8);

#[cfg(feature = "unittests")]
pub unsafe fn print_non_finite(v: f64, nan: string_view, type_: string_view, out: FormatRawSink) {
    if isnan_f64(v) {
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"std::%s(\"\")".p())), nan.p());
    } else {
        format_str_string_view(
            out,
            Ptr::to(&mut FormatSpecTemplate2::<262148, 524292>::new(c"%sstd::numeric_limits<%s>::infinity()".p())),
            if v > 0.0 { Ptr::new(rt::EMPTY.as_ptr()) } else { c"-".p() },
            type_.p(),
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
impl FloatingPrinter {
    #[cfg(feature = "unittests")]
    pub unsafe fn print_user_value(&self, v: f32, out: FormatRawSink, mode: PrintMode) {
        if matches!(mode, PrintMode::SourceCode) && !isfinite(v) {
            print_non_finite(v as f64, string_view::of(c"nanf"), string_view::of(c"float"), out);
            return;
        }
        print_floating_point_literal(v, out, string_view::of(c"f"));
    }

    #[cfg(feature = "unittests")]
    pub unsafe fn print_user_value_f64(&self, v: f64, out: FormatRawSink, mode: PrintMode) {
        if matches!(mode, PrintMode::SourceCode) && !isfinite_f64(v) {
            print_non_finite(v, string_view::of(c"nan"), string_view::of(c"double"), out);
            return;
        }
        print_floating_point_literal(
            v,
            out,
            string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
        );
    }

    #[cfg(feature = "unittests")]
    pub unsafe fn print_user_value_rtf80(&self, v: rt::f80, out: FormatRawSink, mode: PrintMode) {
        if matches!(mode, PrintMode::SourceCode) && !isfinite_rtf80(v) {
            print_non_finite(rt::f80_to_f64(v), string_view::of(c"nanl"), string_view::of(c"long double"), out);
            return;
        }
        print_floating_point_literal(v, out, string_view::of(c"L"));
    }
}
