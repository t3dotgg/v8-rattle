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

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, EdgeKind, EdgeSpec, ModuleGraphSpec, OpKind, SyntheticModuleKind,
    ThenSettleKind, WrapperKind,
};
use crate::imports::c_escape;
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::absl::numeric::int128::{Int128, Uint128};
use crate::lib::absl::strings::str_format;
use crate::lib::absl::strings::internal::str_format::bind::{FormatSpecTemplate, FormatSpecTemplate2};
use crate::lib::absl::strings::match_::{starts_with, str_contains_i8};
use crate::lib::absl::strings::str_format::{FormatRawSink, format};
use crate::lib::absl::strings::strip::consume_suffix;
use crate::lib::array::array;
use crate::lib::ctype::isprint;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::json::value::Value;
use crate::lib::list::{ListElementOfImplCorpusType, list};
use crate::lib::map::MapValueString;
use crate::lib::memory::allocator;
use crate::lib::optional::optional;
use crate::lib::set::SetI32Allocator;
use crate::lib::string::string;
use crate::lib::string_view::{eq, string_view};
use crate::lib::tuple::{
    TupleAggregateOfImpl, TupleArray, TupleCopyableAnyTuple, TupleEdgeSpecSequenceContainerOfImpl,
    TupleElementOfImplArbitraryImpl, TupleElementOfImplCorpusTypeCopyableAnyTuple,
    TupleElementOfImplCorpusTypeElementOfImplCorpusType,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
    TupleElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeVariantList, TupleElementOfImplU32,
    TupleFlagVariant, TupleFuzzExtMulPairwiseOp, TupleFuzzExtMulPairwiseTree, TupleGenericKind,
    TupleI32ArbitraryImplBool, TupleI32ArbitraryImplI32, TupleI32I32, TupleI32I32U8, TupleI32I32U8Allocator,
    TupleI32I32_2, TupleI32InRangeImpl, TupleI32Vector, TupleI8Variant, TupleInRangeImpl, TupleList, TupleOneOfImpl,
    TuplePatternNodeU16, TuplePatternNodeU8, TupleSimd128AggregateOfImpl, TupleSimd128Array, TupleSimd128ArraySimd128,
    TupleSimd128DomainDomain, TupleSimd128DomainDomainDomain, TupleStringBasicStringFlagsU16,
    TupleStringBasicStringFlagsU8, TupleStringU16, TupleStringU8, TupleSubType, TupleThenSettleKind, TupleTuple,
    TupleU8List, TupleU8ListTupleU8, TupleU8ListU8, TupleValType, TupleVector, TupleWasmOpcodeBool,
    TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeElementOfImplBool, TupleWasmOpcodeElementOfImplSimd128,
    TupleWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl,
    TupleWasmOpcodeFuzzBinopOp, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128,
    TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcode, TupleWasmOpcodeWasmOpcodeSimd128, get_copy,
    get_copy_0_10, get_copy_0_7, get_copy_0_8, get_copy_0_9, get_copy_0_tuple, get_copy_0_tuple_2, get_copy_1_10,
    get_copy_1_7, get_copy_1_8, get_copy_1_9, get_copy_1_tuple, get_copy_1_tuple_2, get_copy_2_2, get_copy_2_3,
    get_copy_aggregate_of_impl, get_copy_array, get_copy_tuple, get_mut_0_10, get_mut_0_11, get_mut_0_3, get_mut_0_4,
    get_mut_0_8, get_mut_0_9, get_mut_1_10, get_mut_1_11, get_mut_1_3, get_mut_1_8, get_mut_1_9, get_mut_2_3,
    get_mut_2_5, get_mut_5, get_mut_6, get_mut_tuple_ref_2, tuple, tuple_0, tuple_1, tuple_13, tuple_16, tuple_1_3,
    tuple_1_4, tuple_1_5, tuple_2_2, tuple_4,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::pair;
use crate::lib::variant::{
    CopyAssignmentArrayType, CopyConstructorElementOfImplCorpusType, TraitsElementOfImplCorpusType,
    UnionElementOfImplCorpusTypeI32, UnionElementOfImplCorpusTypeU32, UnionFlag, VariantElementOfImplCorpusType,
    VariantVariant, __traits_2, get, variant, variant_2, variant_3,
};
use crate::lib::vector::vector;
use crate::src::base::flags::Flags;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::common::simd128::Simd128;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::regexp::regexp_flags::Flag;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{GenericKind, Nullability, ValueType};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate0;
use crate::test_::unittests::copies::lib::absl::strings::str_format::format_format_raw_sink;
use crate::test_::unittests::copies::lib::memory::destroy_at_element_of_impl_corpus_type;
use crate::test_::unittests::copies::lib::tuple::{
    TupleCopyableAny, TupleCopyableAnyCopyableAny, TupleElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeTuple, TupleElementOfImplCorpusTypeU8, TupleElementOfImplCorpusTypeVariantVariant,
    TupleFnMapImpl, TupleI32Set, TupleI32VectorI32, TupleModule, TupleModuleGraphSpec, TupleNumTypeVariant,
    TupleStringArbitraryImplString, TupleStringBasicStringCopyableAny, TupleStringBasicStringI8,
    TupleStringBasicStringString, TupleStringMap, TupleU32ArbitraryImpl, TupleU8ElementOfImplCorpusType, TupleU8Tuple,
    TupleValueDomain, TupleWasmOpcode, TupleWasmOpcodeElementOfImplFloat32, get_copy_copyable_any_tuple,
    get_copy_element_of_impl_corpus_type_tuple, get_copy_num_type, get_copy_string_arbitrary_impl,
    get_copy_string_tuple, get_copy_u8_in_range_impl_0, get_copy_u8_in_range_impl_1, get_copy_value_tuple,
    get_mut_fuzz_ext_mul_pairwise_op_3,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplU8InRangeImplSourceModuleSpec, AggregateOfImplU8InRangeImplU8,
    AggregateOfImplWasmOpcodeElementOfImplSimd128, AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImplGenericKind, ElementOfImplWasmOpcode,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplFlag, OneOfImplI32, OneOfImplI8, OneOfImplU32,
};
use crate::test_::unittests::json::json_unittest::ArbitraryJsonPrimitiveClosure;
use crate::test_::unittests::regexp::regexp_fuzzer::{ArbitraryBytesClosure, ArbitraryFlagsClosure};
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::ArbitraryFloat32Closure;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    ArbitraryBinopStructureClosure, ArbitrarySimdClosure, ExtMulPairwiseTreeClosure, FuzzBinopOp, FuzzExtMulPairwiseOp,
    FuzzExtMulPairwiseTree,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, Module, NumType, RecursionGroup, RefType, StructType, SubType, ValType,
};
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    ConstructorOfClosure, ConstructorOfClosureFuzzBinopOp, ConstructorOfClosureRefType, ConstructorOfClosureValType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplConstructorOfClosure, AggregateOfImplDriverActionSpec, AggregateOfImplFieldType,
    AggregateOfImplFloat32, AggregateOfImplFn, AggregateOfImplI32ArbitraryImpl, AggregateOfImplI32InRangeImplSimd128,
    AggregateOfImplI32InRangeImplWasmOpcode, AggregateOfImplModule, AggregateOfImplModuleGraphSpec,
    AggregateOfImplRecursionGroup, AggregateOfImplSimd128, AggregateOfImplSimd128DomainSimd128,
    AggregateOfImplSimd128DomainSimd128Domain, AggregateOfImplStringStringBasicString, AggregateOfImplStringValue,
    AggregateOfImplU16, AggregateOfImplU8, AggregateOfImplU8ArbitraryImpl, AggregateOfImplU8Domain,
    AggregateOfImplU8SequenceContainerOfImplBool, AggregateOfImplU8SequenceContainerOfImplI32, AggregateOfImplValType,
    AggregateOfImplWasmOpcode, AggregateOfImplYes, AggregateOfImpl_2,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{ArbitraryImpl, ArbitraryImplBool};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, ContainerOfImplBaseI8CharTraits, SequenceContainerOfImplEdgeSpec,
    SequenceContainerOfImplFieldType, SequenceContainerOfImplModule, SequenceContainerOfImplRecursionGroup,
    SequenceContainerOfImplStmtSpec, SequenceContainerOfImplU8, SequenceContainerOfImplValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBaseBoolArbitraryImpl, DomainBaseI32InRangeImpl, DomainBaseU8InRangeImpl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{MapImplI32, MapImplWasmOpcode};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImplFunctionType, VariantOfImplGenericKind, VariantOfImplNumType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    apply_index, apply_index_1, apply_index_12, apply_index_13, apply_index_13_2, apply_index_16, apply_index_1_2,
    apply_index_2, apply_index_3, apply_index_3_2, apply_index_4, apply_index_7, apply_index_9,
    apply_index_print_corpus_value_closure_1, apply_index_print_corpus_value_closure_1_10,
    apply_index_print_corpus_value_closure_1_11, apply_index_print_corpus_value_closure_1_12,
    apply_index_print_corpus_value_closure_1_13, apply_index_print_corpus_value_closure_1_14,
    apply_index_print_corpus_value_closure_1_15, apply_index_print_corpus_value_closure_1_16,
    apply_index_print_corpus_value_closure_1_2, apply_index_print_corpus_value_closure_1_3,
    apply_index_print_corpus_value_closure_1_4, apply_index_print_corpus_value_closure_1_5,
    apply_index_print_corpus_value_closure_1_6, apply_index_print_corpus_value_closure_1_7,
    apply_index_print_corpus_value_closure_1_8, apply_index_print_corpus_value_closure_1_9,
    apply_index_print_corpus_value_closure_3, apply_index_print_corpus_value_closure_3_2,
    apply_index_print_corpus_value_closure_3_3, apply_index_print_formatted_aggregate_value_closure_1_2,
    apply_index_print_formatted_aggregate_value_closure_1_3, apply_index_print_formatted_aggregate_value_closure_1_4,
    apply_index_print_formatted_aggregate_value_closure_1_5, apply_index_print_formatted_aggregate_value_closure_1_6,
    apply_index_print_formatted_aggregate_value_closure_1_7, apply_index_print_formatted_aggregate_value_closure_1_8,
    apply_index_print_formatted_aggregate_value_closure_2_3, apply_index_print_formatted_aggregate_value_closure_3,
    apply_index_print_formatted_aggregate_value_closure_3_2, apply_index_print_formatted_aggregate_value_closure_3_3,
    apply_index_print_formatted_aggregate_value_closure_3_4, apply_index_print_formatted_aggregate_value_closure_3_5,
    apply_index_print_formatted_aggregate_value_closure_3_6, apply_index_print_formatted_aggregate_value_closure_3_7,
    apply_index_print_user_value_closure_1, apply_index_print_user_value_closure_1_2,
    apply_index_print_user_value_closure_1_3, apply_index_print_user_value_closure_1_4,
    apply_index_print_user_value_closure_1_5, apply_index_print_user_value_closure_1_6,
    apply_index_print_user_value_closure_1_7, apply_index_print_user_value_closure_2,
    apply_index_print_user_value_closure_2_2, apply_index_print_user_value_closure_2_3,
    apply_index_print_user_value_closure_2_4, apply_index_print_user_value_closure_2_5,
    apply_index_print_user_value_closure_2_6, apply_index_print_user_value_closure_3,
    apply_index_print_user_value_closure_3_2, apply_index_print_user_value_closure_3_3,
    apply_index_print_user_value_closure_3_4, apply_index_print_user_value_closure_3_5,
    apply_index_print_user_value_closure_3_6, bind_aggregate_value, bind_aggregate_value_3,
    bind_aggregate_value_copyable_any_const, bind_aggregate_value_element_of_impl_corpus_type_const_2,
    bind_aggregate_value_element_of_impl_corpus_type_variant_const, bind_aggregate_value_string_const,
    bind_aggregate_value_u8_const, detect_bind_aggregate,
};
use crate::third_party::fuzztest::src::fuzztest::internal::printer::{
    PrintMode, print_value, print_value_3, print_value_4, print_value_5,
    print_value_element_of_impl_corpus_type_element_of_impl, print_value_element_of_impl_corpus_type_element_of_impl_2,
    print_value_element_of_impl_corpus_type_wasm_opcode, print_value_i32_tuple_arbitrary_binop_structure_closure,
    print_value_variant,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AggregatePrinter, AggregatePrinterModuleGraphSpec, AggregatePrinterPrintCorpusValueClosure,
    AggregatePrinterPrintCorpusValueClosureFloat32, AggregatePrinterPrintCorpusValueClosureSimd128DomainArray,
    AggregatePrinterPrintCorpusValueClosureU8SequenceContainerOfImpl,
    AggregatePrinterPrintFormattedAggregateValueClosure,
    AggregatePrinterPrintFormattedAggregateValueClosureConstructorOfClosureOneOfImpl,
    AggregatePrinterPrintFormattedAggregateValueClosureConstructorOfClosureOneOfImpl_2,
    AggregatePrinterPrintFormattedAggregateValueClosureFieldType,
    AggregatePrinterPrintFormattedAggregateValueClosureFieldType_2,
    AggregatePrinterPrintFormattedAggregateValueClosureFlagsU16,
    AggregatePrinterPrintFormattedAggregateValueClosureFlagsU16_2,
    AggregatePrinterPrintFormattedAggregateValueClosureFlagsU8,
    AggregatePrinterPrintFormattedAggregateValueClosureFlagsU8_2,
    AggregatePrinterPrintFormattedAggregateValueClosureFloat32,
    AggregatePrinterPrintFormattedAggregateValueClosureFloat32_2,
    AggregatePrinterPrintFormattedAggregateValueClosureModule,
    AggregatePrinterPrintFormattedAggregateValueClosureModule_2,
    AggregatePrinterPrintFormattedAggregateValueClosureOpKind,
    AggregatePrinterPrintFormattedAggregateValueClosureOpKind_2,
    AggregatePrinterPrintFormattedAggregateValueClosureRecursionGroup,
    AggregatePrinterPrintFormattedAggregateValueClosureRecursionGroup_2,
    AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainArray,
    AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainArray_2,
    AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainDomain,
    AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainDomain_2,
    AggregatePrinterPrintFormattedAggregateValueClosureSourceModuleSpec,
    AggregatePrinterPrintFormattedAggregateValueClosureSourceModuleSpec_2,
    AggregatePrinterPrintFormattedAggregateValueClosureSyntheticModuleKind,
    AggregatePrinterPrintFormattedAggregateValueClosureSyntheticModuleKind_2,
    AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl,
    AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl_2,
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
    CustomPrinter, FloatingPrinter, IntegralPrinter, MappedPrinter, MappedPrinterConstructorOfClosure,
    MappedPrinterExtMulPairwiseTreeClosure, MappedPrinterFn, MappedPrinterPrintCorpusValueClosure,
    MappedPrinterPrintCorpusValueClosureBool, MappedPrinterPrintCorpusValueClosureBool_2,
    MappedPrinterPrintCorpusValueClosureBool_3, MappedPrinterPrintCorpusValueClosureCopyableAny,
    MappedPrinterPrintCorpusValueClosureCopyableAny_2, MappedPrinterPrintCorpusValueClosureCopyableAny_3,
    MappedPrinterPrintCorpusValueClosureElementOfImplCorpusType,
    MappedPrinterPrintCorpusValueClosureElementOfImplCorpusType_2,
    MappedPrinterPrintCorpusValueClosureElementOfImplCorpusType_3, MappedPrinterPrintCorpusValueClosureI32,
    MappedPrinterPrintCorpusValueClosureI32Array, MappedPrinterPrintCorpusValueClosureI32Array_2,
    MappedPrinterPrintCorpusValueClosureI32Array_3, MappedPrinterPrintCorpusValueClosureI32InRangeImpl,
    MappedPrinterPrintCorpusValueClosureI32InRangeImpl_2, MappedPrinterPrintCorpusValueClosureI32InRangeImpl_3,
    MappedPrinterPrintCorpusValueClosureI32_2, MappedPrinterPrintCorpusValueClosureI32_3,
    MappedPrinterPrintCorpusValueClosureI8Variant, MappedPrinterPrintCorpusValueClosureI8Variant_2,
    MappedPrinterPrintCorpusValueClosureI8Variant_3, MappedPrinterPrintCorpusValueClosureI8Variant_4,
    MappedPrinterPrintCorpusValueClosureI8Variant_5, MappedPrinterPrintCorpusValueClosureI8Variant_6,
    MappedPrinterPrintCorpusValueClosureString, MappedPrinterPrintCorpusValueClosureString_2,
    MappedPrinterPrintCorpusValueClosureString_3, MappedPrinterPrintCorpusValueClosureWasmOpcode,
    MappedPrinterPrintCorpusValueClosureWasmOpcode_2, MappedPrinterPrintCorpusValueClosureWasmOpcode_3,
    MappedPrinterPrintCorpusValueClosure_2, MappedPrinterPrintCorpusValueClosure_3, StringPrinter, UnknownPrinter,
    VariantPrinter, VariantPrinterPrintCorpusValueClosure, autodetect_type_printer_2, autodetect_type_printer_3,
    autodetect_type_printer_4, autodetect_type_printer_5, consume_prefix_until, consume_unnecessary_namespace_prefix,
    get_function_name, get_function_name_fn,
};

/// Destroys `target` and constructs a new object of type `T` in place with
/// `args`. This is useful for re-constructing objects in place when `T` is not
/// assignable (e.g. tuples or variants containing non-assignable types).
pub unsafe fn reconstruct_in_place(
    target: *mut VariantElementOfImplCorpusType,
    args: *mut VariantElementOfImplCorpusType,
) {
    destroy_at_element_of_impl_corpus_type(target);
    VariantElementOfImplCorpusType::construct_move(target, args);
}

/// Use a dedicated namespace so that GCC 12+'s __PRETTY_FUNCTION__ does not
/// omit the `fuzztest::internal::` prefix for types defined in
/// `fuzztest::internal`.
#[inline]
pub unsafe fn get_type_name_value_domain() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<Json::Value>]".as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u8_domain() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<std::vector<unsigned char>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u16_domain() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<std::vector<unsigned short>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_binop_op_domain_2() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<std::vector<v8::internal::wasm::FuzzBinopOp>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_flags_domain() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::base::Flags<v8::internal::regexp::Flag>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_float32() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::internal::Float32>]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_simd128_domain() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::internal::Simd128>]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_binop_op_domain() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::internal::wasm::FuzzBinopOp>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_ext_mul_pairwise_tree_domain() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::internal::wasm::FuzzExtMulPairwiseTree>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_module_domain() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::internal::wasm::test::Module>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_value_indirect_domain() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::DomainBuilder::IndirectDomain<Json::Value>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_value_owning_domain() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::DomainBuilder::OwningDomain<Json::Value>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_aggregate_of_impl_array() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::array<int, 4>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u8_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_simd128_aggregate_of_impl_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 2>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_simd128_aggregate_of_impl_aggregate_of_impl_2() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 3>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_simd128_aggregate_of_impl_aggregate_of_impl_3() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 4>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_string_aggregate_of_impl_pair() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::pair<std::string, Json::Value>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<std::string>, fuzztest::Domain<Json::Value>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_aggregate_of_impl_tuple() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<int, int, std::vector<unsigned char>, bool>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::ArbitraryImpl<unsigned char>>, fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_aggregate_of_impl_tuple_2() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<int, int, std::vector<unsigned char>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::ArbitraryImpl<unsigned char>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_aggregate_of_impl_tuple_3() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<int>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<int>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_simd128_aggregate_of_impl_tuple() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::array<v8::internal::Simd128, 4>, v8::internal::wasm::FuzzExtMulPairwiseTree, int, bool>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 4>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>, fuzztest::Domain<v8::internal::wasm::FuzzExtMulPairwiseTree>, fuzztest::internal::InRangeImpl<int>, fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_aggregate_of_impl_set() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::set<int>, std::set<int>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::AssociativeContainerOfImpl<std::set<int>, fuzztest::internal::InRangeImpl<int>>, fuzztest::internal::AssociativeContainerOfImpl<std::set<int>, fuzztest::internal::InRangeImpl<int>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_string_aggregate_of_impl_tuple() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::string, std::string>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::SequenceContainerOfImpl<std::string, fuzztest::internal::InRangeImpl<char>>, fuzztest::internal::SequenceContainerOfImpl<std::string, fuzztest::internal::InRangeImpl<char>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_string_aggregate_of_impl_tuple_2() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::string, v8::base::Flags<v8::internal::regexp::Flag>, std::vector<unsigned char>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::grammar::InGrammarImpl<fuzztest::internal::grammar::pattern::PatternNode>, fuzztest::Domain<v8::base::Flags<v8::internal::regexp::Flag>>, fuzztest::Domain<std::vector<unsigned char>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_string_aggregate_of_impl_tuple_3() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::string, v8::base::Flags<v8::internal::regexp::Flag>, std::vector<unsigned short>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::grammar::InGrammarImpl<fuzztest::internal::grammar::pattern::PatternNode>, fuzztest::Domain<v8::base::Flags<v8::internal::regexp::Flag>>, fuzztest::Domain<std::vector<unsigned short>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_string_aggregate_of_impl_tuple_4() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::string>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<std::string>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_string_aggregate_of_impl_tuple_5() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::string>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::MapImpl<std::string (*)(const Json::Value &), fuzztest::Domain<Json::Value>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_aggregate_of_impl_vector() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::vector<int>, int>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::SequenceContainerOfImpl<std::vector<int>, fuzztest::internal::InRangeImpl<int>>, fuzztest::internal::InRangeImpl<int>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_module_aggregate_of_impl_vector() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::vector<v8::internal::wasm::test::Module>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::Module>, fuzztest::Domain<v8::internal::wasm::test::Module>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_module_graph_spec_tuple_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::(anonymous namespace)::ModuleGraphSpec>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ModuleGraphSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SourceModuleSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::SourceModuleSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::EdgeSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DefaultExportKind>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ThenExportSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::StmtSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SyntheticModuleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::SyntheticModuleKind>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::DriverActionSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::DriverActionSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DriverActionKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 3>, int, bool>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 3>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>, fuzztest::internal::InRangeImpl<int>, fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_aggregate_of_impl_2() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::Float32, v8::internal::Float32>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::Domain<v8::internal::Float32>, fuzztest::Domain<v8::internal::Float32>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_aggregate_of_impl_3() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::Float32>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::Domain<v8::internal::Float32>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_aggregate_of_impl_4() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::Simd128, std::vector<v8::internal::wasm::FuzzBinopOp>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::internal::FilterImpl<std::vector<v8::internal::wasm::FuzzBinopOp>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_aggregate_of_impl_5() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 4>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, int, bool>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 4>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::InRangeImpl<int>, fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_aggregate_of_impl_6() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 2>, int, unsigned char, int, bool>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 2>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<int>, fuzztest::internal::ArbitraryImpl<int>>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<int>, fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_driver_action_spec_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::DriverActionSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DriverActionKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_edge_spec_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_module_graph_spec_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ModuleGraphSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SourceModuleSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::SourceModuleSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::EdgeSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DefaultExportKind>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ThenExportSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::StmtSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SyntheticModuleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::SyntheticModuleKind>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::DriverActionSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::DriverActionSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DriverActionKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_source_module_spec_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::SourceModuleSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::EdgeSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DefaultExportKind>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ThenExportSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::StmtSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_stmt_spec_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_then_export_spec_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ThenExportSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_array_type_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_field_type_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_function_type_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_module_aggregate_of_impl_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::Module, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::RecursionGroup>, fuzztest::internal::OneOfImpl<fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_num_type_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_recursion_group_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_struct_type_aggregate_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_bool_arbitrary_impl() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<bool>]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i8_arbitrary_impl() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<char>]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_f64() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<double>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_arbitrary_impl() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<int>]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u8_arbitrary_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<unsigned char>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u32_arbitrary_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<unsigned int>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u16_arbitrary_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<unsigned short>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_string_associative_container_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AssociativeContainerOfImpl<std::map<std::string, Json::Value>, fuzztest::internal::AggregateOfImpl<std::pair<std::string, Json::Value>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<std::string>, fuzztest::Domain<Json::Value>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_associative_container_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AssociativeContainerOfImpl<std::set<int>, fuzztest::internal::InRangeImpl<int>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_flag_bit_flag_combination_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::BitFlagCombinationOfImpl<v8::internal::regexp::Flag>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_value_element_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<Json::Value>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_bool_element_of_impl() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<bool>]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i8_element_of_impl() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<char>]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_element_of_impl() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<int>]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u8_element_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<std::vector<unsigned char>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u16_element_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<std::vector<unsigned short>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u32_element_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<unsigned int>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_default_export_kind_element_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DefaultExportKind>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_driver_action_kind_element_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DriverActionKind>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_edge_kind_element_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_op_kind_element_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_synthetic_module_kind_element_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::SyntheticModuleKind>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_then_settle_kind_element_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wrapper_kind_element_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_shared_flag() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_ext_mul_pairwise_tree_element_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::internal::wasm::FuzzExtMulPairwiseTree>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_generic_kind_element_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_nullability_element_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_value_type_element_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_element_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_binop_op_filter_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::FilterImpl<std::vector<v8::internal::wasm::FuzzBinopOp>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_flags_filter_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::FilterImpl<v8::base::Flags<v8::internal::regexp::Flag>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i8_in_range_impl() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::InRangeImpl<char>]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_in_range_impl() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::InRangeImpl<int>]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u8_in_range_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::InRangeImpl<unsigned char>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u32_in_range_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::InRangeImpl<unsigned int>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_in_regexp_impl() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::InRegexpImpl]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_arbitrary_json_primitive_closure() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/json/json-unittest.cc:63:24), fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_arbitrary_json_primitive_closure_2() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/json/json-unittest.cc:63:24), fuzztest::internal::ArbitraryImpl<double>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_arbitrary_json_primitive_closure_3() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/json/json-unittest.cc:63:24), fuzztest::internal::ArbitraryImpl<std::string>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_arbitrary_flags_closure() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:54:7), fuzztest::internal::OneOfImpl<fuzztest::internal::BitFlagCombinationOfImpl<v8::internal::regexp::Flag>, fuzztest::internal::BitFlagCombinationOfImpl<v8::internal::regexp::Flag>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_arbitrary_binop_structure_closure() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:1305:11), fuzztest::internal::InRangeImpl<int>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_ext_mul_pairwise_tree_closure() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:958:7), fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_constructor_of_closure() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_constructor_of_closure_2() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::InRangeImpl<int>, fuzztest::internal::InRangeImpl<int>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:1305:11), fuzztest::internal::InRangeImpl<int>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_constructor_of_closure_3() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_constructor_of_closure_4() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_constructor_of_closure_5() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_fn() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<Json::Value (*)(const std::map<std::string, Json::Value> &), fuzztest::internal::AssociativeContainerOfImpl<std::map<std::string, Json::Value>, fuzztest::internal::AggregateOfImpl<std::pair<std::string, Json::Value>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<std::string>, fuzztest::Domain<Json::Value>>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_fn_2() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<Json::Value (*)(const std::vector<Json::Value> &), fuzztest::internal::SequenceContainerOfImpl<std::vector<Json::Value>, fuzztest::Domain<Json::Value>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_fn_3() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<std::string (*)(const Json::Value &), fuzztest::Domain<Json::Value>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_value_one_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::Domain<Json::Value>, fuzztest::Domain<Json::Value>, fuzztest::Domain<Json::Value>, fuzztest::Domain<Json::Value>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_value_one_of_impl_2() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::Domain<Json::Value>, fuzztest::internal::MapImpl<Json::Value (*)(const std::vector<Json::Value> &), fuzztest::internal::SequenceContainerOfImpl<std::vector<Json::Value>, fuzztest::Domain<Json::Value>>>, fuzztest::internal::MapImpl<Json::Value (*)(const std::map<std::string, Json::Value> &), fuzztest::internal::AssociativeContainerOfImpl<std::map<std::string, Json::Value>, fuzztest::internal::AggregateOfImpl<std::pair<std::string, Json::Value>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<std::string>, fuzztest::Domain<Json::Value>>>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_recursion_group_one_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_flag_one_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::BitFlagCombinationOfImpl<v8::internal::regexp::Flag>, fuzztest::internal::BitFlagCombinationOfImpl<v8::internal::regexp::Flag>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_one_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<int>, fuzztest::internal::ArbitraryImpl<int>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u8_one_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<std::vector<unsigned char>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::InRangeImpl<char>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::ArbitraryImpl<unsigned char>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u16_one_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<std::vector<unsigned short>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::InRangeImpl<char>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::ArbitraryImpl<unsigned short>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u32_one_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_ext_mul_pairwise_tree_one_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<v8::internal::wasm::FuzzExtMulPairwiseTree>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::FuzzExtMulPairwiseTree>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:958:7), fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ArbitraryImpl<bool>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i8_one_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_constructor_of_closure_one_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_arbitrary_float32_closure() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ReversibleMapImpl<(lambda at ../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc:277:7), (lambda at ../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc:279:7), fuzztest::internal::ArbitraryImpl<unsigned int>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_arbitrary_simd_closure() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ReversibleMapImpl<(lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:651:7), (lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:653:7), fuzztest::internal::AggregateOfImpl<std::array<int, 4>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_string_sequence_container_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::string, fuzztest::internal::ArbitraryImpl<char>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_string_sequence_container_of_impl_2() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::string, fuzztest::internal::InRangeImpl<char>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_value_sequence_container_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<Json::Value>, fuzztest::Domain<Json::Value>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_sequence_container_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<int>, fuzztest::internal::InRangeImpl<int>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u8_sequence_container_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::ArbitraryImpl<unsigned char>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u8_sequence_container_of_impl_2() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::InRangeImpl<char>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u8_sequence_container_of_impl_3() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u16_sequence_container_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::ArbitraryImpl<unsigned short>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u16_sequence_container_of_impl_2() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::InRangeImpl<char>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u16_sequence_container_of_impl_3() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_driver_action_spec_vector() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::DriverActionSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::DriverActionSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DriverActionKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_edge_spec_vector() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::EdgeSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_source_module_spec_vector() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SourceModuleSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::SourceModuleSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::EdgeSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DefaultExportKind>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ThenExportSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::StmtSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_stmt_spec_vector() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::StmtSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_synthetic_module_kind_vector() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SyntheticModuleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::SyntheticModuleKind>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_binop_op_sequence_container_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::FuzzBinopOp>, fuzztest::Domain<v8::internal::wasm::FuzzBinopOp>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_field_type_vector() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_module_sequence_container_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::Module>, fuzztest::Domain<v8::internal::wasm::test::Module>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_recursion_group_sequence_container_of_impl() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::RecursionGroup>, fuzztest::internal::OneOfImpl<fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_sub_type_vector() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_val_type_vector() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_untyped_domain_concept() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::UntypedDomainConcept]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_generic_kind_variant() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_function_type_variant() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_num_type_variant() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_pattern_node() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::grammar::InGrammarImpl<fuzztest::internal::grammar::pattern::PatternNode>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_array() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::array<int, 4>]".as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u8_array() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::array<unsigned char, 16>]".as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_simd128_array() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::array<v8::internal::Simd128, 2>]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_simd128_array_2() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::array<v8::internal::Simd128, 3>]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_simd128_array_3() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::array<v8::internal::Simd128, 4>]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_string_pair() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::pair<std::string, Json::Value>]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_tuple_tuple() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<int, int, std::vector<unsigned char>, bool>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_tuple_tuple_2() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<int, int, std::vector<unsigned char>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_tuple_tuple_3() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<int>]".as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_simd128_tuple() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::array<v8::internal::Simd128, 4>, v8::internal::wasm::FuzzExtMulPairwiseTree, int, bool>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_tuple_set() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::set<int>, std::set<int>>]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_string_tuple() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::string, std::string>]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_string_tuple_2() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::string, v8::base::Flags<v8::internal::regexp::Flag>, std::vector<unsigned char>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_string_tuple_3() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::string, v8::base::Flags<v8::internal::regexp::Flag>, std::vector<unsigned short>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_string_tuple_4() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::string>]".as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_tuple_vector() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::vector<int>, int>]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_module_tuple() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::vector<v8::internal::wasm::test::Module>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_module_graph_spec_tuple() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::(anonymous namespace)::ModuleGraphSpec>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_tuple() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 3>, int, bool>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_tuple_2() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::Float32, v8::internal::Float32>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_tuple_3() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::Float32>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_tuple_4() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::Simd128, std::vector<v8::internal::wasm::FuzzBinopOp>>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_tuple_5() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 4>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, int, bool>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_tuple_6() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 2>, int, unsigned char, int, bool>]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_default_export_kind() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::DefaultExportKind]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_driver_action_kind() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::DriverActionKind]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_driver_action_spec() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::DriverActionSpec]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_edge_kind() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::EdgeKind]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_edge_spec() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::EdgeSpec]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_module_graph_spec() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::ModuleGraphSpec]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_op_kind() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::OpKind]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_source_module_spec() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::SourceModuleSpec]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_stmt_spec() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::StmtSpec]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_synthetic_module_kind() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::SyntheticModuleKind]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_then_export_spec() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::ThenExportSpec]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_then_settle_kind() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::ThenSettleKind]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wrapper_kind() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::WrapperKind]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_flag() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::regexp::Flag]".as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_binop_op() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::FuzzBinopOp]".as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_ext_mul_pairwise_op() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::FuzzExtMulPairwiseOp]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_ext_mul_pairwise_tree() -> string_view {
    let mut name = string_view::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::FuzzExtMulPairwiseTree]".as_ptr());
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_generic_kind() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::GenericKind]".as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_nullability() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::Nullability]".as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_value_type() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::ValueType]".as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::WasmOpcode]".as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_array_type() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::ArrayType]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_field_type() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::FieldType]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_function_type() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::FunctionType]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_module() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::Module]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_num_type() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::NumType]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_recursion_group() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::RecursionGroup]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_ref_type() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::RefType]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_struct_type() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::StructType]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_sub_type() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::SubType]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_val_type() -> string_view {
    let mut name = string_view::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::ValType]"
            .as_ptr(),
    );
    let prefix = string_view::of(c"GetTypeName() [T = ");
    let suffix = string_view::of(c"]");
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

pub unsafe fn get_type_name_if_user_defined_i32_array() -> string_view {
    let type_name = get_type_name_i32_array();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_u8() -> string_view {
    let type_name = get_type_name_u8_array();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_simd128() -> string_view {
    let type_name = get_type_name_simd128_array();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_simd128_2() -> string_view {
    let type_name = get_type_name_simd128_array_2();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_simd128_3() -> string_view {
    let type_name = get_type_name_simd128_array_3();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_string_pair() -> string_view {
    let type_name = get_type_name_string_pair();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_i32_tuple() -> string_view {
    let type_name = get_type_name_i32_tuple_tuple();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_i32_tuple_2() -> string_view {
    let type_name = get_type_name_i32_tuple_tuple_2();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_i32_tuple_3() -> string_view {
    let type_name = get_type_name_i32_tuple_tuple_3();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_simd128_tuple() -> string_view {
    let type_name = get_type_name_simd128_tuple();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_i32_set() -> string_view {
    let type_name = get_type_name_i32_tuple_set();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_string_tuple() -> string_view {
    let type_name = get_type_name_string_tuple();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_string_tuple_2() -> string_view {
    let type_name = get_type_name_string_tuple_2();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_string_tuple_3() -> string_view {
    let type_name = get_type_name_string_tuple_3();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_string_tuple_4() -> string_view {
    let type_name = get_type_name_string_tuple_4();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_i32_vector() -> string_view {
    let type_name = get_type_name_i32_tuple_vector();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_module_vector() -> string_view {
    let type_name = get_type_name_module_tuple();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_module_graph_spec_tuple() -> string_view {
    let type_name = get_type_name_module_graph_spec_tuple();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_wasm_opcode() -> string_view {
    let type_name = get_type_name_wasm_opcode_tuple();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_wasm_opcode_2() -> string_view {
    let type_name = get_type_name_wasm_opcode_tuple_2();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_wasm_opcode_3() -> string_view {
    let type_name = get_type_name_wasm_opcode_tuple_3();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_wasm_opcode_4() -> string_view {
    let type_name = get_type_name_wasm_opcode_tuple_4();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_wasm_opcode_5() -> string_view {
    let type_name = get_type_name_wasm_opcode_tuple_5();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_wasm_opcode_6() -> string_view {
    let type_name = get_type_name_wasm_opcode_tuple_6();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_driver_action_spec() -> string_view {
    let type_name = get_type_name_driver_action_spec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_edge_spec() -> string_view {
    let type_name = get_type_name_edge_spec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_module_graph_spec() -> string_view {
    let type_name = get_type_name_module_graph_spec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_source_module_spec() -> string_view {
    let type_name = get_type_name_source_module_spec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_stmt_spec() -> string_view {
    let type_name = get_type_name_stmt_spec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_then_export_spec() -> string_view {
    let type_name = get_type_name_then_export_spec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_fuzz_binop_op() -> string_view {
    let type_name = get_type_name_fuzz_binop_op();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_fuzz_ext_mul_pairwise_op() -> string_view {
    let type_name = get_type_name_fuzz_ext_mul_pairwise_op();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_fuzz_ext_mul_pairwise_tree() -> string_view {
    let type_name = get_type_name_fuzz_ext_mul_pairwise_tree();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_value_type() -> string_view {
    let type_name = get_type_name_value_type();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_array_type() -> string_view {
    let type_name = get_type_name_array_type();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_field_type() -> string_view {
    let type_name = get_type_name_field_type();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_function_type() -> string_view {
    let type_name = get_type_name_function_type();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_module() -> string_view {
    let type_name = get_type_name_module();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_num_type() -> string_view {
    let type_name = get_type_name_num_type();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_recursion_group() -> string_view {
    let type_name = get_type_name_recursion_group();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_struct_type() -> string_view {
    let type_name = get_type_name_struct_type();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(type_name, string_view::of(c"<TYPE>")) || starts_with(type_name, string_view::of(c"std::")) {
        return string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData };
    }
    type_name
}

impl IntegralPrinter {
    #[inline]
    pub unsafe fn print_user_value_u8(this: *const Self, v: u8, out: FormatRawSink, mode: PrintMode) {
        Self::print_user_value_uint128(this, Uint128::new(v as i32), out, mode);
    }

    #[inline]
    pub unsafe fn print_user_value_u16(this: *const Self, v: u16, out: FormatRawSink, mode: PrintMode) {
        Self::print_user_value_uint128(this, Uint128::new(v as i32), out, mode);
    }

    #[inline]
    pub unsafe fn print_user_value_default_export_kind(
        this: *const Self,
        v: DefaultExportKind,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            PrintMode::HumanReadable => {
                format::<524292, string_view>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
                    &get_type_name_default_export_kind(),
                );
            }
            PrintMode::SourceCode => {
                format::<524292, string_view>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".as_ptr()),
                    &get_type_name_default_export_kind(),
                );
            }
        }
        Self::print_user_value_u8(this, v as u8, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c")".as_ptr()));
            }
        }
    }

    #[inline]
    pub unsafe fn print_user_value_driver_action_kind(
        this: *const Self,
        v: DriverActionKind,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            PrintMode::HumanReadable => {
                format::<524292, string_view>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
                    &get_type_name_driver_action_kind(),
                );
            }
            PrintMode::SourceCode => {
                format::<524292, string_view>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".as_ptr()),
                    &get_type_name_driver_action_kind(),
                );
            }
        }
        Self::print_user_value_u8(this, v as u8, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c")".as_ptr()));
            }
        }
    }

    #[inline]
    pub unsafe fn print_user_value_edge_kind(this: *const Self, v: EdgeKind, out: FormatRawSink, mode: PrintMode) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            PrintMode::HumanReadable => {
                format::<524292, string_view>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
                    &get_type_name_edge_kind(),
                );
            }
            PrintMode::SourceCode => {
                format::<524292, string_view>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".as_ptr()),
                    &get_type_name_edge_kind(),
                );
            }
        }
        Self::print_user_value_u8(this, v as u8, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c")".as_ptr()));
            }
        }
    }

    #[inline]
    pub unsafe fn print_user_value_op_kind(this: *const Self, v: OpKind, out: FormatRawSink, mode: PrintMode) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            PrintMode::HumanReadable => {
                format::<524292, string_view>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
                    &get_type_name_op_kind(),
                );
            }
            PrintMode::SourceCode => {
                format::<524292, string_view>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".as_ptr()),
                    &get_type_name_op_kind(),
                );
            }
        }
        Self::print_user_value_u8(this, v as u8, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c")".as_ptr()));
            }
        }
    }

    #[inline]
    pub unsafe fn print_user_value_synthetic_module_kind(
        this: *const Self,
        v: SyntheticModuleKind,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            PrintMode::HumanReadable => {
                format::<524292, string_view>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
                    &get_type_name_synthetic_module_kind(),
                );
            }
            PrintMode::SourceCode => {
                format::<524292, string_view>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".as_ptr()),
                    &get_type_name_synthetic_module_kind(),
                );
            }
        }
        Self::print_user_value_u8(this, v as u8, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c")".as_ptr()));
            }
        }
    }

    #[inline]
    pub unsafe fn print_user_value_then_settle_kind(
        this: *const Self,
        v: ThenSettleKind,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            PrintMode::HumanReadable => {
                format::<524292, string_view>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
                    &get_type_name_then_settle_kind(),
                );
            }
            PrintMode::SourceCode => {
                format::<524292, string_view>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".as_ptr()),
                    &get_type_name_then_settle_kind(),
                );
            }
        }
        Self::print_user_value_u8(this, v as u8, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c")".as_ptr()));
            }
        }
    }

    #[inline]
    pub unsafe fn print_user_value_wrapper_kind(
        this: *const Self,
        v: WrapperKind,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            PrintMode::HumanReadable => {
                format::<524292, string_view>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
                    &get_type_name_wrapper_kind(),
                );
            }
            PrintMode::SourceCode => {
                format::<524292, string_view>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".as_ptr()),
                    &get_type_name_wrapper_kind(),
                );
            }
        }
        Self::print_user_value_u8(this, v as u8, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c")".as_ptr()));
            }
        }
    }

    #[inline]
    pub unsafe fn print_user_value_flag(this: *const Self, v: Flag, out: FormatRawSink, mode: PrintMode) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            PrintMode::HumanReadable => {
                format::<524292, string_view>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
                    &get_type_name_flag(),
                );
            }
            PrintMode::SourceCode => {
                format::<524292, string_view>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".as_ptr()),
                    &get_type_name_flag(),
                );
            }
        }
        Self::print_user_value::<i32, Int128>(this, v, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c")".as_ptr()));
            }
        }
    }

    #[inline]
    pub unsafe fn print_user_value_generic_kind(
        this: *const Self,
        v: GenericKind,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            PrintMode::HumanReadable => {
                format::<524292, string_view>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
                    &get_type_name_generic_kind(),
                );
            }
            PrintMode::SourceCode => {
                format::<524292, string_view>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".as_ptr()),
                    &get_type_name_generic_kind(),
                );
            }
        }
        Self::print_user_value::<u32, Uint128>(this, v, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c")".as_ptr()));
            }
        }
    }

    #[inline]
    pub unsafe fn print_user_value_nullability(this: *const Self, v: Nullability, out: FormatRawSink, mode: PrintMode) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            PrintMode::HumanReadable => {
                format::<524292, string_view>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
                    &get_type_name_nullability(),
                );
            }
            PrintMode::SourceCode => {
                format::<524292, string_view>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".as_ptr()),
                    &get_type_name_nullability(),
                );
            }
        }
        Self::print_user_value_bool(this, !matches!(v, Nullability::NonNullable), out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c")".as_ptr()));
            }
        }
    }

    #[inline]
    pub unsafe fn print_user_value_wasm_opcode(this: *const Self, v: WasmOpcode, out: FormatRawSink, mode: PrintMode) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            PrintMode::HumanReadable => {
                format::<524292, string_view>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
                    &get_type_name_wasm_opcode(),
                );
            }
            PrintMode::SourceCode => {
                format::<524292, string_view>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".as_ptr()),
                    &get_type_name_wasm_opcode(),
                );
            }
        }
        Self::print_user_value::<u32, Uint128>(this, v, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c")".as_ptr()));
            }
        }
    }
}

impl StringPrinter {
    #[inline]
    pub unsafe fn print_user_value_string(self, v: *const string, out: FormatRawSink, mode: PrintMode) {
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c"\"".as_ptr()));
                let mut i: i32 = 0;
                for c in rt::values(string::begin(v).__i, string::end(v).__i) {
                    if isprint(c as i32) != 0 {
                        format::<0x1fffb, i8>(out, &FormatSpecTemplate::<0x1fffb>::new(c"%c".as_ptr()), &raw const c);
                    } else {
                        format::<0x1fffb, i8>(
                            out,
                            &FormatSpecTemplate::<0x1fffb>::new(c"\\%03o".as_ptr()),
                            &raw const c,
                        );
                    }
                    i = i.wrapping_add(1);
                    if i >= Self::MAX_STRING_SIZE {
                        format_format_raw_sink(out, &FormatSpecTemplate0::new(c" ...".as_ptr()));
                        break;
                    }
                }
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c"\"".as_ptr()));
            }
            PrintMode::SourceCode => {
                // Make sure to properly C-escape strings when printing source code, and
                // explicitly construct a std::string of the right length if there is an
                // embedded NULL character.
                rt::scoped!(
                    string,
                    input = string::with_first_str(
                        string::data(v),
                        string::data(v).add(string::size(v)),
                        rt::zeroed!(allocator<i8>)
                    )
                );
                rt::object!(string, escaped = c_escape(string::to_string_view(&raw const input)));
                if str_contains_i8(string::to_string_view(&raw const input), 0) {
                    str_format::format_format_raw_sink::<524292, 655355, string, usize>(
                        out,
                        &FormatSpecTemplate2::<524292, 655355>::new(c"std::string(\"%s\", %d)".as_ptr()),
                        escaped,
                        &string::size(v),
                    );
                } else {
                    format::<524292, string>(out, &FormatSpecTemplate::<524292>::new(c"\"%s\"".as_ptr()), escaped);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn print_user_value_u8(self, v: *const vector<u8, allocator<u8>>, out: FormatRawSink, mode: PrintMode) {
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c"\"".as_ptr()));
                let mut i: i32 = 0;
                let mut begin = vector::<u8, allocator<u8>>::begin(v);
                let end = vector::<u8, allocator<u8>>::end(v);
                while !eq_wrap_iter_wrap_iter::<u8>(begin, end) {
                    let c = *begin.deref() as i8;
                    if isprint(c as i32) != 0 {
                        format::<0x1fffb, i8>(out, &FormatSpecTemplate::<0x1fffb>::new(c"%c".as_ptr()), &raw const c);
                    } else {
                        format::<0x1fffb, i8>(
                            out,
                            &FormatSpecTemplate::<0x1fffb>::new(c"\\%03o".as_ptr()),
                            &raw const c,
                        );
                    }
                    i = i.wrapping_add(1);
                    if i >= Self::MAX_STRING_SIZE {
                        format_format_raw_sink(out, &FormatSpecTemplate0::new(c" ...".as_ptr()));
                        break;
                    }
                    __wrap_iter::<*const u8>::inc(&raw mut begin);
                }
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c"\"".as_ptr()));
            }
            PrintMode::SourceCode => {
                // Make sure to properly C-escape strings when printing source code, and
                // explicitly construct a std::string of the right length if there is an
                // embedded NULL character.
                rt::scoped!(
                    string,
                    input = string::with_first::<*const u8, ()>(
                        vector::<u8, allocator<u8>>::data(v),
                        vector::<u8, allocator<u8>>::data(v).add(vector::<u8, allocator<u8>>::size(v)),
                        rt::zeroed!(allocator<i8>)
                    )
                );
                rt::object!(string, escaped = c_escape(string::to_string_view(&raw const input)));
                str_format::format_format_raw_sink::<524292, 655355, string, usize>(
                    out,
                    &FormatSpecTemplate2::<524292, 655355>::new(
                        c"fuzztest::ToByteArray(std::string(\"%s\", %d))".as_ptr(),
                    ),
                    escaped,
                    &vector::<u8, allocator<u8>>::size(v),
                );
            }
        }
    }
}

impl AggregatePrinter<AggregateOfImplU8InRangeImplU8, tuple_16<InRangeImpl<u8>>> {
    #[inline]
    pub unsafe fn print_corpus_value(this: *const Self, v: *const array<u8, 16>, out: FormatRawSink, mode: PrintMode) {
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::print_formatted_aggregate_value::<array<u8, 16>, tuple_16<*const u8>, 16, (), (), 0, 0>(
            this,
            v,
            out,
            mode,
            string_view::of(c"{"),
            string_view::of(c"}"),
            FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new::<
                *mut AggregatePrinterPrintCorpusValueClosureU8,
                AggregatePrinterPrintCorpusValueClosureU8,
            >(&mut AggregatePrinterPrintCorpusValueClosureU8 { _empty: 0 }),
        );
    }
}

impl AggregatePrinter<AggregateOfImplSimd128DomainSimd128, TupleSimd128DomainDomain> {
    #[inline]
    pub unsafe fn print_corpus_value(
        this: *const Self,
        v: *const tuple<CopyableAny, CopyableAny, CopyableAny>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::print_formatted_aggregate_value_simd128(
            this,
            v,
            out,
            mode,
            string_view::of(c"{"),
            string_view::of(c"}"),
            FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new::<
                *mut AggregatePrinterPrintCorpusValueClosureSimd128DomainArray,
                AggregatePrinterPrintCorpusValueClosureSimd128DomainArray,
            >(&mut AggregatePrinterPrintCorpusValueClosureSimd128DomainArray {
                _empty: 0,
                _of: std::marker::PhantomData,
            }),
        );
    }

    #[inline]
    pub unsafe fn print_formatted_aggregate_value_simd128(
        this: *const Self,
        v: *const tuple<CopyableAny, CopyableAny, CopyableAny>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value_3::<CopyableAny, CopyableAny, CopyableAny>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainArray {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const prefix);
        apply_index_print_formatted_aggregate_value_closure_3(
            AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainArray_2 { print_one: &raw const print_one },
        );
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter<AggregateOfImplU8SequenceContainerOfImplI32, TupleI32ArbitraryImplI32> {
    #[inline]
    pub unsafe fn print_corpus_value(this: *const Self, v: *const TupleI32I32U8, out: FormatRawSink, mode: PrintMode) {
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::print_formatted_aggregate_value_u8_sequence_container_of_impl(
            this,
            v,
            out,
            mode,
            string_view::of(c"{"),
            string_view::of(c"}"),
            FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new::<
                *mut AggregatePrinterPrintCorpusValueClosureU8SequenceContainerOfImpl,
                AggregatePrinterPrintCorpusValueClosureU8SequenceContainerOfImpl,
            >(&mut AggregatePrinterPrintCorpusValueClosureU8SequenceContainerOfImpl {
                _empty: 0,
                _of: std::marker::PhantomData,
            }),
        );
    }

    #[inline]
    pub unsafe fn print_formatted_aggregate_value_u8_sequence_container_of_impl(
        this: *const Self,
        v: *const TupleI32I32U8,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value_3::<i32, i32, vector<u8, allocator<u8>>>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplU8SequenceContainerOfImplI32,
            TupleI32ArbitraryImplI32,
            TupleI32I32_2,
        > {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const prefix);
        apply_index_print_formatted_aggregate_value_closure_3_2(
            AggregatePrinterPrintFormattedAggregateValueClosure_2::<
                AggregateOfImplU8SequenceContainerOfImplI32,
                TupleI32ArbitraryImplI32,
                TupleI32I32_2,
            > {
                print_one: &raw const print_one,
            },
        );
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter<AggregateOfImplFloat32, TupleWasmOpcodeElementOfImplWasmOpcode> {
    #[inline]
    pub unsafe fn print_corpus_value(
        this: *const Self,
        v: *const tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::print_formatted_aggregate_value_float32_domain(
            this,
            v,
            out,
            mode,
            string_view::of(c"{"),
            string_view::of(c"}"),
            FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new::<
                *mut AggregatePrinterPrintCorpusValueClosureFloat32,
                AggregatePrinterPrintCorpusValueClosureFloat32,
            >(&mut AggregatePrinterPrintCorpusValueClosureFloat32 {
                _empty: 0,
                _of: std::marker::PhantomData,
            }),
        );
    }

    #[inline]
    pub unsafe fn print_formatted_aggregate_value_float32_domain(
        this: *const Self,
        v: *const tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value_3::<ElementOfImplCorpusType, CopyableAny, CopyableAny>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureFloat32 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const prefix);
        apply_index_print_formatted_aggregate_value_closure_3_3(
            AggregatePrinterPrintFormattedAggregateValueClosureFloat32_2 { print_one: &raw const print_one },
        );
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter<AggregateOfImplWasmOpcode, TupleWasmOpcodeElementOfImplFloat32> {
    #[inline]
    pub unsafe fn print_corpus_value_wasm_opcode(
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeCopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::print_formatted_aggregate_value_float32(
            this,
            v,
            out,
            mode,
            string_view::of(c"{"),
            string_view::of(c"}"),
            FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new::<
                *mut AggregatePrinterPrintCorpusValueClosure<
                    AggregateOfImplWasmOpcode,
                    ElementOfImplWasmOpcode,
                    Domain<Float32>,
                >,
                AggregatePrinterPrintCorpusValueClosure<
                    AggregateOfImplWasmOpcode,
                    ElementOfImplWasmOpcode,
                    Domain<Float32>,
                >,
            >(&mut AggregatePrinterPrintCorpusValueClosure::<
                AggregateOfImplWasmOpcode,
                ElementOfImplWasmOpcode,
                Domain<Float32>,
            > {
                _empty: 0,
                _of: std::marker::PhantomData,
            }),
        );
    }

    #[inline]
    pub unsafe fn print_formatted_aggregate_value_float32(
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeCopyableAny,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value_element_of_impl_corpus_type_const_2(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcode {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const prefix);
        apply_index_print_formatted_aggregate_value_closure_2_3(
            AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcode_2 { print_one: &raw const print_one },
        );
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeElementOfImplSimd128> {
    #[inline]
    pub unsafe fn print_corpus_value(
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::print_formatted_aggregate_value::<
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8,
            12,
            (),
            (),
            0,
            0,
        >(
            this,
            v,
            out,
            mode,
            string_view::of(c"{"),
            string_view::of(c"}"),
            FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new::<
                *mut AggregatePrinterPrintCorpusValueClosureU8AggregateOfImpl,
                AggregatePrinterPrintCorpusValueClosureU8AggregateOfImpl,
            >(&mut AggregatePrinterPrintCorpusValueClosureU8AggregateOfImpl { _empty: 0 }),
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
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::print_formatted_aggregate_value::<
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
            TupleElementOfImplCorpusTypeElementOfImplCorpusType,
            9,
            (),
            (),
            0,
            0,
        >(
            this,
            v,
            out,
            mode,
            string_view::of(c"{"),
            string_view::of(c"}"),
            FunctionRef::<unsafe fn(usize, FormatRawSink, usize, string_view)>::new::<
                *mut AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode,
                AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode,
            >(&mut AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode { _empty: 0 }),
        );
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
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            format_format_raw_sink(out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinterPrintCorpusValueClosureU8AggregateOfImpl {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            format_format_raw_sink(out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode {
    #[inline]
    pub unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: string_view) {
        if idx > 0 {
            format_format_raw_sink(out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const element);
    }
}

impl AggregatePrinter<AggregateOfImplU8Domain, TuplePatternNodeU8> {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_u8_domain(
        this: *const Self,
        v: *const tuple<ASTNode, CopyableAny, CopyableAny>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value_3::<ASTNode, CopyableAny, CopyableAny>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureFlagsU8 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const prefix);
        apply_index_print_formatted_aggregate_value_closure_3_5(
            AggregatePrinterPrintFormattedAggregateValueClosureFlagsU8_2 { print_one: &raw const print_one },
        );
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter<AggregateOfImplU16, TuplePatternNodeU16> {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_u16(
        this: *const Self,
        v: *const tuple<ASTNode, CopyableAny, CopyableAny>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value_3::<ASTNode, CopyableAny, CopyableAny>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureFlagsU16 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const prefix);
        apply_index_print_formatted_aggregate_value_closure_3_6(
            AggregatePrinterPrintFormattedAggregateValueClosureFlagsU16_2 { print_one: &raw const print_one },
        );
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter<AggregateOfImplStringStringBasicString, TupleStringArbitraryImplString> {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_string(
        this: *const Self,
        v: *const TupleStringBasicStringI8,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound =
            bind_aggregate_value_string_const(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplStringStringBasicString,
            TupleStringArbitraryImplString,
            tuple_1<*const string>,
        > {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const prefix);
        apply_index_print_formatted_aggregate_value_closure_1_2(
            AggregatePrinterPrintFormattedAggregateValueClosure_2::<
                AggregateOfImplStringStringBasicString,
                TupleStringArbitraryImplString,
                tuple_1<*const string>,
            > {
                print_one: &raw const print_one,
            },
        );
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter<AggregateOfImplFn, TupleFnMapImpl> {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_fn(
        this: *const Self,
        v: *const TupleTuple<TupleCopyableAny>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value_copyable_any_const(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplFn,
            TupleFnMapImpl,
            tuple_1<*const TupleCopyableAny>,
        > {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const prefix);
        apply_index_print_formatted_aggregate_value_closure_1_3(
            AggregatePrinterPrintFormattedAggregateValueClosure_2::<
                AggregateOfImplFn,
                TupleFnMapImpl,
                tuple_1<*const TupleCopyableAny>,
            > {
                print_one: &raw const print_one,
            },
        );
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter<AggregateOfImplModule, TupleVector<SequenceContainerOfImplModule>> {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_module(
        this: *const Self,
        v: *const TupleList<list<CopyableAny, allocator<CopyableAny>>>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value::<CopyableAny>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureModule {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const prefix);
        apply_index_print_formatted_aggregate_value_closure_1_4(
            AggregatePrinterPrintFormattedAggregateValueClosureModule_2 { print_one: &raw const print_one },
        );
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter<AggregateOfImplModuleGraphSpec, TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>> {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_synthetic_module_kind(
        this: *const Self,
        v: *const TupleU8Tuple,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound =
            bind_aggregate_value_u8_const(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureSourceModuleSpec {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const prefix);
        apply_index_print_formatted_aggregate_value_closure_1_7(
            AggregatePrinterPrintFormattedAggregateValueClosureSourceModuleSpec_2 { print_one: &raw const print_one },
        );
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinterModuleGraphSpec {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_driver_action_spec(
        this: *const Self,
        v: *const TupleU8ListTupleU8,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value_3::<
            list<TupleU8ListU8, allocator<TupleU8ListU8>>,
            list<ElementOfImplCorpusType, allocator<usize>>,
            list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
        >(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureSyntheticModuleKind {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const prefix);
        apply_index_print_formatted_aggregate_value_closure_3_7(
            AggregatePrinterPrintFormattedAggregateValueClosureSyntheticModuleKind_2 {
                print_one: &raw const print_one,
            },
        );
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter<AggregateOfImplU8ArbitraryImpl, TupleThenSettleKind> {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_u8(
        this: *const Self,
        v: *const tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value_3::<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureOpKind {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const prefix);
        apply_index_print_formatted_aggregate_value_closure_3_4(
            AggregatePrinterPrintFormattedAggregateValueClosureOpKind_2 { print_one: &raw const print_one },
        );
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter<AggregateOfImplYes, TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>> {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_bool(
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeTuple,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value_element_of_impl_corpus_type_variant_const(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureConstructorOfClosureOneOfImpl {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const prefix);
        apply_index_print_formatted_aggregate_value_closure_1_5(
            AggregatePrinterPrintFormattedAggregateValueClosureConstructorOfClosureOneOfImpl_2 {
                print_one: &raw const print_one,
            },
        );
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter<AggregateOfImplRecursionGroup, TupleVector<SequenceContainerOfImplRecursionGroup>> {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_recursion_group(
        this: *const Self,
        v: *const TupleList<list<VariantVariant, allocator<VariantVariant>>>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value::<VariantVariant>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureRecursionGroup {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const prefix);
        apply_index_print_formatted_aggregate_value_closure_1_8(
            AggregatePrinterPrintFormattedAggregateValueClosureRecursionGroup_2 { print_one: &raw const print_one },
        );
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinter<AggregateOfImplFieldType, TupleVector<SequenceContainerOfImplFieldType>> {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_field_type(
        this: *const Self,
        v: *const TupleList<
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
        >,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        mut element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let mut bound = bind_aggregate_value::<TupleElementOfImplCorpusTypeVariantVariant>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureFieldType {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const prefix);
        apply_index_print_formatted_aggregate_value_closure_1_6(
            AggregatePrinterPrintFormattedAggregateValueClosureFieldType_2 { print_one: &raw const print_one },
        );
        format::<524292, string_view>(out, &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()), &raw const suffix);
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl {
    #[inline]
    pub unsafe fn call_u8(this: *const Self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value::<InRangeImpl<u8>, u8>(
            get_copy_u8_in_range_impl_0((*(*this).this_).inner),
            *get_mut_0_10::<*const u8>((*this).bound),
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
    pub unsafe fn call_u8_2(this: *const Self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value::<InRangeImpl<u8>, u8>(
            get_copy_u8_in_range_impl_1((*(*this).this_).inner),
            *get_mut_1_9::<*const u8>((*this).bound),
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

impl
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplWasmOpcodeElementOfImplSimd128,
        TupleWasmOpcodeElementOfImplSimd128,
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8,
    >
{
    #[inline]
    pub unsafe fn call_simd128(this: *const Self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value_element_of_impl_corpus_type_wasm_opcode(
            get_copy_0_9::<
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128DomainSimd128Domain,
                AggregateOfImplU8InRangeImplU8,
                InRangeImpl<i32>,
                ArbitraryImplBool,
            >((*(*this).this_).inner),
            *get_mut_0_9::<
                *const ElementOfImplCorpusType,
                *const tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                *const array<u8, 16>,
                *const i32,
                *const bool,
            >((*this).bound),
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
    pub unsafe fn call_simd128_2(this: *const Self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value_element_of_impl_corpus_type_wasm_opcode(
            get_copy_1_9::<
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128DomainSimd128Domain,
                AggregateOfImplU8InRangeImplU8,
                InRangeImpl<i32>,
                ArbitraryImplBool,
            >((*(*this).this_).inner),
            *get_mut_1_8::<
                *const ElementOfImplCorpusType,
                *const tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                *const array<u8, 16>,
                *const i32,
                *const bool,
            >((*this).bound),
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

impl
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
        TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl,
        TupleElementOfImplCorpusTypeElementOfImplCorpusType,
    >
{
    #[inline]
    pub unsafe fn call_wasm_opcode(this: *const Self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value_element_of_impl_corpus_type_wasm_opcode(
            get_copy_0_10::<
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128,
                OneOfImplI32,
                InRangeImpl<u8>,
                InRangeImpl<i32>,
                ArbitraryImplBool,
            >((*(*this).this_).inner),
            *get_mut_0_11::<
                *const ElementOfImplCorpusType,
                *const TupleCopyableAnyCopyableAny,
                *const variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                *const u8,
                *const i32,
                *const bool,
            >((*this).bound),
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
    pub unsafe fn call_wasm_opcode_2(this: *const Self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value_element_of_impl_corpus_type_wasm_opcode(
            get_copy_1_10::<
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128,
                OneOfImplI32,
                InRangeImpl<u8>,
                InRangeImpl<i32>,
                ArbitraryImplBool,
            >((*(*this).this_).inner),
            *get_mut_1_10::<
                *const ElementOfImplCorpusType,
                *const TupleCopyableAnyCopyableAny,
                *const variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                *const u8,
                *const i32,
                *const bool,
            >((*this).bound),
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

impl
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplU8InRangeImplSourceModuleSpec,
        TupleEdgeSpecSequenceContainerOfImpl,
        TupleU8List,
    >
{
    #[inline]
    pub unsafe fn call_then_export_spec_aggregate_of_impl(this: *const Self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value_3::<
            SequenceContainerOfImplEdgeSpec,
            list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
            vector<EdgeSpec, allocator<EdgeSpec>>,
            AggregateOfImplU8,
            bool,
            optional<bool>,
            (),
            0,
        >(
            get_copy_0_7::<
                SequenceContainerOfImplEdgeSpec,
                ElementOfImpl<DefaultExportKind>,
                InRangeImpl<u8>,
                AggregateOfImplU8ArbitraryImpl,
                SequenceContainerOfImplStmtSpec,
            >((*(*this).this_).inner),
            get_mut_0_8::<
                *const list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
                *const ElementOfImplCorpusType,
                *const u8,
                *const tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
                *const ListElementOfImplCorpusType,
            >((*this).bound),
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
    pub unsafe fn call_then_export_spec_aggregate_of_impl_2(this: *const Self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value_element_of_impl_corpus_type_element_of_impl::<DefaultExportKind>(
            get_copy_1_8::<
                SequenceContainerOfImplEdgeSpec,
                ElementOfImpl<DefaultExportKind>,
                InRangeImpl<u8>,
                AggregateOfImplU8ArbitraryImpl,
                SequenceContainerOfImplStmtSpec,
            >((*(*this).this_).inner),
            *get_mut_1_11::<
                *const list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
                *const ElementOfImplCorpusType,
                *const u8,
                *const tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
                *const ListElementOfImplCorpusType,
            >((*this).bound),
            FormatRawSink::new::<string>(&raw mut str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<1>(),
            string::to_string_view(&raw const str_out),
        );
    }

    #[inline]
    pub unsafe fn call_then_export_spec_aggregate_of_impl_3(this: *const Self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value::<InRangeImpl<u8>, u8>(
            get_copy_tuple::<
                SequenceContainerOfImplEdgeSpec,
                ElementOfImpl<DefaultExportKind>,
                InRangeImpl<u8>,
                AggregateOfImplU8ArbitraryImpl,
                SequenceContainerOfImplStmtSpec,
                InRangeImpl<u8>,
                2,
                464,
            >((*(*this).this_).inner),
            *get_mut_2_5::<
                *const list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
                *const ElementOfImplCorpusType,
                *const u8,
                *const tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
                *const ListElementOfImplCorpusType,
            >((*this).bound),
            FormatRawSink::new::<string>(&raw mut str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<2>(),
            string::to_string_view(&raw const str_out),
        );
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureOpKind {
    #[inline]
    pub unsafe fn call_then_export_spec(this: *const Self, i: integral_constant<usize>) {
        rt::scoped!(string, str_out = string::new());
        print_value::<ArbitraryImpl<u8>, u8>(
            get_copy_2_3::<ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>, 160>(
                (*(*this).this_).inner,
            ),
            *get_mut_2_3::<*const ElementOfImplCorpusType, *const ElementOfImplCorpusType, *const u8>((*this).bound),
            FormatRawSink::new::<string>(&raw mut str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<2>(),
            string::to_string_view(&raw const str_out),
        );
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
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
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call_u8((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call_u8_2((*this).print_one, is_2);
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<2, 272, 16>((*this).print_one, is_3);
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<3, 408, 24>((*this).print_one, is_4);
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<4, 544, 32>((*this).print_one, is_5);
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<5, 680, 40>((*this).print_one, is_6);
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<6, 816, 48>((*this).print_one, is_7);
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<7, 952, 56>((*this).print_one, is_8);
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<8, 1088, 64>((*this).print_one, is_9);
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<9, 1224, 72>((*this).print_one, is_10);
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<10, 1360, 80>(
            (*this).print_one,
            is_11,
        );
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<11, 1496, 88>(
            (*this).print_one,
            is_12,
        );
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<12, 1632, 96>(
            (*this).print_one,
            is_13,
        );
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<13, 1768, 104>(
            (*this).print_one,
            is_14,
        );
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<14, 1904, 112>(
            (*this).print_one,
            is_15,
        );
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<15, 2040, 120>(
            (*this).print_one,
            is_16,
        );
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainArray_2 {
    #[inline]
    pub unsafe fn call_simd128(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainArray::call_2::<0>((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainArray::call_2::<1>((*this).print_one, is_2);
        AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainArray::call_2::<2>((*this).print_one, is_3);
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainDomain_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainDomain::call_2::<
            Domain<Simd128>,
            CopyableAny,
            0,
            0,
        >((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainDomain::call_2::<
            Domain<Simd128>,
            CopyableAny,
            1,
            0,
        >((*this).print_one, is_2);
        AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainDomain::call_2::<
            Domain<Simd128>,
            CopyableAny,
            2,
            0,
        >((*this).print_one, is_3);
        AggregatePrinterPrintFormattedAggregateValueClosureSimd128DomainDomain::call_2::<
            Domain<Simd128>,
            CopyableAny,
            3,
            0,
        >((*this).print_one, is_4);
    }
}

impl
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplU8SequenceContainerOfImplBool,
        TupleI32ArbitraryImplBool,
        TupleI32I32,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplU8SequenceContainerOfImplBool,
            TupleI32ArbitraryImplBool,
            TupleI32I32,
        >::call::<ArbitraryImpl<i32>, i32, 0, 0>((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplU8SequenceContainerOfImplBool,
            TupleI32ArbitraryImplBool,
            TupleI32I32,
        >::call::<ArbitraryImpl<i32>, i32, 1, 0>((*this).print_one, is_2);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplU8SequenceContainerOfImplBool,
            TupleI32ArbitraryImplBool,
            TupleI32I32,
        >::call_2::<SequenceContainerOfImplU8, vector<u8, allocator<u8>>, 2, 0>((*this).print_one, is_3);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplU8SequenceContainerOfImplBool,
            TupleI32ArbitraryImplBool,
            TupleI32I32,
        >::call::<ArbitraryImplBool, bool, 3, 584>((*this).print_one, is_4);
    }
}

impl
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplU8SequenceContainerOfImplI32,
        TupleI32ArbitraryImplI32,
        TupleI32I32_2,
    >
{
    #[inline]
    pub unsafe fn call_i32(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplU8SequenceContainerOfImplI32,
            TupleI32ArbitraryImplI32,
            TupleI32I32_2,
        >::call_3((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplU8SequenceContainerOfImplI32,
            TupleI32ArbitraryImplI32,
            TupleI32I32_2,
        >::call_5((*this).print_one, is_2);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplU8SequenceContainerOfImplI32,
            TupleI32ArbitraryImplI32,
            TupleI32I32_2,
        >::call::<224>((*this).print_one, is_3);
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
    pub unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplI32InRangeImplSimd128,
            TupleSimd128AggregateOfImpl,
            TupleCopyableAnyTuple,
        >::call_2::<
            AggregateOfImplSimd128DomainSimd128Domain,
            tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
            0,
            0,
        >((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplI32InRangeImplSimd128,
            TupleSimd128AggregateOfImpl,
            TupleCopyableAnyTuple,
        >::call_2::<Domain<FuzzExtMulPairwiseTree>, CopyableAny, 1, 0>((*this).print_one, is_2);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplI32InRangeImplSimd128,
            TupleSimd128AggregateOfImpl,
            TupleCopyableAnyTuple,
        >::call::<InRangeImpl<i32>, i32, 2, 0>((*this).print_one, is_3);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplI32InRangeImplSimd128,
            TupleSimd128AggregateOfImpl,
            TupleCopyableAnyTuple,
        >::call::<ArbitraryImplBool, bool, 3, 0>((*this).print_one, is_4);
    }
}

impl
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplI32InRangeImplWasmOpcode,
        TupleWasmOpcodeElementOfImplBool,
        TupleElementOfImplCorpusTypeCopyableAnyTuple,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplI32InRangeImplWasmOpcode,
            TupleWasmOpcodeElementOfImplBool,
            TupleElementOfImplCorpusTypeCopyableAnyTuple,
        >::call::<ElementOfImplWasmOpcode, ElementOfImplCorpusType, 0, 0>((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplI32InRangeImplWasmOpcode,
            TupleWasmOpcodeElementOfImplBool,
            TupleElementOfImplCorpusTypeCopyableAnyTuple,
        >::call_2::<AggregateOfImplSimd128DomainSimd128, tuple<CopyableAny, CopyableAny, CopyableAny>, 1, 0>(
            (*this).print_one,
            is_2,
        );
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplI32InRangeImplWasmOpcode,
            TupleWasmOpcodeElementOfImplBool,
            TupleElementOfImplCorpusTypeCopyableAnyTuple,
        >::call::<InRangeImpl<i32>, i32, 2, 0>((*this).print_one, is_3);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplI32InRangeImplWasmOpcode,
            TupleWasmOpcodeElementOfImplBool,
            TupleElementOfImplCorpusTypeCopyableAnyTuple,
        >::call::<ArbitraryImplBool, bool, 3, 296>((*this).print_one, is_4);
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureFloat32_2 {
    #[inline]
    pub unsafe fn call_wasm_opcode_tuple(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosureFloat32::call_3((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosureFloat32::call_4((*this).print_one, is_2);
        AggregatePrinterPrintFormattedAggregateValueClosureFloat32::call::<88>((*this).print_one, is_3);
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcode_2 {
    #[inline]
    pub unsafe fn call_wasm_opcode_element_of_impl(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcode::call_2::<
            ElementOfImplWasmOpcode,
            ElementOfImplCorpusType,
            0,
        >((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcode::call::<Domain<Float32>, CopyableAny, 1, (), 0>(
            (*this).print_one,
            is_2,
        );
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeElementOfImpl_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeElementOfImpl::call::<
            ElementOfImplWasmOpcode,
            ElementOfImplCorpusType,
            0,
            0,
        >((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeElementOfImpl::call::<
            ElementOfImplWasmOpcode,
            ElementOfImplCorpusType,
            1,
            0,
        >((*this).print_one, is_2);
        AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeElementOfImpl::call_2::<
            Domain<Simd128>,
            CopyableAny,
            2,
            0,
        >((*this).print_one, is_3);
        AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeElementOfImpl::call_2::<
            FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
            CopyableAny,
            3,
            168,
        >((*this).print_one, is_4);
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
    pub unsafe fn call(
        this: *const Self,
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
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplWasmOpcodeElementOfImplSimd128,
            TupleWasmOpcodeElementOfImplSimd128,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8,
        >::call_simd128((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplWasmOpcodeElementOfImplSimd128,
            TupleWasmOpcodeElementOfImplSimd128,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8,
        >::call_simd128_2((*this).print_one, is_2);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplWasmOpcodeElementOfImplSimd128,
            TupleWasmOpcodeElementOfImplSimd128,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8,
        >::call_2::<ElementOfImplWasmOpcode, ElementOfImplCorpusType, 2, 160, 16>((*this).print_one, is_3);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplWasmOpcodeElementOfImplSimd128,
            TupleWasmOpcodeElementOfImplSimd128,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8,
        >::call::<
            AggregateOfImplSimd128DomainSimd128Domain,
            tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
            TupleSimd128DomainDomainDomain,
            CopyableAny,
            3,
            240,
            24,
        >((*this).print_one, is_4);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplWasmOpcodeElementOfImplSimd128,
            TupleWasmOpcodeElementOfImplSimd128,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8,
        >::call::<AggregateOfImplU8InRangeImplU8, array<u8, 16>, tuple_16<InRangeImpl<u8>>, (), 4, 328, 32>(
            (*this).print_one,
            is_5,
        );
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplWasmOpcodeElementOfImplSimd128,
            TupleWasmOpcodeElementOfImplSimd128,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8,
        >::call::<AggregateOfImplU8InRangeImplU8, array<u8, 16>, tuple_16<InRangeImpl<u8>>, (), 5, 2560, 40>(
            (*this).print_one,
            is_6,
        );
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplWasmOpcodeElementOfImplSimd128,
            TupleWasmOpcodeElementOfImplSimd128,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8,
        >::call::<AggregateOfImplU8InRangeImplU8, array<u8, 16>, tuple_16<InRangeImpl<u8>>, (), 6, 4792, 48>(
            (*this).print_one,
            is_7,
        );
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplWasmOpcodeElementOfImplSimd128,
            TupleWasmOpcodeElementOfImplSimd128,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8,
        >::call::<AggregateOfImplU8InRangeImplU8, array<u8, 16>, tuple_16<InRangeImpl<u8>>, (), 7, 7024, 56>(
            (*this).print_one,
            is_8,
        );
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplWasmOpcodeElementOfImplSimd128,
            TupleWasmOpcodeElementOfImplSimd128,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8,
        >::call::<AggregateOfImplU8InRangeImplU8, array<u8, 16>, tuple_16<InRangeImpl<u8>>, (), 8, 9256, 64>(
            (*this).print_one,
            is_9,
        );
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplWasmOpcodeElementOfImplSimd128,
            TupleWasmOpcodeElementOfImplSimd128,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8,
        >::call::<AggregateOfImplU8InRangeImplU8, array<u8, 16>, tuple_16<InRangeImpl<u8>>, (), 9, 11488, 72>(
            (*this).print_one,
            is_10,
        );
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplWasmOpcodeElementOfImplSimd128,
            TupleWasmOpcodeElementOfImplSimd128,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8,
        >::call_2::<InRangeImpl<i32>, i32, 10, 13720, 80>((*this).print_one, is_11);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplWasmOpcodeElementOfImplSimd128,
            TupleWasmOpcodeElementOfImplSimd128,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8,
        >::call_2::<ArbitraryImplBool, bool, 11, 13856, 88>((*this).print_one, is_12);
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
    pub unsafe fn call(
        this: *const Self,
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
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
            TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl,
            TupleElementOfImplCorpusTypeElementOfImplCorpusType,
        >::call_wasm_opcode((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
            TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl,
            TupleElementOfImplCorpusTypeElementOfImplCorpusType,
        >::call_wasm_opcode_2((*this).print_one, is_2);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
            TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl,
            TupleElementOfImplCorpusTypeElementOfImplCorpusType,
        >::call::<ElementOfImplWasmOpcode, ElementOfImplCorpusType, 2, 160, 16>((*this).print_one, is_3);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
            TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl,
            TupleElementOfImplCorpusTypeElementOfImplCorpusType,
        >::call::<ElementOfImplWasmOpcode, ElementOfImplCorpusType, 3, 240, 24>((*this).print_one, is_4);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
            TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl,
            TupleElementOfImplCorpusTypeElementOfImplCorpusType,
        >::call_2::<AggregateOfImplSimd128, TupleCopyableAnyCopyableAny, (), 4, 320, 32>(
            (*this).print_one, is_5
        );
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
            TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl,
            TupleElementOfImplCorpusTypeElementOfImplCorpusType,
        >::call_2::<
            OneOfImplI32,
            variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
            TupleElementOfImplArbitraryImpl<ElementOfImpl<i32>, ArbitraryImpl<i32>>,
            5,
            392,
            40,
        >((*this).print_one, is_6);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
            TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl,
            TupleElementOfImplCorpusTypeElementOfImplCorpusType,
        >::call::<InRangeImpl<u8>, u8, 6, 640, 48>((*this).print_one, is_7);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
            TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl,
            TupleElementOfImplCorpusTypeElementOfImplCorpusType,
        >::call::<InRangeImpl<i32>, i32, 7, 776, 56>((*this).print_one, is_8);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
            TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl,
            TupleElementOfImplCorpusTypeElementOfImplCorpusType,
        >::call::<ArbitraryImplBool, bool, 8, 912, 64>((*this).print_one, is_9);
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
    pub unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
        is_5: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplU8InRangeImplSourceModuleSpec,
            TupleEdgeSpecSequenceContainerOfImpl,
            TupleU8List,
        >::call_then_export_spec_aggregate_of_impl((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplU8InRangeImplSourceModuleSpec,
            TupleEdgeSpecSequenceContainerOfImpl,
            TupleU8List,
        >::call_then_export_spec_aggregate_of_impl_2((*this).print_one, is_2);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplU8InRangeImplSourceModuleSpec,
            TupleEdgeSpecSequenceContainerOfImpl,
            TupleU8List,
        >::call_then_export_spec_aggregate_of_impl_3((*this).print_one, is_3);
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplU8InRangeImplSourceModuleSpec,
            TupleEdgeSpecSequenceContainerOfImpl,
            TupleU8List,
        >::call::<AggregateOfImplU8ArbitraryImpl, tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, 3, 600>(
            (*this).print_one,
            is_4,
        );
        AggregatePrinterPrintFormattedAggregateValueClosure::<
            AggregateOfImplU8InRangeImplSourceModuleSpec,
            TupleEdgeSpecSequenceContainerOfImpl,
            TupleU8List,
        >::call::<SequenceContainerOfImplStmtSpec, ListElementOfImplCorpusType, 4, 928>((*this).print_one, is_5);
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureOpKind_2 {
    #[inline]
    pub unsafe fn call_then_export_spec(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosureOpKind::call_3((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosureOpKind::call_5((*this).print_one, is_2);
        AggregatePrinterPrintFormattedAggregateValueClosureOpKind::call_then_export_spec((*this).print_one, is_3);
    }
}

impl
    VariantPrinterPrintCorpusValueClosure<
        TupleFuzzExtMulPairwiseTree,
        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        print_value_element_of_impl_corpus_type_element_of_impl_2::<FuzzExtMulPairwiseTree, AutodetectAggregatePrinter>(
            get_copy_0_tuple_2::<
                ElementOfImpl<FuzzExtMulPairwiseTree>,
                ElementOfImpl<FuzzExtMulPairwiseTree>,
                MapImplWasmOpcode,
            >((*(*this).this_).inner),
            *get::<
                variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
                ElementOfImplCorpusType,
                0,
            >((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type(this: *const Self, i: integral_constant<usize>) {
        print_value_element_of_impl_corpus_type_element_of_impl_2::<FuzzExtMulPairwiseTree, AutodetectAggregatePrinter>(
            get_copy_1_tuple_2::<
                ElementOfImpl<FuzzExtMulPairwiseTree>,
                ElementOfImpl<FuzzExtMulPairwiseTree>,
                MapImplWasmOpcode,
            >((*(*this).this_).inner),
            *get::<
                variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
                ElementOfImplCorpusType,
                1,
            >((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinter<ArbitraryJsonPrimitiveClosure<string>, TupleStringArbitraryImplString> {
    #[inline]
    pub unsafe fn print_corpus_value_string(
        this: *const Self,
        corpus_value: *const TupleStringBasicStringI8,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut value = rt::room!(Value);
        apply_index_print_corpus_value_closure_1_5(
            &raw mut value,
            MappedPrinterPrintCorpusValueClosure_2::<
                ArbitraryJsonPrimitiveClosure<string>,
                TupleStringArbitraryImplString,
                TupleStringBasicStringI8,
            > {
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
                        get_function_name::<ArbitraryJsonPrimitiveClosure<string>>(t.p(), (*this).mapper, default_name);
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosure_3::<
                    ArbitraryJsonPrimitiveClosure<string>,
                    TupleStringArbitraryImplString,
                    TupleStringBasicStringI8,
                > {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                apply_index_print_corpus_value_closure_1_11(MappedPrinterPrintCorpusValueClosure::<
                    ArbitraryJsonPrimitiveClosure<string>,
                    TupleStringArbitraryImplString,
                    TupleStringBasicStringI8,
                > {
                    print_one: &raw const print_one,
                });
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c")".as_ptr()));
            }
        }
    }
}

impl MappedPrinter<ArbitraryFlagsClosure, TupleOneOfImpl<OneOfImplFlag>> {
    #[inline]
    pub unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const TupleFlagVariant,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = apply_index_print_corpus_value_closure_1_2::<
            ArbitraryFlagsClosure,
            TupleOneOfImpl<OneOfImplFlag>,
            TupleFlagVariant,
            Flags<i32, i32, i32>,
            Flag,
            OneOfImplFlag,
            variant_2<__traits_2<Flag, Flag>, UnionFlag>,
        >(MappedPrinterPrintCorpusValueClosure_2::<
            ArbitraryFlagsClosure,
            TupleOneOfImpl<OneOfImplFlag>,
            TupleFlagVariant,
        > {
            this_: this,
            corpus_value,
        });
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                UnknownPrinter::print_user_value::<Flags<i32, i32, i32>>(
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
                        get_function_name::<ArbitraryFlagsClosure>(t.p(), (*this).mapper, default_name);
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosure_3::<
                    ArbitraryFlagsClosure,
                    TupleOneOfImpl<OneOfImplFlag>,
                    TupleFlagVariant,
                > {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                apply_index_print_corpus_value_closure_1_9(MappedPrinterPrintCorpusValueClosure::<
                    ArbitraryFlagsClosure,
                    TupleOneOfImpl<OneOfImplFlag>,
                    TupleFlagVariant,
                > {
                    print_one: &raw const print_one,
                });
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c")".as_ptr()));
            }
        }
    }
}

impl MappedPrinter<ArbitraryBytesClosure<u16>, TupleOneOfImpl<OneOfImplI8>> {
    #[inline]
    pub unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const TupleI8Variant,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value =
            apply_index_print_corpus_value_closure_1_3::<u16>(MappedPrinterPrintCorpusValueClosureI8Variant_2 {
                this_: this,
                corpus_value,
            });
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                IntegralPrinter::print_user_value_u16(&type_support::autodetect_type_printer(), value, out, mode);
            }
            PrintMode::SourceCode => 'switch: {
                if (*this).map_fn_name.empty() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    IntegralPrinter::print_user_value_u16(&type_support::autodetect_type_printer(), value, out, mode);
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
                        get_function_name::<ArbitraryBytesClosure<u16>>(t.p(), (*this).mapper, default_name);
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosureI8Variant_4 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                apply_index_print_corpus_value_closure_1_13(MappedPrinterPrintCorpusValueClosureI8Variant_6 {
                    print_one: &raw const print_one,
                });
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c")".as_ptr()));
            }
        }
    }
}

impl MappedPrinter<ArbitraryBytesClosure<u8>, TupleOneOfImpl<OneOfImplI8>> {
    #[inline]
    pub unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const TupleI8Variant,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = apply_index_print_corpus_value_closure_1_3::<u8>(MappedPrinterPrintCorpusValueClosureI8Variant {
            this_: this,
            corpus_value,
        });
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                IntegralPrinter::print_user_value_u8(&type_support::autodetect_type_printer(), value, out, mode);
            }
            PrintMode::SourceCode => 'switch: {
                if (*this).map_fn_name.empty() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    IntegralPrinter::print_user_value_u8(&type_support::autodetect_type_printer(), value, out, mode);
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
                        get_function_name::<ArbitraryBytesClosure<u8>>(t.p(), (*this).mapper, default_name);
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosureI8Variant_3 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                apply_index_print_corpus_value_closure_1_12(MappedPrinterPrintCorpusValueClosureI8Variant_5 {
                    print_one: &raw const print_one,
                });
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c")".as_ptr()));
            }
        }
    }
}

impl MappedPrinter<ArbitraryFloat32Closure, TupleU32ArbitraryImpl> {
    #[inline]
    pub unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const tuple_1_5,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = apply_index_1::<
            MappedPrinterPrintCorpusValueClosure_2<ArbitraryFloat32Closure, TupleU32ArbitraryImpl, tuple_1_5>,
            Float32,
            u32,
            ArbitraryImpl<u32>,
        >(MappedPrinterPrintCorpusValueClosure_2::<
            ArbitraryFloat32Closure,
            TupleU32ArbitraryImpl,
            tuple_1_5,
        > {
            this_: this,
            corpus_value,
        });
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                CustomPrinter::print_user_value::<Float32>(
                    &mut autodetect_type_printer_4(),
                    &raw const value,
                    out,
                    mode,
                );
            }
            PrintMode::SourceCode => 'switch: {
                if (*this).map_fn_name.empty() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    CustomPrinter::print_user_value::<Float32>(
                        &mut autodetect_type_printer_4(),
                        &raw const value,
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
                        get_function_name::<ArbitraryFloat32Closure>(t.p(), (*this).mapper, default_name);
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosure_3::<
                    ArbitraryFloat32Closure,
                    TupleU32ArbitraryImpl,
                    tuple_1_5,
                > {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                apply_index_print_corpus_value_closure_1::<
                    ArbitraryFloat32Closure,
                    TupleU32ArbitraryImpl,
                    tuple_1_5,
                    ArbitraryImpl<u32>,
                    u32,
                >(MappedPrinterPrintCorpusValueClosure::<
                    ArbitraryFloat32Closure,
                    TupleU32ArbitraryImpl,
                    tuple_1_5,
                > {
                    print_one: &raw const print_one,
                });
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c")".as_ptr()));
            }
        }
    }
}

impl MappedPrinter<ArbitraryBinopStructureClosure, TupleInRangeImpl<InRangeImpl<i32>>> {
    #[inline]
    pub unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const tuple_1_3,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = apply_index_1::<MappedPrinterPrintCorpusValueClosureI32, bool, i32, InRangeImpl<i32>>(
            MappedPrinterPrintCorpusValueClosureI32 { this_: this, corpus_value },
        );
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                IntegralPrinter::print_user_value_bool(&type_support::autodetect_type_printer(), value, out, mode);
            }
            PrintMode::SourceCode => 'switch: {
                if (*this).map_fn_name.empty() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    IntegralPrinter::print_user_value_bool(&type_support::autodetect_type_printer(), value, out, mode);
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
                        get_function_name::<ArbitraryBinopStructureClosure>(t.p(), (*this).mapper, default_name);
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosureI32_2 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                apply_index_print_corpus_value_closure_1::<
                    ArbitraryBinopStructureClosure,
                    TupleInRangeImpl<InRangeImpl<i32>>,
                    tuple_1_3,
                    InRangeImpl<i32>,
                    i32,
                >(MappedPrinterPrintCorpusValueClosureI32_3 { print_one: &raw const print_one });
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c")".as_ptr()));
            }
        }
    }
}

impl MappedPrinter<ArbitrarySimdClosure, TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>> {
    #[inline]
    pub unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const TupleArray<array<i32, 4>>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = apply_index_print_corpus_value_closure_1_4(MappedPrinterPrintCorpusValueClosureI32Array {
            this_: this,
            corpus_value,
        });
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                CustomPrinter::print_user_value::<Simd128>(
                    &mut autodetect_type_printer_4(),
                    &raw const value,
                    out,
                    mode,
                );
            }
            PrintMode::SourceCode => 'switch: {
                if (*this).map_fn_name.empty() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    CustomPrinter::print_user_value::<Simd128>(
                        &mut autodetect_type_printer_4(),
                        &raw const value,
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
                        get_function_name::<ArbitrarySimdClosure>(t.p(), (*this).mapper, default_name);
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosureI32Array_2 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                apply_index_print_corpus_value_closure_1_10(MappedPrinterPrintCorpusValueClosureI32Array_3 {
                    print_one: &raw const print_one,
                });
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c")".as_ptr()));
            }
        }
    }
}

impl MappedPrinterExtMulPairwiseTreeClosure {
    #[inline]
    pub unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const tuple_13<ElementOfImplCorpusType, u8, bool>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = apply_index_13_2::<MappedPrinterPrintCorpusValueClosureWasmOpcode, FuzzExtMulPairwiseTree>(
            MappedPrinterPrintCorpusValueClosureWasmOpcode { this_: this, corpus_value },
        );
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                AutodetectAggregatePrinter::print_user_value_fuzz_ext_mul_pairwise_tree(
                    &mut autodetect_type_printer_3(),
                    &raw const value,
                    out,
                    mode,
                );
            }
            PrintMode::SourceCode => 'switch: {
                if (*this).map_fn_name.empty() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    AutodetectAggregatePrinter::print_user_value_fuzz_ext_mul_pairwise_tree(
                        &mut autodetect_type_printer_3(),
                        &raw const value,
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
                        get_function_name::<ExtMulPairwiseTreeClosure>(t.p(), (*this).mapper, default_name);
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosureWasmOpcode_2 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                apply_index_13::<MappedPrinterPrintCorpusValueClosureWasmOpcode_3>(
                    MappedPrinterPrintCorpusValueClosureWasmOpcode_3 { print_one: &raw const print_one },
                );
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c")".as_ptr()));
            }
        }
    }
}

impl MappedPrinter<ConstructorOfClosureValType<AggregateOfImpl_2>, TupleAggregateOfImpl<AggregateOfImpl_2>> {
    #[inline]
    pub unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const TupleTuple<tuple_1_4>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value =
            apply_index_print_corpus_value_closure_1_2::<
                ConstructorOfClosureValType<AggregateOfImpl_2>,
                TupleAggregateOfImpl<AggregateOfImpl_2>,
                TupleTuple<tuple_1_4>,
                ValType,
                NumType,
                AggregateOfImpl_2,
                tuple_1_4,
            >(MappedPrinterPrintCorpusValueClosureElementOfImplCorpusType { this_: this, corpus_value });
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                UnknownPrinter::print_user_value::<ValType>(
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
                        get_function_name::<ConstructorOfClosureValType<AggregateOfImpl_2>>(
                            t.p(),
                            (*this).mapper,
                            default_name,
                        );
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosureElementOfImplCorpusType_2 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                apply_index_print_corpus_value_closure_1_14(
                    MappedPrinterPrintCorpusValueClosureElementOfImplCorpusType_3 { print_one: &raw const print_one },
                );
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c")".as_ptr()));
            }
        }
    }
}

impl MappedPrinter<ConstructorOfClosureFuzzBinopOp, TupleI32InRangeImpl> {
    #[inline]
    pub unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const tuple<i32, i32, tuple_1_3>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = apply_index_3_2::<MappedPrinterPrintCorpusValueClosureI32InRangeImpl, FuzzBinopOp>(
            MappedPrinterPrintCorpusValueClosureI32InRangeImpl { this_: this, corpus_value },
        );
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                AutodetectAggregatePrinter::print_user_value_fuzz_binop_op(
                    &mut autodetect_type_printer_3(),
                    &raw const value,
                    out,
                    mode,
                );
            }
            PrintMode::SourceCode => 'switch: {
                if (*this).map_fn_name.empty() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    AutodetectAggregatePrinter::print_user_value_fuzz_binop_op(
                        &mut autodetect_type_printer_3(),
                        &raw const value,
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
                        get_function_name::<ConstructorOfClosureFuzzBinopOp>(t.p(), (*this).mapper, default_name);
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosureI32InRangeImpl_2 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                apply_index_print_corpus_value_closure_3(MappedPrinterPrintCorpusValueClosureI32InRangeImpl_3 {
                    print_one: &raw const print_one,
                });
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c")".as_ptr()));
            }
        }
    }
}

impl MappedPrinter<ConstructorOfClosureRefType, TupleGenericKind> {
    #[inline]
    pub unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const TupleElementOfImplCorpusTypeVariant,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = apply_index_3_2::<
            MappedPrinterPrintCorpusValueClosure_2<
                ConstructorOfClosureRefType,
                TupleGenericKind,
                TupleElementOfImplCorpusTypeVariant,
            >,
            RefType,
        >(MappedPrinterPrintCorpusValueClosure_2::<
            ConstructorOfClosureRefType,
            TupleGenericKind,
            TupleElementOfImplCorpusTypeVariant,
        > {
            this_: this,
            corpus_value,
        });
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                UnknownPrinter::print_user_value::<RefType>(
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
                        get_function_name::<ConstructorOfClosureRefType>(t.p(), (*this).mapper, default_name);
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosure_3::<
                    ConstructorOfClosureRefType,
                    TupleGenericKind,
                    TupleElementOfImplCorpusTypeVariant,
                > {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                apply_index_print_corpus_value_closure_3_2(MappedPrinterPrintCorpusValueClosure::<
                    ConstructorOfClosureRefType,
                    TupleGenericKind,
                    TupleElementOfImplCorpusTypeVariant,
                > {
                    print_one: &raw const print_one,
                });
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c")".as_ptr()));
            }
        }
    }
}

impl MappedPrinterConstructorOfClosure {
    #[inline]
    pub unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const TupleElementOfImplCorpusTypeVariantList,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut value = rt::room!(SubType);
        apply_index_3::<SubType, MappedPrinterPrintCorpusValueClosureBool>(
            &raw mut value,
            MappedPrinterPrintCorpusValueClosureBool { this_: this, corpus_value },
        );
        let _value = rt::guard(&raw mut value);
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                UnknownPrinter::print_user_value::<SubType>(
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
                        get_function_name::<
                            ConstructorOfClosure<SubType, VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>,
                        >(t.p(), (*this).mapper, default_name);
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosureBool_2 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                apply_index_print_corpus_value_closure_3_3(MappedPrinterPrintCorpusValueClosureBool_3 {
                    print_one: &raw const print_one,
                });
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c")".as_ptr()));
            }
        }
    }
}

impl MappedPrinter<ConstructorOfClosureValType<VariantOfImplNumType>, TupleNumTypeVariant> {
    #[inline]
    pub unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = apply_index_print_corpus_value_closure_1_6(MappedPrinterPrintCorpusValueClosure_2::<
            ConstructorOfClosureValType<VariantOfImplNumType>,
            TupleNumTypeVariant,
            crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant,
        > {
            this_: this,
            corpus_value,
        });
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                UnknownPrinter::print_user_value::<ValType>(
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
                        get_function_name::<ConstructorOfClosureValType<VariantOfImplNumType>>(
                            t.p(),
                            (*this).mapper,
                            default_name,
                        );
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosure_3::<
                    ConstructorOfClosureValType<VariantOfImplNumType>,
                    TupleNumTypeVariant,
                    crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant,
                > {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                apply_index_print_corpus_value_closure_1_16(MappedPrinterPrintCorpusValueClosure::<
                    ConstructorOfClosureValType<VariantOfImplNumType>,
                    TupleNumTypeVariant,
                    crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant,
                > {
                    print_one: &raw const print_one,
                });
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c")".as_ptr()));
            }
        }
    }
}

impl MappedPrinter<Option<unsafe fn(*mut Value, *const MapValueString)>, TupleStringMap> {
    #[inline]
    pub unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const TupleList<
            list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
        >,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut value = rt::room!(Value);
        apply_index_1_2::<
            Value,
            MappedPrinterPrintCorpusValueClosureString,
            AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>,
            AggregateOfImplStringValue,
            (),
        >(&raw mut value, MappedPrinterPrintCorpusValueClosureString { this_: this, corpus_value });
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
                        get_function_name_fn::<Value, MapValueString>(t.p(), *(*this).mapper, default_name);
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosureString_2 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                apply_index_print_corpus_value_closure_1_15(MappedPrinterPrintCorpusValueClosureString_3 {
                    print_one: &raw const print_one,
                });
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c")".as_ptr()));
            }
        }
    }
}

impl MappedPrinterFn {
    #[inline]
    pub unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const TupleList<list<CopyableAny, allocator<CopyableAny>>>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut value = rt::room!(Value);
        apply_index_1_2::<
            Value,
            MappedPrinterPrintCorpusValueClosureCopyableAny,
            SequenceContainerOfImplValue,
            Domain<Value>,
            (),
        >(&raw mut value, MappedPrinterPrintCorpusValueClosureCopyableAny { this_: this, corpus_value });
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
                        get_function_name_fn::<Value, vector<Value, allocator<Value>>>(
                            t.p(),
                            *(*this).mapper,
                            default_name,
                        );
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosureCopyableAny_2 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                apply_index_print_corpus_value_closure_1_8(MappedPrinterPrintCorpusValueClosureCopyableAny_3 {
                    print_one: &raw const print_one,
                });
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c")".as_ptr()));
            }
        }
    }
}

impl MappedPrinter<Option<unsafe fn(*mut string, *const Value)>, TupleValueDomain> {
    #[inline]
    pub unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const TupleCopyableAny,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut value = rt::room!(string);
        apply_index_1_2::<
            string,
            MappedPrinterPrintCorpusValueClosure_2<
                Option<unsafe fn(*mut string, *const Value)>,
                TupleValueDomain,
                TupleCopyableAny,
            >,
            (),
            (),
            (),
        >(
            &raw mut value,
            MappedPrinterPrintCorpusValueClosure_2::<
                Option<unsafe fn(*mut string, *const Value)>,
                TupleValueDomain,
                TupleCopyableAny,
            > {
                this_: this,
                corpus_value,
            },
        );
        let _value = rt::guard(&raw mut value);
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                autodetect_type_printer_5().print_user_value_string(&raw const value, out, mode);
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
                        get_function_name_fn::<string, Value>(t.p(), *(*this).mapper, default_name);
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosure_3::<
                    Option<unsafe fn(*mut string, *const Value)>,
                    TupleValueDomain,
                    TupleCopyableAny,
                > {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                apply_index_print_corpus_value_closure_1_7(MappedPrinterPrintCorpusValueClosure::<
                    Option<unsafe fn(*mut string, *const Value)>,
                    TupleValueDomain,
                    TupleCopyableAny,
                > {
                    print_one: &raw const print_one,
                });
                format_format_raw_sink(out, &FormatSpecTemplate0::new(c")".as_ptr()));
            }
        }
    }
}

impl
    MappedPrinterPrintCorpusValueClosure_2<
        ArbitraryJsonPrimitiveClosure<string>,
        TupleStringArbitraryImplString,
        TupleStringBasicStringI8,
    >
{
    #[inline]
    pub unsafe fn call_string(ret: *mut Value, this: *const Self, i: integral_constant<usize>) {
        {
            rt::temp!(t, string);
            ArbitraryJsonPrimitiveClosure::<string>::call(ret, (*(*this).this_).mapper, {
                ContainerOfImplBaseI8CharTraits::get_value(
                    t.p(),
                    get_copy_string_arbitrary_impl((*(*this).this_).inner) as *const ContainerOfImplBaseI8CharTraits,
                    get_copy_string_tuple((*this).corpus_value),
                );
                t.live()
            });
        }
    }
}

impl MappedPrinterPrintCorpusValueClosureI32Array {
    #[inline]
    pub unsafe fn call_i32_array(this: *const Self, i: integral_constant<usize>) -> Simd128 {
        ArbitrarySimdClosure::call(
            (*(*this).this_).mapper,
            AggregateOfImplI32ArbitraryImpl::get_value_i32_array(
                get_copy_aggregate_of_impl::<AggregateOfImplI32ArbitraryImpl>((*(*this).this_).inner),
                *get_copy_array::<i32, 4>((*this).corpus_value),
            ),
        )
    }
}

impl MappedPrinterPrintCorpusValueClosureWasmOpcode {
    #[inline]
    pub unsafe fn call_usize(
        this: *const Self,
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
        ExtMulPairwiseTreeClosure::call(
            (*(*this).this_).mapper,
            ElementOfImplWasmOpcode::get_value(
                get_copy_0_8::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*(*this).this_).inner),
                *get_copy_0_8::<ElementOfImplCorpusType, u8, bool>((*this).corpus_value),
            ),
            ElementOfImplWasmOpcode::get_value(
                get_copy_1_7::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*(*this).this_).inner),
                *get_copy_1_7::<ElementOfImplCorpusType, u8, bool>((*this).corpus_value),
            ),
            DomainBaseU8InRangeImpl::get_value(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 2, 160>(
                    (*(*this).this_).inner,
                ) as *const DomainBaseU8InRangeImpl,
                *get_copy::<ElementOfImplCorpusType, u8, bool, u8, 2, 16>((*this).corpus_value),
            ),
            DomainBaseU8InRangeImpl::get_value(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 3, 296>(
                    (*(*this).this_).inner,
                ) as *const DomainBaseU8InRangeImpl,
                *get_copy::<ElementOfImplCorpusType, u8, bool, u8, 3, 17>((*this).corpus_value),
            ),
            ElementOfImplWasmOpcode::get_value(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ElementOfImplWasmOpcode, 4, 432>(
                    (*(*this).this_).inner,
                ),
                *get_copy::<ElementOfImplCorpusType, u8, bool, ElementOfImplCorpusType, 4, 24>((*this).corpus_value),
            ),
            ElementOfImplWasmOpcode::get_value(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ElementOfImplWasmOpcode, 5, 512>(
                    (*(*this).this_).inner,
                ),
                *get_copy::<ElementOfImplCorpusType, u8, bool, ElementOfImplCorpusType, 5, 32>((*this).corpus_value),
            ),
            DomainBaseU8InRangeImpl::get_value(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 6, 592>(
                    (*(*this).this_).inner,
                ) as *const DomainBaseU8InRangeImpl,
                *get_copy::<ElementOfImplCorpusType, u8, bool, u8, 6, 40>((*this).corpus_value),
            ),
            DomainBaseU8InRangeImpl::get_value(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 7, 728>(
                    (*(*this).this_).inner,
                ) as *const DomainBaseU8InRangeImpl,
                *get_copy::<ElementOfImplCorpusType, u8, bool, u8, 7, 41>((*this).corpus_value),
            ),
            ElementOfImplWasmOpcode::get_value(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ElementOfImplWasmOpcode, 8, 864>(
                    (*(*this).this_).inner,
                ),
                *get_copy::<ElementOfImplCorpusType, u8, bool, ElementOfImplCorpusType, 8, 48>((*this).corpus_value),
            ),
            DomainBaseU8InRangeImpl::get_value(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 9, 944>(
                    (*(*this).this_).inner,
                ) as *const DomainBaseU8InRangeImpl,
                *get_copy::<ElementOfImplCorpusType, u8, bool, u8, 9, 56>((*this).corpus_value),
            ),
            DomainBaseBoolArbitraryImpl::get_value(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ArbitraryImplBool, 10, 1080>(
                    (*(*this).this_).inner,
                ) as *const DomainBaseBoolArbitraryImpl,
                *get_copy::<ElementOfImplCorpusType, u8, bool, bool, 10, 57>((*this).corpus_value),
            ),
            ElementOfImplWasmOpcode::get_value(
                get_copy::<
                    ElementOfImplWasmOpcode,
                    InRangeImpl<u8>,
                    ArbitraryImplBool,
                    ElementOfImplWasmOpcode,
                    11,
                    1136,
                >((*(*this).this_).inner),
                *get_copy::<ElementOfImplCorpusType, u8, bool, ElementOfImplCorpusType, 11, 64>((*this).corpus_value),
            ),
            DomainBaseBoolArbitraryImpl::get_value(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ArbitraryImplBool, 12, 1216>(
                    (*(*this).this_).inner,
                ) as *const DomainBaseBoolArbitraryImpl,
                *get_copy::<ElementOfImplCorpusType, u8, bool, bool, 12, 72>((*this).corpus_value),
            ),
        )
    }
}

impl MappedPrinterPrintCorpusValueClosureI32InRangeImpl {
    #[inline]
    pub unsafe fn call_i32_tuple(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> FuzzBinopOp {
        ConstructorOfClosureFuzzBinopOp::call(
            (*(*this).this_).mapper,
            DomainBaseI32InRangeImpl::get_value(
                get_copy_0_tuple_2::<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>((*(*this).this_).inner)
                    as *const DomainBaseI32InRangeImpl,
                *get_copy_0_tuple::<i32, i32, tuple_1_3>((*this).corpus_value),
            ),
            DomainBaseI32InRangeImpl::get_value(
                get_copy_1_tuple_2::<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>((*(*this).this_).inner)
                    as *const DomainBaseI32InRangeImpl,
                *get_copy_1_tuple::<i32, i32, tuple_1_3>((*this).corpus_value),
            ),
            MapImplI32::get_value(
                get_copy_2_3::<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32, 272>((*(*this).this_).inner),
                get_copy_2_2::<i32, i32, tuple_1_3>((*this).corpus_value),
            ),
        )
    }
}

impl
    MappedPrinterPrintCorpusValueClosure_2<
        ConstructorOfClosureRefType,
        TupleGenericKind,
        TupleElementOfImplCorpusTypeVariant,
    >
{
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> RefType {
        ConstructorOfClosureRefType::call(
            (*(*this).this_).mapper,
            VariantOfImplGenericKind::get_value(
                get_copy_0_tuple_2::<VariantOfImplGenericKind, ElementOfImpl<SharedFlag>, ElementOfImpl<Nullability>>(
                    (*(*this).this_).inner,
                ),
                get_copy_0_tuple::<
                    variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
                    ElementOfImplCorpusType,
                    ElementOfImplCorpusType,
                >((*this).corpus_value),
            ),
            <ElementOfImpl<SharedFlag>>::get_value(
                get_copy_1_tuple_2::<VariantOfImplGenericKind, ElementOfImpl<SharedFlag>, ElementOfImpl<Nullability>>(
                    (*(*this).this_).inner,
                ),
                *get_copy_1_tuple::<
                    variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
                    ElementOfImplCorpusType,
                    ElementOfImplCorpusType,
                >((*this).corpus_value),
            ),
            <ElementOfImpl<Nullability>>::get_value(
                get_copy_2_3::<VariantOfImplGenericKind, ElementOfImpl<SharedFlag>, ElementOfImpl<Nullability>, 352>(
                    (*(*this).this_).inner,
                ),
                *get_copy_2_2::<
                    variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
                    ElementOfImplCorpusType,
                    ElementOfImplCorpusType,
                >((*this).corpus_value),
            ),
        )
    }
}

impl MappedPrinterPrintCorpusValueClosureBool {
    #[inline]
    pub unsafe fn call_tuple(
        ret: *mut SubType,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, variant_3<8, CopyAssignmentArrayType>);
            ConstructorOfClosure::<SubType, VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>::call(
                ret,
                (*(*this).this_).mapper,
                {
                    VariantOfImplFunctionType::get_value(
                        t.p(),
                        get_copy_0_tuple_2::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>(
                            (*(*this).this_).inner,
                        ),
                        get_copy_0_tuple_2::<
                            VariantElementOfImplCorpusType,
                            bool,
                            variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
                        >((*this).corpus_value),
                    );
                    t.live()
                },
                &mut DomainBaseBoolArbitraryImpl::get_value(
                    get_copy_1_tuple_2::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>(
                        (*(*this).this_).inner,
                    ) as *const DomainBaseBoolArbitraryImpl,
                    *get_copy_1_tuple_2::<
                        VariantElementOfImplCorpusType,
                        bool,
                        variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
                    >((*this).corpus_value),
                ),
                &mut OneOfImplU32::get_value(
                    get_copy_2_3::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32, 4592>(
                        (*(*this).this_).inner,
                    ),
                    get_copy_2_3::<
                        VariantElementOfImplCorpusType,
                        bool,
                        variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
                        96,
                    >((*this).corpus_value),
                ),
            );
        }
    }
}

impl
    MappedPrinterPrintCorpusValueClosure_2<
        ConstructorOfClosureValType<VariantOfImplNumType>,
        TupleNumTypeVariant,
        crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariant,
    >
{
    #[inline]
    pub unsafe fn call_num_type(this: *const Self, i: integral_constant<usize>) -> ValType {
        ConstructorOfClosureValType::<VariantOfImplNumType>::call(
            (*(*this).this_).mapper,
            &mut VariantOfImplNumType::get_value(
                get_copy_num_type((*(*this).this_).inner),
                get_copy_element_of_impl_corpus_type_tuple((*this).corpus_value),
            ),
        )
    }
}

impl
    MappedPrinterPrintCorpusValueClosure_2<
        Option<unsafe fn(*mut string, *const Value)>,
        TupleValueDomain,
        TupleCopyableAny,
    >
{
    #[inline]
    pub unsafe fn call_value(ret: *mut string, this: *const Self, i: integral_constant<usize>) {
        {
            rt::temp!(t, Value);
            rt::known(*(*(*this).this_).mapper)(ret, {
                Domain::<Value>::get_value_copyable_any(
                    t.p(),
                    get_copy_value_tuple((*(*this).this_).inner),
                    get_copy_copyable_any_tuple((*this).corpus_value),
                );
                t.live()
            });
        }
    }
}

impl MappedPrinterPrintCorpusValueClosureWasmOpcode_2 {
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type_tuple(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<0>() != 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        print_value_element_of_impl_corpus_type_wasm_opcode(
            get_copy_0_8::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*(*this).this_).inner),
            *get_copy_0_8::<ElementOfImplCorpusType, u8, bool>((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type_tuple_2(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<1>() != 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        print_value_element_of_impl_corpus_type_wasm_opcode(
            get_copy_1_7::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*(*this).this_).inner),
            *get_copy_1_7::<ElementOfImplCorpusType, u8, bool>((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinterPrintCorpusValueClosureI32InRangeImpl_2 {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<0>() != 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        print_value::<InRangeImpl<i32>, i32>(
            get_copy_0_tuple_2::<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>((*(*this).this_).inner),
            *get_copy_0_tuple::<i32, i32, tuple_1_3>((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_i32_2(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<2>() != 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        print_value_i32_tuple_arbitrary_binop_structure_closure(
            get_copy_2_3::<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32, 272>((*(*this).this_).inner),
            get_copy_2_2::<i32, i32, tuple_1_3>((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl
    MappedPrinterPrintCorpusValueClosure_3<
        ConstructorOfClosureRefType,
        TupleGenericKind,
        TupleElementOfImplCorpusTypeVariant,
    >
{
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type_variant(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<0>() != 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        print_value_variant::<
            VariantOfImplGenericKind,
            ElementOfImplCorpusType,
            u32,
            UnionElementOfImplCorpusTypeU32,
            TupleElementOfImplU32<ElementOfImplGenericKind>,
        >(
            get_copy_0_tuple_2::<VariantOfImplGenericKind, ElementOfImpl<SharedFlag>, ElementOfImpl<Nullability>>(
                (*(*this).this_).inner,
            ),
            get_copy_0_tuple::<
                variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
                ElementOfImplCorpusType,
                ElementOfImplCorpusType,
            >((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type_variant_2(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<2>() != 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        print_value_element_of_impl_corpus_type_element_of_impl::<Nullability>(
            get_copy_2_3::<VariantOfImplGenericKind, ElementOfImpl<SharedFlag>, ElementOfImpl<Nullability>, 352>(
                (*(*this).this_).inner,
            ),
            *get_copy_2_2::<
                variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
                ElementOfImplCorpusType,
                ElementOfImplCorpusType,
            >((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinterPrintCorpusValueClosureBool_2 {
    #[inline]
    pub unsafe fn call_tuple(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<0>() != 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        print_value_5::<
            VariantOfImplFunctionType,
            VariantElementOfImplCorpusType,
            VariantPrinter<tuple<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>>,
            3,
            (),
            (),
        >(
            get_copy_0_tuple_2::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>((*(*this).this_).inner),
            get_copy_0_tuple_2::<
                VariantElementOfImplCorpusType,
                bool,
                variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
            >((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_tuple_2(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<1>() != 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        print_value_4::<ArbitraryImplBool, bool, IntegralPrinter, VectorBool>(
            get_copy_1_tuple_2::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>((*(*this).this_).inner),
            *get_copy_1_tuple_2::<
                VariantElementOfImplCorpusType,
                bool,
                variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
            >((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_tuple_3(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<2>() != 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        print_value_variant::<
            OneOfImplU32,
            ElementOfImplCorpusType,
            u32,
            UnionElementOfImplCorpusTypeU32,
            TupleElementOfImplU32<ElementOfImpl<u32>>,
        >(
            get_copy_2_3::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32, 4592>((*(*this).this_).inner),
            get_copy_2_3::<
                VariantElementOfImplCorpusType,
                bool,
                variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
                96,
            >((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinterPrintCorpusValueClosureWasmOpcode_3 {
    #[inline]
    pub unsafe fn call_usize(
        this: *const Self,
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
        MappedPrinterPrintCorpusValueClosureWasmOpcode_2::call_element_of_impl_corpus_type_tuple((*this).print_one, is);
        MappedPrinterPrintCorpusValueClosureWasmOpcode_2::call_element_of_impl_corpus_type_tuple_2(
            (*this).print_one,
            is_2,
        );
        MappedPrinterPrintCorpusValueClosureWasmOpcode_2::call::<2, InRangeImpl<u8>, u8, 160, 16>(
            (*this).print_one,
            is_3,
        );
        MappedPrinterPrintCorpusValueClosureWasmOpcode_2::call::<3, InRangeImpl<u8>, u8, 296, 17>(
            (*this).print_one,
            is_4,
        );
        MappedPrinterPrintCorpusValueClosureWasmOpcode_2::call::<
            4,
            ElementOfImplWasmOpcode,
            ElementOfImplCorpusType,
            432,
            24,
        >((*this).print_one, is_5);
        MappedPrinterPrintCorpusValueClosureWasmOpcode_2::call::<
            5,
            ElementOfImplWasmOpcode,
            ElementOfImplCorpusType,
            512,
            32,
        >((*this).print_one, is_6);
        MappedPrinterPrintCorpusValueClosureWasmOpcode_2::call::<6, InRangeImpl<u8>, u8, 592, 40>(
            (*this).print_one,
            is_7,
        );
        MappedPrinterPrintCorpusValueClosureWasmOpcode_2::call::<7, InRangeImpl<u8>, u8, 728, 41>(
            (*this).print_one,
            is_8,
        );
        MappedPrinterPrintCorpusValueClosureWasmOpcode_2::call::<
            8,
            ElementOfImplWasmOpcode,
            ElementOfImplCorpusType,
            864,
            48,
        >((*this).print_one, is_9);
        MappedPrinterPrintCorpusValueClosureWasmOpcode_2::call::<9, InRangeImpl<u8>, u8, 944, 56>(
            (*this).print_one,
            is_10,
        );
        MappedPrinterPrintCorpusValueClosureWasmOpcode_2::call::<10, ArbitraryImplBool, bool, 1080, 57>(
            (*this).print_one,
            is_11,
        );
        MappedPrinterPrintCorpusValueClosureWasmOpcode_2::call::<
            11,
            ElementOfImplWasmOpcode,
            ElementOfImplCorpusType,
            1136,
            64,
        >((*this).print_one, is_12);
        MappedPrinterPrintCorpusValueClosureWasmOpcode_2::call::<12, ArbitraryImplBool, bool, 1216, 72>(
            (*this).print_one,
            is_13,
        );
    }
}

impl MappedPrinterPrintCorpusValueClosureI32InRangeImpl_3 {
    #[inline]
    pub unsafe fn call_i32(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        MappedPrinterPrintCorpusValueClosureI32InRangeImpl_2::call_i32((*this).print_one, is);
        MappedPrinterPrintCorpusValueClosureI32InRangeImpl_2::call((*this).print_one, is_2);
        MappedPrinterPrintCorpusValueClosureI32InRangeImpl_2::call_i32_2((*this).print_one, is_3);
    }
}

impl
    MappedPrinterPrintCorpusValueClosure<
        ConstructorOfClosureRefType,
        TupleGenericKind,
        TupleElementOfImplCorpusTypeVariant,
    >
{
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        MappedPrinterPrintCorpusValueClosure_3::<
            ConstructorOfClosureRefType,
            TupleGenericKind,
            TupleElementOfImplCorpusTypeVariant,
        >::call_element_of_impl_corpus_type_variant((*this).print_one, is);
        MappedPrinterPrintCorpusValueClosure_3::<
            ConstructorOfClosureRefType,
            TupleGenericKind,
            TupleElementOfImplCorpusTypeVariant,
        >::call((*this).print_one, is_2);
        MappedPrinterPrintCorpusValueClosure_3::<
            ConstructorOfClosureRefType,
            TupleGenericKind,
            TupleElementOfImplCorpusTypeVariant,
        >::call_element_of_impl_corpus_type_variant_2((*this).print_one, is_3);
    }
}

impl MappedPrinterPrintCorpusValueClosureBool_3 {
    #[inline]
    pub unsafe fn call_tuple(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        MappedPrinterPrintCorpusValueClosureBool_2::call_tuple((*this).print_one, is);
        MappedPrinterPrintCorpusValueClosureBool_2::call_tuple_2((*this).print_one, is_2);
        MappedPrinterPrintCorpusValueClosureBool_2::call_tuple_3((*this).print_one, is_3);
    }
}

impl AutodetectAggregatePrinter {
    #[inline]
    pub unsafe fn print_user_value_i32_array(
        this: *mut Self,
        v: *const array<i32, 4>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound =
            detect_bind_aggregate::<array<i32, 4>, tuple_4<*const i32, *const i32, *const i32, *const i32>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureI32 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_i32_array(),
        );
        apply_index_4::<
            AutodetectAggregatePrinterPrintUserValueClosureI32_2,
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
            (),
            (),
            (),
            (),
            0,
        >(AutodetectAggregatePrinterPrintUserValueClosureI32_2 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_u8(
        this: *mut Self,
        v: *const array<u8, 16>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<array<u8, 16>, tuple_16<*const u8>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureU8 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_u8(),
        );
        apply_index_16::<AutodetectAggregatePrinterPrintUserValueClosureU8_2>(
            AutodetectAggregatePrinterPrintUserValueClosureU8_2 {
                print_one: &raw const print_one,
                _of: std::marker::PhantomData,
            },
        );
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_simd128(
        this: *mut Self,
        v: *const array<Simd128, 2>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<array<Simd128, 2>, tuple_2_2<*const Simd128, *const Simd128>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureSimd128_2 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_simd128(),
        );
        apply_index_print_user_value_closure_2_2(AutodetectAggregatePrinterPrintUserValueClosureSimd128_2_2 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_simd128_2(
        this: *mut Self,
        v: *const array<Simd128, 3>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound =
            detect_bind_aggregate::<array<Simd128, 3>, tuple<*const Simd128, *const Simd128, *const Simd128>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureSimd128_3 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_simd128_2(),
        );
        apply_index_print_user_value_closure_3_2(AutodetectAggregatePrinterPrintUserValueClosureSimd128_3_2 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_simd128_3(
        this: *mut Self,
        v: *const array<Simd128, 4>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<
            array<Simd128, 4>,
            tuple_4<*const Simd128, *const Simd128, *const Simd128, *const Simd128>,
        >(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureSimd128_4 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_simd128_3(),
        );
        apply_index_4::<
            AutodetectAggregatePrinterPrintUserValueClosureSimd128_4_2,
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
            (),
            (),
            (),
            (),
            0,
        >(AutodetectAggregatePrinterPrintUserValueClosureSimd128_4_2 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_string_pair(
        this: *mut Self,
        v: *const pair<string, Value>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<pair<string, Value>, tuple_2_2<*const string, *const Value>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureString {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_string_pair(),
        );
        apply_index_print_user_value_closure_2_6(AutodetectAggregatePrinterPrintUserValueClosureString_2 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_i32_tuple(
        this: *mut Self,
        v: *const TupleI32I32U8Allocator,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<TupleI32I32U8Allocator, TupleI32I32>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure::<TupleI32I32U8Allocator, TupleI32I32> {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_i32_tuple(),
        );
        apply_index_4::<
            AutodetectAggregatePrinterPrintUserValueClosure_2<TupleI32I32U8Allocator, TupleI32I32>,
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
            (),
            (),
            (),
            (),
            0,
        >(AutodetectAggregatePrinterPrintUserValueClosure_2::<TupleI32I32U8Allocator, TupleI32I32> {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_i32_tuple_2(
        this: *mut Self,
        v: *const TupleI32I32U8,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<TupleI32I32U8, TupleI32I32_2>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure::<TupleI32I32U8, TupleI32I32_2> {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_i32_tuple_2(),
        );
        apply_index_print_user_value_closure_3_3(AutodetectAggregatePrinterPrintUserValueClosure_2::<
            TupleI32I32U8,
            TupleI32I32_2,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_i32_tuple_3(
        this: *mut Self,
        v: *const tuple_1_3,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<tuple_1_3, tuple_1<*const i32>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure::<tuple_1_3, tuple_1<*const i32>> {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_i32_tuple_3(),
        );
        apply_index_print_user_value_closure_1_2(AutodetectAggregatePrinterPrintUserValueClosure_2::<
            tuple_1_3,
            tuple_1<*const i32>,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_simd128_tuple(
        this: *mut Self,
        v: *const TupleSimd128ArraySimd128,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<TupleSimd128ArraySimd128, TupleSimd128Array>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure::<TupleSimd128ArraySimd128, TupleSimd128Array> {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_simd128_tuple(),
        );
        apply_index_4::<
            AutodetectAggregatePrinterPrintUserValueClosure_2<TupleSimd128ArraySimd128, TupleSimd128Array>,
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
            (),
            (),
            (),
            (),
            0,
        >(AutodetectAggregatePrinterPrintUserValueClosure_2::<TupleSimd128ArraySimd128, TupleSimd128Array> {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_i32_set(
        this: *mut Self,
        v: *const TupleI32Set,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound =
            detect_bind_aggregate::<TupleI32Set, tuple_2_2<*const SetI32Allocator, *const SetI32Allocator>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleI32Set,
            tuple_2_2<*const SetI32Allocator, *const SetI32Allocator>,
        > {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_i32_set(),
        );
        apply_index::<
            AutodetectAggregatePrinterPrintUserValueClosure_2<
                TupleI32Set,
                tuple_2_2<*const SetI32Allocator, *const SetI32Allocator>,
            >,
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
        >(AutodetectAggregatePrinterPrintUserValueClosure_2::<
            TupleI32Set,
            tuple_2_2<*const SetI32Allocator, *const SetI32Allocator>,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_string_tuple(
        this: *mut Self,
        v: *const TupleStringBasicStringString,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound =
            detect_bind_aggregate::<TupleStringBasicStringString, tuple_2_2<*const string, *const string>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleStringBasicStringString,
            tuple_2_2<*const string, *const string>,
        > {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_string_tuple(),
        );
        apply_index_print_user_value_closure_2_5(AutodetectAggregatePrinterPrintUserValueClosure_2::<
            TupleStringBasicStringString,
            tuple_2_2<*const string, *const string>,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_string_tuple_2(
        this: *mut Self,
        v: *const TupleStringBasicStringFlagsU8,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<TupleStringBasicStringFlagsU8, TupleStringU8>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure::<TupleStringBasicStringFlagsU8, TupleStringU8> {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_string_tuple_2(),
        );
        apply_index_print_user_value_closure_3_5(AutodetectAggregatePrinterPrintUserValueClosure_2::<
            TupleStringBasicStringFlagsU8,
            TupleStringU8,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_string_tuple_3(
        this: *mut Self,
        v: *const TupleStringBasicStringFlagsU16,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<TupleStringBasicStringFlagsU16, TupleStringU16>(v);
        let print_one =
            AutodetectAggregatePrinterPrintUserValueClosure::<TupleStringBasicStringFlagsU16, TupleStringU16> {
                out: &raw mut out,
                bound: &raw mut bound,
                mode: &raw mut mode,
                _of: std::marker::PhantomData,
            };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_string_tuple_3(),
        );
        apply_index_print_user_value_closure_3_6(AutodetectAggregatePrinterPrintUserValueClosure_2::<
            TupleStringBasicStringFlagsU16,
            TupleStringU16,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_string_tuple_4(
        this: *mut Self,
        v: *const TupleStringBasicStringI8,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<TupleStringBasicStringI8, tuple_1<*const string>>(v);
        let print_one =
            AutodetectAggregatePrinterPrintUserValueClosure::<TupleStringBasicStringI8, tuple_1<*const string>> {
                out: &raw mut out,
                bound: &raw mut bound,
                mode: &raw mut mode,
                _of: std::marker::PhantomData,
            };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_string_tuple_4(),
        );
        apply_index_print_user_value_closure_1_6(AutodetectAggregatePrinterPrintUserValueClosure_2::<
            TupleStringBasicStringI8,
            tuple_1<*const string>,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_i32_vector(
        this: *mut Self,
        v: *const TupleI32VectorI32,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<TupleI32VectorI32, TupleI32Vector>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure::<TupleI32VectorI32, TupleI32Vector> {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_i32_vector(),
        );
        apply_index_print_user_value_closure_2_3(AutodetectAggregatePrinterPrintUserValueClosure_2::<
            TupleI32VectorI32,
            TupleI32Vector,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_module_vector(
        this: *mut Self,
        v: *const TupleModule,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<TupleModule, tuple_1<*const vector<Module, allocator<Module>>>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureModuleVector {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_module_vector(),
        );
        apply_index_print_user_value_closure_1_7(AutodetectAggregatePrinterPrintUserValueClosureModuleVector_2 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_module_graph_spec(
        this: *mut Self,
        v: *const TupleModuleGraphSpec,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<TupleModuleGraphSpec, tuple_1<*const ModuleGraphSpec>>(v);
        let print_one =
            AutodetectAggregatePrinterPrintUserValueClosure::<TupleModuleGraphSpec, tuple_1<*const ModuleGraphSpec>> {
                out: &raw mut out,
                bound: &raw mut bound,
                mode: &raw mut mode,
                _of: std::marker::PhantomData,
            };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_module_graph_spec_tuple(),
        );
        apply_index_print_user_value_closure_1_5(AutodetectAggregatePrinterPrintUserValueClosure_2::<
            TupleModuleGraphSpec,
            tuple_1<*const ModuleGraphSpec>,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_wasm_opcode(
        this: *mut Self,
        v: *const TupleWasmOpcodeBoolSimd128,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeBool>(v);
        let print_one =
            AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeBool> {
                out: &raw mut out,
                bound: &raw mut bound,
                mode: &raw mut mode,
                _of: std::marker::PhantomData,
            };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_wasm_opcode(),
        );
        apply_index_4::<
            AutodetectAggregatePrinterPrintUserValueClosure_2<TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeBool>,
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
            (),
            (),
            (),
            (),
            0,
        >(
            AutodetectAggregatePrinterPrintUserValueClosure_2::<TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeBool> {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        }
        );
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_wasm_opcode_2(
        this: *mut Self,
        v: *const tuple<WasmOpcode, Float32, Float32>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<
            tuple<WasmOpcode, Float32, Float32>,
            tuple<*const WasmOpcode, *const Float32, *const Float32>,
        >(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureWasmOpcode {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_wasm_opcode_2(),
        );
        apply_index_print_user_value_closure_3_4(AutodetectAggregatePrinterPrintUserValueClosureWasmOpcode_2 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_wasm_opcode_3(
        this: *mut Self,
        v: *const TupleWasmOpcode,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<TupleWasmOpcode, tuple_2_2<*const WasmOpcode, *const Float32>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleWasmOpcode,
            tuple_2_2<*const WasmOpcode, *const Float32>,
        > {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_wasm_opcode_3(),
        );
        apply_index_print_user_value_closure_2_4(AutodetectAggregatePrinterPrintUserValueClosure_2::<
            TupleWasmOpcode,
            tuple_2_2<*const WasmOpcode, *const Float32>,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_wasm_opcode_4(
        this: *mut Self,
        v: *const TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeFuzzBinopOp>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
            TupleWasmOpcodeFuzzBinopOp,
        > {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_wasm_opcode_4(),
        );
        apply_index_4::<
            AutodetectAggregatePrinterPrintUserValueClosure_2<
                TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
                TupleWasmOpcodeFuzzBinopOp,
            >,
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
            (),
            (),
            (),
            (),
            0,
        >(AutodetectAggregatePrinterPrintUserValueClosure_2::<
            TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
            TupleWasmOpcodeFuzzBinopOp,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_wasm_opcode_5(
        this: *mut Self,
        v: *const TupleWasmOpcodeSimd128Simd128,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128>(v);
        let print_one =
            AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128> {
                out: &raw mut out,
                bound: &raw mut bound,
                mode: &raw mut mode,
                _of: std::marker::PhantomData,
            };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_wasm_opcode_5(),
        );
        apply_index_12::<
            AutodetectAggregatePrinterPrintUserValueClosure_2<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128>,
        >(AutodetectAggregatePrinterPrintUserValueClosure_2::<
            TupleWasmOpcodeSimd128Simd128,
            TupleWasmOpcodeSimd128,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_wasm_opcode_6(
        this: *mut Self,
        v: *const TupleWasmOpcodeWasmOpcodeSimd128,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleWasmOpcodeWasmOpcodeSimd128,
            TupleWasmOpcodeWasmOpcode,
        > {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_wasm_opcode_6(),
        );
        apply_index_9::<
            AutodetectAggregatePrinterPrintUserValueClosure_2<
                TupleWasmOpcodeWasmOpcodeSimd128,
                TupleWasmOpcodeWasmOpcode,
            >,
        >(AutodetectAggregatePrinterPrintUserValueClosure_2::<
            TupleWasmOpcodeWasmOpcodeSimd128,
            TupleWasmOpcodeWasmOpcode,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_fuzz_binop_op(
        this: *mut Self,
        v: *const FuzzBinopOp,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<FuzzBinopOp, tuple<*const u8, *const u8, *const bool>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureFuzzBinopOp {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_fuzz_binop_op(),
        );
        apply_index_print_user_value_closure_3(AutodetectAggregatePrinterPrintUserValueClosureFuzzBinopOp_2 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_fuzz_ext_mul_pairwise_op(
        this: *mut Self,
        v: *const FuzzExtMulPairwiseOp,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<
            FuzzExtMulPairwiseOp,
            tuple_4<*const WasmOpcode, *const WasmOpcode, *const u8, *const u8>,
        >(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureFuzzExtMulPairwiseOp {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_fuzz_ext_mul_pairwise_op(),
        );
        apply_index_4::<
            AutodetectAggregatePrinterPrintUserValueClosureFuzzExtMulPairwiseOp_2,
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
            (),
            (),
            (),
            (),
            0,
        >(AutodetectAggregatePrinterPrintUserValueClosureFuzzExtMulPairwiseOp_2 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_fuzz_ext_mul_pairwise_tree(
        this: *mut Self,
        v: *const FuzzExtMulPairwiseTree,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp>(v);
        let print_one =
            AutodetectAggregatePrinterPrintUserValueClosure::<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp> {
                out: &raw mut out,
                bound: &raw mut bound,
                mode: &raw mut mode,
                _of: std::marker::PhantomData,
            };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_fuzz_ext_mul_pairwise_tree(),
        );
        apply_index_7::<
            AutodetectAggregatePrinterPrintUserValueClosure_2<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp>,
        >(AutodetectAggregatePrinterPrintUserValueClosure_2::<
            FuzzExtMulPairwiseTree,
            TupleFuzzExtMulPairwiseOp,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_value_type(
        this: *mut Self,
        v: *const ValueType,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<ValueType, tuple_0>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure::<ValueType, tuple_0> {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_value_type(),
        );
        apply_index_2::<AutodetectAggregatePrinterPrintUserValueClosure_2<ValueType, tuple_0>>(
            AutodetectAggregatePrinterPrintUserValueClosure_2::<ValueType, tuple_0> {
                print_one: &raw const print_one,
                _of: std::marker::PhantomData,
            },
        );
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_array_type(
        this: *mut Self,
        v: *const ArrayType,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<ArrayType, tuple_1<*const FieldType>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure::<ArrayType, tuple_1<*const FieldType>> {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_array_type(),
        );
        apply_index_print_user_value_closure_1::<ArrayType, FieldType>(
            AutodetectAggregatePrinterPrintUserValueClosure_2::<ArrayType, tuple_1<*const FieldType>> {
                print_one: &raw const print_one,
                _of: std::marker::PhantomData,
            },
        );
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_field_type(
        this: *mut Self,
        v: *const FieldType,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<FieldType, tuple_2_2<*const ValType, *const bool>>(v);
        let print_one =
            AutodetectAggregatePrinterPrintUserValueClosure::<FieldType, tuple_2_2<*const ValType, *const bool>> {
                out: &raw mut out,
                bound: &raw mut bound,
                mode: &raw mut mode,
                _of: std::marker::PhantomData,
            };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_field_type(),
        );
        apply_index_print_user_value_closure_2::<FieldType, ValType>(
            AutodetectAggregatePrinterPrintUserValueClosure_2::<FieldType, tuple_2_2<*const ValType, *const bool>> {
                print_one: &raw const print_one,
                _of: std::marker::PhantomData,
            },
        );
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_function_type(
        this: *mut Self,
        v: *const FunctionType,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<FunctionType, TupleValType>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure::<FunctionType, TupleValType> {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_function_type(),
        );
        apply_index::<
            AutodetectAggregatePrinterPrintUserValueClosure_2<FunctionType, TupleValType>,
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
        >(AutodetectAggregatePrinterPrintUserValueClosure_2::<FunctionType, TupleValType> {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_module(
        this: *mut Self,
        v: *const Module,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound =
            detect_bind_aggregate::<Module, tuple_1<*const vector<RecursionGroup, allocator<RecursionGroup>>>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureModule {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_module(),
        );
        apply_index_print_user_value_closure_1_3(AutodetectAggregatePrinterPrintUserValueClosureModule_2 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_num_type(
        this: *mut Self,
        v: *const NumType,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<NumType, tuple_1<*const ValueType>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure::<NumType, tuple_1<*const ValueType>> {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_num_type(),
        );
        apply_index_print_user_value_closure_1::<NumType, ValueType>(
            AutodetectAggregatePrinterPrintUserValueClosure_2::<NumType, tuple_1<*const ValueType>> {
                print_one: &raw const print_one,
                _of: std::marker::PhantomData,
            },
        );
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_recursion_group(
        this: *mut Self,
        v: *const RecursionGroup,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<RecursionGroup, TupleSubType>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure::<RecursionGroup, TupleSubType> {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_recursion_group(),
        );
        apply_index_print_user_value_closure_2::<RecursionGroup, vector<SubType, allocator<SubType>>>(
            AutodetectAggregatePrinterPrintUserValueClosure_2::<RecursionGroup, TupleSubType> {
                print_one: &raw const print_one,
                _of: std::marker::PhantomData,
            },
        );
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_struct_type(
        this: *mut Self,
        v: *const StructType,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<StructType, tuple_1<*const vector<FieldType, allocator<FieldType>>>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureStructType {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, string_view>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_struct_type(),
        );
        apply_index_print_user_value_closure_1_4(AutodetectAggregatePrinterPrintUserValueClosureStructType_2 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &FormatSpecTemplate0::new(c"}".as_ptr()));
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureU8 {
    #[inline]
    pub unsafe fn call_u8(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<0>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_u8(
            &type_support::autodetect_type_printer(),
            *get_mut_0_10::<*const u8>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_u8_2(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<1>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_u8(
            &type_support::autodetect_type_printer(),
            *get_mut_1_9::<*const u8>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure<tuple_1_3, tuple_1<*const i32>> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<0>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value::<i32, Int128>(
            &type_support::autodetect_type_printer(),
            *get_mut_tuple_ref_2::<i32>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure<TupleStringBasicStringI8, tuple_1<*const string>> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<0>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        autodetect_type_printer_5().print_user_value_string(
            get_mut_tuple_ref_2::<string>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure<TupleI32VectorI32, TupleI32Vector> {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<1>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value::<i32, Int128>(
            &type_support::autodetect_type_printer(),
            *get_mut_1_3::<vector<i32, allocator<i32>>, i32>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure<TupleModuleGraphSpec, tuple_1<*const ModuleGraphSpec>> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<0>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        CustomPrinter::print_user_value::<ModuleGraphSpec>(
            &mut autodetect_type_printer_4(),
            get_mut_tuple_ref_2::<ModuleGraphSpec>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureWasmOpcode {
    #[inline]
    pub unsafe fn call_wasm_opcode_usize(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<0>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_wasm_opcode(
            &type_support::autodetect_type_printer(),
            *get_mut_0_4::<*const WasmOpcode, *const Float32, *const Float32>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure<TupleWasmOpcode, tuple_2_2<*const WasmOpcode, *const Float32>> {
    #[inline]
    pub unsafe fn call_wasm_opcode(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<0>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_wasm_opcode(
            &type_support::autodetect_type_printer(),
            *get_mut_0_3::<WasmOpcode, Float32>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128> {
    #[inline]
    pub unsafe fn call_wasm_opcode_simd128(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<0>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_wasm_opcode(
            &type_support::autodetect_type_printer(),
            *get_mut_0_9::<*const WasmOpcode, *const array<Simd128, 4>, *const array<u8, 16>, *const i32, *const bool>(
                (*this).bound,
            ),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_wasm_opcode_simd128_2(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<10>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value::<i32, Int128>(
            &type_support::autodetect_type_printer(),
            *get_mut_5::<
                *const WasmOpcode,
                *const array<Simd128, 4>,
                *const array<u8, 16>,
                *const i32,
                *const bool,
                *const i32,
                10,
                80,
            >((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_wasm_opcode_simd128_3(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<11>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_bool(
            &type_support::autodetect_type_printer(),
            *get_mut_5::<
                *const WasmOpcode,
                *const array<Simd128, 4>,
                *const array<u8, 16>,
                *const i32,
                *const bool,
                *const bool,
                11,
                88,
            >((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_wasm_opcode_simd128_4(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<1>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_wasm_opcode(
            &type_support::autodetect_type_printer(),
            *get_mut_1_8::<*const WasmOpcode, *const array<Simd128, 4>, *const array<u8, 16>, *const i32, *const bool>(
                (*this).bound,
            ),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_wasm_opcode_simd128_5(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<2>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_wasm_opcode(
            &type_support::autodetect_type_printer(),
            *get_mut_5::<
                *const WasmOpcode,
                *const array<Simd128, 4>,
                *const array<u8, 16>,
                *const i32,
                *const bool,
                *const WasmOpcode,
                2,
                16,
            >((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode> {
    #[inline]
    pub unsafe fn call_wasm_opcode_wasm_opcode(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<4>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::print_user_value_simd128(
            &mut autodetect_type_printer_3(),
            get_mut_6::<
                *const WasmOpcode,
                *const array<Simd128, 2>,
                *const i32,
                *const u8,
                *const i32,
                *const bool,
                *const array<Simd128, 2>,
                4,
                32,
            >((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_wasm_opcode_wasm_opcode_2(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<8>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_bool(
            &type_support::autodetect_type_printer(),
            *get_mut_6::<
                *const WasmOpcode,
                *const array<Simd128, 2>,
                *const i32,
                *const u8,
                *const i32,
                *const bool,
                *const bool,
                8,
                64,
            >((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureFuzzBinopOp {
    #[inline]
    pub unsafe fn call_fuzz_binop_op(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<2>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_bool(
            &type_support::autodetect_type_printer(),
            *get_mut_2_3::<*const u8, *const u8, *const bool>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp> {
    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<3>() > 0 {
            format_format_raw_sink(*(*this).out, &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_u8(
            &type_support::autodetect_type_printer(),
            *get_mut_fuzz_ext_mul_pairwise_op_3((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureI32_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosureI32::call::<0, i32>((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosureI32::call::<1, i32>((*this).print_one, is_2);
        AutodetectAggregatePrinterPrintUserValueClosureI32::call::<2, i32>((*this).print_one, is_3);
        AutodetectAggregatePrinterPrintUserValueClosureI32::call::<3, i32>((*this).print_one, is_4);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureU8_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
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
        AutodetectAggregatePrinterPrintUserValueClosureU8::call_u8((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call_u8_2((*this).print_one, is_2);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<2, 16>((*this).print_one, is_3);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<3, 24>((*this).print_one, is_4);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<4, 32>((*this).print_one, is_5);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<5, 40>((*this).print_one, is_6);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<6, 48>((*this).print_one, is_7);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<7, 56>((*this).print_one, is_8);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<8, 64>((*this).print_one, is_9);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<9, 72>((*this).print_one, is_10);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<10, 80>((*this).print_one, is_11);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<11, 88>((*this).print_one, is_12);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<12, 96>((*this).print_one, is_13);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<13, 104>((*this).print_one, is_14);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<14, 112>((*this).print_one, is_15);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<15, 120>((*this).print_one, is_16);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureSimd128_2_2 {
    #[inline]
    pub unsafe fn call_simd128(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>) {
        AutodetectAggregatePrinterPrintUserValueClosureSimd128_2::call_usize::<0>((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosureSimd128_2::call_usize::<1>((*this).print_one, is_2);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureSimd128_3_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosureSimd128_3::call::<0>((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosureSimd128_3::call::<1>((*this).print_one, is_2);
        AutodetectAggregatePrinterPrintUserValueClosureSimd128_3::call::<2>((*this).print_one, is_3);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureSimd128_4_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosureSimd128_4::call_usize::<0>((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosureSimd128_4::call_usize::<1>((*this).print_one, is_2);
        AutodetectAggregatePrinterPrintUserValueClosureSimd128_4::call_usize::<2>((*this).print_one, is_3);
        AutodetectAggregatePrinterPrintUserValueClosureSimd128_4::call_usize::<3>((*this).print_one, is_4);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureString_2 {
    #[inline]
    pub unsafe fn call_string_pair(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>) {
        AutodetectAggregatePrinterPrintUserValueClosureString::call_usize_2::<0>((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosureString::call::<1, Value>((*this).print_one, is_2);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<TupleI32I32U8Allocator, TupleI32I32> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleI32I32U8Allocator, TupleI32I32>::call::<0, i32>(
            (*this).print_one,
            is,
        );
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleI32I32U8Allocator, TupleI32I32>::call::<1, i32>(
            (*this).print_one,
            is_2,
        );
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleI32I32U8Allocator, TupleI32I32>::call_usize_4::<2, u8>(
            (*this).print_one,
            is_3,
        );
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleI32I32U8Allocator, TupleI32I32>::call_usize_3(
            (*this).print_one,
            is_4,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<TupleI32I32U8, TupleI32I32_2> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleI32I32U8, TupleI32I32_2>::call_usize::<0>(
            (*this).print_one,
            is,
        );
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleI32I32U8, TupleI32I32_2>::call_usize::<1>(
            (*this).print_one,
            is_2,
        );
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleI32I32U8, TupleI32I32_2>::call_usize_2::<
            2,
            vector<u8, allocator<u8>>,
        >((*this).print_one, is_3);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<TupleSimd128ArraySimd128, TupleSimd128Array> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleSimd128ArraySimd128, TupleSimd128Array>::call_usize::<
            0,
            array<Simd128, 4>,
        >((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleSimd128ArraySimd128, TupleSimd128Array>::call_usize::<
            1,
            FuzzExtMulPairwiseTree,
        >((*this).print_one, is_2);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleSimd128ArraySimd128, TupleSimd128Array>::call::<2, i32>(
            (*this).print_one,
            is_3,
        );
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleSimd128ArraySimd128, TupleSimd128Array>::call_usize_3(
            (*this).print_one,
            is_4,
        );
    }
}

impl
    AutodetectAggregatePrinterPrintUserValueClosure_2<
        TupleStringBasicStringString,
        tuple_2_2<*const string, *const string>,
    >
{
    #[inline]
    pub unsafe fn call_string_tuple(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>) {
        AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleStringBasicStringString,
            tuple_2_2<*const string, *const string>,
        >::call_usize_2::<0>((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleStringBasicStringString,
            tuple_2_2<*const string, *const string>,
        >::call_usize_2::<1>((*this).print_one, is_2);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<TupleI32VectorI32, TupleI32Vector> {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>) {
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleI32VectorI32, TupleI32Vector>::call::<
            0,
            vector<i32, allocator<i32>>,
        >((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleI32VectorI32, TupleI32Vector>::call_i32(
            (*this).print_one,
            is_2,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeBool> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeBool>::call_usize_2::<0>((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeBool>::call_usize::<
            1,
            array<Simd128, 3>,
        >((*this).print_one, is_2);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeBool>::call::<
            2,
            i32,
        >((*this).print_one, is_3);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeBool>::call_usize_3((*this).print_one, is_4);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureWasmOpcode_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosureWasmOpcode::call_wasm_opcode_usize((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosureWasmOpcode::call::<1>((*this).print_one, is_2);
        AutodetectAggregatePrinterPrintUserValueClosureWasmOpcode::call::<2>((*this).print_one, is_3);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<TupleWasmOpcode, tuple_2_2<*const WasmOpcode, *const Float32>> {
    #[inline]
    pub unsafe fn call_wasm_opcode(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>) {
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcode, tuple_2_2<*const WasmOpcode, *const Float32>>::call_wasm_opcode((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcode, tuple_2_2<*const WasmOpcode, *const Float32>>::call_usize::<1>((*this).print_one, is_2);
    }
}

impl
    AutodetectAggregatePrinterPrintUserValueClosure_2<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeFuzzBinopOp>
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
            TupleWasmOpcodeFuzzBinopOp,
        >::call_usize_2::<0>((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
            TupleWasmOpcodeFuzzBinopOp,
        >::call_usize_2::<1>((*this).print_one, is_2);
        AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
            TupleWasmOpcodeFuzzBinopOp,
        >::call_usize::<2>((*this).print_one, is_3);
        AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
            TupleWasmOpcodeFuzzBinopOp,
        >::call_usize_4::<3, FuzzBinopOp>((*this).print_one, is_4);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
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
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128>::call_wasm_opcode_simd128((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128>::call_wasm_opcode_simd128_4((*this).print_one, is_2);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128>::call_wasm_opcode_simd128_5((*this).print_one, is_3);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128>::call::<
            3,
            Simd128,
            4,
            24,
        >((*this).print_one, is_4);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128>::call::<
            4,
            u8,
            16,
            32,
        >((*this).print_one, is_5);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128>::call::<
            5,
            u8,
            16,
            40,
        >((*this).print_one, is_6);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128>::call::<
            6,
            u8,
            16,
            48,
        >((*this).print_one, is_7);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128>::call::<
            7,
            u8,
            16,
            56,
        >((*this).print_one, is_8);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128>::call::<
            8,
            u8,
            16,
            64,
        >((*this).print_one, is_9);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128>::call::<
            9,
            u8,
            16,
            72,
        >((*this).print_one, is_10);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128>::call_wasm_opcode_simd128_2((*this).print_one, is_11);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128>::call_wasm_opcode_simd128_3((*this).print_one, is_12);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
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
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode>::call::<0>((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode>::call::<1>((*this).print_one, is_2);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode>::call::<2>((*this).print_one, is_3);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode>::call::<3>((*this).print_one, is_4);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode>::call_wasm_opcode_wasm_opcode((*this).print_one, is_5);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode>::call_usize::<5, i32, 40>((*this).print_one, is_6);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode>::call_usize::<6, u8, 48>((*this).print_one, is_7);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode>::call_usize::<7, i32, 56>((*this).print_one, is_8);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode>::call_wasm_opcode_wasm_opcode_2((*this).print_one, is_9);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureFuzzBinopOp_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosureFuzzBinopOp::call_usize::<0>((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosureFuzzBinopOp::call_usize::<1>((*this).print_one, is_2);
        AutodetectAggregatePrinterPrintUserValueClosureFuzzBinopOp::call_fuzz_binop_op((*this).print_one, is_3);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureFuzzExtMulPairwiseOp_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosureFuzzExtMulPairwiseOp::call_usize_2::<0>((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosureFuzzExtMulPairwiseOp::call_usize_2::<1>((*this).print_one, is_2);
        AutodetectAggregatePrinterPrintUserValueClosureFuzzExtMulPairwiseOp::call::<2, u8>((*this).print_one, is_3);
        AutodetectAggregatePrinterPrintUserValueClosureFuzzExtMulPairwiseOp::call::<3, u8>((*this).print_one, is_4);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
        is_5: integral_constant<usize>,
        is_6: integral_constant<usize>,
        is_7: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosure::<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp>::call::<0>(
            (*this).print_one,
            is,
        );
        AutodetectAggregatePrinterPrintUserValueClosure::<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp>::call::<1>(
            (*this).print_one,
            is_2,
        );
        AutodetectAggregatePrinterPrintUserValueClosure::<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp>::call_usize::<2>((*this).print_one, is_3);
        AutodetectAggregatePrinterPrintUserValueClosure::<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp>::call_fuzz_ext_mul_pairwise_tree((*this).print_one, is_4);
        AutodetectAggregatePrinterPrintUserValueClosure::<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp>::call_usize_2::<4>((*this).print_one, is_5);
        AutodetectAggregatePrinterPrintUserValueClosure::<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp>::call_usize::<5>((*this).print_one, is_6);
        AutodetectAggregatePrinterPrintUserValueClosure::<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp>::call_usize_2::<6>((*this).print_one, is_7);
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
