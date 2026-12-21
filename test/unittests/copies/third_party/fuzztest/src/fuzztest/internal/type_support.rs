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
// From third_party/fuzztest/src/fuzztest/internal/type_support.h

use std::marker::PhantomData;
use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, EdgeKind, EdgeSpec, ModuleGraphSpec, OpKind, SourceModuleSpec,
    SyntheticModuleKind, ThenSettleKind, WrapperKind,
};
use crate::imports::c_escape;
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::absl::numeric::int128::{Int128, Uint128};
use crate::lib::absl::strings::internal::str_format::bind::{FormatSpecTemplate, FormatSpecTemplate2};
use crate::lib::absl::strings::match_::{starts_with, str_contains_i8};
use crate::lib::absl::strings::str_format::{FormatRawSink, format_with_2_args, format_with_arg};
use crate::lib::absl::strings::strip::consume_suffix;
use crate::lib::array::array;
use crate::lib::ctype::isprint;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::json::value::Value;
use crate::lib::list::{ListElementOfImplCorpusType, list};
use crate::lib::map::MapValueString;
use crate::lib::memory::allocator;
use crate::lib::optional::optional_2;
use crate::lib::set::SetI32AllocatorI32;
use crate::lib::string::string;
use crate::lib::string_view::{eq, string_view};
use crate::lib::tuple::{
    TupleAggregateOfImpl, TupleArray, TupleCopyableAnyTuple, TupleEdgeSpecSequenceContainerOfImpl,
    TupleElementOfImplCorpusTypeCopyableAnyTuple, TupleElementOfImplCorpusTypeElementOfImplCorpusType,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
    TupleElementOfImplCorpusTypeList, TupleElementOfImplCorpusTypeVariantList, TupleFlagVariant,
    TupleFuzzExtMulPairwiseOp, TupleFuzzExtMulPairwiseTree, TupleGenericKind, TupleI32ArbitraryImplBool,
    TupleI32ArbitraryImplI32, TupleI32I32, TupleI32I32U8, TupleI32I32U8Allocator, TupleI32I32_2, TupleI32List,
    TupleI32Vector, TupleI8Variant, TupleInRangeImpl, TupleList, TupleListList, TupleOneOfImpl,
    TupleSequenceContainerOfImpl, TupleSimd128AggregateOfImpl, TupleSimd128Array, TupleSimd128ArraySimd128,
    TupleStringBasicStringFlagsU16, TupleStringBasicStringFlagsU8, TupleStringU16, TupleStringU8, TupleSubType,
    TupleThenSettleKind, TupleTuple, TupleTuple_2, TupleU8List, TupleU8ListTupleU8, TupleU8ListU8, TupleValType,
    TupleValueDomainDomain, TupleVector, TupleWasmOpcodeBool, TupleWasmOpcodeBoolSimd128,
    TupleWasmOpcodeElementOfImplBool, TupleWasmOpcodeElementOfImplSimd128,
    TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl, TupleWasmOpcodeFuzzBinopOp,
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128, TupleWasmOpcodeSimd128Simd128,
    TupleWasmOpcodeWasmOpcode, TupleWasmOpcodeWasmOpcodeSimd128, TupleWrapperKind, get_copy, get_copy_0_2,
    get_copy_0_3, get_copy_0_6, get_copy_0_7, get_copy_0_8, get_copy_0_9, get_copy_0_tuple, get_copy_0_tuple_2,
    get_copy_1_2, get_copy_1_6, get_copy_1_7, get_copy_1_8, get_copy_1_9, get_copy_1_tuple, get_copy_1_tuple_2,
    get_copy_2, get_copy_2_2, get_copy_2_3, get_copy_2_tuple, get_copy_3_2, get_copy_aggregate_of_impl, get_copy_array,
    get_copy_in_range_impl, get_copy_one_of_impl, get_copy_tuple, get_copy_tuple_3, get_copy_tuple_6,
    get_copy_tuple_tuple, get_copy_variant, get_mut_0_10, get_mut_0_2, get_mut_0_4, get_mut_0_6, get_mut_0_8,
    get_mut_0_9, get_mut_0_tuple_2, get_mut_1_10, get_mut_1_11, get_mut_1_2, get_mut_1_4, get_mut_1_7, get_mut_1_9,
    get_mut_1_tuple_2, get_mut_2_4, get_mut_2_6, get_mut_2_tuple_2, get_mut_3, get_mut_3_tuple_2, get_mut_6,
    get_mut_tuple_ref_2, tuple, tuple_0, tuple_1, tuple_16, tuple_1_2, tuple_1_3, tuple_1_4, tuple_2, tuple_4,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::pair;
use crate::lib::variant::{
    CopyAssignmentArrayType, CopyConstructorElementOfImplCorpusType, TraitsElementOfImplCorpusType,
    UnionElementOfImplCorpusTypeI32, VariantCopyableAny, VariantElementOfImplCorpusType, VariantVariant, __traits_2,
    get, variant, variant_2, variant_3,
};
use crate::lib::vector::vector;
use crate::src::base::flags::Flags;
use crate::src::common::simd128::Simd128;
use crate::src::copies::lib::tuple::{TupleBool, get_copy_bool_bool};
use crate::src::regexp::regexp_flags::Flag;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{GenericKind, Nullability, ValueType};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate0;
use crate::test_::unittests::copies::lib::absl::strings::str_format::format_format_raw_sink;
use crate::test_::unittests::copies::lib::memory::destroy_at_element_of_impl_corpus_type;
use crate::test_::unittests::copies::lib::tuple::{
    TupleBoolArbitraryImpl, TupleConstructorOfClosureOneOfImpl, TupleCopyableAny, TupleCopyableAnyCopyableAny,
    TupleElementOfImplCorpusTypeCopyableAny, TupleElementOfImplCorpusTypeTuple, TupleElementOfImplCorpusTypeU8,
    TupleElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeVariantVariant, TupleF64, TupleF64ArbitraryImpl,
    TupleFnMapImpl, TupleI32Set, TupleI32SetAssociativeContainerOfImpl, TupleI32VectorI32,
    TupleI32VectorSequenceContainerOfImpl, TupleI8, TupleModule, TupleModuleGraphSpec, TupleNumTypeVariant,
    TupleSimd128Domain, TupleStringArbitraryImplString, TupleStringArbitraryImplValue,
    TupleStringBasicStringCopyableAny, TupleStringBasicStringI8, TupleStringBasicStringString, TupleStringMap,
    TupleSubTypeSequenceContainerOfImpl, TupleU32ArbitraryImpl, TupleU8ArbitraryImpl, TupleU8ElementOfImplCorpusType,
    TupleU8Tuple, TupleValueDomain, TupleValueTypeElementOfImpl, TupleVariant, TupleWasmOpcode,
    TupleWasmOpcodeElementOfImplFloat32, get_copy_bool_tuple, get_copy_copyable_any_tuple,
    get_copy_element_of_impl_corpus_type_tuple, get_copy_f64_arbitrary_impl, get_copy_f64_tuple, get_copy_num_type,
    get_copy_string_arbitrary_impl, get_copy_string_tuple, get_copy_u32_arbitrary_impl, get_copy_u8_in_range_impl_0,
    get_copy_u8_in_range_impl_1, get_copy_value_tuple, get_mut_fuzz_ext_mul_pairwise_op_3,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplU8InRangeImplSourceModuleSpec, AggregateOfImplU8InRangeImplU8,
    AggregateOfImplWasmOpcodeElementOfImplSimd128, AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplWasmOpcode;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplFlag, OneOfImplI32, OneOfImplI8,
};
use crate::test_::unittests::json::json_unittest::ArbitraryJsonPrimitiveClosure;
use crate::test_::unittests::regexp::regexp_fuzzer::{ArbitraryBytesClosure, ArbitraryFlagsClosure_2};
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::ArbitraryFloat32Closure;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    ArbitraryBinopStructureClosure, ArbitrarySimdClosure, FuzzBinopOp, FuzzExtMulPairwiseOp, FuzzExtMulPairwiseTree,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, Module, NumType, RecursionGroup, RefType, StructType, SubType, ValType,
};
use crate::third_party::fuzztest::src::fuzztest::domain_core::{ConstructorOfClosureRefType, ConstructorOfClosureValType};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplConstructorOfClosure, AggregateOfImplDriverActionSpec, AggregateOfImplFieldType, AggregateOfImplFn,
    AggregateOfImplI32, AggregateOfImplI32ArbitraryImpl, AggregateOfImplI32InRangeImplSimd128,
    AggregateOfImplI32InRangeImplWasmOpcode, AggregateOfImplI32Set, AggregateOfImplI32Vector, AggregateOfImplModule,
    AggregateOfImplModuleGraphSpec, AggregateOfImplOpKind, AggregateOfImplRecursionGroup, AggregateOfImplSimd128,
    AggregateOfImplSimd128DomainSimd128Domain, AggregateOfImplStringStringBasicString,
    AggregateOfImplStringStringSequenceContainerOfImpl, AggregateOfImplStringValue, AggregateOfImplSubType,
    AggregateOfImplU8, AggregateOfImplU8ArbitraryImpl, AggregateOfImplU8SequenceContainerOfImplBool,
    AggregateOfImplU8SequenceContainerOfImplI32, AggregateOfImplValType, AggregateOfImplWasmOpcode, AggregateOfImplYes,
    AggregateOfImpl_2,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImplBool;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, ContainerOfImplBaseI8CharTraits, SequenceContainerOfImplConstructorOfClosureValType,
    SequenceContainerOfImplFieldType, SequenceContainerOfImplI8InRangeImpl, SequenceContainerOfImplModule,
    SequenceContainerOfImplRecursionGroup, SequenceContainerOfImplStmtSpec, SequenceContainerOfImplValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::VariantOfImplNumType;
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    apply_index, apply_index_1, apply_index_12, apply_index_16, apply_index_1_2, apply_index_3, apply_index_3_2,
    apply_index_3_3, apply_index_4, apply_index_7, apply_index_9, apply_index_print_corpus_value_closure,
    apply_index_print_corpus_value_closure_10, apply_index_print_corpus_value_closure_11,
    apply_index_print_corpus_value_closure_12, apply_index_print_corpus_value_closure_13,
    apply_index_print_corpus_value_closure_14, apply_index_print_corpus_value_closure_15,
    apply_index_print_corpus_value_closure_16, apply_index_print_corpus_value_closure_2,
    apply_index_print_corpus_value_closure_3, apply_index_print_corpus_value_closure_4,
    apply_index_print_corpus_value_closure_5, apply_index_print_corpus_value_closure_6,
    apply_index_print_corpus_value_closure_7, apply_index_print_corpus_value_closure_8,
    apply_index_print_corpus_value_closure_9, apply_index_print_formatted_aggregate_value_closure_1,
    apply_index_print_formatted_aggregate_value_closure_1_2, apply_index_print_formatted_aggregate_value_closure_1_3,
    apply_index_print_formatted_aggregate_value_closure_1_4, apply_index_print_formatted_aggregate_value_closure_1_5,
    apply_index_print_formatted_aggregate_value_closure_1_6, apply_index_print_formatted_aggregate_value_closure_1_7,
    apply_index_print_formatted_aggregate_value_closure_1_8, apply_index_print_formatted_aggregate_value_closure_1_9,
    apply_index_print_formatted_aggregate_value_closure_2, apply_index_print_formatted_aggregate_value_closure_2_10,
    apply_index_print_formatted_aggregate_value_closure_2_11, apply_index_print_formatted_aggregate_value_closure_2_2,
    apply_index_print_formatted_aggregate_value_closure_2_3, apply_index_print_formatted_aggregate_value_closure_2_4,
    apply_index_print_formatted_aggregate_value_closure_2_5, apply_index_print_formatted_aggregate_value_closure_2_6,
    apply_index_print_formatted_aggregate_value_closure_2_7, apply_index_print_formatted_aggregate_value_closure_2_8,
    apply_index_print_formatted_aggregate_value_closure_2_9, apply_index_print_user_value_closure_1,
    apply_index_print_user_value_closure_1_2, apply_index_print_user_value_closure_1_3,
    apply_index_print_user_value_closure_1_4, apply_index_print_user_value_closure_1_5,
    apply_index_print_user_value_closure_1_6, apply_index_print_user_value_closure_1_7,
    apply_index_print_user_value_closure_1_8, apply_index_print_user_value_closure_2,
    apply_index_print_user_value_closure_2_2, apply_index_print_user_value_closure_2_3,
    apply_index_print_user_value_closure_2_4, apply_index_print_user_value_closure_2_5,
    apply_index_print_user_value_closure_2_6, apply_index_print_user_value_closure_2_7,
    apply_index_print_user_value_closure_2_8, apply_index_print_user_value_closure_2_9, bind_aggregate_value,
    bind_aggregate_value_10, bind_aggregate_value_11, bind_aggregate_value_12, bind_aggregate_value_13,
    bind_aggregate_value_14, bind_aggregate_value_15, bind_aggregate_value_16, bind_aggregate_value_17,
    bind_aggregate_value_2, bind_aggregate_value_3, bind_aggregate_value_4, bind_aggregate_value_5,
    bind_aggregate_value_6, bind_aggregate_value_7, bind_aggregate_value_8, bind_aggregate_value_9,
    detect_bind_aggregate,
};
use crate::third_party::fuzztest::src::fuzztest::internal::printer::{
    PrintMode, print_value, print_value_aggregate_of_impl, print_value_arbitrary_impl, print_value_bool,
    print_value_domain, print_value_element_of_impl, print_value_element_of_impl_2, print_value_f64,
    print_value_filter_impl, print_value_function_type, print_value_generic_kind_variant, print_value_in_range_impl,
    print_value_map_impl, print_value_u32, print_value_wasm_opcode_element_of_impl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AggregatePrinter, AggregatePrinterDriverActionSpec, AggregatePrinterModuleGraphSpec,
    AggregatePrinterPrintFormattedAggregateValueClosure,
    AggregatePrinterPrintFormattedAggregateValueClosureConstructorOfClosure,
    AggregatePrinterPrintFormattedAggregateValueClosureConstructorOfClosureOneOfImpl,
    AggregatePrinterPrintFormattedAggregateValueClosureConstructorOfClosureOneOfImpl_2,
    AggregatePrinterPrintFormattedAggregateValueClosureConstructorOfClosure_2,
    AggregatePrinterPrintFormattedAggregateValueClosureDriverActionKind,
    AggregatePrinterPrintFormattedAggregateValueClosureDriverActionKind_2,
    AggregatePrinterPrintFormattedAggregateValueClosureFieldType,
    AggregatePrinterPrintFormattedAggregateValueClosureFieldType_2,
    AggregatePrinterPrintFormattedAggregateValueClosureFloat32_2,
    AggregatePrinterPrintFormattedAggregateValueClosureI32, AggregatePrinterPrintFormattedAggregateValueClosureI32_2,
    AggregatePrinterPrintFormattedAggregateValueClosureModule,
    AggregatePrinterPrintFormattedAggregateValueClosureModule_2,
    AggregatePrinterPrintFormattedAggregateValueClosureOpKind,
    AggregatePrinterPrintFormattedAggregateValueClosureOpKind_2,
    AggregatePrinterPrintFormattedAggregateValueClosureRecursionGroup,
    AggregatePrinterPrintFormattedAggregateValueClosureRecursionGroup_2,
    AggregatePrinterPrintFormattedAggregateValueClosureSimd128,
    AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainArray,
    AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainDomain,
    AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainDomain_2,
    AggregatePrinterPrintFormattedAggregateValueClosureSimd128_2,
    AggregatePrinterPrintFormattedAggregateValueClosureSourceModuleSpec,
    AggregatePrinterPrintFormattedAggregateValueClosureSourceModuleSpec_2,
    AggregatePrinterPrintFormattedAggregateValueClosureStringPair,
    AggregatePrinterPrintFormattedAggregateValueClosureStringPair_2,
    AggregatePrinterPrintFormattedAggregateValueClosureStringTuple,
    AggregatePrinterPrintFormattedAggregateValueClosureStringTuple_2,
    AggregatePrinterPrintFormattedAggregateValueClosureU8,
    AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl,
    AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl_2,
    AggregatePrinterPrintFormattedAggregateValueClosureU8_2,
    AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcode,
    AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeElementOfImpl,
    AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeElementOfImpl_2,
    AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcode_2,
    AggregatePrinterPrintFormattedAggregateValueClosure_2, AutodetectAggregatePrinter,
    AutodetectAggregatePrinterPrintUserValueClosure, AutodetectAggregatePrinterPrintUserValueClosureFuzzBinopOp,
    AutodetectAggregatePrinterPrintUserValueClosureFuzzBinopOp_2,
    AutodetectAggregatePrinterPrintUserValueClosureFuzzExtMulPairwiseOp,
    AutodetectAggregatePrinterPrintUserValueClosureFuzzExtMulPairwiseOp_2,
    AutodetectAggregatePrinterPrintUserValueClosureI32, AutodetectAggregatePrinterPrintUserValueClosureI32_2,
    AutodetectAggregatePrinterPrintUserValueClosureModule, AutodetectAggregatePrinterPrintUserValueClosureModuleVector,
    AutodetectAggregatePrinterPrintUserValueClosureModuleVector_2,
    AutodetectAggregatePrinterPrintUserValueClosureModule_2, AutodetectAggregatePrinterPrintUserValueClosureSimd128_2,
    AutodetectAggregatePrinterPrintUserValueClosureSimd128_2_2,
    AutodetectAggregatePrinterPrintUserValueClosureSimd128_3,
    AutodetectAggregatePrinterPrintUserValueClosureSimd128_3_2,
    AutodetectAggregatePrinterPrintUserValueClosureSimd128_4,
    AutodetectAggregatePrinterPrintUserValueClosureSimd128_4_2, AutodetectAggregatePrinterPrintUserValueClosureString,
    AutodetectAggregatePrinterPrintUserValueClosureString_2, AutodetectAggregatePrinterPrintUserValueClosureStructType,
    AutodetectAggregatePrinterPrintUserValueClosureStructType_2, AutodetectAggregatePrinterPrintUserValueClosureU8,
    AutodetectAggregatePrinterPrintUserValueClosureU8_2, AutodetectAggregatePrinterPrintUserValueClosureWasmOpcode,
    AutodetectAggregatePrinterPrintUserValueClosureWasmOpcode_2, AutodetectAggregatePrinterPrintUserValueClosure_2,
    CustomPrinter, FloatingPrinter, IntegralPrinter, MappedPrinter, MappedPrinterArbitraryBytesClosure,
    MappedPrinterArbitraryBytesClosure_2, MappedPrinterConstructorOfClosure, MappedPrinterFn,
    MappedPrinterPrintCorpusValueClosure, MappedPrinterPrintCorpusValueClosureBool,
    MappedPrinterPrintCorpusValueClosureBool_2, MappedPrinterPrintCorpusValueClosureBool_3,
    MappedPrinterPrintCorpusValueClosureCopyableAny, MappedPrinterPrintCorpusValueClosureCopyableAny_2,
    MappedPrinterPrintCorpusValueClosureCopyableAny_3, MappedPrinterPrintCorpusValueClosureElementOfImplCorpusType,
    MappedPrinterPrintCorpusValueClosureElementOfImplCorpusType_2,
    MappedPrinterPrintCorpusValueClosureElementOfImplCorpusType_3, MappedPrinterPrintCorpusValueClosureI32,
    MappedPrinterPrintCorpusValueClosureI32Array, MappedPrinterPrintCorpusValueClosureI32Array_2,
    MappedPrinterPrintCorpusValueClosureI32Array_3, MappedPrinterPrintCorpusValueClosureI32InRangeImpl,
    MappedPrinterPrintCorpusValueClosureI32InRangeImpl_2, MappedPrinterPrintCorpusValueClosureI32InRangeImpl_3,
    MappedPrinterPrintCorpusValueClosureI32_2, MappedPrinterPrintCorpusValueClosureI32_3,
    MappedPrinterPrintCorpusValueClosureI8, MappedPrinterPrintCorpusValueClosureI8Variant,
    MappedPrinterPrintCorpusValueClosureI8Variant_2, MappedPrinterPrintCorpusValueClosureI8Variant_3,
    MappedPrinterPrintCorpusValueClosureI8Variant_4, MappedPrinterPrintCorpusValueClosureI8Variant_5,
    MappedPrinterPrintCorpusValueClosureI8Variant_6, MappedPrinterPrintCorpusValueClosureI8_2,
    MappedPrinterPrintCorpusValueClosureI8_3, MappedPrinterPrintCorpusValueClosureI8_4,
    MappedPrinterPrintCorpusValueClosureI8_5, MappedPrinterPrintCorpusValueClosureI8_6,
    MappedPrinterPrintCorpusValueClosureString, MappedPrinterPrintCorpusValueClosureString_2,
    MappedPrinterPrintCorpusValueClosureString_3, MappedPrinterPrintCorpusValueClosureWasmOpcode,
    MappedPrinterPrintCorpusValueClosureWasmOpcode_2, MappedPrinterPrintCorpusValueClosureWasmOpcode_3,
    MappedPrinterPrintCorpusValueClosure_2, MappedPrinterPrintCorpusValueClosure_3, StringPrinter,
    VariantPrinterPrintCorpusValueClosure, autodetect_type_printer_2, autodetect_type_printer_3,
    autodetect_type_printer_4, autodetect_type_printer_5, consume_prefix_until, consume_unnecessary_namespace_prefix,
    get_function_name, get_function_name_fn,
};
use rt::{Place as _, Ptr, Text as _};

/// Destroys `target` and constructs a new object of type `T` in place with
/// `args`. This is useful for re-constructing objects in place when `T` is not
/// assignable (e.g. tuples or variants containing non-assignable types).
pub unsafe fn reconstruct_in_place(
    target: Ptr<VariantElementOfImplCorpusType>,
    args: Ptr<VariantElementOfImplCorpusType>,
) {
    destroy_at_element_of_impl_corpus_type(target);
    target.construct_move(args);
}

/// Use a dedicated namespace so that GCC 12+'s __PRETTY_FUNCTION__ does not
/// omit the `fuzztest::internal::` prefix for types defined in
/// `fuzztest::internal`.
#[inline]
pub unsafe fn get_type_name_value_domain() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<Json::Value>]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_u8_domain() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<std::vector<unsigned char>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_u16_domain() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<std::vector<unsigned short>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_binop_op_domain_2() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<std::vector<v8::internal::wasm::FuzzBinopOp>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_flags_domain() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::base::Flags<v8::internal::regexp::Flag>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_float32() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::internal::Float32>]"
            .p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_simd128_domain() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::internal::Simd128>]"
            .p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_binop_op_domain() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::internal::wasm::FuzzBinopOp>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_ext_mul_pairwise_tree_domain() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::internal::wasm::FuzzExtMulPairwiseTree>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_module_domain() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::internal::wasm::test::Module>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_value_indirect_domain() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::DomainBuilder::IndirectDomain<Json::Value>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_value_owning_domain() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::DomainBuilder::OwningDomain<Json::Value>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_i32_aggregate_of_impl_array() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::array<int, 4>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_u8_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_simd128_aggregate_of_impl_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 2>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_simd128_aggregate_of_impl_aggregate_of_impl_2() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 3>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_simd128_aggregate_of_impl_aggregate_of_impl_3() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 4>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_string_aggregate_of_impl_pair() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::pair<std::string, Json::Value>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<std::string>, fuzztest::Domain<Json::Value>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_i32_aggregate_of_impl_tuple() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<int, int, std::vector<unsigned char>, bool>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::ArbitraryImpl<unsigned char>>, fuzztest::internal::ArbitraryImpl<bool>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_i32_aggregate_of_impl_tuple_2() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<int, int, std::vector<unsigned char>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::ArbitraryImpl<unsigned char>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_i32_aggregate_of_impl_tuple_3() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<int>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<int>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_simd128_aggregate_of_impl_tuple() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::array<v8::internal::Simd128, 4>, v8::internal::wasm::FuzzExtMulPairwiseTree, int, bool>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 4>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>, fuzztest::Domain<v8::internal::wasm::FuzzExtMulPairwiseTree>, fuzztest::internal::InRangeImpl<int>, fuzztest::internal::ArbitraryImpl<bool>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_i32_aggregate_of_impl_set() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::set<int>, std::set<int>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::AssociativeContainerOfImpl<std::set<int>, fuzztest::internal::InRangeImpl<int>>, fuzztest::internal::AssociativeContainerOfImpl<std::set<int>, fuzztest::internal::InRangeImpl<int>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_string_aggregate_of_impl_tuple() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::string, std::string>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::SequenceContainerOfImpl<std::string, fuzztest::internal::InRangeImpl<char>>, fuzztest::internal::SequenceContainerOfImpl<std::string, fuzztest::internal::InRangeImpl<char>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_string_aggregate_of_impl_tuple_2() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::string, v8::base::Flags<v8::internal::regexp::Flag>, std::vector<unsigned char>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::grammar::InGrammarImpl<fuzztest::internal::grammar::pattern::PatternNode>, fuzztest::Domain<v8::base::Flags<v8::internal::regexp::Flag>>, fuzztest::Domain<std::vector<unsigned char>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_string_aggregate_of_impl_tuple_3() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::string, v8::base::Flags<v8::internal::regexp::Flag>, std::vector<unsigned short>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::grammar::InGrammarImpl<fuzztest::internal::grammar::pattern::PatternNode>, fuzztest::Domain<v8::base::Flags<v8::internal::regexp::Flag>>, fuzztest::Domain<std::vector<unsigned short>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_string_aggregate_of_impl_tuple_4() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::string>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<std::string>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_string_aggregate_of_impl_tuple_5() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::string>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::MapImpl<std::string (*)(const Json::Value &), fuzztest::Domain<Json::Value>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_i32_aggregate_of_impl_vector() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::vector<int>, int>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::SequenceContainerOfImpl<std::vector<int>, fuzztest::internal::InRangeImpl<int>>, fuzztest::internal::InRangeImpl<int>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_module_aggregate_of_impl_vector() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::vector<v8::internal::wasm::test::Module>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::Module>, fuzztest::Domain<v8::internal::wasm::test::Module>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_module_graph_spec_tuple_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::(anonymous namespace)::ModuleGraphSpec>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ModuleGraphSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SourceModuleSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::SourceModuleSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::EdgeSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DefaultExportKind>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ThenExportSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::StmtSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SyntheticModuleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::SyntheticModuleKind>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::DriverActionSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::DriverActionSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DriverActionKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 3>, int, bool>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 3>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>, fuzztest::internal::InRangeImpl<int>, fuzztest::internal::ArbitraryImpl<bool>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_aggregate_of_impl_2() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::Float32, v8::internal::Float32>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::Domain<v8::internal::Float32>, fuzztest::Domain<v8::internal::Float32>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_aggregate_of_impl_3() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::Float32>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::Domain<v8::internal::Float32>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_aggregate_of_impl_4() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::Simd128, std::vector<v8::internal::wasm::FuzzBinopOp>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::internal::FilterImpl<std::vector<v8::internal::wasm::FuzzBinopOp>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_aggregate_of_impl_5() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 4>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, int, bool>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 4>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::InRangeImpl<int>, fuzztest::internal::ArbitraryImpl<bool>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_aggregate_of_impl_6() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 2>, int, unsigned char, int, bool>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 2>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<int>, fuzztest::internal::ArbitraryImpl<int>>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<int>, fuzztest::internal::ArbitraryImpl<bool>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_driver_action_spec_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::DriverActionSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DriverActionKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_edge_spec_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_module_graph_spec_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ModuleGraphSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SourceModuleSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::SourceModuleSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::EdgeSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DefaultExportKind>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ThenExportSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::StmtSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SyntheticModuleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::SyntheticModuleKind>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::DriverActionSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::DriverActionSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DriverActionKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_source_module_spec_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::SourceModuleSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::EdgeSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DefaultExportKind>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ThenExportSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::StmtSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_stmt_spec_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_then_export_spec_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ThenExportSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_array_type_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_field_type_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_function_type_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_module_aggregate_of_impl_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::Module, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::RecursionGroup>, fuzztest::internal::OneOfImpl<fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_num_type_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_recursion_group_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_struct_type_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_bool_arbitrary_impl() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<bool>]"
            .p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_i8_arbitrary_impl() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<char>]"
            .p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_f64() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<double>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_i32_arbitrary_impl() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<int>]"
            .p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_u8_arbitrary_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<unsigned char>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_u32_arbitrary_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<unsigned int>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_u16_arbitrary_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<unsigned short>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_string_associative_container_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AssociativeContainerOfImpl<std::map<std::string, Json::Value>, fuzztest::internal::AggregateOfImpl<std::pair<std::string, Json::Value>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<std::string>, fuzztest::Domain<Json::Value>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_i32_associative_container_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AssociativeContainerOfImpl<std::set<int>, fuzztest::internal::InRangeImpl<int>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_flag_bit_flag_combination_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::BitFlagCombinationOfImpl<v8::internal::regexp::Flag>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_value_element_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<Json::Value>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_bool_element_of_impl() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<bool>]"
            .p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_i8_element_of_impl() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<char>]"
            .p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_i32_element_of_impl() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<int>]"
            .p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_u8_element_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<std::vector<unsigned char>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_u16_element_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<std::vector<unsigned short>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_u32_element_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<unsigned int>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_default_export_kind_element_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DefaultExportKind>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_driver_action_kind_element_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DriverActionKind>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_edge_kind_element_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_op_kind_element_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_synthetic_module_kind_element_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::SyntheticModuleKind>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_then_settle_kind_element_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_wrapper_kind_element_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_shared_flag() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_ext_mul_pairwise_tree_element_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::internal::wasm::FuzzExtMulPairwiseTree>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_generic_kind_element_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_nullability_element_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_value_type_element_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_element_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_binop_op_filter_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::FilterImpl<std::vector<v8::internal::wasm::FuzzBinopOp>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_flags_filter_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::FilterImpl<v8::base::Flags<v8::internal::regexp::Flag>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_i8_in_range_impl() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::InRangeImpl<char>]"
            .p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_i32_in_range_impl() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::InRangeImpl<int>]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_u8_in_range_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::InRangeImpl<unsigned char>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_u32_in_range_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::InRangeImpl<unsigned int>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_in_regexp_impl() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::InRegexpImpl]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_arbitrary_json_primitive_closure() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/json/json-unittest.cc:63:24), fuzztest::internal::ArbitraryImpl<bool>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_arbitrary_json_primitive_closure_2() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/json/json-unittest.cc:63:24), fuzztest::internal::ArbitraryImpl<double>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_arbitrary_json_primitive_closure_3() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/json/json-unittest.cc:63:24), fuzztest::internal::ArbitraryImpl<std::string>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_arbitrary_flags_closure() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:54:7), fuzztest::internal::OneOfImpl<fuzztest::internal::BitFlagCombinationOfImpl<v8::internal::regexp::Flag>, fuzztest::internal::BitFlagCombinationOfImpl<v8::internal::regexp::Flag>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_arbitrary_binop_structure_closure() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:1305:11), fuzztest::internal::InRangeImpl<int>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_ext_mul_pairwise_tree_closure() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:958:7), fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ArbitraryImpl<bool>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_constructor_of_closure() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_constructor_of_closure_2() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::InRangeImpl<int>, fuzztest::internal::InRangeImpl<int>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:1305:11), fuzztest::internal::InRangeImpl<int>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_constructor_of_closure_3() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_constructor_of_closure_4() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_constructor_of_closure_5() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_fn() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<Json::Value (*)(const std::map<std::string, Json::Value> &), fuzztest::internal::AssociativeContainerOfImpl<std::map<std::string, Json::Value>, fuzztest::internal::AggregateOfImpl<std::pair<std::string, Json::Value>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<std::string>, fuzztest::Domain<Json::Value>>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_fn_2() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<Json::Value (*)(const std::vector<Json::Value> &), fuzztest::internal::SequenceContainerOfImpl<std::vector<Json::Value>, fuzztest::Domain<Json::Value>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_fn_3() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<std::string (*)(const Json::Value &), fuzztest::Domain<Json::Value>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_value_one_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::Domain<Json::Value>, fuzztest::Domain<Json::Value>, fuzztest::Domain<Json::Value>, fuzztest::Domain<Json::Value>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_value_one_of_impl_2() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::Domain<Json::Value>, fuzztest::internal::MapImpl<Json::Value (*)(const std::vector<Json::Value> &), fuzztest::internal::SequenceContainerOfImpl<std::vector<Json::Value>, fuzztest::Domain<Json::Value>>>, fuzztest::internal::MapImpl<Json::Value (*)(const std::map<std::string, Json::Value> &), fuzztest::internal::AssociativeContainerOfImpl<std::map<std::string, Json::Value>, fuzztest::internal::AggregateOfImpl<std::pair<std::string, Json::Value>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<std::string>, fuzztest::Domain<Json::Value>>>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_recursion_group_one_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_flag_one_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::BitFlagCombinationOfImpl<v8::internal::regexp::Flag>, fuzztest::internal::BitFlagCombinationOfImpl<v8::internal::regexp::Flag>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_i32_one_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<int>, fuzztest::internal::ArbitraryImpl<int>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_u8_one_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<std::vector<unsigned char>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::InRangeImpl<char>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::ArbitraryImpl<unsigned char>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_u16_one_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<std::vector<unsigned short>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::InRangeImpl<char>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::ArbitraryImpl<unsigned short>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_u32_one_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_ext_mul_pairwise_tree_one_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<v8::internal::wasm::FuzzExtMulPairwiseTree>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::FuzzExtMulPairwiseTree>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:958:7), fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ArbitraryImpl<bool>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_i8_one_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_constructor_of_closure_one_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_arbitrary_float32_closure() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ReversibleMapImpl<(lambda at ../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc:277:7), (lambda at ../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc:279:7), fuzztest::internal::ArbitraryImpl<unsigned int>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_arbitrary_simd_closure() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ReversibleMapImpl<(lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:651:7), (lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:653:7), fuzztest::internal::AggregateOfImpl<std::array<int, 4>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_string_sequence_container_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::string, fuzztest::internal::ArbitraryImpl<char>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_string_sequence_container_of_impl_2() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::string, fuzztest::internal::InRangeImpl<char>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_value_sequence_container_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<Json::Value>, fuzztest::Domain<Json::Value>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_i32_sequence_container_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<int>, fuzztest::internal::InRangeImpl<int>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_u8_sequence_container_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::ArbitraryImpl<unsigned char>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_u8_sequence_container_of_impl_2() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::InRangeImpl<char>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_u8_sequence_container_of_impl_3() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_u16_sequence_container_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::ArbitraryImpl<unsigned short>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_u16_sequence_container_of_impl_2() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::InRangeImpl<char>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_u16_sequence_container_of_impl_3() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_driver_action_spec_vector() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::DriverActionSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::DriverActionSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DriverActionKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_edge_spec_vector() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::EdgeSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_source_module_spec_vector() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SourceModuleSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::SourceModuleSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::EdgeSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DefaultExportKind>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ThenExportSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::StmtSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_stmt_spec_vector() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::StmtSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_synthetic_module_kind_vector() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SyntheticModuleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::SyntheticModuleKind>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_binop_op_sequence_container_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::FuzzBinopOp>, fuzztest::Domain<v8::internal::wasm::FuzzBinopOp>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_field_type_vector() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_module_sequence_container_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::Module>, fuzztest::Domain<v8::internal::wasm::test::Module>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_recursion_group_sequence_container_of_impl() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::RecursionGroup>, fuzztest::internal::OneOfImpl<fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_sub_type_vector() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_val_type_vector() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_untyped_domain_concept() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::UntypedDomainConcept]"
            .p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_generic_kind_variant() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_function_type_variant() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_num_type_variant() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_pattern_node() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::grammar::InGrammarImpl<fuzztest::internal::grammar::pattern::PatternNode>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_i32_array() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::array<int, 4>]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_u8_array() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::array<unsigned char, 16>]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_simd128_array() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::array<v8::internal::Simd128, 2>]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_simd128_array_2() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::array<v8::internal::Simd128, 3>]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_simd128_array_3() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::array<v8::internal::Simd128, 4>]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_string_pair() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::pair<std::string, Json::Value>]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_i32_tuple_tuple() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<int, int, std::vector<unsigned char>, bool>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_i32_tuple_tuple_2() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<int, int, std::vector<unsigned char>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_i32_tuple_tuple_3() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<int>]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_simd128_tuple() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::array<v8::internal::Simd128, 4>, v8::internal::wasm::FuzzExtMulPairwiseTree, int, bool>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_i32_tuple_set() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::set<int>, std::set<int>>]"
            .p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_string_tuple() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::string, std::string>]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_string_tuple_2() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::string, v8::base::Flags<v8::internal::regexp::Flag>, std::vector<unsigned char>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_string_tuple_3() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::string, v8::base::Flags<v8::internal::regexp::Flag>, std::vector<unsigned short>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_string_tuple_4() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::string>]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_i32_tuple_vector() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::vector<int>, int>]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_module_tuple() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::vector<v8::internal::wasm::test::Module>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_module_graph_spec_tuple() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::(anonymous namespace)::ModuleGraphSpec>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_tuple() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 3>, int, bool>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_tuple_2() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::Float32, v8::internal::Float32>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_tuple_3() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::Float32>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_tuple_4() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::Simd128, std::vector<v8::internal::wasm::FuzzBinopOp>>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_tuple_5() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 4>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, int, bool>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_tuple_6() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 2>, int, unsigned char, int, bool>]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_default_export_kind() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::DefaultExportKind]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_driver_action_kind() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::DriverActionKind]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_driver_action_spec() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::DriverActionSpec]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_edge_kind() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::EdgeKind]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_edge_spec() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::EdgeSpec]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_module_graph_spec() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::ModuleGraphSpec]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_op_kind() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::OpKind]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_source_module_spec() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::SourceModuleSpec]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_stmt_spec() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::StmtSpec]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_synthetic_module_kind() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::SyntheticModuleKind]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_then_export_spec() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::ThenExportSpec]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_then_settle_kind() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::ThenSettleKind]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_wrapper_kind() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::WrapperKind]"
            .p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_flag() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::regexp::Flag]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_binop_op() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::FuzzBinopOp]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_ext_mul_pairwise_op() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::FuzzExtMulPairwiseOp]"
            .p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_ext_mul_pairwise_tree() -> string_view {
    let mut name = string_view::from_value(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::FuzzExtMulPairwiseTree]".p());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_generic_kind() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::GenericKind]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_nullability() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::Nullability]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_value_type() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::ValueType]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::WasmOpcode]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_array_type() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::ArrayType]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_field_type() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::FieldType]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_function_type() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::FunctionType]"
            .p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_module() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::Module]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_num_type() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::NumType]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_recursion_group() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::RecursionGroup]"
            .p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_ref_type() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::RefType]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_struct_type() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::StructType]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_sub_type() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::SubType]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

#[inline]
pub unsafe fn get_type_name_val_type() -> string_view {
    let mut name = string_view::from_value(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::ValType]".p(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(name.p(), prefix);
    consume_suffix(name.p(), suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(name.p());
    name
}

pub unsafe fn get_type_name_if_user_defined_i32_array() -> string_view {
    let type_name = get_type_name_i32_array();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_u8() -> string_view {
    let type_name = get_type_name_u8_array();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_simd128() -> string_view {
    let type_name = get_type_name_simd128_array();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_simd128_2() -> string_view {
    let type_name = get_type_name_simd128_array_2();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_simd128_3() -> string_view {
    let type_name = get_type_name_simd128_array_3();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_string_pair() -> string_view {
    let type_name = get_type_name_string_pair();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_i32_tuple() -> string_view {
    let type_name = get_type_name_i32_tuple_tuple();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_i32_tuple_2() -> string_view {
    let type_name = get_type_name_i32_tuple_tuple_2();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_i32_tuple_3() -> string_view {
    let type_name = get_type_name_i32_tuple_tuple_3();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_simd128_tuple() -> string_view {
    let type_name = get_type_name_simd128_tuple();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_i32_set() -> string_view {
    let type_name = get_type_name_i32_tuple_set();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_string_tuple() -> string_view {
    let type_name = get_type_name_string_tuple();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_string_tuple_2() -> string_view {
    let type_name = get_type_name_string_tuple_2();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_string_tuple_3() -> string_view {
    let type_name = get_type_name_string_tuple_3();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_string_tuple_4() -> string_view {
    let type_name = get_type_name_string_tuple_4();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_i32_vector() -> string_view {
    let type_name = get_type_name_i32_tuple_vector();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_module_vector() -> string_view {
    let type_name = get_type_name_module_tuple();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_module_graph_spec_tuple() -> string_view {
    let type_name = get_type_name_module_graph_spec_tuple();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_wasm_opcode() -> string_view {
    let type_name = get_type_name_wasm_opcode_tuple();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_wasm_opcode_2() -> string_view {
    let type_name = get_type_name_wasm_opcode_tuple_2();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_wasm_opcode_3() -> string_view {
    let type_name = get_type_name_wasm_opcode_tuple_3();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_wasm_opcode_4() -> string_view {
    let type_name = get_type_name_wasm_opcode_tuple_4();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_wasm_opcode_5() -> string_view {
    let type_name = get_type_name_wasm_opcode_tuple_5();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_wasm_opcode_6() -> string_view {
    let type_name = get_type_name_wasm_opcode_tuple_6();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_driver_action_spec() -> string_view {
    let type_name = get_type_name_driver_action_spec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_edge_spec() -> string_view {
    let type_name = get_type_name_edge_spec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_module_graph_spec() -> string_view {
    let type_name = get_type_name_module_graph_spec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_source_module_spec() -> string_view {
    let type_name = get_type_name_source_module_spec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_stmt_spec() -> string_view {
    let type_name = get_type_name_stmt_spec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_then_export_spec() -> string_view {
    let type_name = get_type_name_then_export_spec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_fuzz_binop_op() -> string_view {
    let type_name = get_type_name_fuzz_binop_op();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_fuzz_ext_mul_pairwise_op() -> string_view {
    let type_name = get_type_name_fuzz_ext_mul_pairwise_op();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_fuzz_ext_mul_pairwise_tree() -> string_view {
    let type_name = get_type_name_fuzz_ext_mul_pairwise_tree();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_value_type() -> string_view {
    let type_name = get_type_name_value_type();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_array_type() -> string_view {
    let type_name = get_type_name_array_type();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_field_type() -> string_view {
    let type_name = get_type_name_field_type();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_function_type() -> string_view {
    let type_name = get_type_name_function_type();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_module() -> string_view {
    let type_name = get_type_name_module();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_num_type() -> string_view {
    let type_name = get_type_name_num_type();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_recursion_group() -> string_view {
    let type_name = get_type_name_recursion_group();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_struct_type() -> string_view {
    let type_name = get_type_name_struct_type();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData };
    }
    type_name
}

impl IntegralPrinter {
    #[inline]
    pub unsafe fn print_user_value_u8(&self, v: u8, out: FormatRawSink, mode: PrintMode) {
        self.print_user_value_uint128(Uint128::new(v as i32), out, mode);
    }

    #[inline]
    pub unsafe fn print_user_value_u16(&self, v: u16, out: FormatRawSink, mode: PrintMode) {
        self.print_user_value_uint128(Uint128::new(v as i32), out, mode);
    }

    #[inline]
    pub unsafe fn print_user_value_default_export_kind(
        &self,
        v: DefaultExportKind,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            PrintMode::HumanReadable => {
                format_with_arg(
                    out,
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
                    Ptr::to(&mut get_type_name_default_export_kind()),
                );
            }
            PrintMode::SourceCode => {
                format_with_arg(
                    out,
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".p())),
                    Ptr::to(&mut get_type_name_default_export_kind()),
                );
            }
        }
        self.print_user_value_u8(v as u8, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }

    #[inline]
    pub unsafe fn print_user_value_driver_action_kind(&self, v: DriverActionKind, out: FormatRawSink, mode: PrintMode) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            PrintMode::HumanReadable => {
                format_with_arg(
                    out,
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
                    Ptr::to(&mut get_type_name_driver_action_kind()),
                );
            }
            PrintMode::SourceCode => {
                format_with_arg(
                    out,
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".p())),
                    Ptr::to(&mut get_type_name_driver_action_kind()),
                );
            }
        }
        self.print_user_value_u8(v as u8, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }

    #[inline]
    pub unsafe fn print_user_value_edge_kind(&self, v: EdgeKind, out: FormatRawSink, mode: PrintMode) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            PrintMode::HumanReadable => {
                format_with_arg(
                    out,
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
                    Ptr::to(&mut get_type_name_edge_kind()),
                );
            }
            PrintMode::SourceCode => {
                format_with_arg(
                    out,
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".p())),
                    Ptr::to(&mut get_type_name_edge_kind()),
                );
            }
        }
        self.print_user_value_u8(v as u8, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }

    #[inline]
    pub unsafe fn print_user_value_op_kind(&self, v: OpKind, out: FormatRawSink, mode: PrintMode) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            PrintMode::HumanReadable => {
                format_with_arg(
                    out,
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
                    Ptr::to(&mut get_type_name_op_kind()),
                );
            }
            PrintMode::SourceCode => {
                format_with_arg(
                    out,
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".p())),
                    Ptr::to(&mut get_type_name_op_kind()),
                );
            }
        }
        self.print_user_value_u8(v as u8, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }

    #[inline]
    pub unsafe fn print_user_value_synthetic_module_kind(
        &self,
        v: SyntheticModuleKind,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            PrintMode::HumanReadable => {
                format_with_arg(
                    out,
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
                    Ptr::to(&mut get_type_name_synthetic_module_kind()),
                );
            }
            PrintMode::SourceCode => {
                format_with_arg(
                    out,
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".p())),
                    Ptr::to(&mut get_type_name_synthetic_module_kind()),
                );
            }
        }
        self.print_user_value_u8(v as u8, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }

    #[inline]
    pub unsafe fn print_user_value_then_settle_kind(&self, v: ThenSettleKind, out: FormatRawSink, mode: PrintMode) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            PrintMode::HumanReadable => {
                format_with_arg(
                    out,
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
                    Ptr::to(&mut get_type_name_then_settle_kind()),
                );
            }
            PrintMode::SourceCode => {
                format_with_arg(
                    out,
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".p())),
                    Ptr::to(&mut get_type_name_then_settle_kind()),
                );
            }
        }
        self.print_user_value_u8(v as u8, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }

    #[inline]
    pub unsafe fn print_user_value_wrapper_kind(&self, v: WrapperKind, out: FormatRawSink, mode: PrintMode) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            PrintMode::HumanReadable => {
                format_with_arg(
                    out,
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
                    Ptr::to(&mut get_type_name_wrapper_kind()),
                );
            }
            PrintMode::SourceCode => {
                format_with_arg(
                    out,
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".p())),
                    Ptr::to(&mut get_type_name_wrapper_kind()),
                );
            }
        }
        self.print_user_value_u8(v as u8, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }

    #[inline]
    pub unsafe fn print_user_value_flag(&self, v: Flag, out: FormatRawSink, mode: PrintMode) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            PrintMode::HumanReadable => {
                format_with_arg(
                    out,
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
                    Ptr::to(&mut get_type_name_flag()),
                );
            }
            PrintMode::SourceCode => {
                format_with_arg(
                    out,
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".p())),
                    Ptr::to(&mut get_type_name_flag()),
                );
            }
        }
        self.print_user_value::<_, Int128>(v, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }

    #[inline]
    pub unsafe fn print_user_value_generic_kind(&self, v: GenericKind, out: FormatRawSink, mode: PrintMode) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            PrintMode::HumanReadable => {
                format_with_arg(
                    out,
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
                    Ptr::to(&mut get_type_name_generic_kind()),
                );
            }
            PrintMode::SourceCode => {
                format_with_arg(
                    out,
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".p())),
                    Ptr::to(&mut get_type_name_generic_kind()),
                );
            }
        }
        self.print_user_value::<_, Uint128>(v, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }

    #[inline]
    pub unsafe fn print_user_value_nullability(&self, v: Nullability, out: FormatRawSink, mode: PrintMode) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            PrintMode::HumanReadable => {
                format_with_arg(
                    out,
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
                    Ptr::to(&mut get_type_name_nullability()),
                );
            }
            PrintMode::SourceCode => {
                format_with_arg(
                    out,
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".p())),
                    Ptr::to(&mut get_type_name_nullability()),
                );
            }
        }
        self.print_user_value_bool(!matches!(v, Nullability::NonNullable), out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }

    #[inline]
    pub unsafe fn print_user_value_wasm_opcode(&self, v: WasmOpcode, out: FormatRawSink, mode: PrintMode) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            PrintMode::HumanReadable => {
                format_with_arg(
                    out,
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
                    Ptr::to(&mut get_type_name_wasm_opcode()),
                );
            }
            PrintMode::SourceCode => {
                format_with_arg(
                    out,
                    Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".p())),
                    Ptr::to(&mut get_type_name_wasm_opcode()),
                );
            }
        }
        self.print_user_value::<_, Uint128>(v, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }
}

impl StringPrinter {
    #[inline]
    pub unsafe fn print_user_value_string(self, v: Ptr<string>, out: FormatRawSink, mode: PrintMode) {
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"\"".p())));
                let mut i: i32 = 0;
                for c in rt::values(v.begin().__i, v.end().__i) {
                    if isprint(c as i32) != 0 {
                        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<0x1fffb>::new(c"%c".p())), c.p());
                    } else {
                        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<0x1fffb>::new(c"\\%03o".p())), c.p());
                    }
                    i = i.wrapping_add(1);
                    if i >= Self::MAX_STRING_SIZE {
                        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c" ...".p())));
                        break;
                    }
                }
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"\"".p())));
            }
            PrintMode::SourceCode => {
                // Make sure to properly C-escape strings when printing source code, and
                // explicitly construct a std::string of the right length if there is an
                // embedded NULL character.
                rt::scoped!(
                    string,
                    input = string::with_first_str(v.data(), v.data().add(v.size()), rt::zeroed!(allocator<i8>))
                );
                rt::local!(escaped, string);
                c_escape(escaped.raw(), rt::same_bytes(input.to_basic_string_view()));
                let _escaped = rt::guard(escaped);
                if str_contains_i8(input.to_basic_string_view(), 0) {
                    format_with_2_args(
                        out,
                        Ptr::to(&mut FormatSpecTemplate2::<524292, 655355>::new(c"std::string(\"%s\", %d)".p())),
                        escaped,
                        Ptr::to(&mut v.size()),
                    );
                } else {
                    format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"\"%s\"".p())), escaped);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn print_user_value_u8(self, v: Ptr<vector<u8, allocator<u8>>>, out: FormatRawSink, mode: PrintMode) {
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"\"".p())));
                let mut i: i32 = 0;
                let begin = v.begin();
                let end = v.end();
                while !eq_wrap_iter(begin, end) {
                    let c = *begin.deref() as i8;
                    if isprint(c as i32) != 0 {
                        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<0x1fffb>::new(c"%c".p())), c.p());
                    } else {
                        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<0x1fffb>::new(c"\\%03o".p())), c.p());
                    }
                    i = i.wrapping_add(1);
                    if i >= Self::MAX_STRING_SIZE {
                        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c" ...".p())));
                        break;
                    }
                    begin.inc();
                }
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"\"".p())));
            }
            PrintMode::SourceCode => {
                // Make sure to properly C-escape strings when printing source code, and
                // explicitly construct a std::string of the right length if there is an
                // embedded NULL character.
                rt::scoped!(
                    string,
                    input = string::with_first(v.data(), v.data().add(v.size()), rt::zeroed!(allocator<i8>))
                );
                rt::local!(escaped, string);
                c_escape(escaped.raw(), rt::same_bytes(input.to_basic_string_view()));
                let _escaped = rt::guard(escaped);
                format_with_2_args(
                    out,
                    Ptr::to(&mut FormatSpecTemplate2::<524292, 655355>::new(
                        c"fuzztest::ToByteArray(std::string(\"%s\", %d))".p(),
                    )),
                    escaped,
                    Ptr::to(&mut v.size()),
                );
            }
        }
    }
}

impl AggregatePrinter<AggregateOfImplU8InRangeImplU8, tuple_16<InRangeImpl<u8>>> {
    #[inline]
    pub unsafe fn print_corpus_value(&self, v: Ptr<array<u8, 16>>, out: FormatRawSink, mode: PrintMode) {
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), self.type_name.p());
        self.print_formatted_aggregate_value::<_, _, 16, 0, 0>(
            v,
            out,
            mode,
            string_view::of(c"{"),
            string_view::of(c"}"),
            FunctionRef::new::<AggregatePrinterPrintCorpusValueClosureU8, _>(Ptr::to(
                &mut AggregatePrinterPrintCorpusValueClosureU8 { _empty: 0 },
            )),
        );
    }
}

impl AggregatePrinter<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeElementOfImplSimd128> {
    #[inline]
    pub unsafe fn print_corpus_value(
        &self,
        v: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), self.type_name.p());
        self.print_formatted_aggregate_value::<_, _, 12, 0, 0>(
            v,
            out,
            mode,
            string_view::of(c"{"),
            string_view::of(c"}"),
            FunctionRef::new::<AggregatePrinterPrintCorpusValueClosureU8AggregateOfImpl, _>(Ptr::to(
                &mut AggregatePrinterPrintCorpusValueClosureU8AggregateOfImpl { _empty: 0 },
            )),
        );
    }
}

impl
    AggregatePrinter<
        AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
        TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl,
    >
{
    #[inline]
    pub unsafe fn print_corpus_value(
        &self,
        v: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), self.type_name.p());
        self.print_formatted_aggregate_value::<_, _, 9, 0, 0>(
            v,
            out,
            mode,
            string_view::of(c"{"),
            string_view::of(c"}"),
            FunctionRef::new::<AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode, _>(Ptr::to(
                &mut AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode { _empty: 0 },
            )),
        );
    }
}

impl AggregatePrinterModuleGraphSpec {
    #[inline]
    pub unsafe fn print_corpus_value_module_graph_spec(
        &self,
        v: Ptr<TupleU8ListTupleU8>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        // Prefer the custom printer if there is one.
        rt::temp!(t, ModuleGraphSpec);
        Ptr::to(&mut CustomPrinter { _empty: 0 }).print_user_value::<ModuleGraphSpec>(
            {
                self.domain.get_value_tuple(t.p(), v);
                t.live()
            },
            out,
            mode,
        );
    }
}

impl AggregatePrinter<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleEdgeSpecSequenceContainerOfImpl> {
    #[inline]
    pub unsafe fn print_corpus_value(&self, v: Ptr<TupleU8ListU8>, out: FormatRawSink, mode: PrintMode) {
        // Prefer the custom printer if there is one.
        rt::temp!(t, SourceModuleSpec);
        Ptr::to(&mut CustomPrinter { _empty: 0 }).print_user_value::<SourceModuleSpec>(
            {
                self.domain.get_value(t.p(), v);
                t.live()
            },
            out,
            mode,
        );
    }
}

impl AggregatePrinter<AggregateOfImplOpKind, TupleWrapperKind> {
    #[inline]
    pub unsafe fn print_corpus_value_stmt_spec(
        &self,
        v: Ptr<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        // Prefer the custom printer if there is one.
        Ptr::to(&mut CustomPrinter { _empty: 0 }).print_user_value(Ptr::to(&mut self.domain.get_value(v)), out, mode);
    }
}

impl AggregatePrinter<AggregateOfImplU8ArbitraryImpl, TupleThenSettleKind> {
    #[inline]
    pub unsafe fn print_corpus_value_then_export_spec(
        &self,
        v: Ptr<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        // Prefer the custom printer if there is one.
        Ptr::to(&mut CustomPrinter { _empty: 0 }).print_user_value(Ptr::to(&mut self.domain.get_value(v)), out, mode);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintCorpusValueClosureU8AggregateOfImpl {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintCorpusValueClosureU8 {
    pub _empty: u8,
}

impl AggregatePrinterPrintCorpusValueClosureU8 {
    #[inline]
    pub unsafe fn call(&self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), element.p());
    }
}

impl AggregatePrinterPrintCorpusValueClosureU8AggregateOfImpl {
    #[inline]
    pub unsafe fn call(&self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), element.p());
    }
}

impl AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode {
    #[inline]
    pub unsafe fn call(&self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), element.p());
    }
}

impl AggregatePrinter<AggregateOfImplSimd128, TupleSimd128Domain> {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_simd128(
        &self,
        v: Ptr<TupleCopyableAnyCopyableAny>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value_9(v, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureSimd128 {
            this_: self.p(),
            bound: bound.p(),
            mode: mode.p(),
            element_formatter: element_formatter.p(),
            out: out.p(),
        };
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), prefix.p());
        apply_index_print_formatted_aggregate_value_closure_2(
            AggregatePrinterPrintFormattedAggregateValueClosureSimd128_2 { print_one: print_one.p() },
        );
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), suffix.p());
    }
}

impl AggregatePrinter<AggregateOfImplStringValue, TupleStringArbitraryImplValue> {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_string_arbitrary_impl(
        &self,
        v: Ptr<TupleStringBasicStringCopyableAny>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value_12(v, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureStringPair {
            this_: self.p(),
            bound: bound.p(),
            mode: mode.p(),
            element_formatter: element_formatter.p(),
            out: out.p(),
        };
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), prefix.p());
        apply_index_print_formatted_aggregate_value_closure_2_5(
            AggregatePrinterPrintFormattedAggregateValueClosureStringPair_2 { print_one: print_one.p() },
        );
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), suffix.p());
    }
}

impl AggregatePrinter<AggregateOfImplI32, TupleInRangeImpl<InRangeImpl<i32>>> {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_i32(
        &self,
        v: Ptr<tuple_1_2>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value_3(v, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureI32 {
            this_: self.p(),
            bound: bound.p(),
            mode: mode.p(),
            element_formatter: element_formatter.p(),
            out: out.p(),
        };
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), prefix.p());
        apply_index_print_formatted_aggregate_value_closure_1(
            AggregatePrinterPrintFormattedAggregateValueClosureI32_2 { print_one: print_one.p() },
        );
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), suffix.p());
    }
}

impl AggregatePrinter<AggregateOfImplI32Set, TupleI32SetAssociativeContainerOfImpl> {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_i32_set(
        &self,
        v: Ptr<TupleListList<list<i32, allocator<i32>>>>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value_8(v, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosure_2::<
            AggregateOfImplI32Set,
            TupleI32SetAssociativeContainerOfImpl,
            TupleI32List,
        > {
            this_: self.p(),
            bound: bound.p(),
            mode: mode.p(),
            element_formatter: element_formatter.p(),
            out: out.p(),
        };
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), prefix.p());
        apply_index_print_formatted_aggregate_value_closure_2_6(AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplI32Set,
            TupleI32SetAssociativeContainerOfImpl,
            TupleI32List,
        > {
            print_one: print_one.p(),
        });
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), suffix.p());
    }
}

impl
    AggregatePrinter<
        AggregateOfImplStringStringSequenceContainerOfImpl,
        TupleSequenceContainerOfImpl<SequenceContainerOfImplI8InRangeImpl>,
    >
{
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_string_sequence_container_of_impl(
        &self,
        v: Ptr<TupleStringBasicStringString>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value_13(v, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureStringTuple {
            this_: self.p(),
            bound: bound.p(),
            mode: mode.p(),
            element_formatter: element_formatter.p(),
            out: out.p(),
        };
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), prefix.p());
        apply_index_print_formatted_aggregate_value_closure_2_3(
            AggregatePrinterPrintFormattedAggregateValueClosureStringTuple_2 { print_one: print_one.p() },
        );
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), suffix.p());
    }
}

impl AggregatePrinter<AggregateOfImplStringStringBasicString, TupleStringArbitraryImplString> {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_string_basic_string(
        &self,
        v: Ptr<TupleStringBasicStringI8>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value_2(v, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosure_2::<
            AggregateOfImplStringStringBasicString,
            TupleStringArbitraryImplString,
            tuple_1<Ptr<string>>,
        > {
            this_: self.p(),
            bound: bound.p(),
            mode: mode.p(),
            element_formatter: element_formatter.p(),
            out: out.p(),
        };
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), prefix.p());
        apply_index_print_formatted_aggregate_value_closure_1_2(AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplStringStringBasicString,
            TupleStringArbitraryImplString,
            tuple_1<Ptr<string>>,
        > {
            print_one: print_one.p(),
        });
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), suffix.p());
    }
}

impl AggregatePrinter<AggregateOfImplFn, TupleFnMapImpl> {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_fn(
        &self,
        v: Ptr<TupleTuple<TupleCopyableAny>>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value_7(v, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosure_2::<
            AggregateOfImplFn,
            TupleFnMapImpl,
            tuple_1<Ptr<TupleCopyableAny>>,
        > {
            this_: self.p(),
            bound: bound.p(),
            mode: mode.p(),
            element_formatter: element_formatter.p(),
            out: out.p(),
        };
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), prefix.p());
        apply_index_print_formatted_aggregate_value_closure_1_4(AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplFn,
            TupleFnMapImpl,
            tuple_1<Ptr<TupleCopyableAny>>,
        > {
            print_one: print_one.p(),
        });
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), suffix.p());
    }
}

impl AggregatePrinter<AggregateOfImplI32Vector, TupleI32VectorSequenceContainerOfImpl> {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_i32_vector(
        &self,
        v: Ptr<TupleI32VectorI32>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value_14(v, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosure_2::<
            AggregateOfImplI32Vector,
            TupleI32VectorSequenceContainerOfImpl,
            TupleI32Vector,
        > {
            this_: self.p(),
            bound: bound.p(),
            mode: mode.p(),
            element_formatter: element_formatter.p(),
            out: out.p(),
        };
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), prefix.p());
        apply_index_print_formatted_aggregate_value_closure_2_2(AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplI32Vector,
            TupleI32VectorSequenceContainerOfImpl,
            TupleI32Vector,
        > {
            print_one: print_one.p(),
        });
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), suffix.p());
    }
}

impl AggregatePrinter<AggregateOfImplModule, TupleVector<SequenceContainerOfImplModule>> {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_module(
        &self,
        v: Ptr<TupleList<list<CopyableAny, allocator<CopyableAny>>>>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value(v, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureModule {
            this_: self.p(),
            bound: bound.p(),
            mode: mode.p(),
            element_formatter: element_formatter.p(),
            out: out.p(),
        };
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), prefix.p());
        apply_index_print_formatted_aggregate_value_closure_1_5(
            AggregatePrinterPrintFormattedAggregateValueClosureModule_2 { print_one: print_one.p() },
        );
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), suffix.p());
    }
}

impl AggregatePrinter<AggregateOfImplModuleGraphSpec, TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>> {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_module_graph_spec(
        &self,
        v: Ptr<TupleU8Tuple>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value_4(v, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureSourceModuleSpec {
            this_: self.p(),
            bound: bound.p(),
            mode: mode.p(),
            element_formatter: element_formatter.p(),
            out: out.p(),
        };
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), prefix.p());
        apply_index_print_formatted_aggregate_value_closure_1_8(
            AggregatePrinterPrintFormattedAggregateValueClosureSourceModuleSpec_2 { print_one: print_one.p() },
        );
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), suffix.p());
    }
}

impl AggregatePrinter<AggregateOfImplWasmOpcode, TupleWasmOpcodeElementOfImplFloat32> {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_wasm_opcode(
        &self,
        v: Ptr<TupleElementOfImplCorpusTypeCopyableAny>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value_10(v, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcode {
            this_: self.p(),
            bound: bound.p(),
            mode: mode.p(),
            element_formatter: element_formatter.p(),
            out: out.p(),
        };
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), prefix.p());
        apply_index_print_formatted_aggregate_value_closure_2_8(
            AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcode_2 { print_one: print_one.p() },
        );
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), suffix.p());
    }
}

impl AggregatePrinterDriverActionSpec {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_driver_action_kind(
        &self,
        v: Ptr<TupleElementOfImplCorpusTypeU8>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value_11(v, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureDriverActionKind {
            this_: self.p(),
            bound: bound.p(),
            mode: mode.p(),
            element_formatter: element_formatter.p(),
            out: out.p(),
        };
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), prefix.p());
        apply_index_print_formatted_aggregate_value_closure_2_7(
            AggregatePrinterPrintFormattedAggregateValueClosureDriverActionKind_2 { print_one: print_one.p() },
        );
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), suffix.p());
    }
}

impl AggregatePrinter<AggregateOfImplU8, TupleU8ArbitraryImpl> {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_u8(
        &self,
        v: Ptr<TupleU8ElementOfImplCorpusType>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value_15(v, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureU8 {
            this_: self.p(),
            bound: bound.p(),
            mode: mode.p(),
            element_formatter: element_formatter.p(),
            out: out.p(),
        };
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), prefix.p());
        apply_index_print_formatted_aggregate_value_closure_2_4(
            AggregatePrinterPrintFormattedAggregateValueClosureU8_2 { print_one: print_one.p() },
        );
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), suffix.p());
    }
}

impl AggregatePrinter<AggregateOfImplYes, TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>> {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_field_type(
        &self,
        v: Ptr<TupleElementOfImplCorpusTypeTuple>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value_5(v, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureConstructorOfClosureOneOfImpl {
            this_: self.p(),
            bound: bound.p(),
            mode: mode.p(),
            element_formatter: element_formatter.p(),
            out: out.p(),
        };
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), prefix.p());
        apply_index_print_formatted_aggregate_value_closure_1_6(
            AggregatePrinterPrintFormattedAggregateValueClosureConstructorOfClosureOneOfImpl_2 {
                print_one: print_one.p(),
            },
        );
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), suffix.p());
    }
}

impl AggregatePrinter<AggregateOfImplConstructorOfClosure, TupleConstructorOfClosureOneOfImpl> {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_constructor_of_closure(
        &self,
        v: Ptr<TupleElementOfImplCorpusTypeVariantVariant>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value_17(v, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureConstructorOfClosure {
            this_: self.p(),
            bound: bound.p(),
            mode: mode.p(),
            element_formatter: element_formatter.p(),
            out: out.p(),
        };
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), prefix.p());
        apply_index_print_formatted_aggregate_value_closure_2_10(
            AggregatePrinterPrintFormattedAggregateValueClosureConstructorOfClosure_2 { print_one: print_one.p() },
        );
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), suffix.p());
    }
}

impl
    AggregatePrinter<
        AggregateOfImplValType,
        TupleSequenceContainerOfImpl<SequenceContainerOfImplConstructorOfClosureValType>,
    >
{
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_val_type(
        &self,
        v: Ptr<
            TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
        >,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value_8(v, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosure_2::<
            AggregateOfImplValType,
            TupleSequenceContainerOfImpl<SequenceContainerOfImplConstructorOfClosureValType>,
            TupleElementOfImplCorpusTypeList,
        > {
            this_: self.p(),
            bound: bound.p(),
            mode: mode.p(),
            element_formatter: element_formatter.p(),
            out: out.p(),
        };
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), prefix.p());
        apply_index_print_formatted_aggregate_value_closure_2_9(AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplValType,
            TupleSequenceContainerOfImpl<SequenceContainerOfImplConstructorOfClosureValType>,
            TupleElementOfImplCorpusTypeList,
        > {
            print_one: print_one.p(),
        });
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), suffix.p());
    }
}

impl AggregatePrinter<AggregateOfImplRecursionGroup, TupleVector<SequenceContainerOfImplRecursionGroup>> {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_recursion_group(
        &self,
        v: Ptr<TupleList<list<VariantVariant, allocator<VariantVariant>>>>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value(v, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureRecursionGroup {
            this_: self.p(),
            bound: bound.p(),
            mode: mode.p(),
            element_formatter: element_formatter.p(),
            out: out.p(),
        };
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), prefix.p());
        apply_index_print_formatted_aggregate_value_closure_1_9(
            AggregatePrinterPrintFormattedAggregateValueClosureRecursionGroup_2 { print_one: print_one.p() },
        );
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), suffix.p());
    }
}

impl AggregatePrinter<AggregateOfImpl_2, TupleValueTypeElementOfImpl> {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_value_type(
        &self,
        v: Ptr<tuple_1_3>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value_6(v, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosure_2::<
            AggregateOfImpl_2,
            TupleValueTypeElementOfImpl,
            tuple_1<Ptr<usize>>,
        > {
            this_: self.p(),
            bound: bound.p(),
            mode: mode.p(),
            element_formatter: element_formatter.p(),
            out: out.p(),
        };
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), prefix.p());
        apply_index_print_formatted_aggregate_value_closure_1_3(AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImpl_2,
            TupleValueTypeElementOfImpl,
            tuple_1<Ptr<usize>>,
        > {
            print_one: print_one.p(),
        });
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), suffix.p());
    }
}

impl AggregatePrinter<AggregateOfImplSubType, TupleSubTypeSequenceContainerOfImpl> {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_sub_type(
        &self,
        v: Ptr<TupleVariant>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value_16(v, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosure_2::<
            AggregateOfImplSubType,
            TupleSubTypeSequenceContainerOfImpl,
            TupleTuple_2,
        > {
            this_: self.p(),
            bound: bound.p(),
            mode: mode.p(),
            element_formatter: element_formatter.p(),
            out: out.p(),
        };
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), prefix.p());
        apply_index_print_formatted_aggregate_value_closure_2_11(
            AggregatePrinterPrintFormattedAggregateValueClosure::<
                AggregateOfImplSubType,
                TupleSubTypeSequenceContainerOfImpl,
                TupleTuple_2,
            > {
                print_one: print_one.p(),
            },
        );
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), suffix.p());
    }
}

impl AggregatePrinter<AggregateOfImplFieldType, TupleVector<SequenceContainerOfImplFieldType>> {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_field_type_vector(
        &self,
        v: Ptr<
            TupleList<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >,
        >,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value(v, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureFieldType {
            this_: self.p(),
            bound: bound.p(),
            mode: mode.p(),
            element_formatter: element_formatter.p(),
            out: out.p(),
        };
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), prefix.p());
        apply_index_print_formatted_aggregate_value_closure_1_7(
            AggregatePrinterPrintFormattedAggregateValueClosureFieldType_2 { print_one: print_one.p() },
        );
        format_with_arg(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s".p())), suffix.p());
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl {
    #[inline]
    pub unsafe fn call_u8(&self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value_in_range_impl(
            get_copy_u8_in_range_impl_0(self.this_.inner),
            *get_mut_0_8(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<0>(), str_out.to_basic_string_view());
    }

    #[inline]
    pub unsafe fn call_u8_2(&self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value_in_range_impl(
            get_copy_u8_in_range_impl_1(self.this_.inner),
            *get_mut_1_7(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<1>(), str_out.to_basic_string_view());
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainArray {
    #[inline]
    pub unsafe fn call_simd128_array(&self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value_domain(
            get_copy_0_tuple(self.this_.inner),
            get_mut_0_4(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<0>(), str_out.to_basic_string_view());
    }

    #[inline]
    pub unsafe fn call_simd128_array_2(&self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value_domain(
            get_copy_1_tuple(self.this_.inner),
            get_mut_1_4(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<1>(), str_out.to_basic_string_view());
    }

    #[inline]
    pub unsafe fn call_simd128_array_3(&self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value_domain(
            get_copy_2_2(self.this_.inner),
            get_mut_2_4(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<2>(), str_out.to_basic_string_view());
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainDomain {
    #[inline]
    pub unsafe fn call_simd128_domain(&self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value_domain(
            get_copy_0_2(self.this_.inner),
            get_mut_0_tuple_2(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<0>(), str_out.to_basic_string_view());
    }

    #[inline]
    pub unsafe fn call_simd128_domain_2(&self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value_domain(
            get_copy_1_2(self.this_.inner),
            get_mut_1_tuple_2(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<1>(), str_out.to_basic_string_view());
    }

    #[inline]
    pub unsafe fn call_simd128_domain_3(&self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value_domain(
            get_copy_2_tuple(self.this_.inner),
            get_mut_2_tuple_2(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<2>(), str_out.to_basic_string_view());
    }

    #[inline]
    pub unsafe fn call_simd128_domain_4(&self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value_domain(
            get_copy_3_2(self.this_.inner),
            get_mut_3_tuple_2(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<3>(), str_out.to_basic_string_view());
    }
}

impl
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplI32InRangeImplSimd128,
        TupleSimd128AggregateOfImpl,
        TupleCopyableAnyTuple,
    >
{
    #[inline]
    pub unsafe fn call_bool(&self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value_aggregate_of_impl::<_, _, _, _, _, _, _, CopyableAny, CopyableAny, CopyableAny, CopyableAny, 0, 0>(
            get_copy_0_3(self.this_.inner),
            get_mut_0_tuple_2(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<0>(), str_out.to_basic_string_view());
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeElementOfImpl {
    #[inline]
    pub unsafe fn call_fuzz_binop_op(&self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value_filter_impl(
            get_copy_2::<3, _, _, _, _, FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>, 168>(self.this_.inner),
            get_mut_3_tuple_2(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<3>(), str_out.to_basic_string_view());
    }
}

impl
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplWasmOpcodeElementOfImplSimd128,
        TupleWasmOpcodeElementOfImplSimd128,
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8,
    >
{
    #[inline]
    pub unsafe fn call_simd128_aggregate_of_impl(&self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value_wasm_opcode_element_of_impl(
            get_copy_0_8(self.this_.inner),
            *get_mut_0_10(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<0>(), str_out.to_basic_string_view());
    }

    #[inline]
    pub unsafe fn call_simd128_aggregate_of_impl_2(&self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value_wasm_opcode_element_of_impl(
            get_copy_1_8(self.this_.inner),
            *get_mut_1_10(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<1>(), str_out.to_basic_string_view());
    }
}

impl
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
        TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl,
        TupleElementOfImplCorpusTypeElementOfImplCorpusType,
    >
{
    #[inline]
    pub unsafe fn call_wasm_opcode(&self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value_wasm_opcode_element_of_impl(
            get_copy_0_9(self.this_.inner),
            *get_mut_0_9(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<0>(), str_out.to_basic_string_view());
    }

    #[inline]
    pub unsafe fn call_wasm_opcode_2(&self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value_wasm_opcode_element_of_impl(
            get_copy_1_9(self.this_.inner),
            *get_mut_1_9(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<1>(), str_out.to_basic_string_view());
    }
}

impl
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplU8InRangeImplSourceModuleSpec,
        TupleEdgeSpecSequenceContainerOfImpl,
        TupleU8List,
    >
{
    #[inline]
    pub unsafe fn call_then_export_spec_aggregate_of_impl(&self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value::<_, _, vector<EdgeSpec, allocator<EdgeSpec>>, AggregateOfImplU8, bool, optional_2<bool>>(
            get_copy_0_6(self.this_.inner),
            get_mut_0_6(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<0>(), str_out.to_basic_string_view());
    }

    #[inline]
    pub unsafe fn call_then_export_spec_aggregate_of_impl_2(&self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value_element_of_impl(
            get_copy_1_7(self.this_.inner),
            *get_mut_1_11(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<1>(), str_out.to_basic_string_view());
    }

    #[inline]
    pub unsafe fn call_then_export_spec_aggregate_of_impl_3(&self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value_in_range_impl(
            get_copy_tuple::<2, _, _, _, _, _, InRangeImpl<u8>, 464>(self.this_.inner),
            *get_mut_2_6(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<2>(), str_out.to_basic_string_view());
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureOpKind {
    #[inline]
    pub unsafe fn call_then_export_spec(&self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value_arbitrary_impl(
            get_copy_2_3::<_, _, _, 160>(self.this_.inner),
            *get_mut_2_4(self.bound),
            FormatRawSink::new(str_out.p()),
            *self.mode,
        );
        self.element_formatter.call_format_raw_sink(*self.out, i.to_value_type::<2>(), str_out.to_basic_string_view());
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl_2 {
    #[inline]
    pub unsafe fn call_with_16_args(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
        is_5: integral_constant<usize>,
        is_6: integral_constant<usize>,
        is_7: integral_constant<usize>,
        is_8: integral_constant<usize>,
        is_9: integral_constant<usize>,
        is_10: integral_constant<usize>,
        is_11: integral_constant<usize>,
        is_12: integral_constant<usize>,
        is_13: integral_constant<usize>,
        is_14: integral_constant<usize>,
        is_15: integral_constant<usize>,
        is_16: integral_constant<usize>,
    ) {
        self.print_one.call_u8(is);
        self.print_one.call_u8_2(is_2);
        self.print_one.call::<272, 2, 16>(is_3);
        self.print_one.call::<408, 3, 24>(is_4);
        self.print_one.call::<544, 4, 32>(is_5);
        self.print_one.call::<680, 5, 40>(is_6);
        self.print_one.call::<816, 6, 48>(is_7);
        self.print_one.call::<952, 7, 56>(is_8);
        self.print_one.call::<1088, 8, 64>(is_9);
        self.print_one.call::<1224, 9, 72>(is_10);
        self.print_one.call::<1360, 10, 80>(is_11);
        self.print_one.call::<1496, 11, 88>(is_12);
        self.print_one.call::<1632, 12, 96>(is_13);
        self.print_one.call::<1768, 13, 104>(is_14);
        self.print_one.call::<1904, 14, 112>(is_15);
        self.print_one.call::<2040, 15, 120>(is_16);
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainDomain_2 {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        self.print_one.call_simd128_domain(is);
        self.print_one.call_simd128_domain_2(is_2);
        self.print_one.call_simd128_domain_3(is_3);
        self.print_one.call_simd128_domain_4(is_4);
    }
}

impl
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplU8SequenceContainerOfImplBool,
        TupleI32ArbitraryImplBool,
        TupleI32I32,
    >
{
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        self.print_one.call(is);
        self.print_one.call_3(is_2);
        self.print_one.call_5::<224>(is_3);
        self.print_one.call_2::<584>(is_4);
    }
}

impl
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplU8SequenceContainerOfImplI32,
        TupleI32ArbitraryImplI32,
        TupleI32I32_2,
    >
{
    #[inline]
    pub unsafe fn call_with_3_args_i32(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        self.print_one.call_3(is);
        self.print_one.call_5(is_2);
        self.print_one.call::<224>(is_3);
    }
}

impl
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplI32InRangeImplSimd128,
        TupleSimd128AggregateOfImpl,
        TupleCopyableAnyTuple,
    >
{
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        self.print_one.call_bool(is);
        self.print_one.call_6(is_2);
        self.print_one.call_4::<96>(is_3);
        self.print_one.call_2::<232>(is_4);
    }
}

impl
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplI32InRangeImplWasmOpcode,
        TupleWasmOpcodeElementOfImplBool,
        TupleElementOfImplCorpusTypeCopyableAnyTuple,
    >
{
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        self.print_one.call(is);
        self.print_one.call_6(is_2);
        self.print_one.call_4::<160>(is_3);
        self.print_one.call_2::<296>(is_4);
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureFloat32_2 {
    #[inline]
    pub unsafe fn call_with_3_args_wasm_opcode(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        self.print_one.call_3(is);
        self.print_one.call_2(is_2);
        self.print_one.call::<88>(is_3);
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcode_2 {
    #[inline]
    pub unsafe fn call_with_2_args_wasm_opcode(&self, is: integral_constant<usize>, is_2: integral_constant<usize>) {
        self.print_one.call_2::<ElementOfImplWasmOpcode, _, 0>(is);
        self.print_one.call::<Domain<Float32>, CopyableAny, 1>(is_2);
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeElementOfImpl_2 {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        self.print_one.call(is);
        self.print_one.call_3(is_2);
        self.print_one.call_5::<160>(is_3);
        self.print_one.call_fuzz_binop_op(is_4);
    }
}

impl
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplWasmOpcodeElementOfImplSimd128,
        TupleWasmOpcodeElementOfImplSimd128,
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8,
    >
{
    #[inline]
    pub unsafe fn call_with_12_args(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
        is_5: integral_constant<usize>,
        is_6: integral_constant<usize>,
        is_7: integral_constant<usize>,
        is_8: integral_constant<usize>,
        is_9: integral_constant<usize>,
        is_10: integral_constant<usize>,
        is_11: integral_constant<usize>,
        is_12: integral_constant<usize>,
    ) {
        self.print_one.call_simd128_aggregate_of_impl(is);
        self.print_one.call_simd128_aggregate_of_impl_2(is_2);
        self.print_one.call_2::<ElementOfImplWasmOpcode, _, 160, 2, 16>(is_3);
        self.print_one.call::<AggregateOfImplSimd128DomainSimd128Domain, tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, CopyableAny, 240, 3, 24>(is_4);
        self.print_one.call::<AggregateOfImplU8InRangeImplU8, array<u8, 16>, _, 328, 4, 32>(is_5);
        self.print_one.call::<AggregateOfImplU8InRangeImplU8, array<u8, 16>, _, 2560, 5, 40>(is_6);
        self.print_one.call::<AggregateOfImplU8InRangeImplU8, array<u8, 16>, _, 4792, 6, 48>(is_7);
        self.print_one.call::<AggregateOfImplU8InRangeImplU8, array<u8, 16>, _, 7024, 7, 56>(is_8);
        self.print_one.call::<AggregateOfImplU8InRangeImplU8, array<u8, 16>, _, 9256, 8, 64>(is_9);
        self.print_one.call::<AggregateOfImplU8InRangeImplU8, array<u8, 16>, _, 11488, 9, 72>(is_10);
        self.print_one.call_2::<InRangeImpl<i32>, _, 13720, 10, 80>(is_11);
        self.print_one.call_2::<ArbitraryImplBool, _, 13856, 11, 88>(is_12);
    }
}

impl
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
        TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl,
        TupleElementOfImplCorpusTypeElementOfImplCorpusType,
    >
{
    #[inline]
    pub unsafe fn call_with_9_args(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
        is_5: integral_constant<usize>,
        is_6: integral_constant<usize>,
        is_7: integral_constant<usize>,
        is_8: integral_constant<usize>,
        is_9: integral_constant<usize>,
    ) {
        self.print_one.call_wasm_opcode(is);
        self.print_one.call_wasm_opcode_2(is_2);
        self.print_one.call::<ElementOfImplWasmOpcode, _, 160, 2, 16>(is_3);
        self.print_one.call::<ElementOfImplWasmOpcode, _, 240, 3, 24>(is_4);
        self.print_one.call_2::<AggregateOfImplSimd128, TupleCopyableAnyCopyableAny, 320, 4, 32>(is_5);
        self.print_one.call_2::<OneOfImplI32, variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>, 392, 5, 40>(is_6);
        self.print_one.call::<InRangeImpl<u8>, _, 640, 6, 48>(is_7);
        self.print_one.call::<InRangeImpl<i32>, _, 776, 7, 56>(is_8);
        self.print_one.call::<ArbitraryImplBool, _, 912, 8, 64>(is_9);
    }
}

impl
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplU8InRangeImplSourceModuleSpec,
        TupleEdgeSpecSequenceContainerOfImpl,
        TupleU8List,
    >
{
    #[inline]
    pub unsafe fn call_with_5_args(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
        is_5: integral_constant<usize>,
    ) {
        self.print_one.call_then_export_spec_aggregate_of_impl(is);
        self.print_one.call_then_export_spec_aggregate_of_impl_2(is_2);
        self.print_one.call_then_export_spec_aggregate_of_impl_3(is_3);
        self.print_one.call::<AggregateOfImplU8ArbitraryImpl, tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, 600, 3>(is_4);
        self.print_one.call::<SequenceContainerOfImplStmtSpec, ListElementOfImplCorpusType, 928, 4>(is_5);
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureOpKind_2 {
    #[inline]
    pub unsafe fn call_with_3_args_then_export_spec(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        self.print_one.call_3(is);
        self.print_one.call_5(is_2);
        self.print_one.call_then_export_spec(is_3);
    }
}

impl VariantPrinterPrintCorpusValueClosure<TupleValueDomainDomain, VariantCopyableAny> {
    #[inline]
    pub unsafe fn call_copyable_any(&self, i: integral_constant<usize>) {
        print_value_domain(get_copy_0_2(self.this_.inner), get::<0, _, CopyableAny, ()>(self.v), *self.out, *self.mode);
    }
}

impl
    VariantPrinterPrintCorpusValueClosure<
        TupleFuzzExtMulPairwiseTree,
        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
    >
{
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type(&self, i: integral_constant<usize>) {
        print_value_element_of_impl_2(
            get_copy_0_tuple_2(self.this_.inner),
            *get::<0, _, ElementOfImplCorpusType, ()>(self.v),
            *self.out,
            *self.mode,
        );
    }

    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type_2(&self, i: integral_constant<usize>) {
        print_value_element_of_impl_2(
            get_copy_1_tuple_2(self.this_.inner),
            *get::<1, _, ElementOfImplCorpusType, ()>(self.v),
            *self.out,
            *self.mode,
        );
    }
}

impl MappedPrinter<ArbitraryJsonPrimitiveClosure<bool>, TupleBoolArbitraryImpl> {
    #[inline]
    pub unsafe fn print_corpus_value_bool(
        &self,
        corpus_value: Ptr<TupleBool>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        rt::object!(Value, mut value = apply_index_1_2::<MappedPrinterPrintCorpusValueClosure<ArbitraryJsonPrimitiveClosure<bool>, TupleBoolArbitraryImpl, TupleBool>, Value, (), (), ()>(MappedPrinterPrintCorpusValueClosure::<ArbitraryJsonPrimitiveClosure<bool>, TupleBoolArbitraryImpl, TupleBool> { this_: self.p(), corpus_value }));
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                Ptr::to(&mut autodetect_type_printer_2()).print_user_value(value.p(), out, mode);
            }
            PrintMode::SourceCode => {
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
                let print_one = MappedPrinterPrintCorpusValueClosure_3::<
                    ArbitraryJsonPrimitiveClosure<bool>,
                    TupleBoolArbitraryImpl,
                    TupleBool,
                > {
                    out: out.p(),
                    this_: self.p(),
                    corpus_value,
                    mode: mode.p(),
                };
                apply_index_print_corpus_value_closure_3(MappedPrinterPrintCorpusValueClosure_2::<
                    ArbitraryJsonPrimitiveClosure<bool>,
                    TupleBoolArbitraryImpl,
                    TupleBool,
                > {
                    print_one: print_one.p(),
                });
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }
}

impl MappedPrinter<ArbitraryJsonPrimitiveClosure<f64>, TupleF64ArbitraryImpl> {
    #[inline]
    pub unsafe fn print_corpus_value_f64(
        &self,
        corpus_value: Ptr<TupleF64>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        rt::object!(Value, mut value = apply_index_1_2::<MappedPrinterPrintCorpusValueClosure<ArbitraryJsonPrimitiveClosure<f64>, TupleF64ArbitraryImpl, TupleF64>, Value, (), (), ()>(MappedPrinterPrintCorpusValueClosure::<ArbitraryJsonPrimitiveClosure<f64>, TupleF64ArbitraryImpl, TupleF64> { this_: self.p(), corpus_value }));
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                Ptr::to(&mut autodetect_type_printer_2()).print_user_value(value.p(), out, mode);
            }
            PrintMode::SourceCode => {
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
                let print_one = MappedPrinterPrintCorpusValueClosure_3::<
                    ArbitraryJsonPrimitiveClosure<f64>,
                    TupleF64ArbitraryImpl,
                    TupleF64,
                > {
                    out: out.p(),
                    this_: self.p(),
                    corpus_value,
                    mode: mode.p(),
                };
                apply_index_print_corpus_value_closure_4(MappedPrinterPrintCorpusValueClosure_2::<
                    ArbitraryJsonPrimitiveClosure<f64>,
                    TupleF64ArbitraryImpl,
                    TupleF64,
                > {
                    print_one: print_one.p(),
                });
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }
}

impl MappedPrinter<ArbitraryJsonPrimitiveClosure<string>, TupleStringArbitraryImplString> {
    #[inline]
    pub unsafe fn print_corpus_value_string(
        &self,
        corpus_value: Ptr<TupleStringBasicStringI8>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        rt::object!(Value, mut value = apply_index_1_2::<MappedPrinterPrintCorpusValueClosure<ArbitraryJsonPrimitiveClosure<string>, TupleStringArbitraryImplString, TupleStringBasicStringI8>, Value, (), (), ()>(MappedPrinterPrintCorpusValueClosure::<ArbitraryJsonPrimitiveClosure<string>, TupleStringArbitraryImplString, TupleStringBasicStringI8> { this_: self.p(), corpus_value }));
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                Ptr::to(&mut autodetect_type_printer_2()).print_user_value(value.p(), out, mode);
            }
            PrintMode::SourceCode => {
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
                let print_one = MappedPrinterPrintCorpusValueClosure_3::<
                    ArbitraryJsonPrimitiveClosure<string>,
                    TupleStringArbitraryImplString,
                    TupleStringBasicStringI8,
                > {
                    out: out.p(),
                    this_: self.p(),
                    corpus_value,
                    mode: mode.p(),
                };
                apply_index_print_corpus_value_closure_11(MappedPrinterPrintCorpusValueClosure_2::<
                    ArbitraryJsonPrimitiveClosure<string>,
                    TupleStringArbitraryImplString,
                    TupleStringBasicStringI8,
                > {
                    print_one: print_one.p(),
                });
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }
}

impl MappedPrinter<ArbitraryFlagsClosure_2, TupleOneOfImpl<OneOfImplFlag>> {
    #[inline]
    pub unsafe fn print_corpus_value_flag(
        &self,
        corpus_value: Ptr<TupleFlagVariant>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = apply_index_1::<_, Flags<i32, i32, i32>>(MappedPrinterPrintCorpusValueClosure::<
            ArbitraryFlagsClosure_2,
            TupleOneOfImpl<OneOfImplFlag>,
            TupleFlagVariant,
        > {
            this_: self.p(),
            corpus_value,
        });
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                Ptr::to(&mut autodetect_type_printer_2()).print_user_value(value.p(), out, mode);
            }
            PrintMode::SourceCode => {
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
                let print_one = MappedPrinterPrintCorpusValueClosure_3::<
                    ArbitraryFlagsClosure_2,
                    TupleOneOfImpl<OneOfImplFlag>,
                    TupleFlagVariant,
                > {
                    out: out.p(),
                    this_: self.p(),
                    corpus_value,
                    mode: mode.p(),
                };
                apply_index_print_corpus_value_closure_9(MappedPrinterPrintCorpusValueClosure_2::<
                    ArbitraryFlagsClosure_2,
                    TupleOneOfImpl<OneOfImplFlag>,
                    TupleFlagVariant,
                > {
                    print_one: print_one.p(),
                });
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }
}

impl MappedPrinterArbitraryBytesClosure_2 {
    #[inline]
    pub unsafe fn print_corpus_value_i8_tuple(
        &self,
        corpus_value: Ptr<TupleI8>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = apply_index_1::<_, u16>(MappedPrinterPrintCorpusValueClosureI8 { this_: self.p(), corpus_value });
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                type_support::autodetect_type_printer().print_user_value_u16(value, out, mode);
            }
            PrintMode::SourceCode => 'switch: {
                if self.map_fn_name.empty() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    type_support::autodetect_type_printer().print_user_value_u16(value, out, mode);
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
                let print_one = MappedPrinterPrintCorpusValueClosureI8_4 {
                    out: out.p(),
                    this_: self.p(),
                    corpus_value,
                    mode: mode.p(),
                };
                apply_index_print_corpus_value_closure_7(MappedPrinterPrintCorpusValueClosureI8_6 {
                    print_one: print_one.p(),
                });
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }
}

impl MappedPrinterArbitraryBytesClosure {
    #[inline]
    pub unsafe fn print_corpus_value_i8_tuple(
        &self,
        corpus_value: Ptr<TupleI8>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = apply_index_1::<_, u8>(MappedPrinterPrintCorpusValueClosureI8_2 { this_: self.p(), corpus_value });
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                type_support::autodetect_type_printer().print_user_value_u8(value, out, mode);
            }
            PrintMode::SourceCode => 'switch: {
                if self.map_fn_name.empty() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    type_support::autodetect_type_printer().print_user_value_u8(value, out, mode);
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
                let print_one = MappedPrinterPrintCorpusValueClosureI8_3 {
                    out: out.p(),
                    this_: self.p(),
                    corpus_value,
                    mode: mode.p(),
                };
                apply_index_print_corpus_value_closure_6(MappedPrinterPrintCorpusValueClosureI8_5 {
                    print_one: print_one.p(),
                });
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }
}

impl MappedPrinter<ArbitraryBytesClosure<u16>, TupleOneOfImpl<OneOfImplI8>> {
    #[inline]
    pub unsafe fn print_corpus_value_i8_variant(
        &self,
        corpus_value: Ptr<TupleI8Variant>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value =
            apply_index_1::<_, u16>(MappedPrinterPrintCorpusValueClosureI8Variant_2 { this_: self.p(), corpus_value });
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                type_support::autodetect_type_printer().print_user_value_u16(value, out, mode);
            }
            PrintMode::SourceCode => 'switch: {
                if self.map_fn_name.empty() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    type_support::autodetect_type_printer().print_user_value_u16(value, out, mode);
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
                let print_one = MappedPrinterPrintCorpusValueClosureI8Variant_4 {
                    out: out.p(),
                    this_: self.p(),
                    corpus_value,
                    mode: mode.p(),
                };
                apply_index_print_corpus_value_closure_13(MappedPrinterPrintCorpusValueClosureI8Variant_6 {
                    print_one: print_one.p(),
                });
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }
}

impl MappedPrinter<ArbitraryBytesClosure<u8>, TupleOneOfImpl<OneOfImplI8>> {
    #[inline]
    pub unsafe fn print_corpus_value_i8_variant(
        &self,
        corpus_value: Ptr<TupleI8Variant>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value =
            apply_index_1::<_, u8>(MappedPrinterPrintCorpusValueClosureI8Variant { this_: self.p(), corpus_value });
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                type_support::autodetect_type_printer().print_user_value_u8(value, out, mode);
            }
            PrintMode::SourceCode => 'switch: {
                if self.map_fn_name.empty() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    type_support::autodetect_type_printer().print_user_value_u8(value, out, mode);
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
                let print_one = MappedPrinterPrintCorpusValueClosureI8Variant_3 {
                    out: out.p(),
                    this_: self.p(),
                    corpus_value,
                    mode: mode.p(),
                };
                apply_index_print_corpus_value_closure_12(MappedPrinterPrintCorpusValueClosureI8Variant_5 {
                    print_one: print_one.p(),
                });
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }
}

impl MappedPrinter<ArbitraryFloat32Closure, TupleU32ArbitraryImpl> {
    #[inline]
    pub unsafe fn print_corpus_value_u32(
        &self,
        corpus_value: Ptr<tuple_1_4>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = apply_index_1::<_, Float32>(MappedPrinterPrintCorpusValueClosure::<
            ArbitraryFloat32Closure,
            TupleU32ArbitraryImpl,
            tuple_1_4,
        > {
            this_: self.p(),
            corpus_value,
        });
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                Ptr::to(&mut autodetect_type_printer_3()).print_user_value(value.p(), out, mode);
            }
            PrintMode::SourceCode => 'switch: {
                if self.map_fn_name.empty() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    Ptr::to(&mut autodetect_type_printer_3()).print_user_value(value.p(), out, mode);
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
                let print_one = MappedPrinterPrintCorpusValueClosure_3::<
                    ArbitraryFloat32Closure,
                    TupleU32ArbitraryImpl,
                    tuple_1_4,
                > {
                    out: out.p(),
                    this_: self.p(),
                    corpus_value,
                    mode: mode.p(),
                };
                apply_index_print_corpus_value_closure(MappedPrinterPrintCorpusValueClosure_2::<
                    ArbitraryFloat32Closure,
                    TupleU32ArbitraryImpl,
                    tuple_1_4,
                > {
                    print_one: print_one.p(),
                });
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }
}

impl MappedPrinter<ArbitraryBinopStructureClosure, TupleInRangeImpl<InRangeImpl<i32>>> {
    #[inline]
    pub unsafe fn print_corpus_value_i32_tuple(
        &self,
        corpus_value: Ptr<tuple_1_2>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = apply_index_1::<_, bool>(MappedPrinterPrintCorpusValueClosureI32 { this_: self.p(), corpus_value });
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                type_support::autodetect_type_printer().print_user_value_bool(value, out, mode);
            }
            PrintMode::SourceCode => 'switch: {
                if self.map_fn_name.empty() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    type_support::autodetect_type_printer().print_user_value_bool(value, out, mode);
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
                let print_one = MappedPrinterPrintCorpusValueClosureI32_2 {
                    out: out.p(),
                    this_: self.p(),
                    corpus_value,
                    mode: mode.p(),
                };
                apply_index_print_corpus_value_closure_2(MappedPrinterPrintCorpusValueClosureI32_3 {
                    print_one: print_one.p(),
                });
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }
}

impl MappedPrinter<ArbitrarySimdClosure, TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>> {
    #[inline]
    pub unsafe fn print_corpus_value_i32_array(
        &self,
        corpus_value: Ptr<TupleArray<array<i32, 4>>>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value =
            apply_index_1::<_, Simd128>(MappedPrinterPrintCorpusValueClosureI32Array { this_: self.p(), corpus_value });
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                Ptr::to(&mut autodetect_type_printer_3()).print_user_value(value.p(), out, mode);
            }
            PrintMode::SourceCode => 'switch: {
                if self.map_fn_name.empty() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    Ptr::to(&mut autodetect_type_printer_3()).print_user_value(value.p(), out, mode);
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
                let print_one = MappedPrinterPrintCorpusValueClosureI32Array_2 {
                    out: out.p(),
                    this_: self.p(),
                    corpus_value,
                    mode: mode.p(),
                };
                apply_index_print_corpus_value_closure_10(MappedPrinterPrintCorpusValueClosureI32Array_3 {
                    print_one: print_one.p(),
                });
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }
}

impl MappedPrinter<ConstructorOfClosureValType<AggregateOfImpl_2>, TupleAggregateOfImpl<AggregateOfImpl_2>> {
    #[inline]
    pub unsafe fn print_corpus_value_element_of_impl_corpus_type_tuple_tuple(
        &self,
        corpus_value: Ptr<TupleTuple<tuple_1_3>>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = apply_index_1::<_, ValType>(MappedPrinterPrintCorpusValueClosureElementOfImplCorpusType {
            this_: self.p(),
            corpus_value,
        });
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                Ptr::to(&mut autodetect_type_printer_2()).print_user_value(value.p(), out, mode);
            }
            PrintMode::SourceCode => {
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
                let print_one = MappedPrinterPrintCorpusValueClosureElementOfImplCorpusType_2 {
                    out: out.p(),
                    this_: self.p(),
                    corpus_value,
                    mode: mode.p(),
                };
                apply_index_print_corpus_value_closure_14(
                    MappedPrinterPrintCorpusValueClosureElementOfImplCorpusType_3 { print_one: print_one.p() },
                );
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }
}

impl MappedPrinter<ConstructorOfClosureRefType, TupleGenericKind> {
    #[inline]
    pub unsafe fn print_corpus_value_element_of_impl_corpus_type_variant(
        &self,
        corpus_value: Ptr<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = apply_index_3_3::<_, RefType>(MappedPrinterPrintCorpusValueClosure::<
            ConstructorOfClosureRefType,
            TupleGenericKind,
            crate::lib::tuple::TupleElementOfImplCorpusTypeVariant,
        > {
            this_: self.p(),
            corpus_value,
        });
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                Ptr::to(&mut autodetect_type_printer_2()).print_user_value(value.p(), out, mode);
            }
            PrintMode::SourceCode => {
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
                let print_one = MappedPrinterPrintCorpusValueClosure_3::<
                    ConstructorOfClosureRefType,
                    TupleGenericKind,
                    crate::lib::tuple::TupleElementOfImplCorpusTypeVariant,
                > {
                    out: out.p(),
                    this_: self.p(),
                    corpus_value,
                    mode: mode.p(),
                };
                apply_index_3(MappedPrinterPrintCorpusValueClosure_2::<
                    ConstructorOfClosureRefType,
                    TupleGenericKind,
                    crate::lib::tuple::TupleElementOfImplCorpusTypeVariant,
                > {
                    print_one: print_one.p(),
                });
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }
}

impl MappedPrinterConstructorOfClosure {
    #[inline]
    pub unsafe fn print_corpus_value_tuple(
        &self,
        corpus_value: Ptr<TupleElementOfImplCorpusTypeVariantList>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        rt::object!(SubType, mut value = apply_index_3_2::<MappedPrinterPrintCorpusValueClosureBool, SubType>(MappedPrinterPrintCorpusValueClosureBool { this_: self.p(), corpus_value }));
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                Ptr::to(&mut autodetect_type_printer_2()).print_user_value(value.p(), out, mode);
            }
            PrintMode::SourceCode => {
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
                let print_one = MappedPrinterPrintCorpusValueClosureBool_2 {
                    out: out.p(),
                    this_: self.p(),
                    corpus_value,
                    mode: mode.p(),
                };
                apply_index_3(MappedPrinterPrintCorpusValueClosureBool_3 { print_one: print_one.p() });
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }
}

impl MappedPrinter<ConstructorOfClosureValType<VariantOfImplNumType>, TupleNumTypeVariant> {
    #[inline]
    pub unsafe fn print_corpus_value_element_of_impl_corpus_type_tuple_variant(
        &self,
        corpus_value: Ptr<TupleElementOfImplCorpusTypeVariant>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = apply_index_1::<_, ValType>(MappedPrinterPrintCorpusValueClosure::<
            ConstructorOfClosureValType<VariantOfImplNumType>,
            TupleNumTypeVariant,
            TupleElementOfImplCorpusTypeVariant,
        > {
            this_: self.p(),
            corpus_value,
        });
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                Ptr::to(&mut autodetect_type_printer_2()).print_user_value(value.p(), out, mode);
            }
            PrintMode::SourceCode => {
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
                let print_one = MappedPrinterPrintCorpusValueClosure_3::<
                    ConstructorOfClosureValType<VariantOfImplNumType>,
                    TupleNumTypeVariant,
                    TupleElementOfImplCorpusTypeVariant,
                > {
                    out: out.p(),
                    this_: self.p(),
                    corpus_value,
                    mode: mode.p(),
                };
                apply_index_print_corpus_value_closure_16(MappedPrinterPrintCorpusValueClosure_2::<
                    ConstructorOfClosureValType<VariantOfImplNumType>,
                    TupleNumTypeVariant,
                    TupleElementOfImplCorpusTypeVariant,
                > {
                    print_one: print_one.p(),
                });
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }
}

impl MappedPrinter<Option<unsafe fn(*mut Value, *const MapValueString)>, TupleStringMap> {
    #[inline]
    pub unsafe fn print_corpus_value_string_list(
        &self,
        corpus_value: Ptr<
            TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
        >,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        rt::object!(Value, mut value = apply_index_1_2::<MappedPrinterPrintCorpusValueClosureString, Value, AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>, AggregateOfImplStringValue, ()>(MappedPrinterPrintCorpusValueClosureString { this_: self.p(), corpus_value }));
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                Ptr::to(&mut autodetect_type_printer_2()).print_user_value(value.p(), out, mode);
            }
            PrintMode::SourceCode => {
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: string_view =
                    if self.map_fn_name.empty() { string_view::of(c"<MAPPING_FUNCTION>") } else { self.map_fn_name };
                {
                    rt::temp!(t, string);
                    format_with_arg::<string, _>(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s(".p())), {
                        get_function_name_fn::<Value, MapValueString>(t.p(), *self.mapper, default_name);
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosureString_2 {
                    out: out.p(),
                    this_: self.p(),
                    corpus_value,
                    mode: mode.p(),
                };
                apply_index_print_corpus_value_closure_15(MappedPrinterPrintCorpusValueClosureString_3 {
                    print_one: print_one.p(),
                });
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }
}

impl MappedPrinterFn {
    #[inline]
    pub unsafe fn print_corpus_value_copyable_any_list(
        &self,
        corpus_value: Ptr<TupleList<list<CopyableAny, allocator<CopyableAny>>>>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        rt::object!(Value, mut value = apply_index_1_2::<MappedPrinterPrintCorpusValueClosureCopyableAny, Value, SequenceContainerOfImplValue, Domain<Value>, ()>(MappedPrinterPrintCorpusValueClosureCopyableAny { this_: self.p(), corpus_value }));
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                Ptr::to(&mut autodetect_type_printer_2()).print_user_value(value.p(), out, mode);
            }
            PrintMode::SourceCode => {
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: string_view =
                    if self.map_fn_name.empty() { string_view::of(c"<MAPPING_FUNCTION>") } else { self.map_fn_name };
                {
                    rt::temp!(t, string);
                    format_with_arg::<string, _>(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s(".p())), {
                        get_function_name_fn::<Value, vector<Value, allocator<Value>>>(
                            t.p(),
                            *self.mapper,
                            default_name,
                        );
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosureCopyableAny_2 {
                    out: out.p(),
                    this_: self.p(),
                    corpus_value,
                    mode: mode.p(),
                };
                apply_index_print_corpus_value_closure_8(MappedPrinterPrintCorpusValueClosureCopyableAny_3 {
                    print_one: print_one.p(),
                });
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }
}

impl MappedPrinter<Option<unsafe fn(*mut string, *const Value)>, TupleValueDomain> {
    #[inline]
    pub unsafe fn print_corpus_value_copyable_any_tuple(
        &self,
        corpus_value: Ptr<TupleCopyableAny>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        rt::object!(string, mut value = apply_index_1_2::<MappedPrinterPrintCorpusValueClosure<Option<unsafe fn(*mut string, *const Value)>, TupleValueDomain, TupleCopyableAny>, string, (), (), ()>(MappedPrinterPrintCorpusValueClosure::<Option<unsafe fn(*mut string, *const Value)>, TupleValueDomain, TupleCopyableAny> { this_: self.p(), corpus_value }));
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                autodetect_type_printer_5().print_user_value_string(value.p(), out, mode);
            }
            PrintMode::SourceCode => {
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: string_view =
                    if self.map_fn_name.empty() { string_view::of(c"<MAPPING_FUNCTION>") } else { self.map_fn_name };
                {
                    rt::temp!(t, string);
                    format_with_arg::<string, _>(out, Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s(".p())), {
                        get_function_name_fn::<string, Value>(t.p(), *self.mapper, default_name);
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosure_3::<
                    Option<unsafe fn(*mut string, *const Value)>,
                    TupleValueDomain,
                    TupleCopyableAny,
                > {
                    out: out.p(),
                    this_: self.p(),
                    corpus_value,
                    mode: mode.p(),
                };
                apply_index_print_corpus_value_closure_5(MappedPrinterPrintCorpusValueClosure_2::<
                    Option<unsafe fn(*mut string, *const Value)>,
                    TupleValueDomain,
                    TupleCopyableAny,
                > {
                    print_one: print_one.p(),
                });
                format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c")".p())));
            }
        }
    }
}

impl MappedPrinterPrintCorpusValueClosure<ArbitraryJsonPrimitiveClosure<bool>, TupleBoolArbitraryImpl, TupleBool> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<Value>, i: integral_constant<usize>) {
        self.this_
            .mapper
            .call(ret, get_copy_bool_tuple(self.this_.inner).get_value(*get_copy_bool_bool(self.corpus_value)));
    }
}

impl MappedPrinterPrintCorpusValueClosure<ArbitraryJsonPrimitiveClosure<f64>, TupleF64ArbitraryImpl, TupleF64> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<Value>, i: integral_constant<usize>) {
        self.this_
            .mapper
            .call(ret, get_copy_f64_arbitrary_impl(self.this_.inner).get_value(*get_copy_f64_tuple(self.corpus_value)));
    }
}

impl
    MappedPrinterPrintCorpusValueClosure<
        ArbitraryJsonPrimitiveClosure<string>,
        TupleStringArbitraryImplString,
        TupleStringBasicStringI8,
    >
{
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<Value>, i: integral_constant<usize>) {
        rt::temp!(t, string);
        self.this_.mapper.call(ret, {
            ContainerOfImplBaseI8CharTraits::get_value(
                &*get_copy_string_arbitrary_impl(self.this_.inner),
                t.p(),
                get_copy_string_tuple(self.corpus_value),
            );
            t.live()
        });
    }
}

impl MappedPrinterPrintCorpusValueClosure<ArbitraryFlagsClosure_2, TupleOneOfImpl<OneOfImplFlag>, TupleFlagVariant> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> Flags<i32, i32, i32> {
        self.this_.mapper.call(get_copy_one_of_impl(self.this_.inner).get_value(get_copy_variant(self.corpus_value)))
    }
}

impl MappedPrinterPrintCorpusValueClosure<ArbitraryFloat32Closure, TupleU32ArbitraryImpl, tuple_1_4> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> Float32 {
        self.this_
            .mapper
            .call(get_copy_u32_arbitrary_impl(self.this_.inner).get_value(*get_copy_tuple_3(self.corpus_value)))
    }
}

impl MappedPrinterPrintCorpusValueClosureI32 {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> bool {
        self.this_.mapper.call(get_copy_in_range_impl(self.this_.inner).get_value(*get_copy_tuple_6(self.corpus_value)))
    }
}

impl MappedPrinterPrintCorpusValueClosureI32Array {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> Simd128 {
        self.this_
            .mapper
            .call(get_copy_aggregate_of_impl(self.this_.inner).get_value_i32_array(*get_copy_array(self.corpus_value)))
    }
}

impl MappedPrinterPrintCorpusValueClosureWasmOpcode {
    #[inline]
    pub unsafe fn call(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
        i_5: integral_constant<usize>,
        i_6: integral_constant<usize>,
        i_7: integral_constant<usize>,
        i_8: integral_constant<usize>,
        i_9: integral_constant<usize>,
        i_10: integral_constant<usize>,
        i_11: integral_constant<usize>,
        i_12: integral_constant<usize>,
        i_13: integral_constant<usize>,
    ) -> FuzzExtMulPairwiseTree {
        self.this_.mapper.call(
            get_copy_0_7(self.this_.inner).get_value(*get_copy_0_7(self.corpus_value)),
            get_copy_1_6(self.this_.inner).get_value(*get_copy_1_6(self.corpus_value)),
            get_copy::<2, _, _, _, InRangeImpl<u8>, 160>(self.this_.inner)
                .get_value(*get_copy::<2, _, _, _, u8, 16>(self.corpus_value)),
            get_copy::<3, _, _, _, InRangeImpl<u8>, 296>(self.this_.inner)
                .get_value(*get_copy::<3, _, _, _, u8, 17>(self.corpus_value)),
            get_copy::<4, _, _, _, ElementOfImplWasmOpcode, 432>(self.this_.inner).get_value(*get_copy::<
                4,
                _,
                _,
                _,
                ElementOfImplCorpusType,
                24,
            >(
                self.corpus_value
            )),
            get_copy::<5, _, _, _, ElementOfImplWasmOpcode, 512>(self.this_.inner).get_value(*get_copy::<
                5,
                _,
                _,
                _,
                ElementOfImplCorpusType,
                32,
            >(
                self.corpus_value
            )),
            get_copy::<6, _, _, _, InRangeImpl<u8>, 592>(self.this_.inner)
                .get_value(*get_copy::<6, _, _, _, u8, 40>(self.corpus_value)),
            get_copy::<7, _, _, _, InRangeImpl<u8>, 728>(self.this_.inner)
                .get_value(*get_copy::<7, _, _, _, u8, 41>(self.corpus_value)),
            get_copy::<8, _, _, _, ElementOfImplWasmOpcode, 864>(self.this_.inner).get_value(*get_copy::<
                8,
                _,
                _,
                _,
                ElementOfImplCorpusType,
                48,
            >(
                self.corpus_value
            )),
            get_copy::<9, _, _, _, InRangeImpl<u8>, 944>(self.this_.inner)
                .get_value(*get_copy::<9, _, _, _, u8, 56>(self.corpus_value)),
            get_copy::<10, _, _, _, ArbitraryImplBool, 1080>(self.this_.inner).get_value(*get_copy::<
                10,
                _,
                _,
                _,
                bool,
                57,
            >(
                self.corpus_value
            )),
            get_copy::<11, _, _, _, ElementOfImplWasmOpcode, 1136>(self.this_.inner).get_value(*get_copy::<
                11,
                _,
                _,
                _,
                ElementOfImplCorpusType,
                64,
            >(
                self.corpus_value
            )),
            get_copy::<12, _, _, _, ArbitraryImplBool, 1216>(self.this_.inner).get_value(*get_copy::<
                12,
                _,
                _,
                _,
                bool,
                72,
            >(
                self.corpus_value
            )),
        )
    }
}

impl MappedPrinterPrintCorpusValueClosureElementOfImplCorpusType {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> ValType {
        self.this_
            .mapper
            .call(get_copy_aggregate_of_impl(self.this_.inner).get_value(get_copy_tuple_tuple(self.corpus_value)))
    }
}

impl MappedPrinterPrintCorpusValueClosureI32InRangeImpl {
    #[inline]
    pub unsafe fn call(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> FuzzBinopOp {
        self.this_.mapper.call(
            get_copy_0_tuple_2(self.this_.inner).get_value(*get_copy_0_tuple(self.corpus_value)),
            get_copy_1_tuple_2(self.this_.inner).get_value(*get_copy_1_tuple(self.corpus_value)),
            get_copy_2_3::<_, _, _, 272>(self.this_.inner).get_value(get_copy_2_2(self.corpus_value)),
        )
    }
}

impl
    MappedPrinterPrintCorpusValueClosure<
        ConstructorOfClosureRefType,
        TupleGenericKind,
        crate::lib::tuple::TupleElementOfImplCorpusTypeVariant,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> RefType {
        self.this_.mapper.call(
            get_copy_0_tuple_2(self.this_.inner).get_value(get_copy_0_tuple(self.corpus_value)),
            get_copy_1_tuple_2(self.this_.inner).get_value(*get_copy_1_tuple(self.corpus_value)),
            get_copy_2_3::<_, _, _, 352>(self.this_.inner).get_value(*get_copy_2_2(self.corpus_value)),
        )
    }
}

impl MappedPrinterPrintCorpusValueClosureBool {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<SubType>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        rt::temp!(t, variant_2<8, CopyAssignmentArrayType>);
        self.this_.mapper.call(
            ret,
            {
                get_copy_0_tuple_2(self.this_.inner).get_value(t.p(), get_copy_0_tuple_2(self.corpus_value));
                t.live()
            },
            Ptr::to(&mut get_copy_1_tuple_2(self.this_.inner).get_value(*get_copy_1_tuple_2(self.corpus_value))),
            Ptr::to(
                &mut get_copy_2_3::<_, _, _, 4592>(self.this_.inner)
                    .get_value(get_copy_2_3::<_, _, _, 96>(self.corpus_value)),
            ),
        );
    }
}

impl
    MappedPrinterPrintCorpusValueClosure<
        ConstructorOfClosureValType<VariantOfImplNumType>,
        TupleNumTypeVariant,
        TupleElementOfImplCorpusTypeVariant,
    >
{
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> ValType {
        self.this_.mapper.call(Ptr::to(
            &mut get_copy_num_type(self.this_.inner)
                .get_value(get_copy_element_of_impl_corpus_type_tuple(self.corpus_value)),
        ))
    }
}

impl
    MappedPrinterPrintCorpusValueClosure<
        Option<unsafe fn(*mut string, *const Value)>,
        TupleValueDomain,
        TupleCopyableAny,
    >
{
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<string>, i: integral_constant<usize>) {
        let a = rt::known(*self.this_.mapper);
        rt::object!(
            Value,
            t = get_copy_value_tuple(self.this_.inner)
                .get_value_copyable_any(get_copy_copyable_any_tuple(self.corpus_value))
        );
        a(ret.raw(), t.raw());
    }
}

impl MappedPrinterPrintCorpusValueClosure_3<ArbitraryJsonPrimitiveClosure<f64>, TupleF64ArbitraryImpl, TupleF64> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) {
        if i.to_value_type::<0>() != 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        print_value_f64(
            get_copy_f64_arbitrary_impl(self.this_.inner),
            *get_copy_f64_tuple(self.corpus_value),
            *self.out,
            *self.mode,
        );
    }
}

impl MappedPrinterPrintCorpusValueClosureWasmOpcode_2 {
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type_tuple(&self, i: integral_constant<usize>) {
        if i.to_value_type::<0>() != 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        print_value_wasm_opcode_element_of_impl(
            get_copy_0_7(self.this_.inner),
            *get_copy_0_7(self.corpus_value),
            *self.out,
            *self.mode,
        );
    }

    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type_tuple_2(&self, i: integral_constant<usize>) {
        if i.to_value_type::<1>() != 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        print_value_wasm_opcode_element_of_impl(
            get_copy_1_6(self.this_.inner),
            *get_copy_1_6(self.corpus_value),
            *self.out,
            *self.mode,
        );
    }
}

impl MappedPrinterPrintCorpusValueClosureI32InRangeImpl_2 {
    #[inline]
    pub unsafe fn call_i32(&self, i: integral_constant<usize>) {
        if i.to_value_type::<0>() != 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        print_value_in_range_impl(
            get_copy_0_tuple_2(self.this_.inner),
            *get_copy_0_tuple(self.corpus_value),
            *self.out,
            *self.mode,
        );
    }

    #[inline]
    pub unsafe fn call_i32_2(&self, i: integral_constant<usize>) {
        if i.to_value_type::<2>() != 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        print_value_map_impl(
            get_copy_2_3::<_, _, _, 272>(self.this_.inner),
            get_copy_2_2(self.corpus_value),
            *self.out,
            *self.mode,
        );
    }
}

impl
    MappedPrinterPrintCorpusValueClosure_3<
        ConstructorOfClosureRefType,
        TupleGenericKind,
        crate::lib::tuple::TupleElementOfImplCorpusTypeVariant,
    >
{
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type_variant(&self, i: integral_constant<usize>) {
        if i.to_value_type::<0>() != 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        print_value_generic_kind_variant(
            get_copy_0_tuple_2(self.this_.inner),
            get_copy_0_tuple(self.corpus_value),
            *self.out,
            *self.mode,
        );
    }

    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type_variant_2(&self, i: integral_constant<usize>) {
        if i.to_value_type::<2>() != 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        print_value_element_of_impl(
            get_copy_2_3::<_, _, _, 352>(self.this_.inner),
            *get_copy_2_2(self.corpus_value),
            *self.out,
            *self.mode,
        );
    }
}

impl MappedPrinterPrintCorpusValueClosureBool_2 {
    #[inline]
    pub unsafe fn call_tuple(&self, i: integral_constant<usize>) {
        if i.to_value_type::<0>() != 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        print_value_function_type(
            get_copy_0_tuple_2(self.this_.inner),
            get_copy_0_tuple_2(self.corpus_value),
            *self.out,
            *self.mode,
        );
    }

    #[inline]
    pub unsafe fn call_tuple_2(&self, i: integral_constant<usize>) {
        if i.to_value_type::<1>() != 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        print_value_bool(
            get_copy_1_tuple_2(self.this_.inner),
            *get_copy_1_tuple_2(self.corpus_value),
            *self.out,
            *self.mode,
        );
    }

    #[inline]
    pub unsafe fn call_tuple_3(&self, i: integral_constant<usize>) {
        if i.to_value_type::<2>() != 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        print_value_u32(
            get_copy_2_3::<_, _, _, 4592>(self.this_.inner),
            get_copy_2_3::<_, _, _, 96>(self.corpus_value),
            *self.out,
            *self.mode,
        );
    }
}

impl MappedPrinterPrintCorpusValueClosure_2<ArbitraryJsonPrimitiveClosure<f64>, TupleF64ArbitraryImpl, TupleF64> {
    #[inline]
    pub unsafe fn call_with_arg_f64(&self, is: integral_constant<usize>) { self.print_one.call(is); }
}

impl MappedPrinterPrintCorpusValueClosureWasmOpcode_3 {
    #[inline]
    pub unsafe fn call_with_13_args(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
        is_5: integral_constant<usize>,
        is_6: integral_constant<usize>,
        is_7: integral_constant<usize>,
        is_8: integral_constant<usize>,
        is_9: integral_constant<usize>,
        is_10: integral_constant<usize>,
        is_11: integral_constant<usize>,
        is_12: integral_constant<usize>,
        is_13: integral_constant<usize>,
    ) {
        self.print_one.call_element_of_impl_corpus_type_tuple(is);
        self.print_one.call_element_of_impl_corpus_type_tuple_2(is_2);
        self.print_one.call::<2, InRangeImpl<u8>, _, 160, 16>(is_3);
        self.print_one.call::<3, InRangeImpl<u8>, _, 296, 17>(is_4);
        self.print_one.call::<4, ElementOfImplWasmOpcode, _, 432, 24>(is_5);
        self.print_one.call::<5, ElementOfImplWasmOpcode, _, 512, 32>(is_6);
        self.print_one.call::<6, InRangeImpl<u8>, _, 592, 40>(is_7);
        self.print_one.call::<7, InRangeImpl<u8>, _, 728, 41>(is_8);
        self.print_one.call::<8, ElementOfImplWasmOpcode, _, 864, 48>(is_9);
        self.print_one.call::<9, InRangeImpl<u8>, _, 944, 56>(is_10);
        self.print_one.call::<10, ArbitraryImplBool, _, 1080, 57>(is_11);
        self.print_one.call::<11, ElementOfImplWasmOpcode, _, 1136, 64>(is_12);
        self.print_one.call::<12, ArbitraryImplBool, _, 1216, 72>(is_13);
    }
}

impl MappedPrinterPrintCorpusValueClosureI32InRangeImpl_3 {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        self.print_one.call_i32(is);
        self.print_one.call(is_2);
        self.print_one.call_i32_2(is_3);
    }
}

impl
    MappedPrinterPrintCorpusValueClosure_2<
        ConstructorOfClosureRefType,
        TupleGenericKind,
        crate::lib::tuple::TupleElementOfImplCorpusTypeVariant,
    >
{
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        self.print_one.call_element_of_impl_corpus_type_variant(is);
        self.print_one.call(is_2);
        self.print_one.call_element_of_impl_corpus_type_variant_2(is_3);
    }
}

impl MappedPrinterPrintCorpusValueClosureBool_3 {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        self.print_one.call_tuple(is);
        self.print_one.call_tuple_2(is_2);
        self.print_one.call_tuple_3(is_3);
    }
}

impl AutodetectAggregatePrinter {
    #[inline]
    pub unsafe fn print_user_value_i32_array(
        &self,
        v: Ptr<array<i32, 4>>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureI32 {
            out: out.p(),
            bound: bound.p(),
            mode: mode.p(),
            _of: PhantomData,
        };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_i32_array()),
        );
        apply_index_4(AutodetectAggregatePrinterPrintUserValueClosureI32_2 {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_u8(&self, v: Ptr<array<u8, 16>>, mut out: FormatRawSink, mut mode: PrintMode) {
        let mut bound = detect_bind_aggregate(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureU8 {
            out: out.p(),
            bound: bound.p(),
            mode: mode.p(),
            _of: PhantomData,
        };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_u8()),
        );
        apply_index_16(AutodetectAggregatePrinterPrintUserValueClosureU8_2 {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_simd128(
        &self,
        v: Ptr<array<Simd128, 2>>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureSimd128_2 {
            out: out.p(),
            bound: bound.p(),
            mode: mode.p(),
            _of: PhantomData,
        };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_simd128()),
        );
        apply_index_print_user_value_closure_2_4(AutodetectAggregatePrinterPrintUserValueClosureSimd128_2_2 {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_simd128_2(
        &self,
        v: Ptr<array<Simd128, 3>>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureSimd128_3 {
            out: out.p(),
            bound: bound.p(),
            mode: mode.p(),
            _of: PhantomData,
        };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_simd128_2()),
        );
        apply_index_3(AutodetectAggregatePrinterPrintUserValueClosureSimd128_3_2 {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_simd128_3(
        &self,
        v: Ptr<array<Simd128, 4>>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureSimd128_4 {
            out: out.p(),
            bound: bound.p(),
            mode: mode.p(),
            _of: PhantomData,
        };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_simd128_3()),
        );
        apply_index_4(AutodetectAggregatePrinterPrintUserValueClosureSimd128_4_2 {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_string_pair(
        &self,
        v: Ptr<pair<string, Value>>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<_, tuple_2<Ptr<string>, Ptr<Value>>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureString {
            out: out.p(),
            bound: bound.p(),
            mode: mode.p(),
            _of: PhantomData,
        };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_string_pair()),
        );
        apply_index_print_user_value_closure_2_9(AutodetectAggregatePrinterPrintUserValueClosureString_2 {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_i32_tuple(
        &self,
        v: Ptr<TupleI32I32U8Allocator>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure_2::<TupleI32I32U8Allocator, TupleI32I32> {
            out: out.p(),
            bound: bound.p(),
            mode: mode.p(),
            _of: PhantomData,
        };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_i32_tuple()),
        );
        apply_index_4(AutodetectAggregatePrinterPrintUserValueClosure::<TupleI32I32U8Allocator, TupleI32I32> {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_i32_tuple_2(
        &self,
        v: Ptr<TupleI32I32U8>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure_2::<TupleI32I32U8, TupleI32I32_2> {
            out: out.p(),
            bound: bound.p(),
            mode: mode.p(),
            _of: PhantomData,
        };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_i32_tuple_2()),
        );
        apply_index_3(AutodetectAggregatePrinterPrintUserValueClosure::<TupleI32I32U8, TupleI32I32_2> {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_i32_tuple_3(&self, v: Ptr<tuple_1_2>, mut out: FormatRawSink, mut mode: PrintMode) {
        let mut bound = detect_bind_aggregate(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure_2::<tuple_1_2, tuple_1<Ptr<i32>>> {
            out: out.p(),
            bound: bound.p(),
            mode: mode.p(),
            _of: PhantomData,
        };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_i32_tuple_3()),
        );
        apply_index_print_user_value_closure_1(AutodetectAggregatePrinterPrintUserValueClosure::<
            tuple_1_2,
            tuple_1<Ptr<i32>>,
        > {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_simd128_tuple(
        &self,
        v: Ptr<TupleSimd128ArraySimd128>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate(v);
        let print_one =
            AutodetectAggregatePrinterPrintUserValueClosure_2::<TupleSimd128ArraySimd128, TupleSimd128Array> {
                out: out.p(),
                bound: bound.p(),
                mode: mode.p(),
                _of: PhantomData,
            };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_simd128_tuple()),
        );
        apply_index_4(AutodetectAggregatePrinterPrintUserValueClosure::<TupleSimd128ArraySimd128, TupleSimd128Array> {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_i32_set(&self, v: Ptr<TupleI32Set>, mut out: FormatRawSink, mut mode: PrintMode) {
        let mut bound = detect_bind_aggregate(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure_2::<
            TupleI32Set,
            tuple_2<Ptr<SetI32AllocatorI32>, Ptr<SetI32AllocatorI32>>,
        > {
            out: out.p(),
            bound: bound.p(),
            mode: mode.p(),
            _of: PhantomData,
        };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_i32_set()),
        );
        apply_index_print_user_value_closure_2_7(AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleI32Set,
            tuple_2<Ptr<SetI32AllocatorI32>, Ptr<SetI32AllocatorI32>>,
        > {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_string_tuple(
        &self,
        v: Ptr<TupleStringBasicStringString>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<_, tuple_2<Ptr<string>, Ptr<string>>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure_2::<
            TupleStringBasicStringString,
            tuple_2<Ptr<string>, Ptr<string>>,
        > {
            out: out.p(),
            bound: bound.p(),
            mode: mode.p(),
            _of: PhantomData,
        };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_string_tuple()),
        );
        apply_index_print_user_value_closure_2_8(AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleStringBasicStringString,
            tuple_2<Ptr<string>, Ptr<string>>,
        > {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_string_tuple_2(
        &self,
        v: Ptr<TupleStringBasicStringFlagsU8>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate(v);
        let print_one =
            AutodetectAggregatePrinterPrintUserValueClosure_2::<TupleStringBasicStringFlagsU8, TupleStringU8> {
                out: out.p(),
                bound: bound.p(),
                mode: mode.p(),
                _of: PhantomData,
            };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_string_tuple_2()),
        );
        apply_index_3(
            AutodetectAggregatePrinterPrintUserValueClosure::<TupleStringBasicStringFlagsU8, TupleStringU8> {
                print_one: print_one.p(),
                _of: PhantomData,
            },
        );
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_string_tuple_3(
        &self,
        v: Ptr<TupleStringBasicStringFlagsU16>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate(v);
        let print_one =
            AutodetectAggregatePrinterPrintUserValueClosure_2::<TupleStringBasicStringFlagsU16, TupleStringU16> {
                out: out.p(),
                bound: bound.p(),
                mode: mode.p(),
                _of: PhantomData,
            };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_string_tuple_3()),
        );
        apply_index_3(AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleStringBasicStringFlagsU16,
            TupleStringU16,
        > {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_string_tuple_4(
        &self,
        v: Ptr<TupleStringBasicStringI8>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<_, tuple_1<Ptr<string>>>(v);
        let print_one =
            AutodetectAggregatePrinterPrintUserValueClosure_2::<TupleStringBasicStringI8, tuple_1<Ptr<string>>> {
                out: out.p(),
                bound: bound.p(),
                mode: mode.p(),
                _of: PhantomData,
            };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_string_tuple_4()),
        );
        apply_index_print_user_value_closure_1_7(AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleStringBasicStringI8,
            tuple_1<Ptr<string>>,
        > {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_i32_vector(
        &self,
        v: Ptr<TupleI32VectorI32>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure_2::<TupleI32VectorI32, TupleI32Vector> {
            out: out.p(),
            bound: bound.p(),
            mode: mode.p(),
            _of: PhantomData,
        };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_i32_vector()),
        );
        apply_index_print_user_value_closure_2_5(AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleI32VectorI32,
            TupleI32Vector,
        > {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_module_vector(
        &self,
        v: Ptr<TupleModule>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureModuleVector {
            out: out.p(),
            bound: bound.p(),
            mode: mode.p(),
            _of: PhantomData,
        };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_module_vector()),
        );
        apply_index_print_user_value_closure_1_8(AutodetectAggregatePrinterPrintUserValueClosureModuleVector_2 {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_module_graph_spec(
        &self,
        v: Ptr<TupleModuleGraphSpec>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate(v);
        let print_one =
            AutodetectAggregatePrinterPrintUserValueClosure_2::<TupleModuleGraphSpec, tuple_1<Ptr<ModuleGraphSpec>>> {
                out: out.p(),
                bound: bound.p(),
                mode: mode.p(),
                _of: PhantomData,
            };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_module_graph_spec_tuple()),
        );
        apply_index_print_user_value_closure_1_6(AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleModuleGraphSpec,
            tuple_1<Ptr<ModuleGraphSpec>>,
        > {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_wasm_opcode(
        &self,
        v: Ptr<TupleWasmOpcodeBoolSimd128>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate(v);
        let print_one =
            AutodetectAggregatePrinterPrintUserValueClosure_2::<TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeBool> {
                out: out.p(),
                bound: bound.p(),
                mode: mode.p(),
                _of: PhantomData,
            };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_wasm_opcode()),
        );
        apply_index_4(AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleWasmOpcodeBoolSimd128,
            TupleWasmOpcodeBool,
        > {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_wasm_opcode_2(
        &self,
        v: Ptr<tuple<WasmOpcode, Float32, Float32>>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureWasmOpcode {
            out: out.p(),
            bound: bound.p(),
            mode: mode.p(),
            _of: PhantomData,
        };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_wasm_opcode_2()),
        );
        apply_index_3(AutodetectAggregatePrinterPrintUserValueClosureWasmOpcode_2 {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_wasm_opcode_3(
        &self,
        v: Ptr<TupleWasmOpcode>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure_2::<
            TupleWasmOpcode,
            tuple_2<Ptr<WasmOpcode>, Ptr<Float32>>,
        > {
            out: out.p(),
            bound: bound.p(),
            mode: mode.p(),
            _of: PhantomData,
        };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_wasm_opcode_3()),
        );
        apply_index_print_user_value_closure_2_6(AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleWasmOpcode,
            tuple_2<Ptr<WasmOpcode>, Ptr<Float32>>,
        > {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_wasm_opcode_4(
        &self,
        v: Ptr<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure_2::<
            TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
            TupleWasmOpcodeFuzzBinopOp,
        > {
            out: out.p(),
            bound: bound.p(),
            mode: mode.p(),
            _of: PhantomData,
        };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_wasm_opcode_4()),
        );
        apply_index_4(AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
            TupleWasmOpcodeFuzzBinopOp,
        > {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_wasm_opcode_5(
        &self,
        v: Ptr<TupleWasmOpcodeSimd128Simd128>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure_2::<
            TupleWasmOpcodeSimd128Simd128,
            TupleWasmOpcodeSimd128,
        > {
            out: out.p(),
            bound: bound.p(),
            mode: mode.p(),
            _of: PhantomData,
        };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_wasm_opcode_5()),
        );
        apply_index_12(AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleWasmOpcodeSimd128Simd128,
            TupleWasmOpcodeSimd128,
        > {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_wasm_opcode_6(
        &self,
        v: Ptr<TupleWasmOpcodeWasmOpcodeSimd128>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure_2::<
            TupleWasmOpcodeWasmOpcodeSimd128,
            TupleWasmOpcodeWasmOpcode,
        > {
            out: out.p(),
            bound: bound.p(),
            mode: mode.p(),
            _of: PhantomData,
        };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_wasm_opcode_6()),
        );
        apply_index_9(AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleWasmOpcodeWasmOpcodeSimd128,
            TupleWasmOpcodeWasmOpcode,
        > {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_fuzz_binop_op(
        &self,
        v: Ptr<FuzzBinopOp>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureFuzzBinopOp {
            out: out.p(),
            bound: bound.p(),
            mode: mode.p(),
            _of: PhantomData,
        };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_fuzz_binop_op()),
        );
        apply_index_3(AutodetectAggregatePrinterPrintUserValueClosureFuzzBinopOp_2 {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_fuzz_ext_mul_pairwise_op(
        &self,
        v: Ptr<FuzzExtMulPairwiseOp>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureFuzzExtMulPairwiseOp {
            out: out.p(),
            bound: bound.p(),
            mode: mode.p(),
            _of: PhantomData,
        };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_fuzz_ext_mul_pairwise_op()),
        );
        apply_index_4(AutodetectAggregatePrinterPrintUserValueClosureFuzzExtMulPairwiseOp_2 {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_fuzz_ext_mul_pairwise_tree(
        &self,
        v: Ptr<FuzzExtMulPairwiseTree>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate(v);
        let print_one =
            AutodetectAggregatePrinterPrintUserValueClosure_2::<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp> {
                out: out.p(),
                bound: bound.p(),
                mode: mode.p(),
                _of: PhantomData,
            };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_fuzz_ext_mul_pairwise_tree()),
        );
        apply_index_7(AutodetectAggregatePrinterPrintUserValueClosure::<
            FuzzExtMulPairwiseTree,
            TupleFuzzExtMulPairwiseOp,
        > {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_value_type(&self, v: Ptr<ValueType>, mut out: FormatRawSink, mut mode: PrintMode) {
        let mut bound = detect_bind_aggregate(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure_2::<ValueType, tuple_0> {
            out: out.p(),
            bound: bound.p(),
            mode: mode.p(),
            _of: PhantomData,
        };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_value_type()),
        );
        apply_index(AutodetectAggregatePrinterPrintUserValueClosure::<ValueType, tuple_0> {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_array_type(&self, v: Ptr<ArrayType>, mut out: FormatRawSink, mut mode: PrintMode) {
        let mut bound = detect_bind_aggregate(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure_2::<ArrayType, tuple_1<Ptr<FieldType>>> {
            out: out.p(),
            bound: bound.p(),
            mode: mode.p(),
            _of: PhantomData,
        };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_array_type()),
        );
        apply_index_print_user_value_closure_1_4(AutodetectAggregatePrinterPrintUserValueClosure::<
            ArrayType,
            tuple_1<Ptr<FieldType>>,
        > {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_field_type(&self, v: Ptr<FieldType>, mut out: FormatRawSink, mut mode: PrintMode) {
        let mut bound = detect_bind_aggregate(v);
        let print_one =
            AutodetectAggregatePrinterPrintUserValueClosure_2::<FieldType, tuple_2<Ptr<ValType>, Ptr<bool>>> {
                out: out.p(),
                bound: bound.p(),
                mode: mode.p(),
                _of: PhantomData,
            };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_field_type()),
        );
        apply_index_print_user_value_closure_2(AutodetectAggregatePrinterPrintUserValueClosure::<
            FieldType,
            tuple_2<Ptr<ValType>, Ptr<bool>>,
        > {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_function_type(
        &self,
        v: Ptr<FunctionType>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure_2::<FunctionType, TupleValType> {
            out: out.p(),
            bound: bound.p(),
            mode: mode.p(),
            _of: PhantomData,
        };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_function_type()),
        );
        apply_index_print_user_value_closure_2_2(AutodetectAggregatePrinterPrintUserValueClosure::<
            FunctionType,
            TupleValType,
        > {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_module(&self, v: Ptr<Module>, mut out: FormatRawSink, mut mode: PrintMode) {
        let mut bound = detect_bind_aggregate(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureModule {
            out: out.p(),
            bound: bound.p(),
            mode: mode.p(),
            _of: PhantomData,
        };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_module()),
        );
        apply_index_print_user_value_closure_1_2(AutodetectAggregatePrinterPrintUserValueClosureModule_2 {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_num_type(&self, v: Ptr<NumType>, mut out: FormatRawSink, mut mode: PrintMode) {
        let mut bound = detect_bind_aggregate(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure_2::<NumType, tuple_1<Ptr<ValueType>>> {
            out: out.p(),
            bound: bound.p(),
            mode: mode.p(),
            _of: PhantomData,
        };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_num_type()),
        );
        apply_index_print_user_value_closure_1_3(AutodetectAggregatePrinterPrintUserValueClosure::<
            NumType,
            tuple_1<Ptr<ValueType>>,
        > {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_recursion_group(
        &self,
        v: Ptr<RecursionGroup>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure_2::<RecursionGroup, TupleSubType> {
            out: out.p(),
            bound: bound.p(),
            mode: mode.p(),
            _of: PhantomData,
        };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_recursion_group()),
        );
        apply_index_print_user_value_closure_2_3(AutodetectAggregatePrinterPrintUserValueClosure::<
            RecursionGroup,
            TupleSubType,
        > {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }

    #[inline]
    pub unsafe fn print_user_value_struct_type(&self, v: Ptr<StructType>, mut out: FormatRawSink, mut mode: PrintMode) {
        let mut bound = detect_bind_aggregate(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureStructType {
            out: out.p(),
            bound: bound.p(),
            mode: mode.p(),
            _of: PhantomData,
        };
        format_with_arg(
            out,
            Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"%s{".p())),
            Ptr::to(&mut get_type_name_if_user_defined_struct_type()),
        );
        apply_index_print_user_value_closure_1_5(AutodetectAggregatePrinterPrintUserValueClosureStructType_2 {
            print_one: print_one.p(),
            _of: PhantomData,
        });
        format_format_raw_sink(out, Ptr::to(&mut FormatSpecTemplate0::new(c"}".p())));
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureU8 {
    #[inline]
    pub unsafe fn call_u8(&self, i: integral_constant<usize>) {
        if i.to_value_type::<0>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        type_support::autodetect_type_printer().print_user_value_u8(*get_mut_0_8(self.bound), *self.out, *self.mode);
    }

    #[inline]
    pub unsafe fn call_u8_2(&self, i: integral_constant<usize>) {
        if i.to_value_type::<1>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        type_support::autodetect_type_printer().print_user_value_u8(*get_mut_1_7(self.bound), *self.out, *self.mode);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureSimd128_4 {
    #[inline]
    pub unsafe fn call_simd128(&self, i: integral_constant<usize>) {
        if i.to_value_type::<0>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        Ptr::to(&mut autodetect_type_printer_3()).print_user_value(
            get_mut_0_tuple_2(self.bound),
            *self.out,
            *self.mode,
        );
    }

    #[inline]
    pub unsafe fn call_simd128_2(&self, i: integral_constant<usize>) {
        if i.to_value_type::<1>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        Ptr::to(&mut autodetect_type_printer_3()).print_user_value(
            get_mut_1_tuple_2(self.bound),
            *self.out,
            *self.mode,
        );
    }

    #[inline]
    pub unsafe fn call_simd128_3(&self, i: integral_constant<usize>) {
        if i.to_value_type::<3>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        Ptr::to(&mut autodetect_type_printer_3()).print_user_value(
            get_mut_3_tuple_2(self.bound),
            *self.out,
            *self.mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<TupleI32I32U8Allocator, TupleI32I32> {
    #[inline]
    pub unsafe fn call_i32_tuple(&self, i: integral_constant<usize>) {
        if i.to_value_type::<2>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        Ptr::to(&mut autodetect_type_printer_2()).print_user_value(
            get_mut_2_tuple_2(self.bound),
            *self.out,
            *self.mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<tuple_1_2, tuple_1<Ptr<i32>>> {
    #[inline]
    pub unsafe fn call_i32_tuple(&self, i: integral_constant<usize>) {
        if i.to_value_type::<0>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        type_support::autodetect_type_printer().print_user_value::<_, Int128>(
            *get_mut_tuple_ref_2(self.bound),
            *self.out,
            *self.mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<TupleSimd128ArraySimd128, TupleSimd128Array> {
    #[inline]
    pub unsafe fn call_simd128_tuple(&self, i: integral_constant<usize>) {
        if i.to_value_type::<0>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        Ptr::to(&mut autodetect_type_printer_4()).print_user_value_simd128_3(
            get_mut_0_tuple_2(self.bound),
            *self.out,
            *self.mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<TupleStringBasicStringI8, tuple_1<Ptr<string>>> {
    #[inline]
    pub unsafe fn call_string(&self, i: integral_constant<usize>) {
        if i.to_value_type::<0>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        autodetect_type_printer_5().print_user_value_string(get_mut_tuple_ref_2(self.bound), *self.out, *self.mode);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<TupleI32VectorI32, TupleI32Vector> {
    #[inline]
    pub unsafe fn call_i32_vector(&self, i: integral_constant<usize>) {
        if i.to_value_type::<1>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        type_support::autodetect_type_printer().print_user_value::<_, Int128>(
            *get_mut_1_2(self.bound),
            *self.out,
            *self.mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<TupleModuleGraphSpec, tuple_1<Ptr<ModuleGraphSpec>>> {
    #[inline]
    pub unsafe fn call_module_graph_spec(&self, i: integral_constant<usize>) {
        if i.to_value_type::<0>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        Ptr::to(&mut autodetect_type_printer_3()).print_user_value(
            get_mut_tuple_ref_2(self.bound),
            *self.out,
            *self.mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureWasmOpcode {
    #[inline]
    pub unsafe fn call_wasm_opcode_usize(&self, i: integral_constant<usize>) {
        if i.to_value_type::<0>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        type_support::autodetect_type_printer().print_user_value_wasm_opcode(
            *get_mut_0_4(self.bound),
            *self.out,
            *self.mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<TupleWasmOpcode, tuple_2<Ptr<WasmOpcode>, Ptr<Float32>>> {
    #[inline]
    pub unsafe fn call_wasm_opcode(&self, i: integral_constant<usize>) {
        if i.to_value_type::<0>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        type_support::autodetect_type_printer().print_user_value_wasm_opcode(
            *get_mut_0_2(self.bound),
            *self.out,
            *self.mode,
        );
    }
}

impl
    AutodetectAggregatePrinterPrintUserValueClosure_2<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeFuzzBinopOp>
{
    #[inline]
    pub unsafe fn call_wasm_opcode_fuzz_binop_op(&self, i: integral_constant<usize>) {
        if i.to_value_type::<3>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        Ptr::to(&mut autodetect_type_printer_2()).print_user_value(
            get_mut_3_tuple_2(self.bound),
            *self.out,
            *self.mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128> {
    #[inline]
    pub unsafe fn call_wasm_opcode_simd128(&self, i: integral_constant<usize>) {
        if i.to_value_type::<10>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        type_support::autodetect_type_printer().print_user_value::<_, Int128>(
            *get_mut_3::<10, _, _, i32, 80>(self.bound),
            *self.out,
            *self.mode,
        );
    }

    #[inline]
    pub unsafe fn call_wasm_opcode_simd128_2(&self, i: integral_constant<usize>) {
        if i.to_value_type::<11>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        type_support::autodetect_type_printer().print_user_value_bool(
            *get_mut_3::<11, _, _, bool, 88>(self.bound),
            *self.out,
            *self.mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode> {
    #[inline]
    pub unsafe fn call_wasm_opcode_wasm_opcode(&self, i: integral_constant<usize>) {
        if i.to_value_type::<4>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        Ptr::to(&mut autodetect_type_printer_4()).print_user_value_simd128(
            get_mut_6::<4, _, _, _, array<Simd128, 2>, 32>(self.bound),
            *self.out,
            *self.mode,
        );
    }

    #[inline]
    pub unsafe fn call_wasm_opcode_wasm_opcode_2(&self, i: integral_constant<usize>) {
        if i.to_value_type::<8>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        type_support::autodetect_type_printer().print_user_value_bool(
            *get_mut_6::<8, _, _, _, bool, 64>(self.bound),
            *self.out,
            *self.mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureFuzzBinopOp {
    #[inline]
    pub unsafe fn call_fuzz_binop_op(&self, i: integral_constant<usize>) {
        if i.to_value_type::<2>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        type_support::autodetect_type_printer().print_user_value_bool(*get_mut_2_4(self.bound), *self.out, *self.mode);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp> {
    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree(&self, i: integral_constant<usize>) {
        if i.to_value_type::<3>() > 0 {
            format_format_raw_sink(*self.out, Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        type_support::autodetect_type_printer().print_user_value_u8(
            *get_mut_fuzz_ext_mul_pairwise_op_3(self.bound),
            *self.out,
            *self.mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureU8_2 {
    #[inline]
    pub unsafe fn call_with_16_args(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
        is_5: integral_constant<usize>,
        is_6: integral_constant<usize>,
        is_7: integral_constant<usize>,
        is_8: integral_constant<usize>,
        is_9: integral_constant<usize>,
        is_10: integral_constant<usize>,
        is_11: integral_constant<usize>,
        is_12: integral_constant<usize>,
        is_13: integral_constant<usize>,
        is_14: integral_constant<usize>,
        is_15: integral_constant<usize>,
        is_16: integral_constant<usize>,
    ) {
        self.print_one.call_u8(is);
        self.print_one.call_u8_2(is_2);
        self.print_one.call::<2, 16>(is_3);
        self.print_one.call::<3, 24>(is_4);
        self.print_one.call::<4, 32>(is_5);
        self.print_one.call::<5, 40>(is_6);
        self.print_one.call::<6, 48>(is_7);
        self.print_one.call::<7, 56>(is_8);
        self.print_one.call::<8, 64>(is_9);
        self.print_one.call::<9, 72>(is_10);
        self.print_one.call::<10, 80>(is_11);
        self.print_one.call::<11, 88>(is_12);
        self.print_one.call::<12, 96>(is_13);
        self.print_one.call::<13, 104>(is_14);
        self.print_one.call::<14, 112>(is_15);
        self.print_one.call::<15, 120>(is_16);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureSimd128_2_2 {
    #[inline]
    pub unsafe fn call_with_2_args_simd128(&self, is: integral_constant<usize>, is_2: integral_constant<usize>) {
        self.print_one.call_usize::<0>(is);
        self.print_one.call_usize::<1>(is_2);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureSimd128_3_2 {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        self.print_one.call::<0>(is);
        self.print_one.call::<1>(is_2);
        self.print_one.call::<2>(is_3);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureSimd128_4_2 {
    #[inline]
    pub unsafe fn call_with_4_args_4(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        self.print_one.call_simd128(is);
        self.print_one.call_simd128_2(is_2);
        self.print_one.call_usize_4(is_3);
        self.print_one.call_simd128_3(is_4);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureString_2 {
    #[inline]
    pub unsafe fn call_with_2_args_string_pair(&self, is: integral_constant<usize>, is_2: integral_constant<usize>) {
        self.print_one.call_usize_2::<0>(is);
        self.print_one.call::<1, Value>(is_2);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure<TupleI32I32U8Allocator, TupleI32I32> {
    #[inline]
    pub unsafe fn call_with_4_args_i32(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        self.print_one.call_usize_2(is);
        self.print_one.call_usize_3(is_2);
        self.print_one.call_i32_tuple(is_3);
        self.print_one.call_usize(is_4);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure<TupleI32I32U8, TupleI32I32_2> {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        self.print_one.call_usize::<0>(is);
        self.print_one.call_usize::<1>(is_2);
        self.print_one.call_usize_2::<2, vector<u8, allocator<u8>>>(is_3);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure<TupleSimd128ArraySimd128, TupleSimd128Array> {
    #[inline]
    pub unsafe fn call_with_4_args_fuzz_ext_mul_pairwise_tree(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        self.print_one.call_simd128_tuple(is);
        self.print_one.call_usize_4(is_2);
        self.print_one.call(is_3);
        self.print_one.call_usize(is_4);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure<TupleStringBasicStringString, tuple_2<Ptr<string>, Ptr<string>>> {
    #[inline]
    pub unsafe fn call_with_2_args_string_tuple(&self, is: integral_constant<usize>, is_2: integral_constant<usize>) {
        self.print_one.call_usize_2::<0>(is);
        self.print_one.call_usize_2::<1>(is_2);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure<TupleI32VectorI32, TupleI32Vector> {
    #[inline]
    pub unsafe fn call_with_2_args_i32(&self, is: integral_constant<usize>, is_2: integral_constant<usize>) {
        self.print_one.call::<0, vector<i32, allocator<i32>>>(is);
        self.print_one.call_i32_vector(is_2);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure<TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeBool> {
    #[inline]
    pub unsafe fn call_with_4_args_simd128(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        self.print_one.call_usize_2(is);
        self.print_one.call_usize_4(is_2);
        self.print_one.call(is_3);
        self.print_one.call_usize(is_4);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureWasmOpcode_2 {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        self.print_one.call_wasm_opcode_usize(is);
        self.print_one.call::<1>(is_2);
        self.print_one.call::<2>(is_3);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure<TupleWasmOpcode, tuple_2<Ptr<WasmOpcode>, Ptr<Float32>>> {
    #[inline]
    pub unsafe fn call_with_2_args_wasm_opcode(&self, is: integral_constant<usize>, is_2: integral_constant<usize>) {
        self.print_one.call_wasm_opcode(is);
        self.print_one.call_usize::<1>(is_2);
    }
}

impl
    AutodetectAggregatePrinterPrintUserValueClosure<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeFuzzBinopOp>
{
    #[inline]
    pub unsafe fn call_with_4_args_wasm_opcode(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        self.print_one.call_usize_2(is);
        self.print_one.call_usize_3(is_2);
        self.print_one.call_usize_4(is_3);
        self.print_one.call_wasm_opcode_fuzz_binop_op(is_4);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128> {
    #[inline]
    pub unsafe fn call_with_12_args(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
        is_5: integral_constant<usize>,
        is_6: integral_constant<usize>,
        is_7: integral_constant<usize>,
        is_8: integral_constant<usize>,
        is_9: integral_constant<usize>,
        is_10: integral_constant<usize>,
        is_11: integral_constant<usize>,
        is_12: integral_constant<usize>,
    ) {
        self.print_one.call_usize::<0>(is);
        self.print_one.call_usize::<1>(is_2);
        self.print_one.call_usize::<2>(is_3);
        self.print_one.call::<3, Simd128, 4, 24>(is_4);
        self.print_one.call::<4, u8, 16, 32>(is_5);
        self.print_one.call::<5, u8, 16, 40>(is_6);
        self.print_one.call::<6, u8, 16, 48>(is_7);
        self.print_one.call::<7, u8, 16, 56>(is_8);
        self.print_one.call::<8, u8, 16, 64>(is_9);
        self.print_one.call::<9, u8, 16, 72>(is_10);
        self.print_one.call_wasm_opcode_simd128(is_11);
        self.print_one.call_wasm_opcode_simd128_2(is_12);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode> {
    #[inline]
    pub unsafe fn call_with_9_args(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
        is_5: integral_constant<usize>,
        is_6: integral_constant<usize>,
        is_7: integral_constant<usize>,
        is_8: integral_constant<usize>,
        is_9: integral_constant<usize>,
    ) {
        self.print_one.call::<0>(is);
        self.print_one.call::<1>(is_2);
        self.print_one.call::<2>(is_3);
        self.print_one.call::<3>(is_4);
        self.print_one.call_wasm_opcode_wasm_opcode(is_5);
        self.print_one.call_usize::<5, i32, 40>(is_6);
        self.print_one.call_usize::<6, u8, 48>(is_7);
        self.print_one.call_usize::<7, i32, 56>(is_8);
        self.print_one.call_wasm_opcode_wasm_opcode_2(is_9);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureFuzzBinopOp_2 {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        self.print_one.call_usize::<0>(is);
        self.print_one.call_usize::<1>(is_2);
        self.print_one.call_fuzz_binop_op(is_3);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp> {
    #[inline]
    pub unsafe fn call_with_7_args(
        &self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
        is_5: integral_constant<usize>,
        is_6: integral_constant<usize>,
        is_7: integral_constant<usize>,
    ) {
        self.print_one.call::<0>(is);
        self.print_one.call::<1>(is_2);
        self.print_one.call_usize::<2>(is_3);
        self.print_one.call_fuzz_ext_mul_pairwise_tree(is_4);
        self.print_one.call_usize_2::<4>(is_5);
        self.print_one.call_usize::<5>(is_6);
        self.print_one.call_usize_2::<6>(is_7);
    }
}

/// Return a best effort printer for type `T`.
/// This is useful for cases where the domain can't figure out how to print the
/// value.
/// It implements a good printer for common known types and fallbacks to an
/// "unknown" printer to prevent compile time errors.
pub unsafe fn autodetect_type_printer() -> FloatingPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    FloatingPrinter { _empty: 0 }
}
