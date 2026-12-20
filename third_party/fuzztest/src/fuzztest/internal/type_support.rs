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

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, EdgeKind, ModuleGraphSpec, OpKind, SourceModuleSpec, StmtSpec,
    SyntheticModuleKind, ThenExportSpec, ThenSettleKind, WrapperKind,
};
use crate::imports::{c_escape, symbolize};
use crate::lib::absl::functional::function_ref;
use crate::lib::absl::functional::function_ref::FunctionRef_13;
use crate::lib::absl::numeric::int128::{New, int128, uint128};
use crate::lib::absl::strings::str_format;
use crate::lib::absl::strings::internal::str_format::arg::{FormatArgImpl, Init};
use crate::lib::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate, FormatSpecTemplate524292_262148, FormatSpecTemplate_2,
};
use crate::lib::absl::strings::match_::{starts_with, str_contains_i8};
use crate::lib::absl::strings::str_format::{FormatRawSink, format, str_format_3};
use crate::lib::absl::strings::strip::consume_suffix;
use crate::lib::array::array;
use crate::lib::ctype::{isdigit, isprint};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::json::value::Value;
use crate::lib::limits::{MaxDigits10, numeric_limits};
use crate::lib::list::{
    Begin, End_2, ListCopyableAny, ListElementOfImplCorpusTypeAllocator,
    ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType, ListElementOfImplCorpusTypeTupleAllocatorU8,
    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator, ListI32Allocator, ListI8TupleAllocator,
    ListI8VariantTupleAllocator, ListString, ListU8TupleAllocator, ListU8TupleListTupleAllocator, ListVariant,
    __list_const_iterator, list, ne_list_const_iterator,
};
use crate::lib::map::MapValueString;
use crate::lib::math::{Isfinite, isfinite, isfinite_f64, isfinite_rtf80, isnan_f64};
use crate::lib::memory::allocator;
use crate::lib::optional::{__optional_destruct_base, __optional_move_base, optional_2};
use crate::lib::set::SetI32Allocator;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::tuple::{
    Get, Get_10, Get_12, Get_14, Get_15, Get_17, Get_19, Get_2, Get_23, Get_24, Get_25, Get_3, Get_4, Get_6, Get_7,
    Get_8, Get_9, TupleBoolElementOfImplCorpusType, TupleCopyableAnyASTNode_2,
    TupleCopyableAnyCopyableAnyCopyableAny_2, TupleCopyableAnyCopyableAny_2, TupleCopyableAnyElementOfImplCorpusType_2,
    TupleCopyableAnyStringBasicString, TupleDefaultExportKindElementOfImpl,
    TupleElementOfImplCorpusTypeCopyableAnyTuple, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusType,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTuple,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
    TupleElementOfImplCorpusTypeListU8,
    TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
    TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2, TupleElementOfImplCorpusTypeU8U8, TupleFlagsFlagsU16,
    TupleFlagsFlagsU8, TupleFlagsU16, TupleFlagsU8, TupleFloat32, TupleFloat32_2, TupleFuzzExtMulPairwiseOp,
    TupleFuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseTreeElementOfImpl, TupleFuzzExtMulPairwiseTreeSimd128,
    TupleI32Array, TupleI32I32I32, TupleI32I32Tuple, TupleI32U8, TupleI32U8U8, TupleI32U8U8Allocator, TupleI32U8_2,
    TupleSimd128, TupleSimd128Array, TupleSimd128ArraySimd128, TupleSimd128Simd128, TupleString,
    TupleStringBasicStringString, TupleU8U8Bool, TupleValue, TupleWasmOpcodeElementOfImplSimd128,
    TupleWasmOpcodeElementOfImplU8, TupleWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeFuzzBinopOp,
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128, TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeU8,
    TupleWasmOpcodeWasmOpcode, TupleWasmOpcodeWasmOpcodeSimd128, get_0, get_0_4, get_0_tuple_ref_2, get_10, get_11,
    get_1_tuple_ref_2, get_2_3, get_3_tuple_ref_3, get_4_3, get_8, get_t, get_t_0_2, get_t_0_7, get_t_0_tuple,
    get_t_0_tuple_2, get_t_1, get_t_10, get_t_11, get_t_12, get_t_1_6, get_t_1_tuple_2, get_t_2_2, get_t_2_7,
    get_t_3_6, get_t_4_4, get_t_5_4, get_t_6_2, get_t_7_2, get_t_8_2, get_t_9, tuple, tuple_13, tuple_2, tuple_3,
    tuple_4, tuple_5,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::PairStringBasicStringConstValue;
use crate::lib::variant::{
    AccessBase, CopyAssignmentTriviallyAvailable, GetAlt_17, GetAlt_2, GetAlt_6, GetAlt_7, ImplTuple, Index,
    UnionTupleListTupleVariantTupleListTuple0, ValuelessByException, VariantCopyableAny, VariantCopyableAnyListTuple,
    VariantElementOfImplCorpusTypeElementOfImplCorpusType, VariantElementOfImplCorpusTypeI8, VariantFlag, VariantI32,
    VariantI8U16, VariantI8U8, VariantStructType, VariantTupleListTupleVariantTupleListTuple,
    VariantTupleVariantTupleVariantTupleListTuple, VariantU32ElementOfImplCorpusType, __base_2, __base_3,
    __copy_assignment, __copy_constructor, __impl, __impl_3, __traits, __traits_3, __union, __variant, get_v, get_v_2,
    variant_2, variant_3,
};
use crate::lib::vector::{
    VectorFieldTypeAllocator, VectorFuzzBinopOpAllocator, VectorI32Allocator, VectorModuleAllocator,
    VectorRecursionGroupAllocator, VectorSubTypeAllocator, VectorU16Allocator, VectorValTypeAllocator,
    VectorValueAllocator, VectorWasmType, vector,
};
use crate::src::base::flags::FlagsPropertyHandlerFlags;
use crate::src::builtins::builtins_collections_gen;
use crate::src::common::simd128::Simd128;
use crate::src::copies::lib::vector::VectorBoolAllocator;
use crate::src::regexp::regexp_flags::Flag;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{GenericKind, Nullability, ValueType};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind;
use crate::test_::unittests::copies::lib::absl::strings::str_format::{
    format_format_raw_sink, format_str_format_raw_sink, format_str_string_view, format_string,
};
use crate::test_::unittests::copies::lib::list::ListTuple;
use crate::test_::unittests::copies::lib::memory::destroy_at_element_of_impl_corpus_type;
use crate::test_::unittests::copies::lib::tuple::get_3;
use crate::test_::unittests::copies::lib::variant::{
    VariantElementOfImplCorpusTypeTupleTuple, VariantElementOfImplCorpusTypeVariantTuple,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImplGenericKind, ElementOfImplWasmOpcode,
};
use crate::test_::unittests::json::json_unittest;
use crate::test_::unittests::json::json_unittest::ArbitraryJsonPrimitiveClosure;
use crate::test_::unittests::regexp::regexp_fuzzer;
use crate::test_::unittests::regexp::regexp_fuzzer::{ArbitraryBytesClosure, ArbitraryFlagsClosure};
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::ArbitraryFloat32Closure;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    ArbitraryBinopStructureClosure, ArbitrarySimdClosure, ExtMulPairwiseTreeClosure, FuzzBinopOp, FuzzExtMulPairwiseOp,
    FuzzExtMulPairwiseTree,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, Module, NumType, RecursionGroup, RefType, StructType, SubType, ValType,
};
use crate::third_party::fuzztest::src::fuzztest::domain_core;
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    ConstructorOfClosure, ConstructorOfClosureFuzzBinopOp, ConstructorOfClosureRefType, ConstructorOfClosureSubType,
    ConstructorOfClosureValType, GetPrinter,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{
    aggregate_of_impl, arbitrary_impl, domain, in_grammar_impl, map_impl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl, AggregateOfImplConstructorOfClosure, AggregateOfImplDriverActionKind, AggregateOfImplEdgeSpec,
    AggregateOfImplFieldTypeAggregateOfImpl, AggregateOfImplFieldTypeVectorSequenceContainerOfImpl, AggregateOfImplFn,
    AggregateOfImplGetValueClosure, AggregateOfImplI32ArbitraryImpl, AggregateOfImplI32ArbitraryImplBool,
    AggregateOfImplI32ArbitraryImplI32, AggregateOfImplI32InRangeImpl, AggregateOfImplI32SetAssociativeContainerOfImpl,
    AggregateOfImplI32VectorSequenceContainerOfImpl, AggregateOfImplModule, AggregateOfImplModuleGraphSpec,
    AggregateOfImplPatternNodeU16, AggregateOfImplPatternNodeU8, AggregateOfImplRecursionGroup,
    AggregateOfImplSimd128ArrayAggregateOfImpl, AggregateOfImplSimd128Domain, AggregateOfImplSimd128DomainSimd128,
    AggregateOfImplSimd128DomainSimd128Domain, AggregateOfImplSourceModuleSpec,
    AggregateOfImplStringArbitraryImplStringPair, AggregateOfImplStringArbitraryImplStringTuple,
    AggregateOfImplStringSequenceContainerOfImpl, AggregateOfImplSubType, AggregateOfImplThenSettleKind,
    AggregateOfImplU8ArbitraryImpl, AggregateOfImplU8InRangeImpl, AggregateOfImplValType, AggregateOfImplValueType,
    AggregateOfImplWasmOpcode, AggregateOfImplWasmOpcodeBool, AggregateOfImplWasmOpcodeFuzzBinopOp,
    AggregateOfImplWasmOpcodeSimd128, AggregateOfImplWasmOpcodeWasmOpcode,
    AggregateOfImplWasmOpcodeWasmOpcodeElementOfImpl, AggregateOfImplWrapperKind, AggregateOfImpl_2, AggregateOfImpl_3,
    AggregateOfImpl_4, Call_10, Call_12, Call_13, Call_14, Call_15, Call_17, Call_2, Call_3, Call_4, Call_5, Call_6,
    Call_9, RequireCustomCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplF64, ArbitraryImplString,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, AssociativeContainerOfImplI32, ContainerOfImplBase, ContainerOfImplBaseI8CharTraits,
    GetValue, SequenceContainerOfImpl, SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
    SequenceContainerOfImplConstructorOfClosureSubType, SequenceContainerOfImplConstructorOfClosureValType,
    SequenceContainerOfImplDriverActionSpec, SequenceContainerOfImplEdgeSpec, SequenceContainerOfImplFieldType,
    SequenceContainerOfImplFuzzBinopOp, SequenceContainerOfImplI32, SequenceContainerOfImplI8InRangeImpl,
    SequenceContainerOfImplModule, SequenceContainerOfImplRecursionGroup, SequenceContainerOfImplSourceModuleSpec,
    SequenceContainerOfImplStmtSpec, SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplU16,
    SequenceContainerOfImplU8, SequenceContainerOfImplValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{Domain, PrintFormattedAggregateValue};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseBoolArbitraryImpl, DomainBaseI32InRangeImpl, DomainBaseU8InRangeImpl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType, ElementOfImplSharedFlag,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl, MapImplI32, MapImplNullability, MapImplNumType, MapImplNumTypeVariant, MapImplStringMap, MapImplU8,
    MapImplValue, MapImplValueVector,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplConstructorOfClosure, OneOfImplFlag, OneOfImplI32, OneOfImplI8, OneOfImplU32,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImplFunctionType, VariantOfImplGenericKind, VariantOfImplNumType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    ApplyIndex_10, ApplyIndex_15, ApplyIndex_16, ApplyIndex_8, ApplyIndex_9, BindAggregate, SwitchClosure, apply_index,
    apply_index_1, apply_index_12, apply_index_13, apply_index_13_2, apply_index_16_2, apply_index_1_2, apply_index_2,
    apply_index_3, apply_index_3_2, apply_index_5, apply_index_7, apply_index_9,
    apply_index_print_corpus_value_closure_1_10, apply_index_print_corpus_value_closure_1_11,
    apply_index_print_corpus_value_closure_1_2, apply_index_print_corpus_value_closure_1_3,
    apply_index_print_corpus_value_closure_1_4, apply_index_print_corpus_value_closure_1_6,
    apply_index_print_corpus_value_closure_1_7, apply_index_print_corpus_value_closure_3,
    apply_index_print_corpus_value_closure_3_2, apply_index_print_corpus_value_closure_3_3,
    apply_index_print_formatted_aggregate_value_closure_1_2, apply_index_print_formatted_aggregate_value_closure_2,
    apply_index_print_formatted_aggregate_value_closure_2_2, apply_index_print_formatted_aggregate_value_closure_2_3,
    apply_index_print_formatted_aggregate_value_closure_2_4, apply_index_print_formatted_aggregate_value_closure_2_5,
    apply_index_print_formatted_aggregate_value_closure_2_6, apply_index_print_formatted_aggregate_value_closure_2_7,
    apply_index_print_formatted_aggregate_value_closure_2_8, apply_index_print_formatted_aggregate_value_closure_3,
    apply_index_print_formatted_aggregate_value_closure_3_2, apply_index_print_formatted_aggregate_value_closure_3_3,
    apply_index_print_formatted_aggregate_value_closure_3_4, apply_index_print_formatted_aggregate_value_closure_3_5,
    apply_index_print_formatted_aggregate_value_closure_3_6, apply_index_print_formatted_aggregate_value_closure_3_7,
    apply_index_print_user_value_closure_1, apply_index_print_user_value_closure_1_2,
    apply_index_print_user_value_closure_1_3, apply_index_print_user_value_closure_1_4,
    apply_index_print_user_value_closure_1_5, apply_index_print_user_value_closure_1_6,
    apply_index_print_user_value_closure_1_7, apply_index_print_user_value_closure_2,
    apply_index_print_user_value_closure_2_2, apply_index_print_user_value_closure_2_3,
    apply_index_print_user_value_closure_2_4, apply_index_print_user_value_closure_2_5,
    apply_index_print_user_value_closure_2_6, apply_index_print_user_value_closure_2_7,
    apply_index_print_user_value_closure_2_8, apply_index_print_user_value_closure_3,
    apply_index_print_user_value_closure_3_2, apply_index_print_user_value_closure_3_3,
    apply_index_print_user_value_closure_3_4, apply_index_print_user_value_closure_3_5,
    apply_index_print_user_value_closure_3_6, bind_aggregate_value, bind_aggregate_value_2, bind_aggregate_value_3,
    bind_aggregate_value_5, bind_aggregate_value_6, bind_aggregate_value_u8_array_const,
    bind_aggregate_value_u8_tuple_list_tuple_const, detect_bind_aggregate, switch,
};
use crate::third_party::fuzztest::src::fuzztest::internal::printer::{
    PrintMode, PrintValue, PrintValue_2, print_value, print_value_3, print_value_5, print_value_element_of_impl_4,
};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry,
};

/// Destroys `target` and constructs a new object of type `T` in place with
/// `args`. This is useful for re-constructing objects in place when `T` is not
/// assignable (e.g. tuples or variants containing non-assignable types).
pub unsafe fn reconstruct_in_place<T: Copy>(target: *mut T, value: T) { rt::new_at(target, value); }

pub unsafe fn reconstruct_in_place_tuple(
    target: *mut VariantTupleVariantTupleVariantTupleListTuple,
    args: *mut VariantTupleVariantTupleVariantTupleListTuple,
) {
    destroy_at_element_of_impl_corpus_type(target);
    VariantTupleVariantTupleVariantTupleListTuple::construct_move(target, args);
}

/// If `prefix` is present in `name`, consume everything until the rightmost
/// occurrence of `prefix` and return true. Otherwise, return false.
#[inline]
pub unsafe fn consume_prefix_until(
    name: *mut basic_string_view<i8, CharTraitsI8>,
    prefix: basic_string_view<i8, CharTraitsI8>,
) -> bool {
    let pos = (*name).rfind(prefix, usize::MAX);
    if usize::MAX == pos {
        return false;
    }
    basic_string_view::<i8, CharTraitsI8>::remove_prefix(name, pos.wrapping_add(prefix.size()));
    true
}

#[inline]
pub unsafe fn consume_unnecessary_namespace_prefix(name: *mut basic_string_view<i8, CharTraitsI8>) -> bool {
    let mut begin = array::<*const i8, 4>::begin_const(CONSUME_UNNECESSARY_NAMESPACE_PREFIX_PREFIXES.p());
    let end = array::<*const i8, 4>::end_const(CONSUME_UNNECESSARY_NAMESPACE_PREFIX_PREFIXES.p());
    while !eq_wrap_iter_wrap_iter::<*const i8>(begin, end) {
        let p = basic_string_view::<i8, CharTraitsI8>::from_s(*begin.deref());
        if consume_prefix_until(name, p) {
            return true;
        }
        __wrap_iter::<*const *const i8>::inc(&raw mut begin);
    }
    false
}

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
#[inline]
pub unsafe fn get_type_name_value_domain() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<Json::Value>]".as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u8_vector_domain() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<std::vector<unsigned char>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u16_vector_domain() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<std::vector<unsigned short>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_binop_op_vector_domain() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<std::vector<v8::internal::wasm::FuzzBinopOp>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_flags_domain() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::base::Flags<v8::internal::regexp::Flag>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_float32() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::internal::Float32>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_simd128_domain() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::internal::Simd128>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_binop_op_domain() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::internal::wasm::FuzzBinopOp>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_ext_mul_pairwise_tree_domain() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::internal::wasm::FuzzExtMulPairwiseTree>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_module_domain() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::Domain<v8::internal::wasm::test::Module>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_value_indirect_domain() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::DomainBuilder::IndirectDomain<Json::Value>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_value_owning_domain() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::DomainBuilder::OwningDomain<Json::Value>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_array_aggregate_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::array<int, 4>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u8_array_aggregate_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_simd128_array_aggregate_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 2>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_simd128_array_aggregate_of_impl_2() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 3>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_simd128_array_aggregate_of_impl_3() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 4>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_string_pair_aggregate_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::pair<std::string, Json::Value>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<std::string>, fuzztest::Domain<Json::Value>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_tuple_aggregate_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<int, int, std::vector<unsigned char>, bool>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::ArbitraryImpl<unsigned char>>, fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_tuple_aggregate_of_impl_2() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<int, int, std::vector<unsigned char>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::ArbitraryImpl<unsigned char>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_tuple_aggregate_of_impl_3() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<int>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<int>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_simd128_array_tuple_aggregate_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::array<v8::internal::Simd128, 4>, v8::internal::wasm::FuzzExtMulPairwiseTree, int, bool>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 4>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>, fuzztest::Domain<v8::internal::wasm::FuzzExtMulPairwiseTree>, fuzztest::internal::InRangeImpl<int>, fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_set_tuple_aggregate_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::set<int>, std::set<int>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::AssociativeContainerOfImpl<std::set<int>, fuzztest::internal::InRangeImpl<int>>, fuzztest::internal::AssociativeContainerOfImpl<std::set<int>, fuzztest::internal::InRangeImpl<int>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_string_tuple_aggregate_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::string, std::string>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::SequenceContainerOfImpl<std::string, fuzztest::internal::InRangeImpl<char>>, fuzztest::internal::SequenceContainerOfImpl<std::string, fuzztest::internal::InRangeImpl<char>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_string_tuple_aggregate_of_impl_2() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::string, v8::base::Flags<v8::internal::regexp::Flag>, std::vector<unsigned char>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::grammar::InGrammarImpl<fuzztest::internal::grammar::pattern::PatternNode>, fuzztest::Domain<v8::base::Flags<v8::internal::regexp::Flag>>, fuzztest::Domain<std::vector<unsigned char>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_string_tuple_aggregate_of_impl_3() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::string, v8::base::Flags<v8::internal::regexp::Flag>, std::vector<unsigned short>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::grammar::InGrammarImpl<fuzztest::internal::grammar::pattern::PatternNode>, fuzztest::Domain<v8::base::Flags<v8::internal::regexp::Flag>>, fuzztest::Domain<std::vector<unsigned short>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_string_tuple_aggregate_of_impl_4() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::string>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<std::string>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_string_tuple_aggregate_of_impl_5() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::string>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::MapImpl<std::string (*)(const Json::Value &), fuzztest::Domain<Json::Value>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_vector_tuple_aggregate_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::vector<int>, int>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::SequenceContainerOfImpl<std::vector<int>, fuzztest::internal::InRangeImpl<int>>, fuzztest::internal::InRangeImpl<int>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_module_vector_tuple_aggregate_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<std::vector<v8::internal::wasm::test::Module>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::Module>, fuzztest::Domain<v8::internal::wasm::test::Module>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_module_graph_spec_tuple_aggregate_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::(anonymous namespace)::ModuleGraphSpec>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ModuleGraphSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SourceModuleSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::SourceModuleSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::EdgeSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DefaultExportKind>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ThenExportSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::StmtSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SyntheticModuleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::SyntheticModuleKind>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::DriverActionSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::DriverActionSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DriverActionKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_tuple_aggregate_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 3>, int, bool>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 3>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>, fuzztest::internal::InRangeImpl<int>, fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_tuple_aggregate_of_impl_2() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::Float32, v8::internal::Float32>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::Domain<v8::internal::Float32>, fuzztest::Domain<v8::internal::Float32>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_tuple_aggregate_of_impl_3() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::Float32>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::Domain<v8::internal::Float32>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_tuple_aggregate_of_impl_4() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::Simd128, std::vector<v8::internal::wasm::FuzzBinopOp>>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::internal::FilterImpl<std::vector<v8::internal::wasm::FuzzBinopOp>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_tuple_aggregate_of_impl_5() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 4>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, int, bool>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 4>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::AggregateOfImpl<std::array<unsigned char, 16>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>>, fuzztest::internal::InRangeImpl<int>, fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_tuple_aggregate_of_impl_6() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 2>, int, unsigned char, int, bool>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::AggregateOfImpl<std::array<v8::internal::Simd128, 2>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::Domain<v8::internal::Simd128>, fuzztest::Domain<v8::internal::Simd128>>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<int>, fuzztest::internal::ArbitraryImpl<int>>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<int>, fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_driver_action_spec_aggregate_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::DriverActionSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DriverActionKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_edge_spec_aggregate_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_module_graph_spec_aggregate_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ModuleGraphSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SourceModuleSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::SourceModuleSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::EdgeSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DefaultExportKind>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ThenExportSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::StmtSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SyntheticModuleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::SyntheticModuleKind>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::DriverActionSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::DriverActionSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DriverActionKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_source_module_spec_aggregate_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::SourceModuleSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::EdgeSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DefaultExportKind>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ThenExportSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::StmtSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_stmt_spec_aggregate_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_then_export_spec_aggregate_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ThenExportSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_array_type_aggregate_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_field_type_aggregate_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_function_type_aggregate_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_module_aggregate_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::Module, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::RecursionGroup>, fuzztest::internal::OneOfImpl<fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_num_type_aggregate_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_recursion_group_aggregate_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_struct_type_aggregate_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_bool_arbitrary_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<bool>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i8_arbitrary_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<char>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_f64() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<double>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_arbitrary_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<int>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u8_arbitrary_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<unsigned char>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u32_arbitrary_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<unsigned int>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u16_arbitrary_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ArbitraryImpl<unsigned short>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_string_map_associative_container_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AssociativeContainerOfImpl<std::map<std::string, Json::Value>, fuzztest::internal::AggregateOfImpl<std::pair<std::string, Json::Value>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<std::string>, fuzztest::Domain<Json::Value>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_set_associative_container_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::AssociativeContainerOfImpl<std::set<int>, fuzztest::internal::InRangeImpl<int>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_flag_bit_flag_combination_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::BitFlagCombinationOfImpl<v8::internal::regexp::Flag>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_value_element_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<Json::Value>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_bool_element_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<bool>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i8_element_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<char>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_element_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<int>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u8_vector_element_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<std::vector<unsigned char>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u16_vector_element_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<std::vector<unsigned short>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u32_element_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<unsigned int>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_default_export_kind_element_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DefaultExportKind>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_driver_action_kind_element_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DriverActionKind>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_edge_kind_element_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_op_kind_element_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_synthetic_module_kind_element_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::SyntheticModuleKind>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_then_settle_kind_element_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wrapper_kind_element_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_shared_flag() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_ext_mul_pairwise_tree_element_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::internal::wasm::FuzzExtMulPairwiseTree>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_generic_kind_element_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_nullability_element_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_value_type_element_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_element_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_binop_op_vector_filter_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::FilterImpl<std::vector<v8::internal::wasm::FuzzBinopOp>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_flags_filter_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::FilterImpl<v8::base::Flags<v8::internal::regexp::Flag>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i8_in_range_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::InRangeImpl<char>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_in_range_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::InRangeImpl<int>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u8_in_range_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::InRangeImpl<unsigned char>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u32_in_range_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::InRangeImpl<unsigned int>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_in_regexp_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::InRegexpImpl]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_arbitrary_json_primitive_closure() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/json/json-unittest.cc:63:24), fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_arbitrary_json_primitive_closure_2() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/json/json-unittest.cc:63:24), fuzztest::internal::ArbitraryImpl<double>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_arbitrary_json_primitive_closure_3() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/json/json-unittest.cc:63:24), fuzztest::internal::ArbitraryImpl<std::string>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_arbitrary_flags_closure() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:54:7), fuzztest::internal::OneOfImpl<fuzztest::internal::BitFlagCombinationOfImpl<v8::internal::regexp::Flag>, fuzztest::internal::BitFlagCombinationOfImpl<v8::internal::regexp::Flag>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::InRangeImpl<char>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_arbitrary_bytes_closure() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_arbitrary_binop_structure_closure() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:1305:11), fuzztest::internal::InRangeImpl<int>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_ext_mul_pairwise_tree_closure() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:958:7), fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ArbitraryImpl<bool>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_constructor_of_closure_map_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_constructor_of_closure_map_impl_2() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::InRangeImpl<int>, fuzztest::internal::InRangeImpl<int>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:1305:11), fuzztest::internal::InRangeImpl<int>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_constructor_of_closure_map_impl_3() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_constructor_of_closure_map_impl_4() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_constructor_of_closure_map_impl_5() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_fn() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<Json::Value (*)(const std::map<std::string, Json::Value> &), fuzztest::internal::AssociativeContainerOfImpl<std::map<std::string, Json::Value>, fuzztest::internal::AggregateOfImpl<std::pair<std::string, Json::Value>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<std::string>, fuzztest::Domain<Json::Value>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_fn_2() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<Json::Value (*)(const std::vector<Json::Value> &), fuzztest::internal::SequenceContainerOfImpl<std::vector<Json::Value>, fuzztest::Domain<Json::Value>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_fn_3() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::MapImpl<std::string (*)(const Json::Value &), fuzztest::Domain<Json::Value>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_value_domain_one_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::Domain<Json::Value>, fuzztest::Domain<Json::Value>, fuzztest::Domain<Json::Value>, fuzztest::Domain<Json::Value>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_value_domain_one_of_impl_2() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::Domain<Json::Value>, fuzztest::internal::MapImpl<Json::Value (*)(const std::vector<Json::Value> &), fuzztest::internal::SequenceContainerOfImpl<std::vector<Json::Value>, fuzztest::Domain<Json::Value>>>, fuzztest::internal::MapImpl<Json::Value (*)(const std::map<std::string, Json::Value> &), fuzztest::internal::AssociativeContainerOfImpl<std::map<std::string, Json::Value>, fuzztest::internal::AggregateOfImpl<std::pair<std::string, Json::Value>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<std::string>, fuzztest::Domain<Json::Value>>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_recursion_group_aggregate_of_impl_one_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_flag_bit_flag_combination_of_impl_one_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::BitFlagCombinationOfImpl<v8::internal::regexp::Flag>, fuzztest::internal::BitFlagCombinationOfImpl<v8::internal::regexp::Flag>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_element_of_impl_one_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<int>, fuzztest::internal::ArbitraryImpl<int>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u8_vector_element_of_impl_one_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<std::vector<unsigned char>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::InRangeImpl<char>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::ArbitraryImpl<unsigned char>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u16_vector_element_of_impl_one_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<std::vector<unsigned short>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::InRangeImpl<char>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::ArbitraryImpl<unsigned short>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u32_element_of_impl_one_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_ext_mul_pairwise_tree_element_of_impl_one_of_impl()
-> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<v8::internal::wasm::FuzzExtMulPairwiseTree>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::FuzzExtMulPairwiseTree>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:958:7), fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::WasmOpcode>, fuzztest::internal::ArbitraryImpl<bool>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i8_in_range_impl_one_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_constructor_of_closure_map_impl_one_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_arbitrary_float32_closure() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ReversibleMapImpl<(lambda at ../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc:277:7), (lambda at ../../test/unittests/wasm/float32-cross-compiler-determinism-fuzztest.cc:279:7), fuzztest::internal::ArbitraryImpl<unsigned int>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_arbitrary_simd_closure() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::ReversibleMapImpl<(lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:651:7), (lambda at ../../test/unittests/wasm/simd-cross-compiler-determinism-fuzztest.cc:653:7), fuzztest::internal::AggregateOfImpl<std::array<int, 4>, fuzztest::internal::RequireCustomCorpusType::kNo, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>, fuzztest::internal::ArbitraryImpl<int>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_string_sequence_container_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::string, fuzztest::internal::ArbitraryImpl<char>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_string_sequence_container_of_impl_2() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::string, fuzztest::internal::InRangeImpl<char>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_value_vector_sequence_container_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<Json::Value>, fuzztest::Domain<Json::Value>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_vector_sequence_container_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<int>, fuzztest::internal::InRangeImpl<int>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u8_vector_sequence_container_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::ArbitraryImpl<unsigned char>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u8_vector_sequence_container_of_impl_2() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::InRangeImpl<char>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u8_vector_sequence_container_of_impl_3() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned char>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u16_vector_sequence_container_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::ArbitraryImpl<unsigned short>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u16_vector_sequence_container_of_impl_2() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::InRangeImpl<char>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u16_vector_sequence_container_of_impl_3() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<unsigned short>, fuzztest::internal::MapImpl<(lambda at ../../test/unittests/regexp/regexp-fuzzer.cc:68:29), fuzztest::internal::OneOfImpl<fuzztest::internal::InRangeImpl<char>, fuzztest::internal::ElementOfImpl<char>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_driver_action_spec_vector_sequence_container_of_impl() -> basic_string_view<i8, CharTraitsI8>
{
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::DriverActionSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::DriverActionSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DriverActionKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_edge_spec_vector_sequence_container_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::EdgeSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_source_module_spec_vector_sequence_container_of_impl() -> basic_string_view<i8, CharTraitsI8>
{
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SourceModuleSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::SourceModuleSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::EdgeSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::EdgeSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ArbitraryImpl<unsigned char>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::EdgeKind>>>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::DefaultExportKind>, fuzztest::internal::InRangeImpl<unsigned char>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::ThenExportSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::ThenSettleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::StmtSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_stmt_spec_vector_sequence_container_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::StmtSpec>, fuzztest::internal::AggregateOfImpl<v8::(anonymous namespace)::StmtSpec, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::WrapperKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::OpKind>, fuzztest::internal::ArbitraryImpl<unsigned char>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_synthetic_module_kind_vector_sequence_container_of_impl()
-> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::(anonymous namespace)::SyntheticModuleKind>, fuzztest::internal::ElementOfImpl<v8::(anonymous namespace)::SyntheticModuleKind>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_binop_op_vector_sequence_container_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::FuzzBinopOp>, fuzztest::Domain<v8::internal::wasm::FuzzBinopOp>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_field_type_vector_sequence_container_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_module_vector_sequence_container_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::Module>, fuzztest::Domain<v8::internal::wasm::test::Module>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_recursion_group_vector_sequence_container_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::RecursionGroup>, fuzztest::internal::OneOfImpl<fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::RecursionGroup, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>, fuzztest::internal::ElementOfImpl<bool>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_sub_type_vector_sequence_container_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::SubType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::ArbitraryImpl<bool>, fuzztest::internal::OneOfImpl<fuzztest::internal::ElementOfImpl<unsigned int>, fuzztest::internal::InRangeImpl<unsigned int>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_val_type_vector_sequence_container_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_untyped_domain_concept() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::UntypedDomainConcept]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_generic_kind_variant_variant_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_function_type_variant_variant_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::FunctionType, v8::internal::wasm::test::StructType, v8::internal::wasm::test::ArrayType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FunctionType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::ValType>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::StructType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::SequenceContainerOfImpl<std::vector<v8::internal::wasm::test::FieldType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::ArrayType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::FieldType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::OneOfImpl<fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>>>, fuzztest::internal::ArbitraryImpl<bool>>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_num_type_variant_variant_of_impl() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::test::NumType, v8::internal::wasm::test::RefType>, fuzztest::internal::AggregateOfImpl<v8::internal::wasm::test::NumType, fuzztest::internal::RequireCustomCorpusType::kYes, fuzztest::internal::ElementOfImpl<v8::internal::wasm::ValueType>>, fuzztest::internal::MapImpl<(lambda at ../../third_party/fuzztest/src/./fuzztest/domain_core.h:1075:7), fuzztest::internal::VariantOfImpl<std::variant<v8::internal::wasm::GenericKind, unsigned int>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::GenericKind>, fuzztest::internal::InRangeImpl<unsigned int>>, fuzztest::internal::ElementOfImpl<v8::base::StrongAlias<v8::internal::SharedFlagTag, bool>>, fuzztest::internal::ElementOfImpl<v8::internal::wasm::Nullability>>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_pattern_node() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = fuzztest::internal::grammar::InGrammarImpl<fuzztest::internal::grammar::pattern::PatternNode>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_array() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::array<int, 4>]".as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_u8_array() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::array<unsigned char, 16>]".as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_simd128_array() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::array<v8::internal::Simd128, 2>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_simd128_array_2() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::array<v8::internal::Simd128, 3>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_simd128_array_3() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::array<v8::internal::Simd128, 4>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_string_pair() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::pair<std::string, Json::Value>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_tuple() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<int, int, std::vector<unsigned char>, bool>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_tuple_2() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<int, int, std::vector<unsigned char>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_tuple_3() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<int>]".as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_simd128_array_tuple() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::array<v8::internal::Simd128, 4>, v8::internal::wasm::FuzzExtMulPairwiseTree, int, bool>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_set_tuple() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::set<int>, std::set<int>>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_string_tuple() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::string, std::string>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_string_tuple_2() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::string, v8::base::Flags<v8::internal::regexp::Flag>, std::vector<unsigned char>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_string_tuple_3() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::string, v8::base::Flags<v8::internal::regexp::Flag>, std::vector<unsigned short>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_string_tuple_4() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::string>]".as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_i32_vector_tuple() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::vector<int>, int>]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_module_vector_tuple() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<std::vector<v8::internal::wasm::test::Module>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_module_graph_spec_tuple() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::(anonymous namespace)::ModuleGraphSpec>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_tuple() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 3>, int, bool>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_tuple_2() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::Float32, v8::internal::Float32>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_tuple_3() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::Float32>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_tuple_4() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::Simd128, std::vector<v8::internal::wasm::FuzzBinopOp>>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_tuple_5() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 4>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, std::array<unsigned char, 16>, int, bool>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode_tuple_6() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = std::tuple<v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, v8::internal::wasm::WasmOpcode, std::array<v8::internal::Simd128, 2>, int, unsigned char, int, bool>]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_default_export_kind() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::DefaultExportKind]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_driver_action_kind() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::DriverActionKind]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_driver_action_spec() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::DriverActionSpec]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_edge_kind() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::EdgeKind]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_edge_spec() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::EdgeSpec]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_module_graph_spec() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::ModuleGraphSpec]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_op_kind() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::OpKind]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_source_module_spec() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::SourceModuleSpec]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_stmt_spec() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::StmtSpec]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_synthetic_module_kind() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::SyntheticModuleKind]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_then_export_spec() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::ThenExportSpec]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_then_settle_kind() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::ThenSettleKind]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wrapper_kind() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::(anonymous namespace)::WrapperKind]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_flag() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::regexp::Flag]".as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_binop_op() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::FuzzBinopOp]".as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_ext_mul_pairwise_op() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::FuzzExtMulPairwiseOp]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_fuzz_ext_mul_pairwise_tree() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::FuzzExtMulPairwiseTree]".as_ptr());
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_generic_kind() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::GenericKind]".as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_nullability() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::Nullability]".as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_value_type() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::ValueType]".as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_wasm_opcode() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::WasmOpcode]".as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_array_type() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::ArrayType]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_field_type() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::FieldType]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_function_type() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::FunctionType]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_module() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::Module]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_num_type() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::NumType]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_recursion_group() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::RecursionGroup]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_ref_type() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::RefType]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_struct_type() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::StructType]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_sub_type() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::SubType]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

#[inline]
pub unsafe fn get_type_name_val_type() -> basic_string_view<i8, CharTraitsI8> {
    let mut name = basic_string_view::<i8, CharTraitsI8>::from_s(
        c"auto fuzztest::internal::type_support_internal::GetTypeName() [T = v8::internal::wasm::test::ValType]"
            .as_ptr(),
    );
    let prefix = basic_string_view::<i8, CharTraitsI8> {
        __data: c"GetTypeName() [T = ".as_ptr(),
        __size: 19,
        _of: std::marker::PhantomData,
    };
    let suffix =
        basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData };
    // First we remove the prefix and suffix to get a fully qualified type name.
    consume_prefix_until(&raw mut name, prefix);
    consume_suffix(&raw mut name, suffix);
    // Then we remove any unnecessary namespaces from the type name.
    consume_unnecessary_namespace_prefix(&raw mut name);
    name
}

pub unsafe fn get_type_name_if_user_defined_i32_array() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_i32_array();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_u8() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_u8_array();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_simd128_array() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_simd128_array();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_simd128_array_2() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_simd128_array_2();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_simd128_array_3() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_simd128_array_3();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_string_pair() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_string_pair();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_i32_tuple() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_i32_tuple();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_i32_tuple_2() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_i32_tuple_2();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_i32_tuple_3() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_i32_tuple_3();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_simd128_array_tuple() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_simd128_array_tuple();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_i32_set_tuple() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_i32_set_tuple();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_string_tuple() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_string_tuple();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_string_tuple_2() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_string_tuple_2();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_string_tuple_3() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_string_tuple_3();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_string_tuple_4() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_string_tuple_4();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_i32_vector_tuple() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_i32_vector_tuple();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_module_vector_tuple() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_module_vector_tuple();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_module_graph_spec_tuple() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_module_graph_spec_tuple();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_wasm_opcode() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_wasm_opcode_tuple();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_wasm_opcode_2() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_wasm_opcode_tuple_2();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_wasm_opcode_3() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_wasm_opcode_tuple_3();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_wasm_opcode_4() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_wasm_opcode_tuple_4();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_wasm_opcode_5() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_wasm_opcode_tuple_5();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_wasm_opcode_6() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_wasm_opcode_tuple_6();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_driver_action_spec() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_driver_action_spec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_edge_spec() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_edge_spec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_module_graph_spec() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_module_graph_spec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_source_module_spec() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_source_module_spec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_stmt_spec() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_stmt_spec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_then_export_spec() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_then_export_spec();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_fuzz_binop_op() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_fuzz_binop_op();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_fuzz_ext_mul_pairwise_op() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_fuzz_ext_mul_pairwise_op();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_fuzz_ext_mul_pairwise_tree() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_fuzz_ext_mul_pairwise_tree();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_value_type() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_value_type();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_array_type() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_array_type();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_field_type() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_field_type();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_function_type() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_function_type();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_module() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_module();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_num_type() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_num_type();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_recursion_group() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_recursion_group();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

pub unsafe fn get_type_name_if_user_defined_struct_type() -> basic_string_view<i8, CharTraitsI8> {
    let type_name = get_type_name_struct_type();
    // Exclude aggregate types like `std::pair`, `std::tuple`, and `std::array`,
    // for which we don't want to print a long and unwieldy type name.
    if eq(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"<TYPE>".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || starts_with(
        type_name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"std::".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        };
    }
    type_name
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegralPrinter {
    pub _empty: u8,
}

impl IntegralPrinter {
    #[inline]
    pub unsafe fn print_user_value<T: Copy, U: Copy>(this: *const Self, v: T, out: FormatRawSink, mode: PrintMode)
    where
        Self: PrintUserValue_4<U>,
        U: New<T>,
    {
        // Cast to [u]int128 to cover all integral types.
        <Self as PrintUserValue_4<U>>::print_user_value(this, <U as New<T>>::new(v), out, mode);
    }

    #[inline]
    pub unsafe fn print_user_value_u8(this: *const Self, v: u8, out: FormatRawSink, mode: PrintMode) {
        Self::print_user_value_uint128(this, uint128::new(v as i32), out, mode);
    }

    #[inline]
    pub unsafe fn print_user_value_u16(this: *const Self, v: u16, out: FormatRawSink, mode: PrintMode) {
        Self::print_user_value_uint128(this, uint128::new(v as i32), out, mode);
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
                format::<524292, basic_string_view<i8, CharTraitsI8>>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
                    &get_type_name_default_export_kind(),
                );
            }
            PrintMode::SourceCode => {
                format::<524292, basic_string_view<i8, CharTraitsI8>>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".as_ptr()),
                    &get_type_name_default_export_kind(),
                );
            }
        }
        Self::print_user_value_u8(this, v as u8, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c")".as_ptr()));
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
                format::<524292, basic_string_view<i8, CharTraitsI8>>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
                    &get_type_name_driver_action_kind(),
                );
            }
            PrintMode::SourceCode => {
                format::<524292, basic_string_view<i8, CharTraitsI8>>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".as_ptr()),
                    &get_type_name_driver_action_kind(),
                );
            }
        }
        Self::print_user_value_u8(this, v as u8, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c")".as_ptr()));
            }
        }
    }

    #[inline]
    pub unsafe fn print_user_value_edge_kind(this: *const Self, v: EdgeKind, out: FormatRawSink, mode: PrintMode) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            PrintMode::HumanReadable => {
                format::<524292, basic_string_view<i8, CharTraitsI8>>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
                    &get_type_name_edge_kind(),
                );
            }
            PrintMode::SourceCode => {
                format::<524292, basic_string_view<i8, CharTraitsI8>>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".as_ptr()),
                    &get_type_name_edge_kind(),
                );
            }
        }
        Self::print_user_value_u8(this, v as u8, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c")".as_ptr()));
            }
        }
    }

    #[inline]
    pub unsafe fn print_user_value_op_kind(this: *const Self, v: OpKind, out: FormatRawSink, mode: PrintMode) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            PrintMode::HumanReadable => {
                format::<524292, basic_string_view<i8, CharTraitsI8>>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
                    &get_type_name_op_kind(),
                );
            }
            PrintMode::SourceCode => {
                format::<524292, basic_string_view<i8, CharTraitsI8>>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".as_ptr()),
                    &get_type_name_op_kind(),
                );
            }
        }
        Self::print_user_value_u8(this, v as u8, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c")".as_ptr()));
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
                format::<524292, basic_string_view<i8, CharTraitsI8>>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
                    &get_type_name_synthetic_module_kind(),
                );
            }
            PrintMode::SourceCode => {
                format::<524292, basic_string_view<i8, CharTraitsI8>>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".as_ptr()),
                    &get_type_name_synthetic_module_kind(),
                );
            }
        }
        Self::print_user_value_u8(this, v as u8, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c")".as_ptr()));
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
                format::<524292, basic_string_view<i8, CharTraitsI8>>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
                    &get_type_name_then_settle_kind(),
                );
            }
            PrintMode::SourceCode => {
                format::<524292, basic_string_view<i8, CharTraitsI8>>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".as_ptr()),
                    &get_type_name_then_settle_kind(),
                );
            }
        }
        Self::print_user_value_u8(this, v as u8, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c")".as_ptr()));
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
                format::<524292, basic_string_view<i8, CharTraitsI8>>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
                    &get_type_name_wrapper_kind(),
                );
            }
            PrintMode::SourceCode => {
                format::<524292, basic_string_view<i8, CharTraitsI8>>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".as_ptr()),
                    &get_type_name_wrapper_kind(),
                );
            }
        }
        Self::print_user_value_u8(this, v as u8, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c")".as_ptr()));
            }
        }
    }

    #[inline]
    pub unsafe fn print_user_value_flag(this: *const Self, v: Flag, out: FormatRawSink, mode: PrintMode) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            PrintMode::HumanReadable => {
                format::<524292, basic_string_view<i8, CharTraitsI8>>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
                    &get_type_name_flag(),
                );
            }
            PrintMode::SourceCode => {
                format::<524292, basic_string_view<i8, CharTraitsI8>>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".as_ptr()),
                    &get_type_name_flag(),
                );
            }
        }
        Self::print_user_value::<i32, int128>(this, v, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c")".as_ptr()));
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
                format::<524292, basic_string_view<i8, CharTraitsI8>>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
                    &get_type_name_generic_kind(),
                );
            }
            PrintMode::SourceCode => {
                format::<524292, basic_string_view<i8, CharTraitsI8>>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".as_ptr()),
                    &get_type_name_generic_kind(),
                );
            }
        }
        Self::print_user_value::<u32, uint128>(this, v, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c")".as_ptr()));
            }
        }
    }

    #[inline]
    pub unsafe fn print_user_value_nullability(this: *const Self, v: Nullability, out: FormatRawSink, mode: PrintMode) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            PrintMode::HumanReadable => {
                format::<524292, basic_string_view<i8, CharTraitsI8>>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
                    &get_type_name_nullability(),
                );
            }
            PrintMode::SourceCode => {
                format::<524292, basic_string_view<i8, CharTraitsI8>>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".as_ptr()),
                    &get_type_name_nullability(),
                );
            }
        }
        Self::print_user_value_bool(this, !matches!(v, Nullability::NonNullable), out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c")".as_ptr()));
            }
        }
    }

    #[inline]
    pub unsafe fn print_user_value_wasm_opcode(this: *const Self, v: WasmOpcode, out: FormatRawSink, mode: PrintMode) {
        // TODO(sbenzaquen): Try to use enum labels where possible.
        // Use static_cast<> when printing source code to avoid init conversion.
        match mode {
            PrintMode::HumanReadable => {
                format::<524292, basic_string_view<i8, CharTraitsI8>>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
                    &get_type_name_wasm_opcode(),
                );
            }
            PrintMode::SourceCode => {
                format::<524292, basic_string_view<i8, CharTraitsI8>>(
                    out,
                    &FormatSpecTemplate::<524292>::new(c"static_cast<%s>(".as_ptr()),
                    &get_type_name_wasm_opcode(),
                );
            }
        }
        Self::print_user_value::<u32, uint128>(this, v, out, mode);
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
            }
            PrintMode::SourceCode => {
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c")".as_ptr()));
            }
        }
    }
}

pub trait PrintUserValue_2<T>: Sized {
    unsafe fn print_user_value(this: *const IntegralPrinter, v: T, out: FormatRawSink, mode: PrintMode);
}

impl PrintUserValue_2<i32> for IntegralPrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *const Self, v: i32, out: FormatRawSink, mode: PrintMode) {
        IntegralPrinter::print_user_value::<i32, int128>(this, v, out, mode)
    }
}

impl PrintUserValue_2<u32> for IntegralPrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *const Self, v: u32, out: FormatRawSink, mode: PrintMode) {
        IntegralPrinter::print_user_value::<u32, uint128>(this, v, out, mode)
    }
}

impl PrintUserValue_2<u8> for IntegralPrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *const Self, v: u8, out: FormatRawSink, mode: PrintMode) {
        IntegralPrinter::print_user_value_u8(this, v, out, mode)
    }
}

impl PrintUserValue_2<u16> for IntegralPrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *const Self, v: u16, out: FormatRawSink, mode: PrintMode) {
        IntegralPrinter::print_user_value_u16(this, v, out, mode)
    }
}

impl PrintUserValue_2<DefaultExportKind> for IntegralPrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *const Self, v: DefaultExportKind, out: FormatRawSink, mode: PrintMode) {
        IntegralPrinter::print_user_value_default_export_kind(this, v, out, mode)
    }
}

impl PrintUserValue_2<DriverActionKind> for IntegralPrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *const Self, v: DriverActionKind, out: FormatRawSink, mode: PrintMode) {
        IntegralPrinter::print_user_value_driver_action_kind(this, v, out, mode)
    }
}

impl PrintUserValue_2<EdgeKind> for IntegralPrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *const Self, v: EdgeKind, out: FormatRawSink, mode: PrintMode) {
        IntegralPrinter::print_user_value_edge_kind(this, v, out, mode)
    }
}

impl PrintUserValue_2<OpKind> for IntegralPrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *const Self, v: OpKind, out: FormatRawSink, mode: PrintMode) {
        IntegralPrinter::print_user_value_op_kind(this, v, out, mode)
    }
}

impl PrintUserValue_2<SyntheticModuleKind> for IntegralPrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *const Self, v: SyntheticModuleKind, out: FormatRawSink, mode: PrintMode) {
        IntegralPrinter::print_user_value_synthetic_module_kind(this, v, out, mode)
    }
}

impl PrintUserValue_2<ThenSettleKind> for IntegralPrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *const Self, v: ThenSettleKind, out: FormatRawSink, mode: PrintMode) {
        IntegralPrinter::print_user_value_then_settle_kind(this, v, out, mode)
    }
}

impl PrintUserValue_2<WrapperKind> for IntegralPrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *const Self, v: WrapperKind, out: FormatRawSink, mode: PrintMode) {
        IntegralPrinter::print_user_value_wrapper_kind(this, v, out, mode)
    }
}

impl PrintUserValue_2<Nullability> for IntegralPrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *const Self, v: Nullability, out: FormatRawSink, mode: PrintMode) {
        IntegralPrinter::print_user_value_nullability(this, v, out, mode)
    }
}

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

    #[inline]
    pub unsafe fn print_user_value_string(self, v: *const basic_string<i8>, out: FormatRawSink, mode: PrintMode) {
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"\"".as_ptr()));
                let mut i: i32 = 0;
                for c in rt::values(<basic_string<i8>>::begin_const(v).__i, <basic_string<i8>>::end_const(v).__i) {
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
                        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c" ...".as_ptr()));
                        break;
                    }
                }
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"\"".as_ptr()));
            }
            PrintMode::SourceCode => {
                // Make sure to properly C-escape strings when printing source code, and
                // explicitly construct a std::string of the right length if there is an
                // embedded NULL character.
                rt::object!(
                    basic_string<i8>,
                    input = <basic_string<i8>>::construct_with_first_str(
                        <basic_string<i8>>::data(v),
                        <basic_string<i8>>::data(v).add(<basic_string<i8>>::size(v)),
                        rt::zeroed!(allocator<i8>)
                    )
                );
                rt::object!(basic_string<i8>, escaped = c_escape(<basic_string<i8>>::to_string_view(input)));
                if str_contains_i8(<basic_string<i8>>::to_string_view(input), 0) {
                    str_format::format_format_raw_sink::<524292, 655355, basic_string<i8>, usize>(
                        out,
                        &FormatSpecTemplate_2::<524292, 655355>::new(c"std::string(\"%s\", %d)".as_ptr()),
                        escaped,
                        &<basic_string<i8>>::size(v),
                    );
                } else {
                    format::<524292, basic_string<i8>>(
                        out,
                        &FormatSpecTemplate::<524292>::new(c"\"%s\"".as_ptr()),
                        escaped,
                    );
                }
            }
        }
    }

    #[inline]
    pub unsafe fn print_user_value_u8(self, v: *const VectorWasmType, out: FormatRawSink, mode: PrintMode) {
        match mode {
            PrintMode::HumanReadable => {
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"\"".as_ptr()));
                let mut i: i32 = 0;
                let mut begin = VectorWasmType::begin_const(v);
                let end = VectorWasmType::end_const(v);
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
                        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c" ...".as_ptr()));
                        break;
                    }
                    __wrap_iter::<*const u8>::inc(&raw mut begin);
                }
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"\"".as_ptr()));
            }
            PrintMode::SourceCode => {
                // Make sure to properly C-escape strings when printing source code, and
                // explicitly construct a std::string of the right length if there is an
                // embedded NULL character.
                rt::object!(
                    basic_string<i8>,
                    input = <basic_string<i8>>::construct_with_first::<*const u8, ()>(
                        VectorWasmType::data_const(v),
                        VectorWasmType::data_const(v).add(VectorWasmType::size(v)),
                        rt::zeroed!(allocator<i8>)
                    )
                );
                rt::object!(basic_string<i8>, escaped = c_escape(<basic_string<i8>>::to_string_view(input)));
                str_format::format_format_raw_sink::<524292, 655355, basic_string<i8>, usize>(
                    out,
                    &FormatSpecTemplate_2::<524292, 655355>::new(
                        c"fuzztest::ToByteArray(std::string(\"%s\", %d))".as_ptr(),
                    ),
                    escaped,
                    &VectorWasmType::size(v),
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomPrinter {
    pub _empty: u8,
}

impl CustomPrinter {
    #[inline]
    pub unsafe fn print_user_value<T: Copy>(this: *mut Self, v: *const T, out: FormatRawSink, mode: PrintMode)
    where
        FormatArgImpl: Init<T>,
    {
        if matches!(mode, PrintMode::HumanReadable) {
            // Prefer AbslStringify, fall back on source code printer.
            format::<524288, T>(out, &FormatSpecTemplate::<524288>::new(c"%v".as_ptr()), v);
        } else {
            // Prefer source code printer, fall back on AbslStringify.
            format::<524288, T>(out, &FormatSpecTemplate::<524288>::new(c"%v".as_ptr()), v);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_4<DomainT, Inner0, Inner1, Inner2, Inner3> {
    pub domain: *const DomainT,
    pub inner: *const tuple_4<Inner0, Inner1, Inner2, Inner3>,
    pub type_name: basic_string_view<i8, CharTraitsI8>,
}

pub type AggregatePrinterI32Array = AggregatePrinter_4<
    AggregateOfImplI32ArbitraryImplI32,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterU8InRangeImpl {
    pub domain: *const AggregateOfImplU8InRangeImpl,
    pub inner: *const tuple_13<InRangeImpl<u8>>,
    pub type_name: basic_string_view<i8, CharTraitsI8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter<DomainT, Inner0, Inner1> {
    pub domain: *const DomainT,
    pub inner: *const tuple_2<Inner0, Inner1>,
    pub type_name: basic_string_view<i8, CharTraitsI8>,
}

pub type AggregatePrinterSimd128Domain =
    AggregatePrinter<AggregateOfImplSimd128DomainSimd128, Domain<Simd128>, Domain<Simd128>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_3<DomainT, Inner0, Inner1, Inner2> {
    pub domain: *const DomainT,
    pub inner: *const tuple_3<Inner0, Inner1, Inner2>,
    pub type_name: basic_string_view<i8, CharTraitsI8>,
}

pub type AggregatePrinterNoSimd128 =
    AggregatePrinter_3<AggregateOfImplSimd128Domain, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>;

pub type AggregatePrinterSimd128Array = AggregatePrinter_4<
    AggregateOfImplSimd128DomainSimd128Domain,
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
>;

pub type AggregatePrinterStringArbitraryImpl =
    AggregatePrinter<AggregateOfImplStringArbitraryImplStringPair, ArbitraryImplString, Domain<Value>>;

pub type AggregatePrinterI32Tuple = AggregatePrinter_4<
    AggregateOfImplI32ArbitraryImplBool,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    SequenceContainerOfImplU8,
    ArbitraryImplBool,
>;

pub type AggregatePrinterNoU8VectorSequenceContainerOfImpl = AggregatePrinter_3<
    AggregateOfImplI32ArbitraryImpl,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    SequenceContainerOfImplU8,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_2<DomainT, Inner0> {
    pub domain: *const DomainT,
    pub inner: *const tuple<Inner0>,
    pub type_name: basic_string_view<i8, CharTraitsI8>,
}

pub type AggregatePrinterI32 = AggregatePrinter_2<AggregateOfImplI32InRangeImpl, InRangeImpl<i32>>;

pub type AggregatePrinterSimd128ArrayTuple = AggregatePrinter_4<
    AggregateOfImplSimd128ArrayAggregateOfImpl,
    AggregateOfImplSimd128DomainSimd128Domain,
    Domain<FuzzExtMulPairwiseTree>,
    InRangeImpl<i32>,
    ArbitraryImplBool,
>;

pub type AggregatePrinterI32SetAssociativeContainerOfImpl = AggregatePrinter<
    AggregateOfImplI32SetAssociativeContainerOfImpl,
    AssociativeContainerOfImplI32,
    AssociativeContainerOfImplI32,
>;

pub type AggregatePrinterStringSequenceContainerOfImpl = AggregatePrinter<
    AggregateOfImplStringSequenceContainerOfImpl,
    SequenceContainerOfImplI8InRangeImpl,
    SequenceContainerOfImplI8InRangeImpl,
>;

pub type AggregatePrinterNoU8VectorDomain = AggregatePrinter_3<
    AggregateOfImplPatternNodeU8,
    InGrammarImpl,
    Domain<FlagsPropertyHandlerFlags>,
    Domain<VectorWasmType>,
>;

pub type AggregatePrinterNoU16 = AggregatePrinter_3<
    AggregateOfImplPatternNodeU16,
    InGrammarImpl,
    Domain<FlagsPropertyHandlerFlags>,
    Domain<VectorU16Allocator>,
>;

pub type AggregatePrinterI32VectorSequenceContainerOfImpl =
    AggregatePrinter<AggregateOfImplI32VectorSequenceContainerOfImpl, SequenceContainerOfImplI32, InRangeImpl<i32>>;

pub type AggregatePrinterWasmOpcodeTupleSimd128 = AggregatePrinter_4<
    AggregateOfImplWasmOpcodeBool,
    ElementOfImplWasmOpcode,
    AggregateOfImplSimd128Domain,
    InRangeImpl<i32>,
    ArbitraryImplBool,
>;

pub type AggregatePrinterNoFloat32 =
    AggregatePrinter_3<AggregateOfImplWasmOpcode, ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>>;

pub type AggregatePrinterWasmOpcodeElementOfImpl =
    AggregatePrinter<AggregateOfImplWasmOpcodeWasmOpcode, ElementOfImplWasmOpcode, Domain<Float32>>;

pub type AggregatePrinterWasmOpcodeTupleWasmOpcode = AggregatePrinter_4<
    AggregateOfImplWasmOpcodeFuzzBinopOp,
    ElementOfImplWasmOpcode,
    ElementOfImplWasmOpcode,
    Domain<Simd128>,
    FilterImpl<VectorFuzzBinopOpAllocator>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterU8ArrayAggregateOfImpl {
    pub domain: *const AggregateOfImplWasmOpcodeSimd128,
    pub inner: *const TupleWasmOpcodeElementOfImplSimd128,
    pub type_name: basic_string_view<i8, CharTraitsI8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterI32ElementOfImplOneOfImpl {
    pub domain: *const AggregateOfImplWasmOpcodeWasmOpcodeElementOfImpl,
    pub inner: *const TupleWasmOpcodeElementOfImplWasmOpcode,
    pub type_name: basic_string_view<i8, CharTraitsI8>,
}

pub type AggregatePrinterDriverActionKind =
    AggregatePrinter<AggregateOfImplDriverActionKind, ElementOfImpl<DriverActionKind>, ArbitraryImpl<u8>>;

pub type AggregatePrinterU8ArbitraryImpl =
    AggregatePrinter<AggregateOfImplU8ArbitraryImpl, ArbitraryImpl<u8>, ElementOfImpl<EdgeKind>>;

pub type AggregatePrinterYesModuleGraphSpec = AggregatePrinter_3<
    AggregateOfImplSourceModuleSpec,
    SequenceContainerOfImplSourceModuleSpec,
    SequenceContainerOfImplSyntheticModuleKind,
    SequenceContainerOfImplDriverActionSpec,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinter_5 {
    pub domain: *const AggregateOfImplEdgeSpec,
    pub inner: *const TupleDefaultExportKindElementOfImpl,
    pub type_name: basic_string_view<i8, CharTraitsI8>,
}

pub type AggregatePrinterStmtSpec = AggregatePrinter_4<
    AggregateOfImplWrapperKind,
    ElementOfImpl<WrapperKind>,
    ElementOfImpl<OpKind>,
    ElementOfImpl<OpKind>,
    ArbitraryImpl<u8>,
>;

pub type AggregatePrinterYesThenExportSpec = AggregatePrinter_3<
    AggregateOfImplThenSettleKind,
    ElementOfImpl<ThenSettleKind>,
    ElementOfImpl<OpKind>,
    ArbitraryImpl<u8>,
>;

pub type AggregatePrinterConstructorOfClosure =
    AggregatePrinter<AggregateOfImplConstructorOfClosure, OneOfImplConstructorOfClosure, ArbitraryImplBool>;

pub type AggregatePrinterValType = AggregatePrinter<
    AggregateOfImplValType,
    SequenceContainerOfImplConstructorOfClosureValType,
    SequenceContainerOfImplConstructorOfClosureValType,
>;

pub type AggregatePrinterValueType = AggregatePrinter_2<AggregateOfImplValueType, ElementOfImpl<ValueType>>;

pub type AggregatePrinterSubType = AggregatePrinter<
    AggregateOfImplSubType,
    SequenceContainerOfImplConstructorOfClosureSubType,
    ElementOfImpl<bool, VectorBoolAllocator>,
>;

impl<T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, U: Copy>
    AggregatePrinter_4<
        AggregateOfImpl_3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
        Inner0,
        Inner1,
        Inner2,
        Inner3,
    >
{
    #[inline]
    pub unsafe fn print_corpus_value<V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *const Self,
        v: *const U,
        out: FormatRawSink,
        mode: PrintMode,
    ) where
        *const U: BindAggregate<tuple_4<*const V, *const W, *const X, *const Y>>,
        AggregatePrinterPrintFormattedAggregateValueClosure_7<
            AggregateOfImpl_3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
            Inner0,
            Inner1,
            Inner2,
            Inner3,
            V,
            W,
            X,
            Y,
        >: Call_4<
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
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
        FunctionRef_13: function_ref::New<
                *mut AggregatePrinterPrintCorpusValueClosureNo<
                    AggregateOfImpl_3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
                    Inner0,
                    Inner1,
                    Inner2,
                    Inner3,
                >,
                AggregatePrinterPrintCorpusValueClosureNo<
                    AggregateOfImpl_3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
                    Inner0,
                    Inner1,
                    Inner2,
                    Inner3,
                >,
            >,
    {
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::print_formatted_aggregate_value::<V, W, X, Y>(
            this,
            v,
            out,
            mode,
            basic_string_view::<i8, CharTraitsI8> { __data: c"{".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            basic_string_view::<i8, CharTraitsI8> { __data: c"}".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            FunctionRef_13::new::<
                *mut AggregatePrinterPrintCorpusValueClosureNo<
                    AggregateOfImpl_3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
                    Inner0,
                    Inner1,
                    Inner2,
                    Inner3,
                >,
                AggregatePrinterPrintCorpusValueClosureNo<
                    AggregateOfImpl_3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
                    Inner0,
                    Inner1,
                    Inner2,
                    Inner3,
                >,
            >(&mut AggregatePrinterPrintCorpusValueClosureNo::<
                AggregateOfImpl_3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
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

impl AggregatePrinterU8InRangeImpl {
    #[inline]
    pub unsafe fn print_corpus_value(this: *const Self, v: *const array<u8, 16>, out: FormatRawSink, mode: PrintMode) {
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::print_formatted_aggregate_value(
            this,
            v,
            out,
            mode,
            basic_string_view::<i8, CharTraitsI8> { __data: c"{".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            basic_string_view::<i8, CharTraitsI8> { __data: c"}".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            FunctionRef_13::new::<
                *mut AggregatePrinterPrintCorpusValueClosureU8InRangeImpl,
                AggregatePrinterPrintCorpusValueClosureU8InRangeImpl,
            >(&mut AggregatePrinterPrintCorpusValueClosureU8InRangeImpl { _empty: 0 }),
        );
    }

    #[inline]
    pub unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const array<u8, 16>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        mut element_formatter: FunctionRef_13,
    ) {
        let mut bound = bind_aggregate_value_u8_array_const(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        apply_index_16_2::<AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl_2>(
            AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl_2 { print_one: &raw const print_one },
        );
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    AggregatePrinter<AggregateOfImpl<T, N, Inner0, Inner1, U, V>, Inner0, Inner1>
{
    #[inline]
    pub unsafe fn print_corpus_value(this: *const Self, v: *const tuple_2<U, V>, out: FormatRawSink, mode: PrintMode)
    where
        Self: PrintFormattedAggregateValue<tuple_2<U, V>, (), (), (), ()>,
        FunctionRef_13: function_ref::New<
                *mut AggregatePrinterPrintCorpusValueClosure<
                    AggregateOfImpl<T, N, Inner0, Inner1, U, V>,
                    Inner0,
                    Inner1,
                >,
                AggregatePrinterPrintCorpusValueClosure<AggregateOfImpl<T, N, Inner0, Inner1, U, V>, Inner0, Inner1>,
            >,
    {
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        <Self as PrintFormattedAggregateValue<tuple_2<U, V>, (), (), (), ()>>::print_formatted_aggregate_value(
            this,
            v,
            out,
            mode,
            basic_string_view::<i8, CharTraitsI8> { __data: c"{".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            basic_string_view::<i8, CharTraitsI8> { __data: c"}".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            FunctionRef_13::new::<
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

    #[inline]
    pub unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const tuple_2<U, V>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        mut element_formatter: FunctionRef_13,
    ) where
        *const Inner0: PrintValue<U, (), (), (), ()>,
        *const Inner1: PrintValue_2<V>,
    {
        let mut bound =
            bind_aggregate_value_2::<U, V>(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosure_5::<
            AggregateOfImpl<T, N, Inner0, Inner1, U, V>,
            Inner0,
            Inner1,
            U,
            V,
        > {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        apply_index_print_formatted_aggregate_value_closure_2_8::<T, N, Inner0, Inner1, U, V>(
            AggregatePrinterPrintFormattedAggregateValueClosure_2::<
                AggregateOfImpl<T, N, Inner0, Inner1, U, V>,
                Inner0,
                Inner1,
                U,
                V,
            > {
                print_one: &raw const print_one,
            },
        );
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl<T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy>
    AggregatePrinter_3<
        AggregateOfImpl_4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
        Inner0,
        Inner1,
        Inner2,
    >
{
    #[inline]
    pub unsafe fn print_corpus_value(this: *const Self, v: *const tuple_3<U, V, W>, out: FormatRawSink, mode: PrintMode)
    where
        Self: PrintFormattedAggregateValue<tuple_3<U, V, W>, (), (), (), ()>,
        FunctionRef_13: function_ref::New<
                *mut AggregatePrinterPrintCorpusValueClosureNo_2<
                    AggregateOfImpl_4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
                    Inner0,
                    Inner1,
                    Inner2,
                >,
                AggregatePrinterPrintCorpusValueClosureNo_2<
                    AggregateOfImpl_4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
                    Inner0,
                    Inner1,
                    Inner2,
                >,
            >,
    {
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        <Self as PrintFormattedAggregateValue<tuple_3<U, V, W>, (), (), (), ()>>::print_formatted_aggregate_value(
            this,
            v,
            out,
            mode,
            basic_string_view::<i8, CharTraitsI8> { __data: c"{".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            basic_string_view::<i8, CharTraitsI8> { __data: c"}".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            FunctionRef_13::new::<
                *mut AggregatePrinterPrintCorpusValueClosureNo_2<
                    AggregateOfImpl_4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
                    Inner0,
                    Inner1,
                    Inner2,
                >,
                AggregatePrinterPrintCorpusValueClosureNo_2<
                    AggregateOfImpl_4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
                    Inner0,
                    Inner1,
                    Inner2,
                >,
            >(&mut AggregatePrinterPrintCorpusValueClosureNo_2::<
                AggregateOfImpl_4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
                Inner0,
                Inner1,
                Inner2,
            > {
                _empty: 0,
                _of: std::marker::PhantomData,
            }),
        );
    }
}

impl<T: Copy, const N: i32, Inner0: Copy, U: Copy> AggregatePrinter_2<AggregateOfImpl_2<T, N, Inner0, U>, Inner0> {
    #[inline]
    pub unsafe fn print_corpus_value(this: *const Self, v: *const tuple<U>, out: FormatRawSink, mode: PrintMode)
    where
        Self: PrintFormattedAggregateValue<tuple<U>, (), (), (), ()>,
        FunctionRef_13: function_ref::New<
                *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl_2<T, N, Inner0, U>, Inner0>,
                AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl_2<T, N, Inner0, U>, Inner0>,
            >,
    {
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        <Self as PrintFormattedAggregateValue<tuple<U>, (), (), (), ()>>::print_formatted_aggregate_value(
            this,
            v,
            out,
            mode,
            basic_string_view::<i8, CharTraitsI8> { __data: c"{".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            basic_string_view::<i8, CharTraitsI8> { __data: c"}".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            FunctionRef_13::new::<
                *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl_2<T, N, Inner0, U>, Inner0>,
                AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl_2<T, N, Inner0, U>, Inner0>,
            >(
                &mut AggregatePrinterPrintCorpusValueClosure_2::<AggregateOfImpl_2<T, N, Inner0, U>, Inner0> {
                _empty: 0,
                _of: std::marker::PhantomData,
            }
            ),
        );
    }

    #[inline]
    pub unsafe fn print_formatted_aggregate_value_2(
        this: *const Self,
        v: *const tuple<U>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        mut element_formatter: FunctionRef_13,
    ) where
        *const Inner0: PrintValue_2<U>,
    {
        let mut bound =
            bind_aggregate_value::<U>(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one =
            AggregatePrinterPrintFormattedAggregateValueClosure_8::<AggregateOfImpl_2<T, N, Inner0, U>, Inner0, U> {
                this_: this,
                bound: &raw mut bound,
                mode: &raw mut mode,
                element_formatter: &raw mut element_formatter,
                out: &raw mut out,
            };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        apply_index_print_formatted_aggregate_value_closure_1_2::<T, N, Inner0, U>(
            AggregatePrinterPrintFormattedAggregateValueClosure::<AggregateOfImpl_2<T, N, Inner0, U>, Inner0, U> {
                print_one: &raw const print_one,
            },
        );
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }

    #[inline]
    pub unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const tuple<U>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        mut element_formatter: FunctionRef_13,
    ) where
        AggregatePrinterPrintFormattedAggregateValueClosure<AggregateOfImpl_2<T, N, Inner0, U>, Inner0, U>:
            ApplyIndex_8,
    {
        let mut bound =
            bind_aggregate_value::<U>(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one =
            AggregatePrinterPrintFormattedAggregateValueClosure_8::<AggregateOfImpl_2<T, N, Inner0, U>, Inner0, U> {
                this_: this,
                bound: &raw mut bound,
                mode: &raw mut mode,
                element_formatter: &raw mut element_formatter,
                out: &raw mut out,
            };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        <AggregatePrinterPrintFormattedAggregateValueClosure<AggregateOfImpl_2<T, N, Inner0, U>, Inner0, U> as ApplyIndex_8>::apply_index(AggregatePrinterPrintFormattedAggregateValueClosure::<AggregateOfImpl_2<T, N, Inner0, U>, Inner0, U> { print_one: &raw const print_one });
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinterU8ArrayAggregateOfImpl {
    #[inline]
    pub unsafe fn print_corpus_value(
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::print_formatted_aggregate_value(
            this,
            v,
            out,
            mode,
            basic_string_view::<i8, CharTraitsI8> { __data: c"{".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            basic_string_view::<i8, CharTraitsI8> { __data: c"}".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            FunctionRef_13::new::<
                *mut AggregatePrinterPrintCorpusValueClosureWasmOpcodeElementOfImplSimd128,
                AggregatePrinterPrintCorpusValueClosureWasmOpcodeElementOfImplSimd128,
            >(&mut AggregatePrinterPrintCorpusValueClosureWasmOpcodeElementOfImplSimd128 { _empty: 0 }),
        );
    }

    #[inline]
    pub unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        mut element_formatter: FunctionRef_13,
    ) {
        let mut bound = bind_aggregate_value_6::<ElementOfImplCorpusType, TupleCopyableAnyCopyableAnyCopyableAny_2>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureU8ArrayAggregateOfImpl {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        apply_index_12::<AggregatePrinterPrintFormattedAggregateValueClosureU8ArrayAggregateOfImpl_2>(
            AggregatePrinterPrintFormattedAggregateValueClosureU8ArrayAggregateOfImpl_2 {
                print_one: &raw const print_one,
            },
        );
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinterI32ElementOfImplOneOfImpl {
    #[inline]
    pub unsafe fn print_corpus_value(
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const (*this).type_name,
        );
        Self::print_formatted_aggregate_value(
            this,
            v,
            out,
            mode,
            basic_string_view::<i8, CharTraitsI8> { __data: c"{".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            basic_string_view::<i8, CharTraitsI8> { __data: c"}".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            FunctionRef_13::new::<
                *mut AggregatePrinterPrintCorpusValueClosureWasmOpcodeElementOfImplWasmOpcode,
                AggregatePrinterPrintCorpusValueClosureWasmOpcodeElementOfImplWasmOpcode,
            >(&mut AggregatePrinterPrintCorpusValueClosureWasmOpcodeElementOfImplWasmOpcode { _empty: 0 }),
        );
    }

    #[inline]
    pub unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        mut element_formatter: FunctionRef_13,
    ) {
        let mut bound = bind_aggregate_value_5::<ElementOfImplCorpusType, tuple_2<CopyableAny, CopyableAny>, VariantI32>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureSimd128ArrayAggregateOfImpl {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        apply_index_9::<AggregatePrinterPrintFormattedAggregateValueClosureSimd128ArrayAggregateOfImpl_2>(
            AggregatePrinterPrintFormattedAggregateValueClosureSimd128ArrayAggregateOfImpl_2 {
                print_one: &raw const print_one,
            },
        );
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    AggregatePrinter<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>, Inner0, Inner1>
{
    #[inline]
    pub unsafe fn print_corpus_value_2(this: *const Self, v: *const tuple_2<U, V>, out: FormatRawSink, mode: PrintMode)
    where
        FormatArgImpl: Init<T>,
        AggregateOfImplGetValueClosure<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>:
            aggregate_of_impl::Call<T, (), ()>,
    {
        // Prefer the custom printer if there is one.
        CustomPrinter::print_user_value::<T>(
            &mut CustomPrinter { _empty: 0 },
            &AggregateOfImpl::<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>::get_value_2(
                (*this).domain,
                v,
            ),
            out,
            mode,
        );
    }

    #[inline]
    pub unsafe fn print_formatted_aggregate_value_tuple(
        this: *const Self,
        v: *const tuple_2<U, V>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        mut element_formatter: FunctionRef_13,
    ) where
        *const Inner0: PrintValue_2<U>,
        *const Inner1: PrintValue_2<V>,
    {
        let mut bound =
            bind_aggregate_value_2::<U, V>(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosure_5::<
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
            Inner0,
            Inner1,
            U,
            V,
        > {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        apply_index_print_formatted_aggregate_value_closure_2_5::<T, Inner0, Inner1, U, V>(
            AggregatePrinterPrintFormattedAggregateValueClosure_2::<
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
                Inner0,
                Inner1,
                U,
                V,
            > {
                print_one: &raw const print_one,
            },
        );
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinterYesModuleGraphSpec {
    #[inline]
    pub unsafe fn print_corpus_value_module_graph_spec(
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeListU8,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        // Prefer the custom printer if there is one.
        {
            rt::temp!(t, ModuleGraphSpec);
            CustomPrinter::print_user_value::<ModuleGraphSpec>(
                &mut CustomPrinter { _empty: 0 },
                {
                    AggregateOfImplSourceModuleSpec::get_value_tuple(t.p(), (*this).domain, v);
                    t.live()
                },
                out,
                mode,
            );
        }
    }

    #[inline]
    pub unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeListU8,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        mut element_formatter: FunctionRef_13,
    ) {
        let mut bound = bind_aggregate_value_3::<
            ListU8TupleListTupleAllocator,
            ListElementOfImplCorpusTypeAllocator,
            ListElementOfImplCorpusTypeTupleAllocatorU8,
        >(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureYesModuleGraphSpec {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        apply_index_print_formatted_aggregate_value_closure_3_7(
            AggregatePrinterPrintFormattedAggregateValueClosureYesModuleGraphSpec_2 { print_one: &raw const print_one },
        );
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinter_5 {
    #[inline]
    pub unsafe fn print_corpus_value(
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        // Prefer the custom printer if there is one.
        {
            rt::temp!(t, SourceModuleSpec);
            CustomPrinter::print_user_value::<SourceModuleSpec>(
                &mut CustomPrinter { _empty: 0 },
                {
                    AggregateOfImplEdgeSpec::get_value(t.p(), (*this).domain, v);
                    t.live()
                },
                out,
                mode,
            );
        }
    }

    #[inline]
    pub unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        mut element_formatter: FunctionRef_13,
    ) {
        let mut bound = bind_aggregate_value_u8_tuple_list_tuple_const(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureStmtSpecVectorSequenceContainerOfImpl {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        apply_index_5::<AggregatePrinterPrintFormattedAggregateValueClosureStmtSpecVectorSequenceContainerOfImpl_2>(
            AggregatePrinterPrintFormattedAggregateValueClosureStmtSpecVectorSequenceContainerOfImpl_2 {
                print_one: &raw const print_one,
            },
        );
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinterStmtSpec {
    #[inline]
    pub unsafe fn print_corpus_value_stmt_spec(
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        // Prefer the custom printer if there is one.
        CustomPrinter::print_user_value::<StmtSpec>(
            &mut CustomPrinter { _empty: 0 },
            &AggregateOfImplWrapperKind::get_value((*this).domain, v),
            out,
            mode,
        );
    }
}

impl AggregatePrinterYesThenExportSpec {
    #[inline]
    pub unsafe fn print_corpus_value_then_export_spec(
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        // Prefer the custom printer if there is one.
        CustomPrinter::print_user_value::<ThenExportSpec>(
            &mut CustomPrinter { _empty: 0 },
            &AggregateOfImplThenSettleKind::get_value((*this).domain, v),
            out,
            mode,
        );
    }

    #[inline]
    pub unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        mut element_formatter: FunctionRef_13,
    ) {
        let mut bound = bind_aggregate_value_3::<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureYesThenExportSpec {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        apply_index_print_formatted_aggregate_value_closure_3_4(
            AggregatePrinterPrintFormattedAggregateValueClosureYesThenExportSpec_2 { print_one: &raw const print_one },
        );
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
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
pub struct AggregatePrinterPrintCorpusValueClosureNo<DomainT, Inner0, Inner1, Inner2, Inner3> {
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
pub struct AggregatePrinterPrintCorpusValueClosureNo_2<DomainT, Inner0, Inner1, Inner2> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(DomainT, Inner0, Inner1, Inner2)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintCorpusValueClosureWasmOpcodeElementOfImplWasmOpcode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintCorpusValueClosureWasmOpcodeElementOfImplSimd128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintCorpusValueClosureU8InRangeImpl {
    pub _empty: u8,
}

impl<T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, U: Copy>
    AggregatePrinterPrintCorpusValueClosureNo<
        AggregateOfImpl_3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
        Inner0,
        Inner1,
        Inner2,
        Inner3,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        out: FormatRawSink,
        idx: usize,
        element: basic_string_view<i8, CharTraitsI8>,
    ) {
        if idx > 0 {
            format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const element,
        );
    }
}

impl AggregatePrinterPrintCorpusValueClosureU8InRangeImpl {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        out: FormatRawSink,
        idx: usize,
        element: basic_string_view<i8, CharTraitsI8>,
    ) {
        if idx > 0 {
            format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const element,
        );
    }
}

impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    AggregatePrinterPrintCorpusValueClosure<AggregateOfImpl<T, N, Inner0, Inner1, U, V>, Inner0, Inner1>
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        out: FormatRawSink,
        idx: usize,
        element: basic_string_view<i8, CharTraitsI8>,
    ) {
        if idx > 0 {
            format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const element,
        );
    }
}

impl<T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy>
    AggregatePrinterPrintCorpusValueClosureNo_2<
        AggregateOfImpl_4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
        Inner0,
        Inner1,
        Inner2,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        out: FormatRawSink,
        idx: usize,
        element: basic_string_view<i8, CharTraitsI8>,
    ) {
        if idx > 0 {
            format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const element,
        );
    }
}

impl<T: Copy, const N: i32, Inner0: Copy, U: Copy>
    AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl_2<T, N, Inner0, U>, Inner0>
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        out: FormatRawSink,
        idx: usize,
        element: basic_string_view<i8, CharTraitsI8>,
    ) {
        if idx > 0 {
            format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const element,
        );
    }
}

impl AggregatePrinterPrintCorpusValueClosureWasmOpcodeElementOfImplSimd128 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        out: FormatRawSink,
        idx: usize,
        element: basic_string_view<i8, CharTraitsI8>,
    ) {
        if idx > 0 {
            format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const element,
        );
    }
}

impl AggregatePrinterPrintCorpusValueClosureWasmOpcodeElementOfImplWasmOpcode {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        out: FormatRawSink,
        idx: usize,
        element: basic_string_view<i8, CharTraitsI8>,
    ) {
        if idx > 0 {
            format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const element,
        );
    }
}

impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, U: Copy>
    AggregatePrinter_4<AggregateOfImpl_3<T, N, Inner0, Inner1, Inner2, Inner3, U>, Inner0, Inner1, Inner2, Inner3>
{
    #[inline]
    pub unsafe fn print_formatted_aggregate_value<V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *const Self,
        v: *const U,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        mut element_formatter: FunctionRef_13,
    ) where
        *const U: BindAggregate<tuple_4<*const V, *const W, *const X, *const Y>>,
        AggregatePrinterPrintFormattedAggregateValueClosure_7<
            AggregateOfImpl_3<T, N, Inner0, Inner1, Inner2, Inner3, U>,
            Inner0,
            Inner1,
            Inner2,
            Inner3,
            V,
            W,
            X,
            Y,
        >: Call_4<
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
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
        let mut bound = <*const U as BindAggregate<tuple_4<*const V, *const W, *const X, *const Y>>>::bind_aggregate(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosure_3::<
            AggregateOfImpl_3<T, N, Inner0, Inner1, Inner2, Inner3, U>,
            Inner0,
            Inner1,
            Inner2,
            Inner3,
            V,
            W,
            X,
            Y,
        > {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        apply_index::<
            AggregatePrinterPrintFormattedAggregateValueClosure_7<
                AggregateOfImpl_3<T, N, Inner0, Inner1, Inner2, Inner3, U>,
                Inner0,
                Inner1,
                Inner2,
                Inner3,
                V,
                W,
                X,
                Y,
            >,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(AggregatePrinterPrintFormattedAggregateValueClosure_7::<
            AggregateOfImpl_3<T, N, Inner0, Inner1, Inner2, Inner3, U>,
            Inner0,
            Inner1,
            Inner2,
            Inner3,
            V,
            W,
            X,
            Y,
        > {
            print_one: &raw const print_one,
        });
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinterSimd128Domain {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_simd128(
        this: *const Self,
        v: *const tuple_2<CopyableAny, CopyableAny>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        mut element_formatter: FunctionRef_13,
    ) {
        let mut bound = bind_aggregate_value_2::<CopyableAny, CopyableAny>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureSimd128Domain {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        apply_index_print_formatted_aggregate_value_closure_2(
            AggregatePrinterPrintFormattedAggregateValueClosureSimd128Domain_2 { print_one: &raw const print_one },
        );
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinterNoSimd128 {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const TupleCopyableAnyCopyableAny_2,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        mut element_formatter: FunctionRef_13,
    ) {
        let mut bound = bind_aggregate_value_3::<CopyableAny, CopyableAny, CopyableAny>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureNoSimd128 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        apply_index_print_formatted_aggregate_value_closure_3(
            AggregatePrinterPrintFormattedAggregateValueClosureNoSimd128_2 { print_one: &raw const print_one },
        );
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinterStringArbitraryImpl {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_string_pair_aggregate_of_impl(
        this: *const Self,
        v: *const TupleCopyableAnyStringBasicString,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        mut element_formatter: FunctionRef_13,
    ) {
        let mut bound = bind_aggregate_value_2::<basic_string<i8>, CopyableAny>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureStringArbitraryImpl {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        apply_index_print_formatted_aggregate_value_closure_2_3(
            AggregatePrinterPrintFormattedAggregateValueClosureStringArbitraryImpl_2 {
                print_one: &raw const print_one,
            },
        );
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinterNoU8VectorSequenceContainerOfImpl {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const TupleI32U8U8Allocator,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        mut element_formatter: FunctionRef_13,
    ) {
        let mut bound = bind_aggregate_value_3::<i32, i32, VectorWasmType>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureNoU8VectorSequenceContainerOfImpl {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        apply_index_print_formatted_aggregate_value_closure_3_2(
            AggregatePrinterPrintFormattedAggregateValueClosureNoU8VectorSequenceContainerOfImpl_2 {
                print_one: &raw const print_one,
            },
        );
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinterI32SetAssociativeContainerOfImpl {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_i32(
        this: *const Self,
        v: *const tuple_2<ListI32Allocator, ListI32Allocator>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        mut element_formatter: FunctionRef_13,
    ) {
        let mut bound = bind_aggregate_value_2::<ListI32Allocator, ListI32Allocator>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureI32SetAssociativeContainerOfImpl {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        apply_index_print_formatted_aggregate_value_closure_2_4(
            AggregatePrinterPrintFormattedAggregateValueClosureI32SetAssociativeContainerOfImpl_2 {
                print_one: &raw const print_one,
            },
        );
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinterStringSequenceContainerOfImpl {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_string_tuple_aggregate_of_impl(
        this: *const Self,
        v: *const TupleStringBasicStringString,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        mut element_formatter: FunctionRef_13,
    ) {
        let mut bound = bind_aggregate_value_2::<basic_string<i8>, basic_string<i8>>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureStringSequenceContainerOfImpl {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        apply_index_print_formatted_aggregate_value_closure_2_2(
            AggregatePrinterPrintFormattedAggregateValueClosureStringSequenceContainerOfImpl_2 {
                print_one: &raw const print_one,
            },
        );
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinterNoU8VectorDomain {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const TupleCopyableAnyASTNode_2,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        mut element_formatter: FunctionRef_13,
    ) {
        let mut bound = bind_aggregate_value_3::<ASTNode, CopyableAny, CopyableAny>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureNoU8VectorDomain {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        apply_index_print_formatted_aggregate_value_closure_3_5(
            AggregatePrinterPrintFormattedAggregateValueClosureNoU8VectorDomain_2 { print_one: &raw const print_one },
        );
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinterNoU16 {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const TupleCopyableAnyASTNode_2,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        mut element_formatter: FunctionRef_13,
    ) {
        let mut bound = bind_aggregate_value_3::<ASTNode, CopyableAny, CopyableAny>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureNoU16 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        apply_index_print_formatted_aggregate_value_closure_3_6(
            AggregatePrinterPrintFormattedAggregateValueClosureNoU16_2 { print_one: &raw const print_one },
        );
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinterNoFloat32 {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const TupleCopyableAnyElementOfImplCorpusType_2,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        mut element_formatter: FunctionRef_13,
    ) {
        let mut bound = bind_aggregate_value_3::<ElementOfImplCorpusType, CopyableAny, CopyableAny>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureNoFloat32 {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        apply_index_print_formatted_aggregate_value_closure_3_3(
            AggregatePrinterPrintFormattedAggregateValueClosureNoFloat32_2 { print_one: &raw const print_one },
        );
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinterWasmOpcodeElementOfImpl {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_wasm_opcode(
        this: *const Self,
        v: *const tuple_2<ElementOfImplCorpusType, CopyableAny>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        mut element_formatter: FunctionRef_13,
    ) {
        let mut bound = bind_aggregate_value_2::<ElementOfImplCorpusType, CopyableAny>(
            v,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeElementOfImpl {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        apply_index_print_formatted_aggregate_value_closure_2_6(
            AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeElementOfImpl_2 {
                print_one: &raw const print_one,
            },
        );
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

impl AggregatePrinterValType {
    #[inline]
    pub unsafe fn print_formatted_aggregate_value_function_type(
        this: *const Self,
        v: *const tuple_2<
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        >,
        mut out: FormatRawSink,
        mut mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        mut element_formatter: FunctionRef_13,
    ) {
        let mut bound = bind_aggregate_value_2::<
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        >(v, integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData });
        let print_one = AggregatePrinterPrintFormattedAggregateValueClosureValType {
            this_: this,
            bound: &raw mut bound,
            mode: &raw mut mode,
            element_formatter: &raw mut element_formatter,
            out: &raw mut out,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const prefix,
        );
        apply_index_print_formatted_aggregate_value_closure_2_7(
            AggregatePrinterPrintFormattedAggregateValueClosureValType_2 { print_one: &raw const print_one },
        );
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s".as_ptr()),
            &raw const suffix,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintFormattedAggregateValueClosure_3<
    DomainT,
    Inner0,
    Inner1,
    Inner2,
    Inner3,
    T = ElementOfImplCorpusType,
    U = T,
    V = T,
    W = bool,
> {
    pub this_: *const AggregatePrinter_4<DomainT, Inner0, Inner1, Inner2, Inner3>,
    pub bound: *mut tuple_4<*const T, *const U, *const V, *const W>,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut FunctionRef_13,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintFormattedAggregateValueClosure_5<DomainT, Inner0, Inner1, T, U = T> {
    pub this_: *const AggregatePrinter<DomainT, Inner0, Inner1>,
    pub bound: *mut tuple_2<*const T, *const U>,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut FunctionRef_13,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintFormattedAggregateValueClosure_8<DomainT, Inner0, T> {
    pub this_: *const AggregatePrinter_2<DomainT, Inner0>,
    pub bound: *mut tuple<*const T>,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut FunctionRef_13,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintFormattedAggregateValueClosure_6<
    DomainT,
    Inner0,
    Inner1,
    Inner2,
    T = ElementOfImplCorpusType,
    U = CopyableAny,
    V = U,
> {
    pub this_: *const AggregatePrinter_3<DomainT, Inner0, Inner1, Inner2>,
    pub bound: *mut tuple_3<*const T, *const U, *const V>,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut FunctionRef_13,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintFormattedAggregateValueClosureStmtSpecVectorSequenceContainerOfImpl {
    pub this_: *const AggregatePrinter_5,
    pub bound: *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTuple,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut FunctionRef_13,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintFormattedAggregateValueClosureU8ArrayAggregateOfImpl {
    pub this_: *const AggregatePrinterU8ArrayAggregateOfImpl,
    pub bound: *mut TupleElementOfImplCorpusTypeCopyableAnyTuple,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut FunctionRef_13,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl {
    pub this_: *const AggregatePrinterU8InRangeImpl,
    pub bound: *mut tuple_13<*const u8>,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut FunctionRef_13,
    pub out: *mut FormatRawSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintFormattedAggregateValueClosureSimd128ArrayAggregateOfImpl {
    pub this_: *const AggregatePrinterI32ElementOfImplOneOfImpl,
    pub bound: *mut TupleElementOfImplCorpusTypeElementOfImplCorpusType,
    pub mode: *mut PrintMode,
    pub element_formatter: *mut FunctionRef_13,
    pub out: *mut FormatRawSink,
}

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
    AggregatePrinterPrintFormattedAggregateValueClosure_3<
        AggregateOfImpl_3<T, N, Inner0, Inner1, Inner2, Inner3, U>,
        Inner0,
        Inner1,
        Inner2,
        Inner3,
        V,
        W,
        X,
        Y,
    >
{
    #[inline]
    pub unsafe fn call<Z: Copy, T2: Copy, const M: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *const Z: PrintValue_2<T2>,
        *const tuple_4<Inner0, Inner1, Inner2, Inner3>: Get_3<*const Z, M, Inner0, Inner1, Inner2, Inner3>,
        *mut tuple_4<*const V, *const W, *const X, *const Y>: Get_4<*const T2, M>,
    {
        rt::object!(basic_string<i8>, str_out = <basic_string<i8>>::construct());
        <*const Z as PrintValue_2<T2>>::print_value(
            <*const tuple_4<Inner0, Inner1, Inner2, Inner3> as Get_3<*const Z, M, Inner0, Inner1, Inner2, Inner3>>::get(
                (*(*this).this_).inner,
            ),
            *<*mut tuple_4<*const V, *const W, *const X, *const Y> as Get_4<*const T2, M>>::get((*this).bound),
            FormatRawSink::new::<basic_string<i8>>(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<M>(),
            <basic_string<i8>>::to_string_view(str_out),
        );
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl {
    #[inline]
    pub unsafe fn call<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *const tuple_13<InRangeImpl<u8>>: Get_15<N>,
        *mut tuple_13<*const u8>: Get_9<*const u8, N>,
    {
        rt::object!(basic_string<i8>, str_out = <basic_string<i8>>::construct());
        print_value_3::<InRangeImpl<u8>, u8>(
            <*const tuple_13<InRangeImpl<u8>> as Get_15<N>>::get((*(*this).this_).inner),
            *<*mut tuple_13<*const u8> as Get_9<*const u8, N>>::get((*this).bound),
            FormatRawSink::new::<basic_string<i8>>(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<N>(),
            <basic_string<i8>>::to_string_view(str_out),
        );
    }
}

impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure_5<
        AggregateOfImpl<T, N, Inner0, Inner1, U, V>,
        Inner0,
        Inner1,
        U,
        V,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>)
    where
        *const Inner0: PrintValue<U, (), (), (), ()>,
    {
        rt::object!(basic_string<i8>, str_out = <basic_string<i8>>::construct());
        <*const Inner0 as PrintValue<U, (), (), (), ()>>::print_value(
            get_t_0_tuple_2::<Inner0, Inner1>((*(*this).this_).inner),
            get_0_tuple_ref_2::<*const U, *const V>((*this).bound),
            FormatRawSink::new::<basic_string<i8>>(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<0>(),
            <basic_string<i8>>::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self, i: integral_constant<usize>)
    where
        *const Inner1: PrintValue<V, (), (), (), ()>,
    {
        rt::object!(basic_string<i8>, str_out = <basic_string<i8>>::construct());
        <*const Inner1 as PrintValue<V, (), (), (), ()>>::print_value(
            get_t_1_tuple_2::<Inner0, Inner1>((*(*this).this_).inner),
            get_1_tuple_ref_2::<*const U, *const V>((*this).bound),
            FormatRawSink::new::<basic_string<i8>>(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<1>(),
            <basic_string<i8>>::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_3(this: *const Self, i: integral_constant<usize>)
    where
        *const Inner1: PrintValue_2<V>,
    {
        rt::object!(basic_string<i8>, str_out = <basic_string<i8>>::construct());
        <*const Inner1 as PrintValue_2<V>>::print_value(
            get_t_1_tuple_2::<Inner0, Inner1>((*(*this).this_).inner),
            *get_1_tuple_ref_2::<*const U, *const V>((*this).bound),
            FormatRawSink::new::<basic_string<i8>>(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<1>(),
            <basic_string<i8>>::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_4(this: *const Self, i: integral_constant<usize>)
    where
        *const Inner0: PrintValue_2<U>,
    {
        rt::object!(basic_string<i8>, str_out = <basic_string<i8>>::construct());
        <*const Inner0 as PrintValue_2<U>>::print_value(
            get_t_0_tuple_2::<Inner0, Inner1>((*(*this).this_).inner),
            *get_0_tuple_ref_2::<*const U, *const V>((*this).bound),
            FormatRawSink::new::<basic_string<i8>>(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<0>(),
            <basic_string<i8>>::to_string_view(str_out),
        );
    }
}

impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure_6<
        AggregateOfImpl_4<T, N, Inner0, Inner1, Inner2, U, V, W>,
        Inner0,
        Inner1,
        Inner2,
        U,
        V,
        W,
    >
{
    #[inline]
    pub unsafe fn call<X: Copy, Y: Copy, const M: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *const X: PrintValue<Y, (), (), (), ()>,
        *const tuple_3<Inner0, Inner1, Inner2>: Get<*const X, M, Inner0, Inner1, Inner2>,
        *mut tuple_3<*const U, *const V, *const W>: Get_12<*const Y, M>,
    {
        rt::object!(basic_string<i8>, str_out = <basic_string<i8>>::construct());
        <*const X as PrintValue<Y, (), (), (), ()>>::print_value(
            <*const tuple_3<Inner0, Inner1, Inner2> as Get<*const X, M, Inner0, Inner1, Inner2>>::get(
                (*(*this).this_).inner,
            ),
            <*mut tuple_3<*const U, *const V, *const W> as Get_12<*const Y, M>>::get((*this).bound),
            FormatRawSink::new::<basic_string<i8>>(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<M>(),
            <basic_string<i8>>::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_2<X: Copy, Y: Copy, const M: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *const X: PrintValue_2<Y>,
        *const tuple_3<Inner0, Inner1, Inner2>: Get<*const X, M, Inner0, Inner1, Inner2>,
        *mut tuple_3<*const U, *const V, *const W>: Get_12<*const Y, M>,
    {
        rt::object!(basic_string<i8>, str_out = <basic_string<i8>>::construct());
        <*const X as PrintValue_2<Y>>::print_value(
            <*const tuple_3<Inner0, Inner1, Inner2> as Get<*const X, M, Inner0, Inner1, Inner2>>::get(
                (*(*this).this_).inner,
            ),
            *<*mut tuple_3<*const U, *const V, *const W> as Get_12<*const Y, M>>::get((*this).bound),
            FormatRawSink::new::<basic_string<i8>>(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<M>(),
            <basic_string<i8>>::to_string_view(str_out),
        );
    }
}

impl<T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure_3<
        AggregateOfImpl_3<
            T,
            { RequireCustomCorpusType::No as i32 },
            Inner0,
            Inner1,
            Inner2,
            Inner3,
            tuple_4<U, V, W, X>,
        >,
        Inner0,
        Inner1,
        Inner2,
        Inner3,
        U,
        V,
        W,
        X,
    >
{
    #[inline]
    pub unsafe fn call_2<Y: Copy, Z: Copy, const N: usize, T2: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        *const Y: PrintValue<Z, T2, T2, T2, T2>,
        *const tuple_4<Inner0, Inner1, Inner2, Inner3>: Get_3<*const Y, N, Inner0, Inner1, Inner2, Inner3>,
        *mut tuple_4<*const U, *const V, *const W, *const X>: Get_4<*const Z, N>,
    {
        rt::object!(basic_string<i8>, str_out = <basic_string<i8>>::construct());
        <*const Y as PrintValue<Z, T2, T2, T2, T2>>::print_value(
            <*const tuple_4<Inner0, Inner1, Inner2, Inner3> as Get_3<*const Y, N, Inner0, Inner1, Inner2, Inner3>>::get(
                (*(*this).this_).inner,
            ),
            <*mut tuple_4<*const U, *const V, *const W, *const X> as Get_4<*const Z, N>>::get((*this).bound),
            FormatRawSink::new::<basic_string<i8>>(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<N>(),
            <basic_string<i8>>::to_string_view(str_out),
        );
    }
}

impl<T: Copy, const N: i32, Inner0: Copy, U: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure_8<AggregateOfImpl_2<T, N, Inner0, U>, Inner0, U>
{
    #[inline]
    pub unsafe fn call_2(this: *const Self, i: integral_constant<usize>)
    where
        *const Inner0: PrintValue_2<U>,
    {
        rt::object!(basic_string<i8>, str_out = <basic_string<i8>>::construct());
        <*const Inner0 as PrintValue_2<U>>::print_value(
            get_t::<Inner0>((*(*this).this_).inner),
            *get_0::<*const U>((*this).bound),
            FormatRawSink::new::<basic_string<i8>>(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<0>(),
            <basic_string<i8>>::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>)
    where
        *const Inner0: PrintValue<U, (), (), (), ()>,
    {
        rt::object!(basic_string<i8>, str_out = <basic_string<i8>>::construct());
        <*const Inner0 as PrintValue<U, (), (), (), ()>>::print_value(
            get_t::<Inner0>((*(*this).this_).inner),
            get_0::<*const U>((*this).bound),
            FormatRawSink::new::<basic_string<i8>>(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<0>(),
            <basic_string<i8>>::to_string_view(str_out),
        );
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureU8ArrayAggregateOfImpl {
    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy, const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *const T: PrintValue_2<U>,
        *const TupleWasmOpcodeElementOfImplSimd128: Get_8<T, N>,
        *mut TupleElementOfImplCorpusTypeCopyableAnyTuple: Get_10<*const U, N>,
    {
        rt::object!(basic_string<i8>, str_out = <basic_string<i8>>::construct());
        <*const T as PrintValue_2<U>>::print_value(
            <*const TupleWasmOpcodeElementOfImplSimd128 as Get_8<T, N>>::get((*(*this).this_).inner),
            *<*mut TupleElementOfImplCorpusTypeCopyableAnyTuple as Get_10<*const U, N>>::get((*this).bound),
            FormatRawSink::new::<basic_string<i8>>(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<N>(),
            <basic_string<i8>>::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call<T: Copy, const N: usize, U: Copy, V: Copy, W: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        *const TupleWasmOpcodeElementOfImplSimd128: Get_8<T, N>,
        *mut TupleElementOfImplCorpusTypeCopyableAnyTuple: Get_10<*const U, N>,
        T: GetPrinter<V>,
        V: domain::PrintCorpusValue<U, W, W, W, W>,
    {
        rt::object!(basic_string<i8>, str_out = <basic_string<i8>>::construct());
        print_value::<T, U, V, W, W, W, W>(
            <*const TupleWasmOpcodeElementOfImplSimd128 as Get_8<T, N>>::get((*(*this).this_).inner),
            <*mut TupleElementOfImplCorpusTypeCopyableAnyTuple as Get_10<*const U, N>>::get((*this).bound),
            FormatRawSink::new::<basic_string<i8>>(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<N>(),
            <basic_string<i8>>::to_string_view(str_out),
        );
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureSimd128ArrayAggregateOfImpl {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *const T: PrintValue_2<U>,
        *const TupleWasmOpcodeElementOfImplWasmOpcode: Get_6<T, N>,
        *mut TupleElementOfImplCorpusTypeElementOfImplCorpusType: Get_14<*const U, N>,
    {
        rt::object!(basic_string<i8>, str_out = <basic_string<i8>>::construct());
        <*const T as PrintValue_2<U>>::print_value(
            <*const TupleWasmOpcodeElementOfImplWasmOpcode as Get_6<T, N>>::get((*(*this).this_).inner),
            *<*mut TupleElementOfImplCorpusTypeElementOfImplCorpusType as Get_14<*const U, N>>::get((*this).bound),
            FormatRawSink::new::<basic_string<i8>>(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<N>(),
            <basic_string<i8>>::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy, const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *const T: PrintValue<U, (), (), (), ()>,
        *const TupleWasmOpcodeElementOfImplWasmOpcode: Get_6<T, N>,
        *mut TupleElementOfImplCorpusTypeElementOfImplCorpusType: Get_14<*const U, N>,
    {
        rt::object!(basic_string<i8>, str_out = <basic_string<i8>>::construct());
        <*const T as PrintValue<U, (), (), (), ()>>::print_value(
            <*const TupleWasmOpcodeElementOfImplWasmOpcode as Get_6<T, N>>::get((*(*this).this_).inner),
            <*mut TupleElementOfImplCorpusTypeElementOfImplCorpusType as Get_14<*const U, N>>::get((*this).bound),
            FormatRawSink::new::<basic_string<i8>>(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<N>(),
            <basic_string<i8>>::to_string_view(str_out),
        );
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureStmtSpecVectorSequenceContainerOfImpl {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *const T: PrintValue<U, (), (), (), ()>,
        *const TupleDefaultExportKindElementOfImpl: Get_17<T, N>,
        *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTuple: Get_19<*const U, N>,
    {
        rt::object!(basic_string<i8>, str_out = <basic_string<i8>>::construct());
        <*const T as PrintValue<U, (), (), (), ()>>::print_value(
            <*const TupleDefaultExportKindElementOfImpl as Get_17<T, N>>::get((*(*this).this_).inner),
            <*mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTuple as Get_19<*const U, N>>::get((*this).bound),
            FormatRawSink::new::<basic_string<i8>>(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<N>(),
            <basic_string<i8>>::to_string_view(str_out),
        );
    }

    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy, const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *const T: PrintValue_2<U>,
        *const TupleDefaultExportKindElementOfImpl: Get_17<T, N>,
        *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTuple: Get_19<*const U, N>,
    {
        rt::object!(basic_string<i8>, str_out = <basic_string<i8>>::construct());
        <*const T as PrintValue_2<U>>::print_value(
            <*const TupleDefaultExportKindElementOfImpl as Get_17<T, N>>::get((*(*this).this_).inner),
            *<*mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTuple as Get_19<*const U, N>>::get((*this).bound),
            FormatRawSink::new::<basic_string<i8>>(str_out),
            *(*this).mode,
        );
        (*(*this).element_formatter).call_format_raw_sink(
            *(*this).out,
            i.to_usize::<N>(),
            <basic_string<i8>>::to_string_view(str_out),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintFormattedAggregateValueClosure_2<DomainT, Inner0, Inner1, T, U = T> {
    pub print_one: *const AggregatePrinterPrintFormattedAggregateValueClosure_5<DomainT, Inner0, Inner1, T, U>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintFormattedAggregateValueClosure<DomainT, Inner0, T> {
    pub print_one: *const AggregatePrinterPrintFormattedAggregateValueClosure_8<DomainT, Inner0, T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintFormattedAggregateValueClosure_7<
    DomainT,
    Inner0,
    Inner1,
    Inner2,
    Inner3,
    T = ElementOfImplCorpusType,
    U = T,
    V = T,
    W = bool,
> {
    pub print_one: *const AggregatePrinterPrintFormattedAggregateValueClosure_3<
        DomainT,
        Inner0,
        Inner1,
        Inner2,
        Inner3,
        T,
        U,
        V,
        W,
    >,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintFormattedAggregateValueClosure_4<
    DomainT,
    Inner0,
    Inner1,
    Inner2,
    T = ElementOfImplCorpusType,
    U = CopyableAny,
    V = U,
> {
    pub print_one:
        *const AggregatePrinterPrintFormattedAggregateValueClosure_6<DomainT, Inner0, Inner1, Inner2, T, U, V>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintFormattedAggregateValueClosureSimd128ArrayAggregateOfImpl_2 {
    pub print_one: *const AggregatePrinterPrintFormattedAggregateValueClosureSimd128ArrayAggregateOfImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintFormattedAggregateValueClosureU8ArrayAggregateOfImpl_2 {
    pub print_one: *const AggregatePrinterPrintFormattedAggregateValueClosureU8ArrayAggregateOfImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintFormattedAggregateValueClosureStmtSpecVectorSequenceContainerOfImpl_2 {
    pub print_one: *const AggregatePrinterPrintFormattedAggregateValueClosureStmtSpecVectorSequenceContainerOfImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl_2 {
    pub print_one: *const AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl,
}

impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy, W: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure_7<
        AggregateOfImpl_3<T, N, Inner0, Inner1, Inner1, ArbitraryImpl<U>, V>,
        Inner0,
        Inner1,
        Inner1,
        ArbitraryImpl<U>,
        W,
        W,
        W,
        U,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) where
        *const Inner0: PrintValue_2<W>,
        *const Inner1: PrintValue_2<W>,
        *const ArbitraryImpl<U>: PrintValue_2<U>,
    {
        AggregatePrinterPrintFormattedAggregateValueClosure_3::<
            AggregateOfImpl_3<T, N, Inner0, Inner1, Inner1, ArbitraryImpl<U>, V>,
            Inner0,
            Inner1,
            Inner1,
            ArbitraryImpl<U>,
            W,
            W,
            W,
            U,
        >::call::<Inner0, W, 0>((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosure_3::<
            AggregateOfImpl_3<T, N, Inner0, Inner1, Inner1, ArbitraryImpl<U>, V>,
            Inner0,
            Inner1,
            Inner1,
            ArbitraryImpl<U>,
            W,
            W,
            W,
            U,
        >::call::<Inner1, W, 1>((*this).print_one, is_2);
        AggregatePrinterPrintFormattedAggregateValueClosure_3::<
            AggregateOfImpl_3<T, N, Inner0, Inner1, Inner1, ArbitraryImpl<U>, V>,
            Inner0,
            Inner1,
            Inner1,
            ArbitraryImpl<U>,
            W,
            W,
            W,
            U,
        >::call::<Inner1, W, 2>((*this).print_one, is_3);
        AggregatePrinterPrintFormattedAggregateValueClosure_3::<
            AggregateOfImpl_3<T, N, Inner0, Inner1, Inner1, ArbitraryImpl<U>, V>,
            Inner0,
            Inner1,
            Inner1,
            ArbitraryImpl<U>,
            W,
            W,
            W,
            U,
        >::call::<ArbitraryImpl<U>, U, 3>((*this).print_one, is_4);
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
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<0>((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<1>((*this).print_one, is_2);
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<2>((*this).print_one, is_3);
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<3>((*this).print_one, is_4);
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<4>((*this).print_one, is_5);
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<5>((*this).print_one, is_6);
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<6>((*this).print_one, is_7);
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<7>((*this).print_one, is_8);
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<8>((*this).print_one, is_9);
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<9>((*this).print_one, is_10);
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<10>((*this).print_one, is_11);
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<11>((*this).print_one, is_12);
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<12>((*this).print_one, is_13);
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<13>((*this).print_one, is_14);
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<14>((*this).print_one, is_15);
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl::call::<15>((*this).print_one, is_16);
    }
}

impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImpl<T, N, Inner0, Inner1, U, V>,
        Inner0,
        Inner1,
        U,
        V,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>)
    where
        *const Inner0: PrintValue<U, (), (), (), ()>,
        *const Inner1: PrintValue<V, (), (), (), ()>,
    {
        AggregatePrinterPrintFormattedAggregateValueClosure_5::<
            AggregateOfImpl<T, N, Inner0, Inner1, U, V>,
            Inner0,
            Inner1,
            U,
            V,
        >::call((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosure_5::<
            AggregateOfImpl<T, N, Inner0, Inner1, U, V>,
            Inner0,
            Inner1,
            U,
            V,
        >::call_2((*this).print_one, is_2);
    }

    #[inline]
    pub unsafe fn call_usize(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>)
    where
        *const Inner0: PrintValue<U, (), (), (), ()>,
        *const Inner1: PrintValue_2<V>,
    {
        AggregatePrinterPrintFormattedAggregateValueClosure_5::<
            AggregateOfImpl<T, N, Inner0, Inner1, U, V>,
            Inner0,
            Inner1,
            U,
            V,
        >::call((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosure_5::<
            AggregateOfImpl<T, N, Inner0, Inner1, U, V>,
            Inner0,
            Inner1,
            U,
            V,
        >::call_3((*this).print_one, is_2);
    }
}

impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure_4<
        AggregateOfImpl_4<T, N, Inner0, Inner1, Inner2, U, V, W>,
        Inner0,
        Inner1,
        Inner2,
        U,
        V,
        W,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) where
        *const Inner0: PrintValue<U, (), (), (), ()>,
        *const Inner1: PrintValue<V, (), (), (), ()>,
        *const Inner2: PrintValue<W, (), (), (), ()>,
    {
        AggregatePrinterPrintFormattedAggregateValueClosure_6::<
            AggregateOfImpl_4<T, N, Inner0, Inner1, Inner2, U, V, W>,
            Inner0,
            Inner1,
            Inner2,
            U,
            V,
            W,
        >::call::<Inner0, U, 0>((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosure_6::<
            AggregateOfImpl_4<T, N, Inner0, Inner1, Inner2, U, V, W>,
            Inner0,
            Inner1,
            Inner2,
            U,
            V,
            W,
        >::call::<Inner1, V, 1>((*this).print_one, is_2);
        AggregatePrinterPrintFormattedAggregateValueClosure_6::<
            AggregateOfImpl_4<T, N, Inner0, Inner1, Inner2, U, V, W>,
            Inner0,
            Inner1,
            Inner2,
            U,
            V,
            W,
        >::call::<Inner2, W, 2>((*this).print_one, is_3);
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureSimd128Array_2 {
    #[inline]
    pub unsafe fn call_simd128_domain(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosureSimd128Array::call_2::<Domain<Simd128>, CopyableAny, 0, ()>(
            (*this).print_one,
            is,
        );
        AggregatePrinterPrintFormattedAggregateValueClosureSimd128Array::call_2::<Domain<Simd128>, CopyableAny, 1, ()>(
            (*this).print_one,
            is_2,
        );
        AggregatePrinterPrintFormattedAggregateValueClosureSimd128Array::call_2::<Domain<Simd128>, CopyableAny, 2, ()>(
            (*this).print_one,
            is_3,
        );
        AggregatePrinterPrintFormattedAggregateValueClosureSimd128Array::call_2::<Domain<Simd128>, CopyableAny, 3, ()>(
            (*this).print_one,
            is_4,
        );
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureI32Tuple_2 {
    #[inline]
    pub unsafe fn call_i32(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosureI32Tuple::call::<ArbitraryImpl<i32>, i32, 0>(
            (*this).print_one,
            is,
        );
        AggregatePrinterPrintFormattedAggregateValueClosureI32Tuple::call::<ArbitraryImpl<i32>, i32, 1>(
            (*this).print_one,
            is_2,
        );
        AggregatePrinterPrintFormattedAggregateValueClosureI32Tuple::call_2::<
            SequenceContainerOfImplU8,
            VectorWasmType,
            2,
            (),
        >((*this).print_one, is_3);
        AggregatePrinterPrintFormattedAggregateValueClosureI32Tuple::call::<ArbitraryImplBool, bool, 3>(
            (*this).print_one,
            is_4,
        );
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureNoU8VectorSequenceContainerOfImpl_2 {
    #[inline]
    pub unsafe fn call_i32(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosureNoU8VectorSequenceContainerOfImpl::call_2::<
            ArbitraryImpl<i32>,
            i32,
            0,
        >((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosureNoU8VectorSequenceContainerOfImpl::call_2::<
            ArbitraryImpl<i32>,
            i32,
            1,
        >((*this).print_one, is_2);
        AggregatePrinterPrintFormattedAggregateValueClosureNoU8VectorSequenceContainerOfImpl::call::<
            SequenceContainerOfImplU8,
            VectorWasmType,
            2,
        >((*this).print_one, is_3);
    }
}

impl<T: Copy, const N: i32, Inner0: Copy, U: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure<AggregateOfImpl_2<T, N, Inner0, U>, Inner0, U>
{
    #[inline]
    pub unsafe fn call_2(this: *const Self, is: integral_constant<usize>)
    where
        *const Inner0: PrintValue_2<U>,
    {
        AggregatePrinterPrintFormattedAggregateValueClosure_8::<AggregateOfImpl_2<T, N, Inner0, U>, Inner0, U>::call_2(
            (*this).print_one,
            is,
        );
    }

    #[inline]
    pub unsafe fn call(this: *const Self, is: integral_constant<usize>)
    where
        *const Inner0: PrintValue<U, (), (), (), ()>,
    {
        AggregatePrinterPrintFormattedAggregateValueClosure_8::<AggregateOfImpl_2<T, N, Inner0, U>, Inner0, U>::call(
            (*this).print_one,
            is,
        );
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureSimd128ArrayTuple_2 {
    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosureSimd128ArrayTuple::call_2::<
            AggregateOfImplSimd128DomainSimd128Domain,
            TupleCopyableAnyCopyableAnyCopyableAny_2,
            0,
            CopyableAny,
        >((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosureSimd128ArrayTuple::call_2::<
            Domain<FuzzExtMulPairwiseTree>,
            CopyableAny,
            1,
            (),
        >((*this).print_one, is_2);
        AggregatePrinterPrintFormattedAggregateValueClosureSimd128ArrayTuple::call::<InRangeImpl<i32>, i32, 2>(
            (*this).print_one,
            is_3,
        );
        AggregatePrinterPrintFormattedAggregateValueClosureSimd128ArrayTuple::call::<ArbitraryImplBool, bool, 3>(
            (*this).print_one,
            is_4,
        );
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeTupleSimd128_2 {
    #[inline]
    pub unsafe fn call_simd128_array_aggregate_of_impl(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeTupleSimd128::call::<
            ElementOfImplWasmOpcode,
            ElementOfImplCorpusType,
            0,
        >((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeTupleSimd128::call_2::<
            AggregateOfImplSimd128Domain,
            TupleCopyableAnyCopyableAny_2,
            1,
            (),
        >((*this).print_one, is_2);
        AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeTupleSimd128::call::<InRangeImpl<i32>, i32, 2>(
            (*this).print_one,
            is_3,
        );
        AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeTupleSimd128::call::<ArbitraryImplBool, bool, 3>(
            (*this).print_one,
            is_4,
        );
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureNoFloat32_2 {
    #[inline]
    pub unsafe fn call_wasm_opcode(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosureNoFloat32::call_2::<
            ElementOfImplWasmOpcode,
            ElementOfImplCorpusType,
            0,
        >((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosureNoFloat32::call::<Domain<Float32>, CopyableAny, 1>(
            (*this).print_one,
            is_2,
        );
        AggregatePrinterPrintFormattedAggregateValueClosureNoFloat32::call::<Domain<Float32>, CopyableAny, 2>(
            (*this).print_one,
            is_3,
        );
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeElementOfImpl_2 {
    #[inline]
    pub unsafe fn call_wasm_opcode(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>) {
        AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeElementOfImpl::call_4((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeElementOfImpl::call_2((*this).print_one, is_2);
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeTupleWasmOpcode_2 {
    #[inline]
    pub unsafe fn call_wasm_opcode(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeTupleWasmOpcode::call::<
            ElementOfImplWasmOpcode,
            ElementOfImplCorpusType,
            0,
        >((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeTupleWasmOpcode::call::<
            ElementOfImplWasmOpcode,
            ElementOfImplCorpusType,
            1,
        >((*this).print_one, is_2);
        AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeTupleWasmOpcode::call_2::<
            Domain<Simd128>,
            CopyableAny,
            2,
            (),
        >((*this).print_one, is_3);
        AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeTupleWasmOpcode::call_2::<
            FilterImpl<VectorFuzzBinopOpAllocator>,
            CopyableAny,
            3,
            (),
        >((*this).print_one, is_4);
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureU8ArrayAggregateOfImpl_2 {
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
        AggregatePrinterPrintFormattedAggregateValueClosureU8ArrayAggregateOfImpl::call_2::<
            ElementOfImplWasmOpcode,
            ElementOfImplCorpusType,
            0,
        >((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosureU8ArrayAggregateOfImpl::call_2::<
            ElementOfImplWasmOpcode,
            ElementOfImplCorpusType,
            1,
        >((*this).print_one, is_2);
        AggregatePrinterPrintFormattedAggregateValueClosureU8ArrayAggregateOfImpl::call_2::<
            ElementOfImplWasmOpcode,
            ElementOfImplCorpusType,
            2,
        >((*this).print_one, is_3);
        AggregatePrinterPrintFormattedAggregateValueClosureU8ArrayAggregateOfImpl::call::<
            AggregateOfImplSimd128DomainSimd128Domain,
            3,
            TupleCopyableAnyCopyableAnyCopyableAny_2,
            AggregatePrinterSimd128Array,
            CopyableAny,
        >((*this).print_one, is_4);
        AggregatePrinterPrintFormattedAggregateValueClosureU8ArrayAggregateOfImpl::call::<
            AggregateOfImplU8InRangeImpl,
            4,
            array<u8, 16>,
            AggregatePrinterU8InRangeImpl,
            (),
        >((*this).print_one, is_5);
        AggregatePrinterPrintFormattedAggregateValueClosureU8ArrayAggregateOfImpl::call::<
            AggregateOfImplU8InRangeImpl,
            5,
            array<u8, 16>,
            AggregatePrinterU8InRangeImpl,
            (),
        >((*this).print_one, is_6);
        AggregatePrinterPrintFormattedAggregateValueClosureU8ArrayAggregateOfImpl::call::<
            AggregateOfImplU8InRangeImpl,
            6,
            array<u8, 16>,
            AggregatePrinterU8InRangeImpl,
            (),
        >((*this).print_one, is_7);
        AggregatePrinterPrintFormattedAggregateValueClosureU8ArrayAggregateOfImpl::call::<
            AggregateOfImplU8InRangeImpl,
            7,
            array<u8, 16>,
            AggregatePrinterU8InRangeImpl,
            (),
        >((*this).print_one, is_8);
        AggregatePrinterPrintFormattedAggregateValueClosureU8ArrayAggregateOfImpl::call::<
            AggregateOfImplU8InRangeImpl,
            8,
            array<u8, 16>,
            AggregatePrinterU8InRangeImpl,
            (),
        >((*this).print_one, is_9);
        AggregatePrinterPrintFormattedAggregateValueClosureU8ArrayAggregateOfImpl::call::<
            AggregateOfImplU8InRangeImpl,
            9,
            array<u8, 16>,
            AggregatePrinterU8InRangeImpl,
            (),
        >((*this).print_one, is_10);
        AggregatePrinterPrintFormattedAggregateValueClosureU8ArrayAggregateOfImpl::call_2::<InRangeImpl<i32>, i32, 10>(
            (*this).print_one,
            is_11,
        );
        AggregatePrinterPrintFormattedAggregateValueClosureU8ArrayAggregateOfImpl::call_2::<ArbitraryImplBool, bool, 11>(
            (*this).print_one,
            is_12,
        );
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureSimd128ArrayAggregateOfImpl_2 {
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
        AggregatePrinterPrintFormattedAggregateValueClosureSimd128ArrayAggregateOfImpl::call::<
            ElementOfImplWasmOpcode,
            ElementOfImplCorpusType,
            0,
        >((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosureSimd128ArrayAggregateOfImpl::call::<
            ElementOfImplWasmOpcode,
            ElementOfImplCorpusType,
            1,
        >((*this).print_one, is_2);
        AggregatePrinterPrintFormattedAggregateValueClosureSimd128ArrayAggregateOfImpl::call::<
            ElementOfImplWasmOpcode,
            ElementOfImplCorpusType,
            2,
        >((*this).print_one, is_3);
        AggregatePrinterPrintFormattedAggregateValueClosureSimd128ArrayAggregateOfImpl::call::<
            ElementOfImplWasmOpcode,
            ElementOfImplCorpusType,
            3,
        >((*this).print_one, is_4);
        AggregatePrinterPrintFormattedAggregateValueClosureSimd128ArrayAggregateOfImpl::call_2::<
            AggregateOfImplSimd128DomainSimd128,
            tuple_2<CopyableAny, CopyableAny>,
            4,
        >((*this).print_one, is_5);
        AggregatePrinterPrintFormattedAggregateValueClosureSimd128ArrayAggregateOfImpl::call_2::<
            OneOfImplI32,
            VariantI32,
            5,
        >((*this).print_one, is_6);
        AggregatePrinterPrintFormattedAggregateValueClosureSimd128ArrayAggregateOfImpl::call::<InRangeImpl<u8>, u8, 6>(
            (*this).print_one,
            is_7,
        );
        AggregatePrinterPrintFormattedAggregateValueClosureSimd128ArrayAggregateOfImpl::call::<InRangeImpl<i32>, i32, 7>(
            (*this).print_one,
            is_8,
        );
        AggregatePrinterPrintFormattedAggregateValueClosureSimd128ArrayAggregateOfImpl::call::<
            ArbitraryImplBool,
            bool,
            8,
        >((*this).print_one, is_9);
    }
}

impl<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
        Inner0,
        Inner1,
        U,
        V,
    >
{
    #[inline]
    pub unsafe fn call_usize_2(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>)
    where
        *const Inner0: PrintValue_2<U>,
        *const Inner1: PrintValue_2<V>,
    {
        AggregatePrinterPrintFormattedAggregateValueClosure_5::<
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
            Inner0,
            Inner1,
            U,
            V,
        >::call_4((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosure_5::<
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
            Inner0,
            Inner1,
            U,
            V,
        >::call_3((*this).print_one, is_2);
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureStmtSpecVectorSequenceContainerOfImpl_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
        is_5: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosureStmtSpecVectorSequenceContainerOfImpl::call::<
            SequenceContainerOfImplEdgeSpec,
            ListU8TupleAllocator,
            0,
        >((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosureStmtSpecVectorSequenceContainerOfImpl::call_2::<
            ElementOfImpl<DefaultExportKind>,
            ElementOfImplCorpusType,
            1,
        >((*this).print_one, is_2);
        AggregatePrinterPrintFormattedAggregateValueClosureStmtSpecVectorSequenceContainerOfImpl::call_2::<
            InRangeImpl<u8>,
            u8,
            2,
        >((*this).print_one, is_3);
        AggregatePrinterPrintFormattedAggregateValueClosureStmtSpecVectorSequenceContainerOfImpl::call::<
            AggregateOfImplThenSettleKind,
            TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
            3,
        >((*this).print_one, is_4);
        AggregatePrinterPrintFormattedAggregateValueClosureStmtSpecVectorSequenceContainerOfImpl::call::<
            SequenceContainerOfImplStmtSpec,
            ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
            4,
        >((*this).print_one, is_5);
    }
}

impl AggregatePrinterPrintFormattedAggregateValueClosureYesThenExportSpec_2 {
    #[inline]
    pub unsafe fn call_then_export_spec(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosureYesThenExportSpec::call_2::<
            ElementOfImpl<ThenSettleKind>,
            ElementOfImplCorpusType,
            0,
        >((*this).print_one, is);
        AggregatePrinterPrintFormattedAggregateValueClosureYesThenExportSpec::call_2::<
            ElementOfImpl<OpKind>,
            ElementOfImplCorpusType,
            1,
        >((*this).print_one, is_2);
        AggregatePrinterPrintFormattedAggregateValueClosureYesThenExportSpec::call_2::<ArbitraryImpl<u8>, u8, 2>(
            (*this).print_one,
            is_3,
        );
    }
}

impl<U: Copy, T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    domain::PrintCorpusValue<U, V, W, X, Y>
    for AggregatePrinter_4<
        AggregateOfImpl_3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
        Inner0,
        Inner1,
        Inner2,
        Inner3,
    >
where
    *const U: BindAggregate<tuple_4<*const V, *const W, *const X, *const Y>>,
    AggregatePrinterPrintFormattedAggregateValueClosure_7<
        AggregateOfImpl_3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
        Inner0,
        Inner1,
        Inner2,
        Inner3,
        V,
        W,
        X,
        Y,
    >: Call_4<
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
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
    FunctionRef_13: function_ref::New<
            *mut AggregatePrinterPrintCorpusValueClosureNo<
                AggregateOfImpl_3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
                Inner0,
                Inner1,
                Inner2,
                Inner3,
            >,
            AggregatePrinterPrintCorpusValueClosureNo<
                AggregateOfImpl_3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
                Inner0,
                Inner1,
                Inner2,
                Inner3,
            >,
        >,
{
    #[inline(always)]
    unsafe fn print_corpus_value(this: *const Self, v: *const U, out: FormatRawSink, mode: PrintMode) {
        AggregatePrinter_4::<
            AggregateOfImpl_3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
            Inner0,
            Inner1,
            Inner2,
            Inner3,
        >::print_corpus_value::<V, W, X, Y>(this, v, out, mode)
    }
}

impl domain::PrintCorpusValue<array<u8, 16>, (), (), (), ()> for AggregatePrinterU8InRangeImpl {
    #[inline(always)]
    unsafe fn print_corpus_value(this: *const Self, v: *const array<u8, 16>, out: FormatRawSink, mode: PrintMode) {
        AggregatePrinterU8InRangeImpl::print_corpus_value(this, v, out, mode)
    }
}

impl<U: Copy, V: Copy, T: Copy, const N: i32, Inner0: Copy, Inner1: Copy>
    domain::PrintCorpusValue<tuple_2<U, V>, (), (), (), ()>
    for AggregatePrinter<AggregateOfImpl<T, N, Inner0, Inner1, U, V>, Inner0, Inner1>
where
    Self: PrintFormattedAggregateValue<tuple_2<U, V>, (), (), (), ()>,
    FunctionRef_13: function_ref::New<
            *mut AggregatePrinterPrintCorpusValueClosure<AggregateOfImpl<T, N, Inner0, Inner1, U, V>, Inner0, Inner1>,
            AggregatePrinterPrintCorpusValueClosure<AggregateOfImpl<T, N, Inner0, Inner1, U, V>, Inner0, Inner1>,
        >,
{
    #[inline(always)]
    unsafe fn print_corpus_value(this: *const Self, v: *const tuple_2<U, V>, out: FormatRawSink, mode: PrintMode) {
        AggregatePrinter::<AggregateOfImpl<T, N, Inner0, Inner1, U, V>, Inner0, Inner1>::print_corpus_value(
            this, v, out, mode,
        )
    }
}

impl<U: Copy, V: Copy, W: Copy, T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy>
    domain::PrintCorpusValue<tuple_3<U, V, W>, (), (), (), ()>
    for AggregatePrinter_3<
        AggregateOfImpl_4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
        Inner0,
        Inner1,
        Inner2,
    >
where
    Self: PrintFormattedAggregateValue<tuple_3<U, V, W>, (), (), (), ()>,
    FunctionRef_13: function_ref::New<
            *mut AggregatePrinterPrintCorpusValueClosureNo_2<
                AggregateOfImpl_4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
                Inner0,
                Inner1,
                Inner2,
            >,
            AggregatePrinterPrintCorpusValueClosureNo_2<
                AggregateOfImpl_4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
                Inner0,
                Inner1,
                Inner2,
            >,
        >,
{
    #[inline(always)]
    unsafe fn print_corpus_value(this: *const Self, v: *const tuple_3<U, V, W>, out: FormatRawSink, mode: PrintMode) {
        AggregatePrinter_3::<
            AggregateOfImpl_4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
            Inner0,
            Inner1,
            Inner2,
        >::print_corpus_value(this, v, out, mode)
    }
}

impl<U: Copy, T: Copy, const N: i32, Inner0: Copy> domain::PrintCorpusValue<tuple<U>, (), (), (), ()>
    for AggregatePrinter_2<AggregateOfImpl_2<T, N, Inner0, U>, Inner0>
where
    Self: PrintFormattedAggregateValue<tuple<U>, (), (), (), ()>,
    FunctionRef_13: function_ref::New<
            *mut AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl_2<T, N, Inner0, U>, Inner0>,
            AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl_2<T, N, Inner0, U>, Inner0>,
        >,
{
    #[inline(always)]
    unsafe fn print_corpus_value(this: *const Self, v: *const tuple<U>, out: FormatRawSink, mode: PrintMode) {
        AggregatePrinter_2::<AggregateOfImpl_2<T, N, Inner0, U>, Inner0>::print_corpus_value(this, v, out, mode)
    }
}

impl domain::PrintCorpusValue<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny, (), (), (), ()>
    for AggregatePrinterU8ArrayAggregateOfImpl
{
    #[inline(always)]
    unsafe fn print_corpus_value(
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        AggregatePrinterU8ArrayAggregateOfImpl::print_corpus_value(this, v, out, mode)
    }
}

impl domain::PrintCorpusValue<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny, (), (), (), ()>
    for AggregatePrinterI32ElementOfImplOneOfImpl
{
    #[inline(always)]
    unsafe fn print_corpus_value(
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        AggregatePrinterI32ElementOfImplOneOfImpl::print_corpus_value(this, v, out, mode)
    }
}

impl domain::PrintCorpusValue<TupleElementOfImplCorpusTypeListU8, (), (), (), ()>
    for AggregatePrinterYesModuleGraphSpec
{
    #[inline(always)]
    unsafe fn print_corpus_value(
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeListU8,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        AggregatePrinterYesModuleGraphSpec::print_corpus_value_module_graph_spec(this, v, out, mode)
    }
}

impl domain::PrintCorpusValue<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8, (), (), (), ()>
    for AggregatePrinter_5
{
    #[inline(always)]
    unsafe fn print_corpus_value(
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        AggregatePrinter_5::print_corpus_value(this, v, out, mode)
    }
}

impl domain::PrintCorpusValue<TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2, (), (), (), ()>
    for AggregatePrinterStmtSpec
{
    #[inline(always)]
    unsafe fn print_corpus_value(
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        AggregatePrinterStmtSpec::print_corpus_value_stmt_spec(this, v, out, mode)
    }
}

impl domain::PrintCorpusValue<TupleElementOfImplCorpusTypeElementOfImplCorpusType_3, (), (), (), ()>
    for AggregatePrinterYesThenExportSpec
{
    #[inline(always)]
    unsafe fn print_corpus_value(
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        AggregatePrinterYesThenExportSpec::print_corpus_value_then_export_spec(this, v, out, mode)
    }
}

pub type AggregatePrinterPrintCorpusValueClosureYes =
    AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplValueType, ElementOfImpl<ValueType>>;

pub type AggregatePrinterPrintCorpusValueClosureSimd128DomainSimd128Domain = AggregatePrinterPrintCorpusValueClosureNo<
    AggregateOfImplSimd128DomainSimd128Domain,
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
>;

pub type AggregatePrinterPrintCorpusValueClosureI32SetTuple = AggregatePrinterPrintCorpusValueClosure<
    AggregateOfImplI32SetAssociativeContainerOfImpl,
    AssociativeContainerOfImplI32,
    AssociativeContainerOfImplI32,
>;

pub type AggregatePrinterPrintCorpusValueClosureSimd128Array =
    AggregatePrinterPrintCorpusValueClosure<AggregateOfImplSimd128DomainSimd128, Domain<Simd128>, Domain<Simd128>>;

pub type AggregatePrinterPrintCorpusValueClosureI32VectorTuple = AggregatePrinterPrintCorpusValueClosure<
    AggregateOfImplI32VectorSequenceContainerOfImpl,
    SequenceContainerOfImplI32,
    InRangeImpl<i32>,
>;

pub type AggregatePrinterPrintCorpusValueClosureI32InRangeImplSimd128 = AggregatePrinterPrintCorpusValueClosureNo<
    AggregateOfImplSimd128ArrayAggregateOfImpl,
    AggregateOfImplSimd128DomainSimd128Domain,
    Domain<FuzzExtMulPairwiseTree>,
    InRangeImpl<i32>,
    ArbitraryImplBool,
>;

pub type AggregatePrinterPrintCorpusValueClosureSimd128DomainSimd128Array = AggregatePrinterPrintCorpusValueClosureNo_2<
    AggregateOfImplSimd128Domain,
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
>;

pub type AggregatePrinterPrintCorpusValueClosureSimd128DomainFuzzBinopOp = AggregatePrinterPrintCorpusValueClosureNo<
    AggregateOfImplWasmOpcodeFuzzBinopOp,
    ElementOfImplWasmOpcode,
    ElementOfImplWasmOpcode,
    Domain<Simd128>,
    FilterImpl<VectorFuzzBinopOpAllocator>,
>;

pub type AggregatePrinterPrintCorpusValueClosureU8VectorSequenceContainerOfImplI32 =
    AggregatePrinterPrintCorpusValueClosureNo_2<
        AggregateOfImplI32ArbitraryImpl,
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        SequenceContainerOfImplU8,
    >;

pub type AggregatePrinterPrintCorpusValueClosureU8VectorDomain = AggregatePrinterPrintCorpusValueClosureNo_2<
    AggregateOfImplPatternNodeU8,
    InGrammarImpl,
    Domain<FlagsPropertyHandlerFlags>,
    Domain<VectorWasmType>,
>;

pub type AggregatePrinterPrintCorpusValueClosureU16 = AggregatePrinterPrintCorpusValueClosureNo_2<
    AggregateOfImplPatternNodeU16,
    InGrammarImpl,
    Domain<FlagsPropertyHandlerFlags>,
    Domain<VectorU16Allocator>,
>;

pub type AggregatePrinterPrintCorpusValueClosureStringPair = AggregatePrinterPrintCorpusValueClosure<
    AggregateOfImplStringArbitraryImplStringPair,
    ArbitraryImplString,
    Domain<Value>,
>;

pub type AggregatePrinterPrintCorpusValueClosureFloat32 = AggregatePrinterPrintCorpusValueClosureNo_2<
    AggregateOfImplWasmOpcode,
    ElementOfImplWasmOpcode,
    Domain<Float32>,
    Domain<Float32>,
>;

pub type AggregatePrinterPrintCorpusValueClosureI32InRangeImplWasmOpcode = AggregatePrinterPrintCorpusValueClosureNo<
    AggregateOfImplWasmOpcodeBool,
    ElementOfImplWasmOpcode,
    AggregateOfImplSimd128Domain,
    InRangeImpl<i32>,
    ArbitraryImplBool,
>;

pub type AggregatePrinterPrintCorpusValueClosureNo_3 =
    AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImplI32InRangeImpl, InRangeImpl<i32>>;

pub type AggregatePrinterPrintCorpusValueClosureU8VectorSequenceContainerOfImplBool =
    AggregatePrinterPrintCorpusValueClosureNo<
        AggregateOfImplI32ArbitraryImplBool,
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        SequenceContainerOfImplU8,
        ArbitraryImplBool,
    >;

pub type AggregatePrinterPrintCorpusValueClosureStringTuple = AggregatePrinterPrintCorpusValueClosure<
    AggregateOfImplStringSequenceContainerOfImpl,
    SequenceContainerOfImplI8InRangeImpl,
    SequenceContainerOfImplI8InRangeImpl,
>;

pub type AggregatePrinterPrintCorpusValueClosureFunctionType = AggregatePrinterPrintCorpusValueClosure<
    AggregateOfImplValType,
    SequenceContainerOfImplConstructorOfClosureValType,
    SequenceContainerOfImplConstructorOfClosureValType,
>;

pub type AggregatePrinterPrintCorpusValueClosureI32ArbitraryImpl = AggregatePrinterPrintCorpusValueClosureNo<
    AggregateOfImplI32ArbitraryImplI32,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
>;

pub type AggregatePrinterPrintCorpusValueClosureRecursionGroup = AggregatePrinterPrintCorpusValueClosure<
    AggregateOfImplSubType,
    SequenceContainerOfImplConstructorOfClosureSubType,
    ElementOfImpl<bool, VectorBoolAllocator>,
>;

pub type AggregatePrinterPrintCorpusValueClosureFieldType = AggregatePrinterPrintCorpusValueClosure<
    AggregateOfImplConstructorOfClosure,
    OneOfImplConstructorOfClosure,
    ArbitraryImplBool,
>;

pub type AggregatePrinterPrintCorpusValueClosureWasmOpcodeTuple = AggregatePrinterPrintCorpusValueClosure<
    AggregateOfImplWasmOpcodeWasmOpcode,
    ElementOfImplWasmOpcode,
    Domain<Float32>,
>;

impl<T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, U: Copy>
    builtins_collections_gen::Call<FormatRawSink, usize, basic_string_view<i8, CharTraitsI8>>
    for AggregatePrinterPrintCorpusValueClosureNo<
        AggregateOfImpl_3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
        Inner0,
        Inner1,
        Inner2,
        Inner3,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: basic_string_view<i8, CharTraitsI8>) {
        AggregatePrinterPrintCorpusValueClosureNo::<
            AggregateOfImpl_3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
            Inner0,
            Inner1,
            Inner2,
            Inner3,
        >::call(this, out, idx, element)
    }
}

impl builtins_collections_gen::Call<FormatRawSink, usize, basic_string_view<i8, CharTraitsI8>>
    for AggregatePrinterPrintCorpusValueClosureU8InRangeImpl
{
    #[inline(always)]
    unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: basic_string_view<i8, CharTraitsI8>) {
        AggregatePrinterPrintCorpusValueClosureU8InRangeImpl::call(this, out, idx, element)
    }
}

impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    builtins_collections_gen::Call<FormatRawSink, usize, basic_string_view<i8, CharTraitsI8>>
    for AggregatePrinterPrintCorpusValueClosure<AggregateOfImpl<T, N, Inner0, Inner1, U, V>, Inner0, Inner1>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: basic_string_view<i8, CharTraitsI8>) {
        AggregatePrinterPrintCorpusValueClosure::<AggregateOfImpl<T, N, Inner0, Inner1, U, V>, Inner0, Inner1>::call(
            this, out, idx, element,
        )
    }
}

impl<T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy>
    builtins_collections_gen::Call<FormatRawSink, usize, basic_string_view<i8, CharTraitsI8>>
    for AggregatePrinterPrintCorpusValueClosureNo_2<
        AggregateOfImpl_4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
        Inner0,
        Inner1,
        Inner2,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: basic_string_view<i8, CharTraitsI8>) {
        AggregatePrinterPrintCorpusValueClosureNo_2::<
            AggregateOfImpl_4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
            Inner0,
            Inner1,
            Inner2,
        >::call(this, out, idx, element)
    }
}

impl<T: Copy, const N: i32, Inner0: Copy, U: Copy>
    builtins_collections_gen::Call<FormatRawSink, usize, basic_string_view<i8, CharTraitsI8>>
    for AggregatePrinterPrintCorpusValueClosure_2<AggregateOfImpl_2<T, N, Inner0, U>, Inner0>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: basic_string_view<i8, CharTraitsI8>) {
        AggregatePrinterPrintCorpusValueClosure_2::<AggregateOfImpl_2<T, N, Inner0, U>, Inner0>::call(
            this, out, idx, element,
        )
    }
}

impl builtins_collections_gen::Call<FormatRawSink, usize, basic_string_view<i8, CharTraitsI8>>
    for AggregatePrinterPrintCorpusValueClosureWasmOpcodeElementOfImplSimd128
{
    #[inline(always)]
    unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: basic_string_view<i8, CharTraitsI8>) {
        AggregatePrinterPrintCorpusValueClosureWasmOpcodeElementOfImplSimd128::call(this, out, idx, element)
    }
}

impl builtins_collections_gen::Call<FormatRawSink, usize, basic_string_view<i8, CharTraitsI8>>
    for AggregatePrinterPrintCorpusValueClosureWasmOpcodeElementOfImplWasmOpcode
{
    #[inline(always)]
    unsafe fn call(this: *const Self, out: FormatRawSink, idx: usize, element: basic_string_view<i8, CharTraitsI8>) {
        AggregatePrinterPrintCorpusValueClosureWasmOpcodeElementOfImplWasmOpcode::call(this, out, idx, element)
    }
}

impl<
    U: Copy,
    T: Copy,
    const N: i32,
    Inner0: Copy,
    Inner1: Copy,
    Inner2: Copy,
    Inner3: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
> PrintFormattedAggregateValue<U, V, W, X, Y>
    for AggregatePrinter_4<AggregateOfImpl_3<T, N, Inner0, Inner1, Inner2, Inner3, U>, Inner0, Inner1, Inner2, Inner3>
where
    *const U: BindAggregate<tuple_4<*const V, *const W, *const X, *const Y>>,
    AggregatePrinterPrintFormattedAggregateValueClosure_7<
        AggregateOfImpl_3<T, N, Inner0, Inner1, Inner2, Inner3, U>,
        Inner0,
        Inner1,
        Inner2,
        Inner3,
        V,
        W,
        X,
        Y,
    >: Call_4<
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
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
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const U,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinter_4::<AggregateOfImpl_3<T, N, Inner0, Inner1, Inner2, Inner3, U>, Inner0, Inner1, Inner2, Inner3>::print_formatted_aggregate_value::<V, W, X, Y>(this, v, out, mode, prefix, suffix, element_formatter)
    }
}

impl PrintFormattedAggregateValue<array<u8, 16>, (), (), (), ()> for AggregatePrinterU8InRangeImpl {
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const array<u8, 16>,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinterU8InRangeImpl::print_formatted_aggregate_value(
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

impl PrintFormattedAggregateValue<tuple_2<CopyableAny, CopyableAny>, (), (), (), ()> for AggregatePrinterSimd128Domain {
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const tuple_2<CopyableAny, CopyableAny>,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinterSimd128Domain::print_formatted_aggregate_value_simd128(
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

impl PrintFormattedAggregateValue<TupleCopyableAnyCopyableAny_2, (), (), (), ()> for AggregatePrinterNoSimd128 {
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const TupleCopyableAnyCopyableAny_2,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinterNoSimd128::print_formatted_aggregate_value(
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

impl PrintFormattedAggregateValue<TupleCopyableAnyStringBasicString, (), (), (), ()>
    for AggregatePrinterStringArbitraryImpl
{
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const TupleCopyableAnyStringBasicString,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinterStringArbitraryImpl::print_formatted_aggregate_value_string_pair_aggregate_of_impl(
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

impl PrintFormattedAggregateValue<TupleI32U8U8Allocator, (), (), (), ()>
    for AggregatePrinterNoU8VectorSequenceContainerOfImpl
{
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const TupleI32U8U8Allocator,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinterNoU8VectorSequenceContainerOfImpl::print_formatted_aggregate_value(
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

impl PrintFormattedAggregateValue<tuple<i32>, (), (), (), ()> for AggregatePrinterI32 {
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const tuple<i32>,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinterI32::print_formatted_aggregate_value_2(this, v, out, mode, prefix, suffix, element_formatter)
    }
}

impl PrintFormattedAggregateValue<tuple<usize>, (), (), (), ()> for AggregatePrinterValueType {
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const tuple<usize>,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinterValueType::print_formatted_aggregate_value_2(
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

impl PrintFormattedAggregateValue<tuple_2<ListI32Allocator, ListI32Allocator>, (), (), (), ()>
    for AggregatePrinterI32SetAssociativeContainerOfImpl
{
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const tuple_2<ListI32Allocator, ListI32Allocator>,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinterI32SetAssociativeContainerOfImpl::print_formatted_aggregate_value_i32(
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

impl PrintFormattedAggregateValue<TupleStringBasicStringString, (), (), (), ()>
    for AggregatePrinterStringSequenceContainerOfImpl
{
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const TupleStringBasicStringString,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinterStringSequenceContainerOfImpl::print_formatted_aggregate_value_string_tuple_aggregate_of_impl(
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

impl PrintFormattedAggregateValue<TupleCopyableAnyASTNode_2, (), (), (), ()> for AggregatePrinterNoU8VectorDomain {
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const TupleCopyableAnyASTNode_2,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinterNoU8VectorDomain::print_formatted_aggregate_value(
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

impl PrintFormattedAggregateValue<TupleCopyableAnyASTNode_2, (), (), (), ()> for AggregatePrinterNoU16 {
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const TupleCopyableAnyASTNode_2,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinterNoU16::print_formatted_aggregate_value(this, v, out, mode, prefix, suffix, element_formatter)
    }
}

impl PrintFormattedAggregateValue<tuple<basic_string<i8>>, (), (), (), ()>
    for AggregatePrinter_2<AggregateOfImplStringArbitraryImplStringTuple, ArbitraryImplString>
{
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const tuple<basic_string<i8>>,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinter_2::<AggregateOfImplStringArbitraryImplStringTuple, ArbitraryImplString>::print_formatted_aggregate_value(this, v, out, mode, prefix, suffix, element_formatter)
    }
}

impl PrintFormattedAggregateValue<tuple<tuple<CopyableAny>>, (), (), (), ()>
    for AggregatePrinter_2<AggregateOfImplFn, MapImplValue>
{
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const tuple<tuple<CopyableAny>>,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinter_2::<AggregateOfImplFn, MapImplValue>::print_formatted_aggregate_value(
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

impl<T: Copy, U: Copy, const N: i32, V: Copy, W: Copy> PrintFormattedAggregateValue<tuple<T>, (), (), (), ()>
    for AggregatePrinter_2<
        AggregateOfImpl_2<U, N, SequenceContainerOfImpl<vector<V, allocator<V>>, W, T>, T>,
        SequenceContainerOfImpl<vector<V, allocator<V>>, W, T>,
    >
where
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImpl_2<U, N, SequenceContainerOfImpl<vector<V, allocator<V>>, W, T>, T>,
        SequenceContainerOfImpl<vector<V, allocator<V>>, W, T>,
        T,
    >: ApplyIndex_8,
{
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const tuple<T>,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinter_2::<
            AggregateOfImpl_2<U, N, SequenceContainerOfImpl<vector<V, allocator<V>>, W, T>, T>,
            SequenceContainerOfImpl<vector<V, allocator<V>>, W, T>,
        >::print_formatted_aggregate_value(this, v, out, mode, prefix, suffix, element_formatter)
    }
}

impl PrintFormattedAggregateValue<tuple<TupleElementOfImplCorpusTypeListU8>, (), (), (), ()>
    for AggregatePrinter_2<AggregateOfImplModuleGraphSpec, AggregateOfImplSourceModuleSpec>
{
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const tuple<TupleElementOfImplCorpusTypeListU8>,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinter_2::<AggregateOfImplModuleGraphSpec, AggregateOfImplSourceModuleSpec>::print_formatted_aggregate_value(this, v, out, mode, prefix, suffix, element_formatter)
    }
}

impl
    PrintFormattedAggregateValue<
        TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
        (),
        (),
        (),
        (),
    > for AggregatePrinter_2<AggregateOfImplFieldTypeAggregateOfImpl, AggregateOfImplConstructorOfClosure>
{
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinter_2::<AggregateOfImplFieldTypeAggregateOfImpl, AggregateOfImplConstructorOfClosure>::print_formatted_aggregate_value(this, v, out, mode, prefix, suffix, element_formatter)
    }
}

impl PrintFormattedAggregateValue<tuple_2<VectorI32Allocator, i32>, (), (), (), ()>
    for AggregatePrinterI32VectorSequenceContainerOfImpl
{
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const tuple_2<VectorI32Allocator, i32>,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinterI32VectorSequenceContainerOfImpl::print_formatted_aggregate_value(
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

impl PrintFormattedAggregateValue<tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>, (), (), (), ()>
    for AggregatePrinterConstructorOfClosure
{
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinterConstructorOfClosure::print_formatted_aggregate_value(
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

impl PrintFormattedAggregateValue<tuple_2<ListVariant, ElementOfImplCorpusType>, (), (), (), ()>
    for AggregatePrinterSubType
{
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const tuple_2<ListVariant, ElementOfImplCorpusType>,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinterSubType::print_formatted_aggregate_value(this, v, out, mode, prefix, suffix, element_formatter)
    }
}

impl PrintFormattedAggregateValue<TupleCopyableAnyElementOfImplCorpusType_2, (), (), (), ()>
    for AggregatePrinterNoFloat32
{
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const TupleCopyableAnyElementOfImplCorpusType_2,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinterNoFloat32::print_formatted_aggregate_value(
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

impl PrintFormattedAggregateValue<tuple_2<ElementOfImplCorpusType, CopyableAny>, (), (), (), ()>
    for AggregatePrinterWasmOpcodeElementOfImpl
{
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const tuple_2<ElementOfImplCorpusType, CopyableAny>,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinterWasmOpcodeElementOfImpl::print_formatted_aggregate_value_wasm_opcode(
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

impl PrintFormattedAggregateValue<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny, (), (), (), ()>
    for AggregatePrinterU8ArrayAggregateOfImpl
{
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinterU8ArrayAggregateOfImpl::print_formatted_aggregate_value(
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

impl PrintFormattedAggregateValue<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny, (), (), (), ()>
    for AggregatePrinterI32ElementOfImplOneOfImpl
{
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinterI32ElementOfImplOneOfImpl::print_formatted_aggregate_value(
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

impl PrintFormattedAggregateValue<tuple_2<ElementOfImplCorpusType, u8>, (), (), (), ()>
    for AggregatePrinterDriverActionKind
{
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const tuple_2<ElementOfImplCorpusType, u8>,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinterDriverActionKind::print_formatted_aggregate_value_tuple(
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

impl PrintFormattedAggregateValue<tuple_2<u8, ElementOfImplCorpusType>, (), (), (), ()>
    for AggregatePrinterU8ArbitraryImpl
{
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const tuple_2<u8, ElementOfImplCorpusType>,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinterU8ArbitraryImpl::print_formatted_aggregate_value_tuple(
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

impl PrintFormattedAggregateValue<TupleElementOfImplCorpusTypeListU8, (), (), (), ()>
    for AggregatePrinterYesModuleGraphSpec
{
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeListU8,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinterYesModuleGraphSpec::print_formatted_aggregate_value(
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

impl PrintFormattedAggregateValue<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8, (), (), (), ()>
    for AggregatePrinter_5
{
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinter_5::print_formatted_aggregate_value(this, v, out, mode, prefix, suffix, element_formatter)
    }
}

impl PrintFormattedAggregateValue<TupleElementOfImplCorpusTypeElementOfImplCorpusType_3, (), (), (), ()>
    for AggregatePrinterYesThenExportSpec
{
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinterYesThenExportSpec::print_formatted_aggregate_value(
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

impl
    PrintFormattedAggregateValue<
        tuple_2<
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        >,
        (),
        (),
        (),
        (),
    > for AggregatePrinterValType
{
    #[inline(always)]
    unsafe fn print_formatted_aggregate_value(
        this: *const Self,
        v: *const tuple_2<
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        >,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: basic_string_view<i8, CharTraitsI8>,
        suffix: basic_string_view<i8, CharTraitsI8>,
        element_formatter: FunctionRef_13,
    ) {
        AggregatePrinterValType::print_formatted_aggregate_value_function_type(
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

pub type AggregatePrinterPrintFormattedAggregateValueClosureSimd128Array =
    AggregatePrinterPrintFormattedAggregateValueClosure_3<
        AggregateOfImplSimd128DomainSimd128Domain,
        Domain<Simd128>,
        Domain<Simd128>,
        Domain<Simd128>,
        Domain<Simd128>,
        CopyableAny,
        CopyableAny,
        CopyableAny,
        CopyableAny,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureI32Array =
    AggregatePrinterPrintFormattedAggregateValueClosure_3<
        AggregateOfImplI32ArbitraryImplI32,
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        i32,
        i32,
        i32,
        i32,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeElementOfImpl =
    AggregatePrinterPrintFormattedAggregateValueClosure_5<
        AggregateOfImplWasmOpcodeWasmOpcode,
        ElementOfImplWasmOpcode,
        Domain<Float32>,
        ElementOfImplCorpusType,
        CopyableAny,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureFn =
    AggregatePrinterPrintFormattedAggregateValueClosure_8<AggregateOfImplFn, MapImplValue, tuple<CopyableAny>>;

pub type AggregatePrinterPrintFormattedAggregateValueClosureU8ArbitraryImpl =
    AggregatePrinterPrintFormattedAggregateValueClosure_5<
        AggregateOfImplU8ArbitraryImpl,
        ArbitraryImpl<u8>,
        ElementOfImpl<EdgeKind>,
        u8,
        ElementOfImplCorpusType,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureNoU8VectorDomain =
    AggregatePrinterPrintFormattedAggregateValueClosure_6<
        AggregateOfImplPatternNodeU8,
        InGrammarImpl,
        Domain<FlagsPropertyHandlerFlags>,
        Domain<VectorWasmType>,
        ASTNode,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureSubType =
    AggregatePrinterPrintFormattedAggregateValueClosure_5<
        AggregateOfImplSubType,
        SequenceContainerOfImplConstructorOfClosureSubType,
        ElementOfImpl<bool, VectorBoolAllocator>,
        ListVariant,
        ElementOfImplCorpusType,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureValType =
    AggregatePrinterPrintFormattedAggregateValueClosure_5<
        AggregateOfImplValType,
        SequenceContainerOfImplConstructorOfClosureValType,
        SequenceContainerOfImplConstructorOfClosureValType,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureSimd128ArrayTuple =
    AggregatePrinterPrintFormattedAggregateValueClosure_3<
        AggregateOfImplSimd128ArrayAggregateOfImpl,
        AggregateOfImplSimd128DomainSimd128Domain,
        Domain<FuzzExtMulPairwiseTree>,
        InRangeImpl<i32>,
        ArbitraryImplBool,
        TupleCopyableAnyCopyableAnyCopyableAny_2,
        CopyableAny,
        i32,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureI32SetAssociativeContainerOfImpl =
    AggregatePrinterPrintFormattedAggregateValueClosure_5<
        AggregateOfImplI32SetAssociativeContainerOfImpl,
        AssociativeContainerOfImplI32,
        AssociativeContainerOfImplI32,
        ListI32Allocator,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeTupleSimd128 =
    AggregatePrinterPrintFormattedAggregateValueClosure_3<
        AggregateOfImplWasmOpcodeBool,
        ElementOfImplWasmOpcode,
        AggregateOfImplSimd128Domain,
        InRangeImpl<i32>,
        ArbitraryImplBool,
        ElementOfImplCorpusType,
        TupleCopyableAnyCopyableAny_2,
        i32,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureStringBasicString =
    AggregatePrinterPrintFormattedAggregateValueClosure_8<
        AggregateOfImplStringArbitraryImplStringTuple,
        ArbitraryImplString,
        basic_string<i8>,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureModule =
    AggregatePrinterPrintFormattedAggregateValueClosure_8<
        AggregateOfImplModule,
        SequenceContainerOfImplModule,
        ListCopyableAny,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureYesModuleGraphSpec =
    AggregatePrinterPrintFormattedAggregateValueClosure_6<
        AggregateOfImplSourceModuleSpec,
        SequenceContainerOfImplSourceModuleSpec,
        SequenceContainerOfImplSyntheticModuleKind,
        SequenceContainerOfImplDriverActionSpec,
        ListU8TupleListTupleAllocator,
        ListElementOfImplCorpusTypeAllocator,
        ListElementOfImplCorpusTypeTupleAllocatorU8,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureI32Tuple =
    AggregatePrinterPrintFormattedAggregateValueClosure_3<
        AggregateOfImplI32ArbitraryImplBool,
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        SequenceContainerOfImplU8,
        ArbitraryImplBool,
        i32,
        i32,
        VectorWasmType,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureModuleGraphSpec =
    AggregatePrinterPrintFormattedAggregateValueClosure_8<
        AggregateOfImplModuleGraphSpec,
        AggregateOfImplSourceModuleSpec,
        TupleElementOfImplCorpusTypeListU8,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureRecursionGroup =
    AggregatePrinterPrintFormattedAggregateValueClosure_8<
        AggregateOfImplRecursionGroup,
        SequenceContainerOfImplRecursionGroup,
        ListTuple,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureI32VectorSequenceContainerOfImpl =
    AggregatePrinterPrintFormattedAggregateValueClosure_5<
        AggregateOfImplI32VectorSequenceContainerOfImpl,
        SequenceContainerOfImplI32,
        InRangeImpl<i32>,
        VectorI32Allocator,
        i32,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureConstructorOfClosure =
    AggregatePrinterPrintFormattedAggregateValueClosure_5<
        AggregateOfImplConstructorOfClosure,
        OneOfImplConstructorOfClosure,
        ArbitraryImplBool,
        VariantElementOfImplCorpusTypeTupleTuple,
        bool,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureFieldType =
    AggregatePrinterPrintFormattedAggregateValueClosure_8<
        AggregateOfImplFieldTypeAggregateOfImpl,
        AggregateOfImplConstructorOfClosure,
        tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureFieldTypeVector =
    AggregatePrinterPrintFormattedAggregateValueClosure_8<
        AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
        SequenceContainerOfImplFieldType,
        ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeTupleWasmOpcode =
    AggregatePrinterPrintFormattedAggregateValueClosure_3<
        AggregateOfImplWasmOpcodeFuzzBinopOp,
        ElementOfImplWasmOpcode,
        ElementOfImplWasmOpcode,
        Domain<Simd128>,
        FilterImpl<VectorFuzzBinopOpAllocator>,
        ElementOfImplCorpusType,
        ElementOfImplCorpusType,
        CopyableAny,
        CopyableAny,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureSimd128Domain =
    AggregatePrinterPrintFormattedAggregateValueClosure_5<
        AggregateOfImplSimd128DomainSimd128,
        Domain<Simd128>,
        Domain<Simd128>,
        CopyableAny,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureStringSequenceContainerOfImpl =
    AggregatePrinterPrintFormattedAggregateValueClosure_5<
        AggregateOfImplStringSequenceContainerOfImpl,
        SequenceContainerOfImplI8InRangeImpl,
        SequenceContainerOfImplI8InRangeImpl,
        basic_string<i8>,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureNoU16 =
    AggregatePrinterPrintFormattedAggregateValueClosure_6<
        AggregateOfImplPatternNodeU16,
        InGrammarImpl,
        Domain<FlagsPropertyHandlerFlags>,
        Domain<VectorU16Allocator>,
        ASTNode,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureNoFloat32 =
    AggregatePrinterPrintFormattedAggregateValueClosure_6<
        AggregateOfImplWasmOpcode,
        ElementOfImplWasmOpcode,
        Domain<Float32>,
        Domain<Float32>,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureDriverActionKind =
    AggregatePrinterPrintFormattedAggregateValueClosure_5<
        AggregateOfImplDriverActionKind,
        ElementOfImpl<DriverActionKind>,
        ArbitraryImpl<u8>,
        ElementOfImplCorpusType,
        u8,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureYesThenExportSpec =
    AggregatePrinterPrintFormattedAggregateValueClosure_6<
        AggregateOfImplThenSettleKind,
        ElementOfImpl<ThenSettleKind>,
        ElementOfImpl<OpKind>,
        ArbitraryImpl<u8>,
        ElementOfImplCorpusType,
        ElementOfImplCorpusType,
        u8,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureI32 =
    AggregatePrinterPrintFormattedAggregateValueClosure_8<AggregateOfImplI32InRangeImpl, InRangeImpl<i32>, i32>;

pub type AggregatePrinterPrintFormattedAggregateValueClosureStmtSpec =
    AggregatePrinterPrintFormattedAggregateValueClosure_3<
        AggregateOfImplWrapperKind,
        ElementOfImpl<WrapperKind>,
        ElementOfImpl<OpKind>,
        ElementOfImpl<OpKind>,
        ArbitraryImpl<u8>,
        ElementOfImplCorpusType,
        ElementOfImplCorpusType,
        ElementOfImplCorpusType,
        u8,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureNoSimd128 =
    AggregatePrinterPrintFormattedAggregateValueClosure_6<
        AggregateOfImplSimd128Domain,
        Domain<Simd128>,
        Domain<Simd128>,
        Domain<Simd128>,
        CopyableAny,
        CopyableAny,
        CopyableAny,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureNoU8VectorSequenceContainerOfImpl =
    AggregatePrinterPrintFormattedAggregateValueClosure_6<
        AggregateOfImplI32ArbitraryImpl,
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        SequenceContainerOfImplU8,
        i32,
        i32,
        VectorWasmType,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureValueType =
    AggregatePrinterPrintFormattedAggregateValueClosure_8<
        AggregateOfImplValueType,
        ElementOfImpl<ValueType>,
        ElementOfImplCorpusType,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureStringArbitraryImpl =
    AggregatePrinterPrintFormattedAggregateValueClosure_5<
        AggregateOfImplStringArbitraryImplStringPair,
        ArbitraryImplString,
        Domain<Value>,
        basic_string<i8>,
        CopyableAny,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureSubType_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplSubType,
        SequenceContainerOfImplConstructorOfClosureSubType,
        ElementOfImpl<bool, VectorBoolAllocator>,
        ListVariant,
        ElementOfImplCorpusType,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureFn_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<AggregateOfImplFn, MapImplValue, tuple<CopyableAny>>;

pub type AggregatePrinterPrintFormattedAggregateValueClosureI32Array_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_7<
        AggregateOfImplI32ArbitraryImplI32,
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        i32,
        i32,
        i32,
        i32,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureModuleGraphSpec_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplModuleGraphSpec,
        AggregateOfImplSourceModuleSpec,
        TupleElementOfImplCorpusTypeListU8,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureNoFloat32_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_4<
        AggregateOfImplWasmOpcode,
        ElementOfImplWasmOpcode,
        Domain<Float32>,
        Domain<Float32>,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureStringBasicString_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplStringArbitraryImplStringTuple,
        ArbitraryImplString,
        basic_string<i8>,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureYesModuleGraphSpec_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_4<
        AggregateOfImplSourceModuleSpec,
        SequenceContainerOfImplSourceModuleSpec,
        SequenceContainerOfImplSyntheticModuleKind,
        SequenceContainerOfImplDriverActionSpec,
        ListU8TupleListTupleAllocator,
        ListElementOfImplCorpusTypeAllocator,
        ListElementOfImplCorpusTypeTupleAllocatorU8,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeTupleWasmOpcode_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_7<
        AggregateOfImplWasmOpcodeFuzzBinopOp,
        ElementOfImplWasmOpcode,
        ElementOfImplWasmOpcode,
        Domain<Simd128>,
        FilterImpl<VectorFuzzBinopOpAllocator>,
        ElementOfImplCorpusType,
        ElementOfImplCorpusType,
        CopyableAny,
        CopyableAny,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureNoSimd128_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_4<
        AggregateOfImplSimd128Domain,
        Domain<Simd128>,
        Domain<Simd128>,
        Domain<Simd128>,
        CopyableAny,
        CopyableAny,
        CopyableAny,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureI32VectorSequenceContainerOfImpl_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplI32VectorSequenceContainerOfImpl,
        SequenceContainerOfImplI32,
        InRangeImpl<i32>,
        VectorI32Allocator,
        i32,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureNoU16_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_4<
        AggregateOfImplPatternNodeU16,
        InGrammarImpl,
        Domain<FlagsPropertyHandlerFlags>,
        Domain<VectorU16Allocator>,
        ASTNode,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureDriverActionKind_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplDriverActionKind,
        ElementOfImpl<DriverActionKind>,
        ArbitraryImpl<u8>,
        ElementOfImplCorpusType,
        u8,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureNoU8VectorSequenceContainerOfImpl_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_4<
        AggregateOfImplI32ArbitraryImpl,
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        SequenceContainerOfImplU8,
        i32,
        i32,
        VectorWasmType,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureFieldTypeVector_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
        SequenceContainerOfImplFieldType,
        ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureSimd128Array_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_7<
        AggregateOfImplSimd128DomainSimd128Domain,
        Domain<Simd128>,
        Domain<Simd128>,
        Domain<Simd128>,
        Domain<Simd128>,
        CopyableAny,
        CopyableAny,
        CopyableAny,
        CopyableAny,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureRecursionGroup_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplRecursionGroup,
        SequenceContainerOfImplRecursionGroup,
        ListTuple,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureStringSequenceContainerOfImpl_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplStringSequenceContainerOfImpl,
        SequenceContainerOfImplI8InRangeImpl,
        SequenceContainerOfImplI8InRangeImpl,
        basic_string<i8>,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeElementOfImpl_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplWasmOpcodeWasmOpcode,
        ElementOfImplWasmOpcode,
        Domain<Float32>,
        ElementOfImplCorpusType,
        CopyableAny,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureI32_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<AggregateOfImplI32InRangeImpl, InRangeImpl<i32>, i32>;

pub type AggregatePrinterPrintFormattedAggregateValueClosureValType_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplValType,
        SequenceContainerOfImplConstructorOfClosureValType,
        SequenceContainerOfImplConstructorOfClosureValType,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeTupleSimd128_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_7<
        AggregateOfImplWasmOpcodeBool,
        ElementOfImplWasmOpcode,
        AggregateOfImplSimd128Domain,
        InRangeImpl<i32>,
        ArbitraryImplBool,
        ElementOfImplCorpusType,
        TupleCopyableAnyCopyableAny_2,
        i32,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureNoU8VectorDomain_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_4<
        AggregateOfImplPatternNodeU8,
        InGrammarImpl,
        Domain<FlagsPropertyHandlerFlags>,
        Domain<VectorWasmType>,
        ASTNode,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureSimd128Domain_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplSimd128DomainSimd128,
        Domain<Simd128>,
        Domain<Simd128>,
        CopyableAny,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureI32SetAssociativeContainerOfImpl_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplI32SetAssociativeContainerOfImpl,
        AssociativeContainerOfImplI32,
        AssociativeContainerOfImplI32,
        ListI32Allocator,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureStringArbitraryImpl_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplStringArbitraryImplStringPair,
        ArbitraryImplString,
        Domain<Value>,
        basic_string<i8>,
        CopyableAny,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureModule_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplModule,
        SequenceContainerOfImplModule,
        ListCopyableAny,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureValueType_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplValueType,
        ElementOfImpl<ValueType>,
        ElementOfImplCorpusType,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureStmtSpec_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_7<
        AggregateOfImplWrapperKind,
        ElementOfImpl<WrapperKind>,
        ElementOfImpl<OpKind>,
        ElementOfImpl<OpKind>,
        ArbitraryImpl<u8>,
        ElementOfImplCorpusType,
        ElementOfImplCorpusType,
        ElementOfImplCorpusType,
        u8,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureYesThenExportSpec_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_4<
        AggregateOfImplThenSettleKind,
        ElementOfImpl<ThenSettleKind>,
        ElementOfImpl<OpKind>,
        ArbitraryImpl<u8>,
        ElementOfImplCorpusType,
        ElementOfImplCorpusType,
        u8,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureConstructorOfClosure_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplConstructorOfClosure,
        OneOfImplConstructorOfClosure,
        ArbitraryImplBool,
        VariantElementOfImplCorpusTypeTupleTuple,
        bool,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureI32Tuple_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_7<
        AggregateOfImplI32ArbitraryImplBool,
        ArbitraryImpl<i32>,
        ArbitraryImpl<i32>,
        SequenceContainerOfImplU8,
        ArbitraryImplBool,
        i32,
        i32,
        VectorWasmType,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureFieldType_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure<
        AggregateOfImplFieldTypeAggregateOfImpl,
        AggregateOfImplConstructorOfClosure,
        tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureU8ArbitraryImpl_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_2<
        AggregateOfImplU8ArbitraryImpl,
        ArbitraryImpl<u8>,
        ElementOfImpl<EdgeKind>,
        u8,
        ElementOfImplCorpusType,
    >;

pub type AggregatePrinterPrintFormattedAggregateValueClosureSimd128ArrayTuple_2 =
    AggregatePrinterPrintFormattedAggregateValueClosure_7<
        AggregateOfImplSimd128ArrayAggregateOfImpl,
        AggregateOfImplSimd128DomainSimd128Domain,
        Domain<FuzzExtMulPairwiseTree>,
        InRangeImpl<i32>,
        ArbitraryImplBool,
        TupleCopyableAnyCopyableAnyCopyableAny_2,
        CopyableAny,
        i32,
    >;

impl<T: Copy, const N: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy, W: Copy>
    Call_4<
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    >
    for AggregatePrinterPrintFormattedAggregateValueClosure_7<
        AggregateOfImpl_3<T, N, Inner0, Inner1, Inner1, ArbitraryImpl<U>, V>,
        Inner0,
        Inner1,
        Inner1,
        ArbitraryImpl<U>,
        W,
        W,
        W,
        U,
    >
where
    *const Inner0: PrintValue_2<W>,
    *const Inner1: PrintValue_2<W>,
    *const ArbitraryImpl<U>: PrintValue_2<U>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosure_7::<
            AggregateOfImpl_3<T, N, Inner0, Inner1, Inner1, ArbitraryImpl<U>, V>,
            Inner0,
            Inner1,
            Inner1,
            ArbitraryImpl<U>,
            W,
            W,
            W,
            U,
        >::call(this, is, is_2, is_3, is_4)
    }
}

impl Call_17 for AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl_2 {
    #[inline(always)]
    unsafe fn call(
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
        AggregatePrinterPrintFormattedAggregateValueClosureU8InRangeImpl_2::call(
            this, is, is_2, is_3, is_4, is_5, is_6, is_7, is_8, is_9, is_10, is_11, is_12, is_13, is_14, is_15, is_16,
        )
    }
}

impl
    Call_4<
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for AggregatePrinterPrintFormattedAggregateValueClosureSimd128Array_2
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosureSimd128Array_2::call_simd128_domain(
            this, is, is_2, is_3, is_4,
        )
    }
}

impl
    Call_4<
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for AggregatePrinterPrintFormattedAggregateValueClosureI32Tuple_2
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosureI32Tuple_2::call_i32(this, is, is_2, is_3, is_4)
    }
}

impl
    Call_4<
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for AggregatePrinterPrintFormattedAggregateValueClosureSimd128ArrayTuple_2
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosureSimd128ArrayTuple_2::call_fuzz_ext_mul_pairwise_tree(
            this, is, is_2, is_3, is_4,
        )
    }
}

impl
    Call_4<
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeTupleSimd128_2
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeTupleSimd128_2::call_simd128_array_aggregate_of_impl(this, is, is_2, is_3, is_4)
    }
}

impl
    Call_4<
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeTupleWasmOpcode_2
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosureWasmOpcodeTupleWasmOpcode_2::call_wasm_opcode(
            this, is, is_2, is_3, is_4,
        )
    }
}

impl Call_15 for AggregatePrinterPrintFormattedAggregateValueClosureU8ArrayAggregateOfImpl_2 {
    #[inline(always)]
    unsafe fn call(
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
        AggregatePrinterPrintFormattedAggregateValueClosureU8ArrayAggregateOfImpl_2::call(
            this, is, is_2, is_3, is_4, is_5, is_6, is_7, is_8, is_9, is_10, is_11, is_12,
        )
    }
}

impl Call_14 for AggregatePrinterPrintFormattedAggregateValueClosureSimd128ArrayAggregateOfImpl_2 {
    #[inline(always)]
    unsafe fn call(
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
        AggregatePrinterPrintFormattedAggregateValueClosureSimd128ArrayAggregateOfImpl_2::call(
            this, is, is_2, is_3, is_4, is_5, is_6, is_7, is_8, is_9,
        )
    }
}

impl Call_10 for AggregatePrinterPrintFormattedAggregateValueClosureStmtSpecVectorSequenceContainerOfImpl_2 {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
        is_5: integral_constant<usize>,
    ) {
        AggregatePrinterPrintFormattedAggregateValueClosureStmtSpecVectorSequenceContainerOfImpl_2::call(
            this, is, is_2, is_3, is_4, is_5,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_2<Inner0, Inner1, Inner2, Inner3> {
    pub inner: *const tuple_4<Inner0, Inner1, Inner2, Inner3>,
}

pub type VariantPrinterValueValue = VariantPrinter_2<Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter_3<Inner0, Inner1, Inner2> {
    pub inner: *const tuple_3<Inner0, Inner1, Inner2>,
}

pub type VariantPrinterValueFn = VariantPrinter_3<Domain<Value>, MapImplValueVector, MapImplStringMap>;

pub type VariantPrinterFunctionType = VariantPrinter_3<
    AggregateOfImplValType,
    AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
    AggregateOfImplFieldTypeAggregateOfImpl,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinter<Inner0, Inner1> {
    pub inner: *const tuple_2<Inner0, Inner1>,
}

pub type VariantPrinterI32 = VariantPrinter<ElementOfImpl<i32>, ArbitraryImpl<i32>>;

pub type VariantPrinterU8 = VariantPrinter_2<
    ElementOfImpl<VectorWasmType>,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
    SequenceContainerOfImplU8,
>;

pub type VariantPrinterU16 = VariantPrinter_2<
    ElementOfImpl<VectorU16Allocator>,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
    SequenceContainerOfImplU16,
>;

pub type VariantPrinterU32 = VariantPrinter<ElementOfImpl<u32>, InRangeImpl<u32>>;

pub type VariantPrinterFuzzExtMulPairwiseTree =
    VariantPrinter_3<ElementOfImpl<FuzzExtMulPairwiseTree>, ElementOfImpl<FuzzExtMulPairwiseTree>, MapImplU8>;

pub type VariantPrinterGenericKind = VariantPrinter<ElementOfImplGenericKind, InRangeImpl<u32>>;

pub type VariantPrinterI8 = VariantPrinter<InRangeImpl<i8>, ElementOfImpl<i8>>;

impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy> VariantPrinter_2<Inner0, Inner1, Inner2, Inner3> {
    #[inline]
    pub unsafe fn print_corpus_value<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *const Self,
        v: *const variant_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) where
        SwitchClosure<
            4,
            VariantPrinterPrintCorpusValueClosure_2<
                Inner0,
                Inner1,
                Inner2,
                Inner3,
                variant_3<
                    T,
                    U,
                    V,
                    W,
                    __copy_assignment<
                        __traits<T, U, V, W>,
                        __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                    >,
                >,
            >,
        >: Call_3<
            *const Option<
                unsafe fn(
                    *mut VariantPrinterPrintCorpusValueClosure_2<
                        Inner0,
                        Inner1,
                        Inner2,
                        Inner3,
                        variant_3<
                            T,
                            U,
                            V,
                            W,
                            __copy_assignment<
                                __traits<T, U, V, W>,
                                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                            >,
                        >,
                    >,
                ),
            >,
        >,
    {
        // The source code version will work as long as the types are unambiguous.
        // Printing the whole variant type to call the explicit constructor might be
        // an issue.
        switch::<
            VariantPrinterPrintCorpusValueClosure_2<
                Inner0,
                Inner1,
                Inner2,
                Inner3,
                variant_3<
                    T,
                    U,
                    V,
                    W,
                    __copy_assignment<
                        __traits<T, U, V, W>,
                        __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                    >,
                >,
            >,
            4,
        >(
            variant_3::<
                T,
                U,
                V,
                W,
                __copy_assignment<
                    __traits<T, U, V, W>,
                    __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                >,
            >::index(v),
            VariantPrinterPrintCorpusValueClosure_2::<
                Inner0,
                Inner1,
                Inner2,
                Inner3,
                variant_3<
                    T,
                    U,
                    V,
                    W,
                    __copy_assignment<
                        __traits<T, U, V, W>,
                        __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                    >,
                >,
            > {
                this_: this,
                v,
                out: &raw mut out,
                mode: &raw mut mode,
            },
        );
    }
}

impl<Inner0: Copy, Inner1: Copy, Inner2: Copy> VariantPrinter_3<Inner0, Inner1, Inner2> {
    #[inline]
    pub unsafe fn print_corpus_value<T: Copy>(
        this: *const Self,
        v: *const T,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) where
        SwitchClosure<3, VariantPrinterPrintCorpusValueClosureTuple<Inner0, Inner1, Inner2, T>>: Call_2<
            *const Option<unsafe fn(*mut VariantPrinterPrintCorpusValueClosureTuple<Inner0, Inner1, Inner2, T>)>,
        >,
        T: Index,
    {
        // The source code version will work as long as the types are unambiguous.
        // Printing the whole variant type to call the explicit constructor might be
        // an issue.
        switch::<VariantPrinterPrintCorpusValueClosureTuple<Inner0, Inner1, Inner2, T>, 3>(
            <T as Index>::index(v),
            VariantPrinterPrintCorpusValueClosureTuple::<Inner0, Inner1, Inner2, T> {
                this_: this,
                v,
                out: &raw mut out,
                mode: &raw mut mode,
            },
        );
    }
}

impl<Inner0: Copy, Inner1: Copy> VariantPrinter<Inner0, Inner1> {
    #[inline]
    pub unsafe fn print_corpus_value_tuple_variant<T: Copy>(
        this: *const Self,
        v: *const T,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) where
        SwitchClosure<2, VariantPrinterPrintCorpusValueClosure<Inner0, Inner1, T>>: aggregate_of_impl::Call<
                *const Option<unsafe fn(*mut VariantPrinterPrintCorpusValueClosure<Inner0, Inner1, T>)>,
                (),
                (),
            >,
        T: Index,
    {
        // The source code version will work as long as the types are unambiguous.
        // Printing the whole variant type to call the explicit constructor might be
        // an issue.
        switch::<VariantPrinterPrintCorpusValueClosure<Inner0, Inner1, T>, 2>(
            <T as Index>::index(v),
            VariantPrinterPrintCorpusValueClosure::<Inner0, Inner1, T> {
                this_: this,
                v,
                out: &raw mut out,
                mode: &raw mut mode,
            },
        );
    }

    #[inline]
    pub unsafe fn print_corpus_value<T: Copy, U: Copy, V: Copy>(
        this: *const Self,
        v: *const variant_2<T, U, V>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) where
        SwitchClosure<2, VariantPrinterPrintCorpusValueClosure<Inner0, Inner1, variant_2<T, U, V>>>:
            aggregate_of_impl::Call<
                    *const Option<
                        unsafe fn(*mut VariantPrinterPrintCorpusValueClosure<Inner0, Inner1, variant_2<T, U, V>>),
                    >,
                    (),
                    (),
                >,
    {
        // The source code version will work as long as the types are unambiguous.
        // Printing the whole variant type to call the explicit constructor might be
        // an issue.
        switch::<VariantPrinterPrintCorpusValueClosure<Inner0, Inner1, variant_2<T, U, V>>, 2>(
            (*v).index(),
            VariantPrinterPrintCorpusValueClosure::<Inner0, Inner1, variant_2<T, U, V>> {
                this_: this,
                v,
                out: &raw mut out,
                mode: &raw mut mode,
            },
        );
    }
}

impl VariantPrinter<AggregateOfImplSubType, AggregateOfImplSubType> {
    #[inline]
    pub unsafe fn print_corpus_value_list(
        this: *const Self,
        v: *const VariantTupleListTupleVariantTupleListTuple,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        // The source code version will work as long as the types are unambiguous.
        // Printing the whole variant type to call the explicit constructor might be
        // an issue.
        switch::<VariantPrinterPrintCorpusValueClosureRecursionGroup, 2>(
            VariantTupleListTupleVariantTupleListTuple::index(v),
            VariantPrinterPrintCorpusValueClosureRecursionGroup {
                this_: this,
                v,
                out: &raw mut out,
                mode: &raw mut mode,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinterPrintCorpusValueClosure<Inner0, Inner1, T> {
    pub this_: *const VariantPrinter<Inner0, Inner1>,
    pub v: *const T,
    pub out: *mut FormatRawSink,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinterPrintCorpusValueClosure_2<Inner0, Inner1, Inner2, Inner3, T> {
    pub this_: *const VariantPrinter_2<Inner0, Inner1, Inner2, Inner3>,
    pub v: *const T,
    pub out: *mut FormatRawSink,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinterPrintCorpusValueClosureTuple<Inner0, Inner1, Inner2, T> {
    pub this_: *const VariantPrinter_3<Inner0, Inner1, Inner2>,
    pub v: *const T,
    pub out: *mut FormatRawSink,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantPrinterPrintCorpusValueClosureRecursionGroup {
    pub this_: *const VariantPrinter<AggregateOfImplSubType, AggregateOfImplSubType>,
    pub v: *const VariantTupleListTupleVariantTupleListTuple,
    pub out: *mut FormatRawSink,
    pub mode: *mut PrintMode,
}

impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    VariantPrinterPrintCorpusValueClosure_2<
        Inner0,
        Inner1,
        Inner2,
        Inner3,
        variant_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn call<Y: Copy, Z: Copy, const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *const Y: PrintValue<Z, (), (), (), ()>,
        *const tuple_4<Inner0, Inner1, Inner2, Inner3>: Get_3<*const Y, N, Inner0, Inner1, Inner2, Inner3>,
        AccessBase: GetAlt_7<
                T,
                U,
                V,
                W,
                X,
                N,
                Z,
                *const __impl_3<
                    T,
                    U,
                    V,
                    W,
                    __copy_assignment<
                        __traits<T, U, V, W>,
                        __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                    >,
                >,
            >,
    {
        <*const Y as PrintValue<Z, (), (), (), ()>>::print_value(
            <*const tuple_4<Inner0, Inner1, Inner2, Inner3> as Get_3<*const Y, N, Inner0, Inner1, Inner2, Inner3>>::get(
                (*(*this).this_).inner,
            ),
            get_v::<
                variant_3<
                    T,
                    U,
                    V,
                    W,
                    __copy_assignment<
                        __traits<T, U, V, W>,
                        __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                    >,
                >,
                Z,
                N,
            >((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy>
    VariantPrinterPrintCorpusValueClosureTuple<Inner0, Inner1, Inner2, T>
{
    #[inline]
    pub unsafe fn call<U: Copy, V: Copy, W: Copy, const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *const U: PrintValue<V, W, (), (), ()>,
        *const tuple_3<Inner0, Inner1, Inner2>: Get<*const U, N, Inner0, Inner1, Inner2>,
        T: Index + ValuelessByException,
        __variant: GetAlt_2<T, N, V, *const T>,
    {
        <*const U as PrintValue<V, W, (), (), ()>>::print_value(
            <*const tuple_3<Inner0, Inner1, Inner2> as Get<*const U, N, Inner0, Inner1, Inner2>>::get(
                (*(*this).this_).inner,
            ),
            get_v::<T, V, N>((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl<Inner0: Copy, Inner1: Copy, T: Copy> VariantPrinterPrintCorpusValueClosure<Inner0, Inner1, T> {
    #[inline]
    pub unsafe fn call_2<U: Copy, V: Copy, const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *const U: PrintValue<V, (), (), (), ()>,
        *const tuple_2<Inner0, Inner1>: Get_2<*const U, N, Inner0, Inner1>,
        T: Index + ValuelessByException,
        __variant: GetAlt_2<T, N, V, *const T>,
    {
        <*const U as PrintValue<V, (), (), (), ()>>::print_value(
            <*const tuple_2<Inner0, Inner1> as Get_2<*const U, N, Inner0, Inner1>>::get((*(*this).this_).inner),
            get_v::<T, V, N>((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl VariantPrinterPrintCorpusValueClosureRecursionGroup {
    #[inline]
    pub unsafe fn call<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *const tuple_2<AggregateOfImplSubType, AggregateOfImplSubType>:
            Get_2<*const AggregateOfImplSubType, N, AggregateOfImplSubType, AggregateOfImplSubType>,
        AccessBase: GetAlt_17<
                tuple_2<ListVariant, ElementOfImplCorpusType>,
                tuple_2<ListVariant, ElementOfImplCorpusType>,
                UnionTupleListTupleVariantTupleListTuple0,
                N,
                tuple_2<ListVariant, ElementOfImplCorpusType>,
                *const ImplTuple,
            >,
    {
        print_value::<
            AggregateOfImplSubType,
            tuple_2<ListVariant, ElementOfImplCorpusType>,
            AggregatePrinterSubType,
            (),
            (),
            (),
            (),
        >(
            <*const tuple_2<AggregateOfImplSubType, AggregateOfImplSubType> as Get_2<
                *const AggregateOfImplSubType,
                N,
                AggregateOfImplSubType,
                AggregateOfImplSubType,
            >>::get((*(*this).this_).inner),
            get_v::<VariantTupleListTupleVariantTupleListTuple, tuple_2<ListVariant, ElementOfImplCorpusType>, N>(
                (*this).v,
            ),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl<Inner0: Copy, Inner1: Copy, T: Copy, U: Copy, V: Copy>
    VariantPrinterPrintCorpusValueClosure<Inner0, Inner1, variant_2<T, U, V>>
{
    #[inline]
    pub unsafe fn call<W: Copy, X: Copy, const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *const W: PrintValue_2<X>,
        *const tuple_2<Inner0, Inner1>: Get_2<*const W, N, Inner0, Inner1>,
        AccessBase: GetAlt_6<
                T,
                U,
                V,
                N,
                X,
                *const __impl<T, U, CopyAssignmentTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>>,
            >,
    {
        <*const W as PrintValue_2<X>>::print_value(
            <*const tuple_2<Inner0, Inner1> as Get_2<*const W, N, Inner0, Inner1>>::get((*(*this).this_).inner),
            *get_v_2::<T, U, V, X, N>((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl<T: Copy>
    VariantPrinterPrintCorpusValueClosure_2<
        ElementOfImpl<vector<T, allocator<T>>>,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                VariantElementOfImplCorpusTypeI8,
                vector<T, allocator<T>>,
            >,
            ListI8VariantTupleAllocator,
        >,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
            ListI8TupleAllocator,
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
        variant_3<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            vector<T, allocator<T>>,
            __copy_assignment<
                __traits<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                    >,
                    __base_3<
                        1,
                        ElementOfImplCorpusType,
                        ListI8VariantTupleAllocator,
                        ListI8TupleAllocator,
                        vector<T, allocator<T>>,
                        __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                    >,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn call_2(this: *const Self, i: integral_constant<usize>)
    where
        *const ElementOfImpl<vector<T, allocator<T>>>: PrintValue_2<ElementOfImplCorpusType>,
    {
        <*const ElementOfImpl<vector<T, allocator<T>>> as PrintValue_2<ElementOfImplCorpusType>>::print_value(
            get_t_0_tuple::<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        VariantElementOfImplCorpusTypeI8,
                        vector<T, allocator<T>>,
                    >,
                    ListI8VariantTupleAllocator,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
                    ListI8TupleAllocator,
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
            *get_v::<
                variant_3<
                    ElementOfImplCorpusType,
                    ListI8VariantTupleAllocator,
                    ListI8TupleAllocator,
                    vector<T, allocator<T>>,
                    __copy_assignment<
                        __traits<
                            ElementOfImplCorpusType,
                            ListI8VariantTupleAllocator,
                            ListI8TupleAllocator,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                            >,
                            __base_3<
                                1,
                                ElementOfImplCorpusType,
                                ListI8VariantTupleAllocator,
                                ListI8TupleAllocator,
                                vector<T, allocator<T>>,
                                __union<0, ListI8VariantTupleAllocator, ListI8TupleAllocator, vector<T, allocator<T>>>,
                            >,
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

impl VariantPrinterPrintCorpusValueClosureFuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn call_2<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *const TupleFuzzExtMulPairwiseTreeElementOfImpl: Get<
                *const ElementOfImpl<FuzzExtMulPairwiseTree>,
                N,
                ElementOfImpl<FuzzExtMulPairwiseTree>,
                ElementOfImpl<FuzzExtMulPairwiseTree>,
                MapImplU8,
            >,
        __variant: GetAlt_2<
                VariantElementOfImplCorpusTypeElementOfImplCorpusType,
                N,
                ElementOfImplCorpusType,
                *const VariantElementOfImplCorpusTypeElementOfImplCorpusType,
            >,
    {
        print_value_element_of_impl_4::<FuzzExtMulPairwiseTree, AutodetectAggregatePrinter>(
            <*const TupleFuzzExtMulPairwiseTreeElementOfImpl as Get<
                *const ElementOfImpl<FuzzExtMulPairwiseTree>,
                N,
                ElementOfImpl<FuzzExtMulPairwiseTree>,
                ElementOfImpl<FuzzExtMulPairwiseTree>,
                MapImplU8,
            >>::get((*(*this).this_).inner),
            *get_v::<VariantElementOfImplCorpusTypeElementOfImplCorpusType, ElementOfImplCorpusType, N>((*this).v),
            *(*this).out,
            *(*this).mode,
        );
    }
}

pub trait PrintCorpusValue<T, U>: Sized {
    unsafe fn print_corpus_value(this: *const Self, v: *const T, out: FormatRawSink, mode: PrintMode);
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy>
    PrintCorpusValue<
        variant_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
        (),
    > for VariantPrinter_2<Inner0, Inner1, Inner2, Inner3>
where
    SwitchClosure<
        4,
        VariantPrinterPrintCorpusValueClosure_2<
            Inner0,
            Inner1,
            Inner2,
            Inner3,
            variant_3<
                T,
                U,
                V,
                W,
                __copy_assignment<
                    __traits<T, U, V, W>,
                    __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                >,
            >,
        >,
    >: Call_3<
        *const Option<
            unsafe fn(
                *mut VariantPrinterPrintCorpusValueClosure_2<
                    Inner0,
                    Inner1,
                    Inner2,
                    Inner3,
                    variant_3<
                        T,
                        U,
                        V,
                        W,
                        __copy_assignment<
                            __traits<T, U, V, W>,
                            __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                        >,
                    >,
                >,
            ),
        >,
    >,
{
    #[inline(always)]
    unsafe fn print_corpus_value(
        this: *const Self,
        v: *const variant_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        VariantPrinter_2::<Inner0, Inner1, Inner2, Inner3>::print_corpus_value::<T, U, V, W, X>(this, v, out, mode)
    }
}

impl<T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy> PrintCorpusValue<T, ()>
    for VariantPrinter_3<Inner0, Inner1, Inner2>
where
    SwitchClosure<3, VariantPrinterPrintCorpusValueClosureTuple<Inner0, Inner1, Inner2, T>>:
        Call_2<*const Option<unsafe fn(*mut VariantPrinterPrintCorpusValueClosureTuple<Inner0, Inner1, Inner2, T>)>>,
    T: Index,
{
    #[inline(always)]
    unsafe fn print_corpus_value(this: *const Self, v: *const T, out: FormatRawSink, mode: PrintMode) {
        VariantPrinter_3::<Inner0, Inner1, Inner2>::print_corpus_value::<T>(this, v, out, mode)
    }
}

impl PrintCorpusValue<VariantTupleListTupleVariantTupleListTuple, ()>
    for VariantPrinter<AggregateOfImplSubType, AggregateOfImplSubType>
{
    #[inline(always)]
    unsafe fn print_corpus_value(
        this: *const Self,
        v: *const VariantTupleListTupleVariantTupleListTuple,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        VariantPrinter::<AggregateOfImplSubType, AggregateOfImplSubType>::print_corpus_value_list(this, v, out, mode)
    }
}

impl<T: Copy, U: Copy, V: Copy, Inner0: Copy, Inner1: Copy> PrintCorpusValue<variant_2<T, U, V>, ()>
    for VariantPrinter<Inner0, Inner1>
where
    SwitchClosure<2, VariantPrinterPrintCorpusValueClosure<Inner0, Inner1, variant_2<T, U, V>>>:
        aggregate_of_impl::Call<
                *const Option<
                    unsafe fn(*mut VariantPrinterPrintCorpusValueClosure<Inner0, Inner1, variant_2<T, U, V>>),
                >,
                (),
                (),
            >,
{
    #[inline(always)]
    unsafe fn print_corpus_value(this: *const Self, v: *const variant_2<T, U, V>, out: FormatRawSink, mode: PrintMode) {
        VariantPrinter::<Inner0, Inner1>::print_corpus_value::<T, U, V>(this, v, out, mode)
    }
}

pub type VariantPrinterPrintCorpusValueClosureI8 =
    VariantPrinterPrintCorpusValueClosure<InRangeImpl<i8>, ElementOfImpl<i8>, VariantElementOfImplCorpusTypeI8>;

pub type VariantPrinterPrintCorpusValueClosureValueValue = VariantPrinterPrintCorpusValueClosure_2<
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    VariantCopyableAny,
>;

pub type VariantPrinterPrintCorpusValueClosureFunctionType = VariantPrinterPrintCorpusValueClosureTuple<
    AggregateOfImplValType,
    AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
    AggregateOfImplFieldTypeAggregateOfImpl,
    VariantTupleVariantTupleVariantTupleListTuple,
>;

pub type VariantPrinterPrintCorpusValueClosureU16 = VariantPrinterPrintCorpusValueClosure_2<
    ElementOfImpl<VectorU16Allocator>,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
    SequenceContainerOfImplU16,
    VariantI8U16,
>;

pub type VariantPrinterPrintCorpusValueClosureI32 =
    VariantPrinterPrintCorpusValueClosure<ElementOfImpl<i32>, ArbitraryImpl<i32>, VariantI32>;

pub type VariantPrinterPrintCorpusValueClosureConstructorOfClosure = VariantPrinterPrintCorpusValueClosure<
    MapImplNumTypeVariant,
    MapImplNumType,
    VariantElementOfImplCorpusTypeTupleTuple,
>;

pub type VariantPrinterPrintCorpusValueClosureNumType = VariantPrinterPrintCorpusValueClosure<
    AggregateOfImplValueType,
    MapImplNullability,
    VariantElementOfImplCorpusTypeVariantTuple,
>;

pub type VariantPrinterPrintCorpusValueClosureFlag =
    VariantPrinterPrintCorpusValueClosure<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl, VariantFlag>;

pub type VariantPrinterPrintCorpusValueClosureGenericKind = VariantPrinterPrintCorpusValueClosure<
    ElementOfImplGenericKind,
    InRangeImpl<u32>,
    VariantU32ElementOfImplCorpusType,
>;

pub type VariantPrinterPrintCorpusValueClosureU32 =
    VariantPrinterPrintCorpusValueClosure<ElementOfImpl<u32>, InRangeImpl<u32>, VariantU32ElementOfImplCorpusType>;

pub type VariantPrinterPrintCorpusValueClosureValueFn = VariantPrinterPrintCorpusValueClosureTuple<
    Domain<Value>,
    MapImplValueVector,
    MapImplStringMap,
    VariantCopyableAnyListTuple,
>;

pub type VariantPrinterPrintCorpusValueClosureU8 = VariantPrinterPrintCorpusValueClosure_2<
    ElementOfImpl<VectorWasmType>,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
    SequenceContainerOfImplU8,
    VariantI8U8,
>;

pub type VariantPrinterPrintCorpusValueClosureFuzzExtMulPairwiseTree = VariantPrinterPrintCorpusValueClosureTuple<
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    MapImplU8,
    VariantElementOfImplCorpusTypeElementOfImplCorpusType,
>;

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
> Call_12<Y, Z, (), N, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), false, 0>
    for VariantPrinterPrintCorpusValueClosure_2<
        Inner0,
        Inner1,
        Inner2,
        Inner3,
        variant_3<
            T,
            U,
            V,
            W,
            __copy_assignment<
                __traits<T, U, V, W>,
                __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
            >,
        >,
    >
where
    *const Y: PrintValue<Z, (), (), (), ()>,
    *const tuple_4<Inner0, Inner1, Inner2, Inner3>: Get_3<*const Y, N, Inner0, Inner1, Inner2, Inner3>,
    AccessBase: GetAlt_7<
            T,
            U,
            V,
            W,
            X,
            N,
            Z,
            *const __impl_3<
                T,
                U,
                V,
                W,
                __copy_assignment<
                    __traits<T, U, V, W>,
                    __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                >,
            >,
        >,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        VariantPrinterPrintCorpusValueClosure_2::<
            Inner0,
            Inner1,
            Inner2,
            Inner3,
            variant_3<
                T,
                U,
                V,
                W,
                __copy_assignment<
                    __traits<T, U, V, W>,
                    __copy_constructor<__traits<T, U, V, W>, __base_3<1, T, U, V, W, X>>,
                >,
            >,
        >::call::<Y, Z, N>(this, i)
    }
}

impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, const N: usize>
    Call_13<U, V, W, (), 0, (), (), (), N> for VariantPrinterPrintCorpusValueClosureTuple<Inner0, Inner1, Inner2, T>
where
    *const U: PrintValue<V, W, (), (), ()>,
    *const tuple_3<Inner0, Inner1, Inner2>: Get<*const U, N, Inner0, Inner1, Inner2>,
    T: Index + ValuelessByException,
    __variant: GetAlt_2<T, N, V, *const T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        VariantPrinterPrintCorpusValueClosureTuple::<Inner0, Inner1, Inner2, T>::call::<U, V, W, N>(this, i)
    }
}

impl<const N: usize> Call_9<(), (), (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), N>
    for VariantPrinterPrintCorpusValueClosureRecursionGroup
where
    *const tuple_2<AggregateOfImplSubType, AggregateOfImplSubType>:
        Get_2<*const AggregateOfImplSubType, N, AggregateOfImplSubType, AggregateOfImplSubType>,
    AccessBase: GetAlt_17<
            tuple_2<ListVariant, ElementOfImplCorpusType>,
            tuple_2<ListVariant, ElementOfImplCorpusType>,
            UnionTupleListTupleVariantTupleListTuple0,
            N,
            tuple_2<ListVariant, ElementOfImplCorpusType>,
            *const ImplTuple,
        >,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        VariantPrinterPrintCorpusValueClosureRecursionGroup::call::<N>(this, i)
    }
}

impl<Inner0: Copy, Inner1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const N: usize>
    Call_9<W, X, (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), N>
    for VariantPrinterPrintCorpusValueClosure<Inner0, Inner1, variant_2<T, U, V>>
where
    *const W: PrintValue_2<X>,
    *const tuple_2<Inner0, Inner1>: Get_2<*const W, N, Inner0, Inner1>,
    AccessBase: GetAlt_6<
            T,
            U,
            V,
            N,
            X,
            *const __impl<T, U, CopyAssignmentTriviallyAvailable<__traits_3<T, U>, __base_2<0, T, U, V>>>,
        >,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        VariantPrinterPrintCorpusValueClosure::<Inner0, Inner1, variant_2<T, U, V>>::call::<W, X, N>(this, i)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerPrinter<Domain, Inner> {
    pub inner_domain: *const Inner,
    pub _of: std::marker::PhantomData<Domain>,
}

pub type ContainerPrinterString = ContainerPrinter<
    AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
    AggregateOfImplStringArbitraryImplStringPair,
>;

pub type ContainerPrinterI32SetAssociativeContainerOfImpl =
    ContainerPrinter<AssociativeContainerOfImplI32, InRangeImpl<i32>>;

pub type ContainerPrinterValue = ContainerPrinter<SequenceContainerOfImplValue, Domain<Value>>;

pub type ContainerPrinterI32VectorSequenceContainerOfImpl =
    ContainerPrinter<SequenceContainerOfImplI32, InRangeImpl<i32>>;

pub type ContainerPrinterU16 = ContainerPrinter<SequenceContainerOfImplU16, ArbitraryImpl<u16>>;

pub type ContainerPrinterSyntheticModuleKind =
    ContainerPrinter<SequenceContainerOfImplSyntheticModuleKind, ElementOfImpl<SyntheticModuleKind>>;

pub type ContainerPrinterFuzzBinopOp = ContainerPrinter<SequenceContainerOfImplFuzzBinopOp, Domain<FuzzBinopOp>>;

pub type ContainerPrinterModule = ContainerPrinter<SequenceContainerOfImplModule, Domain<Module>>;

impl<Domain: Copy, Inner: Copy> ContainerPrinter<Domain, Inner> {
    #[inline]
    pub unsafe fn print_corpus_value<T: Copy, U: Copy>(
        this: *const Self,
        val: *const T,
        out: FormatRawSink,
        mode: PrintMode,
    ) where
        T: Begin<U> + End_2<U>,
        *const Inner: PrintValue<U, (), (), (), ()>,
    {
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first = true;
        let mut begin = <T as Begin<U>>::begin(val);
        let end = <T as End_2<U>>::end(val);
        while ne_list_const_iterator::<U>(begin, end) {
            let v = begin.deref();
            if !first {
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            <*const Inner as PrintValue<U, (), (), (), ()>>::print_value((*this).inner_domain, v, out, mode);
            __list_const_iterator::<U>::inc(&raw mut begin);
        }
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_corpus_value_list<T: Copy>(
        this: *const Self,
        val: *const list<T, allocator<T>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) where
        *const Inner: PrintValue_2<T>,
    {
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first = true;
        let mut begin = list::<T, allocator<T>>::begin_const(val);
        let end = list::<T, allocator<T>>::end_const(val);
        while ne_list_const_iterator::<T>(begin, end) {
            let v = begin.deref();
            if !first {
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            <*const Inner as PrintValue_2<T>>::print_value((*this).inner_domain, *v, out, mode);
            __list_const_iterator::<T>::inc(&raw mut begin);
        }
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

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
    #[inline]
    pub unsafe fn print_corpus_value_vector(
        this: *const Self,
        val: *const vector<T, allocator<T>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) where
        Inner: arbitrary_impl::GetPrinter<IntegralPrinter>,
        IntegralPrinter: PrintUserValue_2<T>,
    {
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"{".as_ptr()));
        let mut first = true;
        for v in
            rt::each(vector::<T, allocator<T>>::begin_const(val).__i, vector::<T, allocator<T>>::end_const(val).__i)
        {
            if !first {
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
            }
            first = false;
            print_value_3::<Inner, T>((*this).inner_domain, *v, out, mode);
        }
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

#[inline]
pub unsafe fn consume_file_and_line_number(v: *mut basic_string_view<i8, CharTraitsI8>) {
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
        basic_string_view::<i8, CharTraitsI8>::remove_prefix(v, pos);
        return;
    }
}

pub unsafe fn get_function_name<F: Copy>(
    ret: *mut basic_string<i8>,
    f: *const F,
    default_name: basic_string_view<i8, CharTraitsI8>,
) {
    <basic_string<i8>>::construct_with_t(ret, default_name, rt::zeroed!(allocator<i8>));
}

pub unsafe fn get_function_name_fn<T: Copy, U: Copy>(
    ret: *mut basic_string<i8>,
    f: Option<unsafe fn(*mut T, *const U)>,
    default_name: basic_string_view<i8, CharTraitsI8>,
) {
    {
        rt::local!(buffer, [i8; 1024]);
        if symbolize(rt::fn_address(f) as *const rt::c_void, buffer as *mut i8, size_of::<[i8; 1024]>() as i32) {
            let mut v = basic_string_view::<i8, CharTraitsI8>::from_s(buffer as *const i8);
            consume_suffix(
                &raw mut v,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"()".as_ptr(),
                    __size: 2,
                    _of: std::marker::PhantomData,
                },
            );
            consume_file_and_line_number(&raw mut v);
            consume_unnecessary_namespace_prefix(&raw mut v);
            <basic_string<i8>>::construct_with_t(ret, v, rt::zeroed!(allocator<i8>));
            return;
        }
    }
    <basic_string<i8>>::construct_with_t(ret, default_name, rt::zeroed!(allocator<i8>));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinter<Mapper, Inner0> {
    pub mapper: *const Mapper,
    pub inner: *const tuple<Inner0>,
    pub map_fn_name: basic_string_view<i8, CharTraitsI8>,
}

pub type MappedPrinterBool = MappedPrinter<ArbitraryJsonPrimitiveClosure<bool>, ArbitraryImplBool>;

pub type MappedPrinterF64 = MappedPrinter<ArbitraryJsonPrimitiveClosure<f64>, ArbitraryImplF64>;

pub type MappedPrinterStringBasicString =
    MappedPrinter<ArbitraryJsonPrimitiveClosure<basic_string<i8>>, ArbitraryImplString>;

pub type MappedPrinterI8 = MappedPrinter<ArbitraryBytesClosure<u8>, InRangeImpl<i8>>;

pub type MappedPrinterI8_2 = MappedPrinter<ArbitraryBytesClosure<u16>, InRangeImpl<i8>>;

pub type MappedPrinterI8InRangeImpl_2 = MappedPrinter<ArbitraryBytesClosure<u8>, OneOfImplI8>;

pub type MappedPrinterI8InRangeImpl = MappedPrinter<ArbitraryBytesClosure<u16>, OneOfImplI8>;

pub type MappedPrinterU32 = MappedPrinter<ArbitraryFloat32Closure, ArbitraryImpl<u32>>;

pub type MappedPrinterI32 = MappedPrinter<ArbitraryBinopStructureClosure, InRangeImpl<i32>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinterU8 {
    pub mapper: *const ExtMulPairwiseTreeClosure,
    pub inner: *const TupleWasmOpcodeElementOfImplU8,
    pub map_fn_name: basic_string_view<i8, CharTraitsI8>,
}

pub type MappedPrinterNumType =
    MappedPrinter<ConstructorOfClosureValType<AggregateOfImplValueType>, AggregateOfImplValueType>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinterConstructorOfClosure<Mapper, Inner0, Inner1, Inner2> {
    pub mapper: *const Mapper,
    pub inner: *const tuple_3<Inner0, Inner1, Inner2>,
    pub map_fn_name: basic_string_view<i8, CharTraitsI8>,
}

pub type MappedPrinterArbitraryBinopStructureClosure =
    MappedPrinterConstructorOfClosure<ConstructorOfClosureFuzzBinopOp, InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>;

pub type MappedPrinterNullability = MappedPrinterConstructorOfClosure<
    ConstructorOfClosureRefType,
    VariantOfImplGenericKind,
    ElementOfImplSharedFlag,
    ElementOfImpl<Nullability>,
>;

pub type MappedPrinterU32ElementOfImplOneOfImpl = MappedPrinterConstructorOfClosure<
    ConstructorOfClosureSubType,
    VariantOfImplFunctionType,
    ArbitraryImplBool,
    OneOfImplU32,
>;

pub type MappedPrinterNumTypeVariant =
    MappedPrinter<ConstructorOfClosureValType<VariantOfImplNumType>, VariantOfImplNumType>;

pub type MappedPrinterStringMap = MappedPrinter<
    Option<unsafe fn(*mut Value, *const MapValueString)>,
    AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
>;

pub type MappedPrinterValueVector =
    MappedPrinter<Option<unsafe fn(*mut Value, *const VectorValueAllocator)>, SequenceContainerOfImplValue>;

pub type MappedPrinterValue = MappedPrinter<Option<unsafe fn(*mut basic_string<i8>, *const Value)>, Domain<Value>>;

impl<T: Copy, Inner0: Copy> MappedPrinter<ArbitraryJsonPrimitiveClosure<T>, Inner0> {
    #[inline]
    pub unsafe fn print_corpus_value_tuple<U: Copy>(
        this: *const Self,
        corpus_value: *const tuple<T>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) where
        ArbitraryJsonPrimitiveClosure<T>: json_unittest::Call<T>,
        *const Inner0: PrintValue_2<T>,
    {
        let mut value = rt::room!(Value);
        apply_index_1_2::<
            Value,
            MappedPrinterPrintCorpusValueClosure_2<ArbitraryJsonPrimitiveClosure<T>, Inner0, tuple<T>>,
            U,
            (),
            (),
            (),
        >(
            &raw mut value,
            MappedPrinterPrintCorpusValueClosure_2::<ArbitraryJsonPrimitiveClosure<T>, Inner0, tuple<T>> {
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
                let default_name: basic_string_view<i8, CharTraitsI8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t, basic_string<i8>);
                    format::<524292, basic_string<i8>>(out, &FormatSpecTemplate::<524292>::new(c"%s(".as_ptr()), {
                        get_function_name::<ArbitraryJsonPrimitiveClosure<T>>(t.p(), (*this).mapper, default_name);
                        t.live()
                    });
                }
                let print_one =
                    MappedPrinterPrintCorpusValueClosure_3::<ArbitraryJsonPrimitiveClosure<T>, Inner0, tuple<T>> {
                        out: &raw mut out,
                        this_: this,
                        corpus_value,
                        mode: &raw mut mode,
                    };
                apply_index_print_corpus_value_closure_1_7::<ArbitraryJsonPrimitiveClosure<T>, Inner0, T>(
                    MappedPrinterPrintCorpusValueClosure::<ArbitraryJsonPrimitiveClosure<T>, Inner0, tuple<T>> {
                        print_one: &raw const print_one,
                    },
                );
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c")".as_ptr()));
            }
        }
    }
}

impl MappedPrinterStringBasicString {
    #[inline]
    pub unsafe fn print_corpus_value_string(
        this: *const Self,
        corpus_value: *const tuple<basic_string<i8>>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut value = rt::room!(Value);
        apply_index_print_corpus_value_closure_1_3(
            &raw mut value,
            MappedPrinterPrintCorpusValueClosureStringBasicString { this_: this, corpus_value },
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
                let default_name: basic_string_view<i8, CharTraitsI8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t, basic_string<i8>);
                    format::<524292, basic_string<i8>>(out, &FormatSpecTemplate::<524292>::new(c"%s(".as_ptr()), {
                        get_function_name::<ArbitraryJsonPrimitiveClosure<basic_string<i8>>>(
                            t.p(),
                            (*this).mapper,
                            default_name,
                        );
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosureStringBasicString_2 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                apply_index_print_corpus_value_closure_1_11(MappedPrinterPrintCorpusValueClosureStringBasicString_3 {
                    print_one: &raw const print_one,
                });
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c")".as_ptr()));
            }
        }
    }
}

impl<Mapper: Copy, Inner0: Copy> MappedPrinter<Mapper, Inner0> {
    #[inline]
    pub unsafe fn print_corpus_value<T: Copy, U: Copy>(
        this: *const Self,
        corpus_value: *const tuple<T>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) where
        MappedPrinterPrintCorpusValueClosure_2<Mapper, Inner0, tuple<T>>: ApplyIndex_9<U>,
        MappedPrinterPrintCorpusValueClosure<Mapper, Inner0, tuple<T>>: ApplyIndex_10,
    {
        let value = <MappedPrinterPrintCorpusValueClosure_2<Mapper, Inner0, tuple<T>> as ApplyIndex_9<U>>::apply_index(
            MappedPrinterPrintCorpusValueClosure_2::<Mapper, Inner0, tuple<T>> { this_: this, corpus_value },
        );
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                UnknownPrinter::print_user_value::<U>(&mut autodetect_type_printer_2(), &raw const value, out, mode);
            }
            PrintMode::SourceCode => {
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: basic_string_view<i8, CharTraitsI8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t, basic_string<i8>);
                    format::<524292, basic_string<i8>>(out, &FormatSpecTemplate::<524292>::new(c"%s(".as_ptr()), {
                        get_function_name::<Mapper>(t.p(), (*this).mapper, default_name);
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosure_3::<Mapper, Inner0, tuple<T>> {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                <MappedPrinterPrintCorpusValueClosure<Mapper, Inner0, tuple<T>> as ApplyIndex_10>::apply_index(
                    MappedPrinterPrintCorpusValueClosure::<Mapper, Inner0, tuple<T>> {
                        print_one: &raw const print_one,
                    },
                );
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c")".as_ptr()));
            }
        }
    }
}

impl<T: Copy> MappedPrinter<ArbitraryBytesClosure<T>, InRangeImpl<i8>> {
    #[inline]
    pub unsafe fn print_corpus_value_i8_tuple(
        this: *const Self,
        corpus_value: *const tuple<i8>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) where
        ArbitraryBytesClosure<T>: regexp_fuzzer::Call<i8, T>,
        IntegralPrinter: PrintUserValue_2<T>,
    {
        let value = apply_index_1::<
            MappedPrinterPrintCorpusValueClosure_2<ArbitraryBytesClosure<T>, InRangeImpl<i8>, tuple<i8>>,
            T,
            (),
            (),
        >(MappedPrinterPrintCorpusValueClosure_2::<
            ArbitraryBytesClosure<T>,
            InRangeImpl<i8>,
            tuple<i8>,
        > {
            this_: this,
            corpus_value,
        });
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                <IntegralPrinter as PrintUserValue_2<T>>::print_user_value(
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
                    <IntegralPrinter as PrintUserValue_2<T>>::print_user_value(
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
                let default_name: basic_string_view<i8, CharTraitsI8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t, basic_string<i8>);
                    format::<524292, basic_string<i8>>(out, &FormatSpecTemplate::<524292>::new(c"%s(".as_ptr()), {
                        get_function_name::<ArbitraryBytesClosure<T>>(t.p(), (*this).mapper, default_name);
                        t.live()
                    });
                }
                let print_one =
                    MappedPrinterPrintCorpusValueClosure_3::<ArbitraryBytesClosure<T>, InRangeImpl<i8>, tuple<i8>> {
                        out: &raw mut out,
                        this_: this,
                        corpus_value,
                        mode: &raw mut mode,
                    };
                apply_index_print_corpus_value_closure_1_7::<ArbitraryBytesClosure<T>, InRangeImpl<i8>, i8>(
                    MappedPrinterPrintCorpusValueClosure::<ArbitraryBytesClosure<T>, InRangeImpl<i8>, tuple<i8>> {
                        print_one: &raw const print_one,
                    },
                );
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c")".as_ptr()));
            }
        }
    }
}

impl<T: Copy> MappedPrinter<ArbitraryBytesClosure<T>, OneOfImplI8> {
    #[inline]
    pub unsafe fn print_corpus_value_i8_variant_tuple(
        this: *const Self,
        corpus_value: *const tuple<VariantElementOfImplCorpusTypeI8>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) where
        ArbitraryBytesClosure<T>: regexp_fuzzer::Call<i8, T>,
        IntegralPrinter: PrintUserValue_2<T>,
        MappedPrinterPrintCorpusValueClosure<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            tuple<VariantElementOfImplCorpusTypeI8>,
        >: ApplyIndex_16,
    {
        let value = apply_index_print_corpus_value_closure_1_4::<T>(MappedPrinterPrintCorpusValueClosure_2::<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            tuple<VariantElementOfImplCorpusTypeI8>,
        > {
            this_: this,
            corpus_value,
        });
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                <IntegralPrinter as PrintUserValue_2<T>>::print_user_value(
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
                    <IntegralPrinter as PrintUserValue_2<T>>::print_user_value(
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
                let default_name: basic_string_view<i8, CharTraitsI8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t, basic_string<i8>);
                    format::<524292, basic_string<i8>>(out, &FormatSpecTemplate::<524292>::new(c"%s(".as_ptr()), {
                        get_function_name::<ArbitraryBytesClosure<T>>(t.p(), (*this).mapper, default_name);
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosure_3::<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    tuple<VariantElementOfImplCorpusTypeI8>,
                > {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                <MappedPrinterPrintCorpusValueClosure<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    tuple<VariantElementOfImplCorpusTypeI8>,
                > as ApplyIndex_16>::apply_index(MappedPrinterPrintCorpusValueClosure::<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    tuple<VariantElementOfImplCorpusTypeI8>,
                > {
                    print_one: &raw const print_one,
                });
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c")".as_ptr()));
            }
        }
    }
}

impl MappedPrinterU32 {
    #[inline]
    pub unsafe fn print_corpus_value_u32(
        this: *const Self,
        corpus_value: *const tuple<u32>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = apply_index_1::<MappedPrinterPrintCorpusValueClosureU32, Float32, (), ()>(
            MappedPrinterPrintCorpusValueClosureU32 { this_: this, corpus_value },
        );
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                CustomPrinter::print_user_value::<Float32>(
                    &mut autodetect_type_printer_5(),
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
                        &mut autodetect_type_printer_5(),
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
                let default_name: basic_string_view<i8, CharTraitsI8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t, basic_string<i8>);
                    format::<524292, basic_string<i8>>(out, &FormatSpecTemplate::<524292>::new(c"%s(".as_ptr()), {
                        get_function_name::<ArbitraryFloat32Closure>(t.p(), (*this).mapper, default_name);
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosureU32_2 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                apply_index_print_corpus_value_closure_1_7::<ArbitraryFloat32Closure, ArbitraryImpl<u32>, u32>(
                    MappedPrinterPrintCorpusValueClosureU32_3 { print_one: &raw const print_one },
                );
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c")".as_ptr()));
            }
        }
    }
}

impl MappedPrinterI32 {
    #[inline]
    pub unsafe fn print_corpus_value_i32_tuple(
        this: *const Self,
        corpus_value: *const tuple<i32>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = apply_index_1::<MappedPrinterPrintCorpusValueClosureI32, bool, (), ()>(
            MappedPrinterPrintCorpusValueClosureI32 { this_: this, corpus_value },
        );
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                IntegralPrinter::print_user_value_bool(&autodetect_type_printer(), value, out, mode);
            }
            PrintMode::SourceCode => 'switch: {
                if (*this).map_fn_name.empty() {
                    // Fall back on printing the user value if the mapping function is
                    // unknown (e.g. a lambda) and the value has a useful printer.
                    IntegralPrinter::print_user_value_bool(&autodetect_type_printer(), value, out, mode);
                    break 'switch;
                }
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: basic_string_view<i8, CharTraitsI8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t, basic_string<i8>);
                    format::<524292, basic_string<i8>>(out, &FormatSpecTemplate::<524292>::new(c"%s(".as_ptr()), {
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
                apply_index_print_corpus_value_closure_1_7::<ArbitraryBinopStructureClosure, InRangeImpl<i32>, i32>(
                    MappedPrinterPrintCorpusValueClosureI32_3 { print_one: &raw const print_one },
                );
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c")".as_ptr()));
            }
        }
    }
}

impl MappedPrinter<ArbitrarySimdClosure, AggregateOfImplI32ArbitraryImplI32> {
    #[inline]
    pub unsafe fn print_corpus_value_i32_array_tuple(
        this: *const Self,
        corpus_value: *const TupleI32Array,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = apply_index_print_corpus_value_closure_1_2(MappedPrinterPrintCorpusValueClosureI32Array {
            this_: this,
            corpus_value,
        });
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                CustomPrinter::print_user_value::<Simd128>(
                    &mut autodetect_type_printer_5(),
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
                        &mut autodetect_type_printer_5(),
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
                let default_name: basic_string_view<i8, CharTraitsI8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t, basic_string<i8>);
                    format::<524292, basic_string<i8>>(out, &FormatSpecTemplate::<524292>::new(c"%s(".as_ptr()), {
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
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c")".as_ptr()));
            }
        }
    }
}

impl MappedPrinterU8 {
    #[inline]
    pub unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const TupleElementOfImplCorpusTypeU8U8,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = apply_index_13_2::<MappedPrinterPrintCorpusValueClosureWasmOpcode_2, FuzzExtMulPairwiseTree>(
            MappedPrinterPrintCorpusValueClosureWasmOpcode_2 { this_: this, corpus_value },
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
                let default_name: basic_string_view<i8, CharTraitsI8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t, basic_string<i8>);
                    format::<524292, basic_string<i8>>(out, &FormatSpecTemplate::<524292>::new(c"%s(".as_ptr()), {
                        get_function_name::<ExtMulPairwiseTreeClosure>(t.p(), (*this).mapper, default_name);
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosureWasmOpcode {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                apply_index_13::<MappedPrinterPrintCorpusValueClosureWasmOpcode_3>(
                    MappedPrinterPrintCorpusValueClosureWasmOpcode_3 { print_one: &raw const print_one },
                );
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c")".as_ptr()));
            }
        }
    }
}

impl MappedPrinterArbitraryBinopStructureClosure {
    #[inline]
    pub unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const TupleI32I32Tuple,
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
                let default_name: basic_string_view<i8, CharTraitsI8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t, basic_string<i8>);
                    format::<524292, basic_string<i8>>(out, &FormatSpecTemplate::<524292>::new(c"%s(".as_ptr()), {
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
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c")".as_ptr()));
            }
        }
    }
}

impl MappedPrinterNullability {
    #[inline]
    pub unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let value = apply_index_3_2::<MappedPrinterPrintCorpusValueClosureSharedFlag, RefType>(
            MappedPrinterPrintCorpusValueClosureSharedFlag { this_: this, corpus_value },
        );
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
                let default_name: basic_string_view<i8, CharTraitsI8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t, basic_string<i8>);
                    format::<524292, basic_string<i8>>(out, &FormatSpecTemplate::<524292>::new(c"%s(".as_ptr()), {
                        get_function_name::<ConstructorOfClosureRefType>(t.p(), (*this).mapper, default_name);
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosureSharedFlag_2 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                apply_index_print_corpus_value_closure_3_2(MappedPrinterPrintCorpusValueClosureSharedFlag_3 {
                    print_one: &raw const print_one,
                });
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c")".as_ptr()));
            }
        }
    }
}

impl MappedPrinterU32ElementOfImplOneOfImpl {
    #[inline]
    pub unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const TupleBoolElementOfImplCorpusType,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut value = rt::room!(SubType);
        apply_index_3::<SubType, MappedPrinterPrintCorpusValueClosureBoolArbitraryImpl, ()>(
            &raw mut value,
            MappedPrinterPrintCorpusValueClosureBoolArbitraryImpl { this_: this, corpus_value },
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
                let default_name: basic_string_view<i8, CharTraitsI8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t, basic_string<i8>);
                    format::<524292, basic_string<i8>>(out, &FormatSpecTemplate::<524292>::new(c"%s(".as_ptr()), {
                        get_function_name::<ConstructorOfClosureSubType>(t.p(), (*this).mapper, default_name);
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosureBoolArbitraryImpl_2 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                apply_index_print_corpus_value_closure_3_3(MappedPrinterPrintCorpusValueClosureBoolArbitraryImpl_3 {
                    print_one: &raw const print_one,
                });
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c")".as_ptr()));
            }
        }
    }
}

impl<T: Copy, Inner0: Copy> MappedPrinter<Option<unsafe fn(*mut Value, *const T)>, Inner0> {
    #[inline]
    pub unsafe fn print_corpus_value_list_tuple<U: Copy, V: Copy>(
        this: *const Self,
        corpus_value: *const tuple<list<U, allocator<U>>>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) where
        T: rt::Destroy,
        ContainerOfImplBase<Inner0, T, V, list<U, allocator<U>>>: GetValue<T, list<U, allocator<U>>>,
        MappedPrinterPrintCorpusValueClosure<
            Option<unsafe fn(*mut Value, *const T)>,
            Inner0,
            tuple<list<U, allocator<U>>>,
        >: ApplyIndex_15,
    {
        let mut value = rt::room!(Value);
        apply_index_1_2::<
            Value,
            MappedPrinterPrintCorpusValueClosure_2<
                Option<unsafe fn(*mut Value, *const T)>,
                Inner0,
                tuple<list<U, allocator<U>>>,
            >,
            V,
            (),
            (),
            (),
        >(
            &raw mut value,
            MappedPrinterPrintCorpusValueClosure_2::<
                Option<unsafe fn(*mut Value, *const T)>,
                Inner0,
                tuple<list<U, allocator<U>>>,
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
                let default_name: basic_string_view<i8, CharTraitsI8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t, basic_string<i8>);
                    format::<524292, basic_string<i8>>(out, &FormatSpecTemplate::<524292>::new(c"%s(".as_ptr()), {
                        get_function_name_fn::<Value, T>(t.p(), *(*this).mapper, default_name);
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosure_3::<
                    Option<unsafe fn(*mut Value, *const T)>,
                    Inner0,
                    tuple<list<U, allocator<U>>>,
                > {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                <MappedPrinterPrintCorpusValueClosure<
                    Option<unsafe fn(*mut Value, *const T)>,
                    Inner0,
                    tuple<list<U, allocator<U>>>,
                > as ApplyIndex_15>::apply_index(MappedPrinterPrintCorpusValueClosure::<
                    Option<unsafe fn(*mut Value, *const T)>,
                    Inner0,
                    tuple<list<U, allocator<U>>>,
                > {
                    print_one: &raw const print_one,
                });
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c")".as_ptr()));
            }
        }
    }
}

impl MappedPrinterValue {
    #[inline]
    pub unsafe fn print_corpus_value_copyable_any(
        this: *const Self,
        corpus_value: *const tuple<CopyableAny>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut value = rt::room!(basic_string<i8>);
        apply_index_1_2::<basic_string<i8>, MappedPrinterPrintCorpusValueClosureCopyableAny, (), (), (), ()>(
            &raw mut value,
            MappedPrinterPrintCorpusValueClosureCopyableAny { this_: this, corpus_value },
        );
        let _value = rt::guard(&raw mut value);
        match mode {
            PrintMode::HumanReadable => {
                // In human readable mode we try and print the user value.
                autodetect_type_printer_4().print_user_value_string(&raw const value, out, mode);
            }
            PrintMode::SourceCode => {
                // In source code mode we print the mapping expression.
                // This should give a better chance of valid code, given that the result
                // of the mapping function can easily be a user defined type we can't
                // generate otherwise.
                let default_name: basic_string_view<i8, CharTraitsI8> = if (*this).map_fn_name.empty() {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"<MAPPING_FUNCTION>".as_ptr(),
                        __size: 18,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    (*this).map_fn_name
                };
                {
                    rt::temp!(t, basic_string<i8>);
                    format::<524292, basic_string<i8>>(out, &FormatSpecTemplate::<524292>::new(c"%s(".as_ptr()), {
                        get_function_name_fn::<basic_string<i8>, Value>(t.p(), *(*this).mapper, default_name);
                        t.live()
                    });
                }
                let print_one = MappedPrinterPrintCorpusValueClosureCopyableAny_2 {
                    out: &raw mut out,
                    this_: this,
                    corpus_value,
                    mode: &raw mut mode,
                };
                apply_index_print_corpus_value_closure_1_6(MappedPrinterPrintCorpusValueClosureCopyableAny_3 {
                    print_one: &raw const print_one,
                });
                format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c")".as_ptr()));
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinterPrintCorpusValueClosure_2<Mapper, Inner0, CorpusT> {
    pub this_: *const MappedPrinter<Mapper, Inner0>,
    pub corpus_value: *const CorpusT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinterPrintCorpusValueClosureConstructorOfClosure_2<Mapper, Inner0, Inner1, Inner2, CorpusT> {
    pub this_: *const MappedPrinterConstructorOfClosure<Mapper, Inner0, Inner1, Inner2>,
    pub corpus_value: *const CorpusT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinterPrintCorpusValueClosureWasmOpcode_2 {
    pub this_: *const MappedPrinterU8,
    pub corpus_value: *const TupleElementOfImplCorpusTypeU8U8,
}

impl<T: Copy, Inner0: Copy> MappedPrinterPrintCorpusValueClosure_2<ArbitraryJsonPrimitiveClosure<T>, Inner0, tuple<T>> {
    #[inline]
    pub unsafe fn call_usize<U: Copy>(ret: *mut Value, this: *const Self, i: integral_constant<usize>)
    where
        ArbitraryJsonPrimitiveClosure<T>: json_unittest::Call<T>,
    {
        <ArbitraryJsonPrimitiveClosure<T> as json_unittest::Call<T>>::call(
            ret,
            (*(*this).this_).mapper,
            DomainBase::<Inner0, T, T, U, U>::get_value(
                get_t::<Inner0>((*(*this).this_).inner) as *const DomainBase<Inner0, T, T, U, U>,
                *get_t::<T>((*this).corpus_value),
            ),
        );
    }
}

impl MappedPrinterPrintCorpusValueClosureStringBasicString {
    #[inline]
    pub unsafe fn call_string(ret: *mut Value, this: *const Self, i: integral_constant<usize>) {
        {
            rt::temp!(t, basic_string<i8>);
            ArbitraryJsonPrimitiveClosure::<basic_string<i8>>::call(ret, (*(*this).this_).mapper, {
                ContainerOfImplBaseI8CharTraits::get_value_2(
                    t.p(),
                    get_t::<ArbitraryImplString>((*(*this).this_).inner) as *const ContainerOfImplBaseI8CharTraits,
                    get_t::<basic_string<i8>>((*this).corpus_value),
                );
                t.live()
            });
        }
    }
}

impl<Mapper: Copy, Inner0: Copy, T: Copy> MappedPrinterPrintCorpusValueClosure_2<Mapper, Inner0, tuple<T>> {
    #[inline]
    pub unsafe fn call_usize_2<U: Copy, V: Copy>(this: *const Self, i: integral_constant<usize>) -> U
    where
        Mapper: regexp_fuzzer::Call_2<V, U>,
        Inner0: aggregate_of_impl::GetValue<T, V, ()>,
    {
        <Mapper as regexp_fuzzer::Call_2<V, U>>::call(
            (*(*this).this_).mapper,
            <Inner0 as aggregate_of_impl::GetValue<T, V, ()>>::get_value(
                get_t::<Inner0>((*(*this).this_).inner),
                get_t::<T>((*this).corpus_value),
            ),
        )
    }

    #[inline]
    pub unsafe fn call<U: Copy>(this: *const Self, i: integral_constant<usize>) -> U
    where
        Mapper: regexp_fuzzer::Call<T, U>,
    {
        <Mapper as regexp_fuzzer::Call<T, U>>::call(
            (*(*this).this_).mapper,
            DomainBase::<Inner0, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::get_value(
                get_t::<Inner0>((*(*this).this_).inner)
                    as *const DomainBase<Inner0, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>,
                *get_t::<T>((*this).corpus_value),
            ),
        )
    }
}

impl<T: Copy>
    MappedPrinterPrintCorpusValueClosure_2<
        ArbitraryBytesClosure<T>,
        OneOfImplI8,
        tuple<VariantElementOfImplCorpusTypeI8>,
    >
{
    #[inline]
    pub unsafe fn call_usize_3(this: *const Self, i: integral_constant<usize>) -> T
    where
        ArbitraryBytesClosure<T>: regexp_fuzzer::Call<i8, T>,
    {
        <ArbitraryBytesClosure<T> as regexp_fuzzer::Call<i8, T>>::call(
            (*(*this).this_).mapper,
            OneOfImplI8::get_value(
                get_t::<OneOfImplI8>((*(*this).this_).inner),
                get_t::<VariantElementOfImplCorpusTypeI8>((*this).corpus_value),
            ),
        )
    }
}

impl MappedPrinterPrintCorpusValueClosureI32Array {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, i: integral_constant<usize>) -> Simd128 {
        ArbitrarySimdClosure::call(
            (*(*this).this_).mapper,
            AggregateOfImplI32ArbitraryImplI32::get_value_i32_array(
                get_t::<AggregateOfImplI32ArbitraryImplI32>((*(*this).this_).inner),
                *get_t::<array<i32, 4>>((*this).corpus_value),
            ),
        )
    }
}

impl MappedPrinterPrintCorpusValueClosureWasmOpcode_2 {
    #[inline]
    pub unsafe fn call(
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
                get_t_0_7::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*(*this).this_).inner),
                *get_t_0_7::<ElementOfImplCorpusType, u8, bool>((*this).corpus_value),
            ),
            ElementOfImplWasmOpcode::get_value(
                get_t_1_6::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*(*this).this_).inner),
                *get_t_1_6::<ElementOfImplCorpusType, u8, bool>((*this).corpus_value),
            ),
            DomainBaseU8InRangeImpl::get_value(
                get_t_2_7::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*(*this).this_).inner)
                    as *const DomainBaseU8InRangeImpl,
                *get_t_2_7::<ElementOfImplCorpusType, u8, bool>((*this).corpus_value),
            ),
            DomainBaseU8InRangeImpl::get_value(
                get_t_3_6::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*(*this).this_).inner)
                    as *const DomainBaseU8InRangeImpl,
                *get_t_3_6::<ElementOfImplCorpusType, u8, bool>((*this).corpus_value),
            ),
            ElementOfImplWasmOpcode::get_value(
                get_t_4_4::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*(*this).this_).inner),
                *get_t_4_4::<ElementOfImplCorpusType, u8, bool>((*this).corpus_value),
            ),
            ElementOfImplWasmOpcode::get_value(
                get_t_5_4::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*(*this).this_).inner),
                *get_t_5_4::<ElementOfImplCorpusType, u8, bool>((*this).corpus_value),
            ),
            DomainBaseU8InRangeImpl::get_value(
                get_t_6_2::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*(*this).this_).inner)
                    as *const DomainBaseU8InRangeImpl,
                *get_t_6_2::<ElementOfImplCorpusType, u8, bool>((*this).corpus_value),
            ),
            DomainBaseU8InRangeImpl::get_value(
                get_t_7_2::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*(*this).this_).inner)
                    as *const DomainBaseU8InRangeImpl,
                *get_t_7_2::<ElementOfImplCorpusType, u8, bool>((*this).corpus_value),
            ),
            ElementOfImplWasmOpcode::get_value(
                get_t_8_2::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*(*this).this_).inner),
                *get_t_8_2::<ElementOfImplCorpusType, u8, bool>((*this).corpus_value),
            ),
            DomainBaseU8InRangeImpl::get_value(
                get_t_9::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*(*this).this_).inner)
                    as *const DomainBaseU8InRangeImpl,
                *get_t_9::<ElementOfImplCorpusType, u8, bool>((*this).corpus_value),
            ),
            DomainBaseBoolArbitraryImpl::get_value(
                get_t_10::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*(*this).this_).inner)
                    as *const DomainBaseBoolArbitraryImpl,
                *get_t_10::<ElementOfImplCorpusType, u8, bool>((*this).corpus_value),
            ),
            ElementOfImplWasmOpcode::get_value(
                get_t_11::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*(*this).this_).inner),
                *get_t_11::<ElementOfImplCorpusType, u8, bool>((*this).corpus_value),
            ),
            DomainBaseBoolArbitraryImpl::get_value(
                get_t_12::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>((*(*this).this_).inner)
                    as *const DomainBaseBoolArbitraryImpl,
                *get_t_12::<ElementOfImplCorpusType, u8, bool>((*this).corpus_value),
            ),
        )
    }
}

impl MappedPrinterPrintCorpusValueClosureI32InRangeImpl {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> FuzzBinopOp {
        ConstructorOfClosureFuzzBinopOp::call(
            (*(*this).this_).mapper,
            DomainBaseI32InRangeImpl::get_value(
                get_t_0_2::<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>((*(*this).this_).inner)
                    as *const DomainBaseI32InRangeImpl,
                *get_t_0_2::<i32, i32, tuple<i32>>((*this).corpus_value),
            ),
            DomainBaseI32InRangeImpl::get_value(
                get_t_1::<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>((*(*this).this_).inner)
                    as *const DomainBaseI32InRangeImpl,
                *get_t_1::<i32, i32, tuple<i32>>((*this).corpus_value),
            ),
            MapImplI32::get_value(
                get_t_2_2::<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>((*(*this).this_).inner),
                get_t_2_2::<i32, i32, tuple<i32>>((*this).corpus_value),
            ),
        )
    }
}

impl MappedPrinterPrintCorpusValueClosureSharedFlag {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> RefType {
        ConstructorOfClosureRefType::call(
            (*(*this).this_).mapper,
            VariantOfImplGenericKind::get_value(
                get_t_0_2::<VariantOfImplGenericKind, ElementOfImplSharedFlag, ElementOfImpl<Nullability>>(
                    (*(*this).this_).inner,
                ),
                get_t_0_2::<VariantU32ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType>(
                    (*this).corpus_value,
                ),
            ),
            ElementOfImplSharedFlag::get_value(
                get_t_1::<VariantOfImplGenericKind, ElementOfImplSharedFlag, ElementOfImpl<Nullability>>(
                    (*(*this).this_).inner,
                ),
                *get_t_1::<VariantU32ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType>(
                    (*this).corpus_value,
                ),
            ),
            <ElementOfImpl<Nullability>>::get_value(
                get_t_2_2::<VariantOfImplGenericKind, ElementOfImplSharedFlag, ElementOfImpl<Nullability>>(
                    (*(*this).this_).inner,
                ),
                *get_t_2_2::<VariantU32ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType>(
                    (*this).corpus_value,
                ),
            ),
        )
    }
}

impl MappedPrinterPrintCorpusValueClosureBoolArbitraryImpl {
    #[inline]
    pub unsafe fn call(
        ret: *mut SubType,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, VariantStructType);
            ConstructorOfClosureSubType::call(
                ret,
                (*(*this).this_).mapper,
                {
                    VariantOfImplFunctionType::get_value(
                        t.p(),
                        get_t_0_2::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>((*(*this).this_).inner),
                        get_t_0_2::<
                            VariantTupleVariantTupleVariantTupleListTuple,
                            bool,
                            VariantU32ElementOfImplCorpusType,
                        >((*this).corpus_value),
                    );
                    t.live()
                },
                &mut DomainBaseBoolArbitraryImpl::get_value(
                    get_t_1::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>((*(*this).this_).inner)
                        as *const DomainBaseBoolArbitraryImpl,
                    *get_t_1::<VariantTupleVariantTupleVariantTupleListTuple, bool, VariantU32ElementOfImplCorpusType>(
                        (*this).corpus_value,
                    ),
                ),
                &mut OneOfImplU32::get_value(
                    get_t_2_2::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>((*(*this).this_).inner),
                    get_t_2_2::<VariantTupleVariantTupleVariantTupleListTuple, bool, VariantU32ElementOfImplCorpusType>(
                        (*this).corpus_value,
                    ),
                ),
            );
        }
    }
}

impl MappedPrinterPrintCorpusValueClosureElementOfImplCorpusTypeTupleVariant {
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type(this: *const Self, i: integral_constant<usize>) -> ValType {
        ConstructorOfClosureValType::<VariantOfImplNumType>::call(
            (*(*this).this_).mapper,
            &mut VariantOfImplNumType::get_value(
                get_t::<VariantOfImplNumType>((*(*this).this_).inner),
                get_t::<VariantElementOfImplCorpusTypeVariantTuple>((*this).corpus_value),
            ),
        )
    }
}

impl<T: Copy, Inner0: Copy, U: Copy>
    MappedPrinterPrintCorpusValueClosure_2<
        Option<unsafe fn(*mut Value, *const T)>,
        Inner0,
        tuple<list<U, allocator<U>>>,
    >
{
    #[inline]
    pub unsafe fn call_usize_4<V: Copy>(ret: *mut Value, this: *const Self, i: integral_constant<usize>)
    where
        T: rt::Destroy,
        ContainerOfImplBase<Inner0, T, V, list<U, allocator<U>>>: GetValue<T, list<U, allocator<U>>>,
    {
        {
            rt::temp!(t, T);
            rt::known(*(*(*this).this_).mapper)(ret, {
                <ContainerOfImplBase<Inner0, T, V, list<U, allocator<U>>> as GetValue<T, list<U, allocator<U>>>>::get_value(t.p(), get_t::<Inner0>((*(*this).this_).inner) as *const ContainerOfImplBase<Inner0, T, V, list<U, allocator<U>>>, get_t::<list<U, allocator<U>>>((*this).corpus_value));
                t.live()
            });
        }
    }
}

impl MappedPrinterPrintCorpusValueClosureCopyableAny {
    #[inline]
    pub unsafe fn call_copyable_any(ret: *mut basic_string<i8>, this: *const Self, i: integral_constant<usize>) {
        {
            rt::temp!(t, Value);
            rt::known(*(*(*this).this_).mapper)(ret, {
                Domain::<Value>::get_value_copyable_any(
                    t.p(),
                    get_t::<Domain<Value>>((*(*this).this_).inner),
                    get_t::<CopyableAny>((*this).corpus_value),
                );
                t.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinterPrintCorpusValueClosure_3<Mapper, Inner0, CorpusT> {
    pub out: *mut FormatRawSink,
    pub this_: *const MappedPrinter<Mapper, Inner0>,
    pub corpus_value: *const CorpusT,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinterPrintCorpusValueClosureConstructorOfClosure<Mapper, Inner0, Inner1, Inner2, CorpusT> {
    pub out: *mut FormatRawSink,
    pub this_: *const MappedPrinterConstructorOfClosure<Mapper, Inner0, Inner1, Inner2>,
    pub corpus_value: *const CorpusT,
    pub mode: *mut PrintMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinterPrintCorpusValueClosureWasmOpcode {
    pub out: *mut FormatRawSink,
    pub this_: *const MappedPrinterU8,
    pub corpus_value: *const TupleElementOfImplCorpusTypeU8U8,
    pub mode: *mut PrintMode,
}

impl<Mapper: Copy, Inner0: Copy, T: Copy> MappedPrinterPrintCorpusValueClosure_3<Mapper, Inner0, tuple<T>> {
    #[inline]
    pub unsafe fn call_2(this: *const Self, i: integral_constant<usize>)
    where
        *const Inner0: PrintValue_2<T>,
    {
        if i.to_usize::<0>() != 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        <*const Inner0 as PrintValue_2<T>>::print_value(
            get_t::<Inner0>((*(*this).this_).inner),
            *get_t::<T>((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call<U: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        *const Inner0: PrintValue<T, U, U, U, U>,
    {
        if i.to_usize::<0>() != 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        <*const Inner0 as PrintValue<T, U, U, U, U>>::print_value(
            get_t::<Inner0>((*(*this).this_).inner),
            get_t::<T>((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl MappedPrinterPrintCorpusValueClosureWasmOpcode {
    #[inline]
    pub unsafe fn call<const N: usize, T: Copy, U: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        *const T: PrintValue_2<U>,
        *const TupleWasmOpcodeElementOfImplU8: Get_7<T, N>,
        *const TupleElementOfImplCorpusTypeU8U8: Get_7<U, N>,
    {
        if i.to_usize::<N>() != 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        <*const T as PrintValue_2<U>>::print_value(
            <*const TupleWasmOpcodeElementOfImplU8 as Get_7<T, N>>::get((*(*this).this_).inner),
            *<*const TupleElementOfImplCorpusTypeU8U8 as Get_7<U, N>>::get((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl<T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy>
    MappedPrinterPrintCorpusValueClosureConstructorOfClosure<
        ConstructorOfClosure<T, Inner0, Inner1, Inner2>,
        Inner0,
        Inner1,
        Inner2,
        tuple_3<U, V, W>,
    >
{
    #[inline]
    pub unsafe fn call<const N: usize, X: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        *const X: PrintValue_2<V>,
        *const tuple_3<Inner0, Inner1, Inner2>: Get<*const X, N, Inner0, Inner1, Inner2>,
        *const tuple_3<U, V, W>: Get<*const V, N, U, V, W>,
    {
        if i.to_usize::<N>() != 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        <*const X as PrintValue_2<V>>::print_value(
            <*const tuple_3<Inner0, Inner1, Inner2> as Get<*const X, N, Inner0, Inner1, Inner2>>::get(
                (*(*this).this_).inner,
            ),
            *<*const tuple_3<U, V, W> as Get<*const V, N, U, V, W>>::get((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_2<const N: usize, X: Copy, Y: Copy, Z: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        *const tuple_3<Inner0, Inner1, Inner2>: Get<*const X, N, Inner0, Inner1, Inner2>,
        *const tuple_3<U, V, W>: Get<*const Y, N, U, V, W>,
        X: map_impl::GetPrinter<Z>,
        Z: PrintCorpusValue<Y, ()>,
    {
        if i.to_usize::<N>() != 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        print_value_5::<X, Y, Z, ()>(
            <*const tuple_3<Inner0, Inner1, Inner2> as Get<*const X, N, Inner0, Inner1, Inner2>>::get(
                (*(*this).this_).inner,
            ),
            <*const tuple_3<U, V, W> as Get<*const Y, N, U, V, W>>::get((*this).corpus_value),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinterPrintCorpusValueClosure<Mapper, Inner0, CorpusT> {
    pub print_one: *const MappedPrinterPrintCorpusValueClosure_3<Mapper, Inner0, CorpusT>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinterPrintCorpusValueClosureConstructorOfClosure_3<Mapper, Inner0, Inner1, Inner2, CorpusT> {
    pub print_one:
        *const MappedPrinterPrintCorpusValueClosureConstructorOfClosure<Mapper, Inner0, Inner1, Inner2, CorpusT>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MappedPrinterPrintCorpusValueClosureWasmOpcode_3 {
    pub print_one: *const MappedPrinterPrintCorpusValueClosureWasmOpcode,
}

impl<Mapper: Copy, Inner0: Copy, T: Copy> MappedPrinterPrintCorpusValueClosure<Mapper, Inner0, tuple<T>> {
    #[inline]
    pub unsafe fn call_2(this: *const Self, is: integral_constant<usize>)
    where
        *const Inner0: PrintValue_2<T>,
    {
        MappedPrinterPrintCorpusValueClosure_3::<Mapper, Inner0, tuple<T>>::call_2((*this).print_one, is);
    }

    #[inline]
    pub unsafe fn call<U: Copy>(this: *const Self, is: integral_constant<usize>)
    where
        *const Inner0: PrintValue<T, U, U, U, U>,
    {
        MappedPrinterPrintCorpusValueClosure_3::<Mapper, Inner0, tuple<T>>::call::<U>((*this).print_one, is);
    }
}

impl MappedPrinterPrintCorpusValueClosureWasmOpcode_3 {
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
    ) {
        MappedPrinterPrintCorpusValueClosureWasmOpcode::call::<0, ElementOfImplWasmOpcode, ElementOfImplCorpusType>(
            (*this).print_one,
            is,
        );
        MappedPrinterPrintCorpusValueClosureWasmOpcode::call::<1, ElementOfImplWasmOpcode, ElementOfImplCorpusType>(
            (*this).print_one,
            is_2,
        );
        MappedPrinterPrintCorpusValueClosureWasmOpcode::call::<2, InRangeImpl<u8>, u8>((*this).print_one, is_3);
        MappedPrinterPrintCorpusValueClosureWasmOpcode::call::<3, InRangeImpl<u8>, u8>((*this).print_one, is_4);
        MappedPrinterPrintCorpusValueClosureWasmOpcode::call::<4, ElementOfImplWasmOpcode, ElementOfImplCorpusType>(
            (*this).print_one,
            is_5,
        );
        MappedPrinterPrintCorpusValueClosureWasmOpcode::call::<5, ElementOfImplWasmOpcode, ElementOfImplCorpusType>(
            (*this).print_one,
            is_6,
        );
        MappedPrinterPrintCorpusValueClosureWasmOpcode::call::<6, InRangeImpl<u8>, u8>((*this).print_one, is_7);
        MappedPrinterPrintCorpusValueClosureWasmOpcode::call::<7, InRangeImpl<u8>, u8>((*this).print_one, is_8);
        MappedPrinterPrintCorpusValueClosureWasmOpcode::call::<8, ElementOfImplWasmOpcode, ElementOfImplCorpusType>(
            (*this).print_one,
            is_9,
        );
        MappedPrinterPrintCorpusValueClosureWasmOpcode::call::<9, InRangeImpl<u8>, u8>((*this).print_one, is_10);
        MappedPrinterPrintCorpusValueClosureWasmOpcode::call::<10, ArbitraryImplBool, bool>((*this).print_one, is_11);
        MappedPrinterPrintCorpusValueClosureWasmOpcode::call::<11, ElementOfImplWasmOpcode, ElementOfImplCorpusType>(
            (*this).print_one,
            is_12,
        );
        MappedPrinterPrintCorpusValueClosureWasmOpcode::call::<12, ArbitraryImplBool, bool>((*this).print_one, is_13);
    }
}

impl MappedPrinterPrintCorpusValueClosureI32InRangeImpl_3 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        MappedPrinterPrintCorpusValueClosureI32InRangeImpl_2::call::<0, InRangeImpl<i32>>((*this).print_one, is);
        MappedPrinterPrintCorpusValueClosureI32InRangeImpl_2::call::<1, InRangeImpl<i32>>((*this).print_one, is_2);
        MappedPrinterPrintCorpusValueClosureI32InRangeImpl_2::call_2::<2, MapImplI32, tuple<i32>, MappedPrinterI32>(
            (*this).print_one,
            is_3,
        );
    }
}

impl MappedPrinterPrintCorpusValueClosureSharedFlag_3 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        MappedPrinterPrintCorpusValueClosureSharedFlag_2::call_2::<
            0,
            VariantOfImplGenericKind,
            VariantU32ElementOfImplCorpusType,
            VariantPrinterGenericKind,
        >((*this).print_one, is);
        MappedPrinterPrintCorpusValueClosureSharedFlag_2::call::<1, ElementOfImplSharedFlag>((*this).print_one, is_2);
        MappedPrinterPrintCorpusValueClosureSharedFlag_2::call::<2, ElementOfImpl<Nullability>>(
            (*this).print_one,
            is_3,
        );
    }
}

impl MappedPrinterPrintCorpusValueClosureBoolArbitraryImpl_3 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        MappedPrinterPrintCorpusValueClosureBoolArbitraryImpl_2::call_2::<
            0,
            VariantOfImplFunctionType,
            VariantTupleVariantTupleVariantTupleListTuple,
            VariantPrinterFunctionType,
        >((*this).print_one, is);
        MappedPrinterPrintCorpusValueClosureBoolArbitraryImpl_2::call::<1, ArbitraryImplBool>((*this).print_one, is_2);
        MappedPrinterPrintCorpusValueClosureBoolArbitraryImpl_2::call_2::<
            2,
            OneOfImplU32,
            VariantU32ElementOfImplCorpusType,
            VariantPrinterU32,
        >((*this).print_one, is_3);
    }
}

impl<T: Copy, Inner0: Copy, U: Copy> PrintCorpusValue<tuple<T>, U>
    for MappedPrinter<ArbitraryJsonPrimitiveClosure<T>, Inner0>
where
    ArbitraryJsonPrimitiveClosure<T>: json_unittest::Call<T>,
    *const Inner0: PrintValue_2<T>,
{
    #[inline(always)]
    unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const tuple<T>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        MappedPrinter::<ArbitraryJsonPrimitiveClosure<T>, Inner0>::print_corpus_value_tuple::<U>(
            this,
            corpus_value,
            out,
            mode,
        )
    }
}

impl<T: Copy> PrintCorpusValue<tuple<i8>, ()> for MappedPrinter<ArbitraryBytesClosure<T>, InRangeImpl<i8>>
where
    ArbitraryBytesClosure<T>: regexp_fuzzer::Call<i8, T>,
    IntegralPrinter: PrintUserValue_2<T>,
{
    #[inline(always)]
    unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const tuple<i8>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        MappedPrinter::<ArbitraryBytesClosure<T>, InRangeImpl<i8>>::print_corpus_value_i8_tuple(
            this,
            corpus_value,
            out,
            mode,
        )
    }
}

impl<T: Copy> PrintCorpusValue<tuple<VariantElementOfImplCorpusTypeI8>, ()>
    for MappedPrinter<ArbitraryBytesClosure<T>, OneOfImplI8>
where
    ArbitraryBytesClosure<T>: regexp_fuzzer::Call<i8, T>,
    IntegralPrinter: PrintUserValue_2<T>,
    MappedPrinterPrintCorpusValueClosure<
        ArbitraryBytesClosure<T>,
        OneOfImplI8,
        tuple<VariantElementOfImplCorpusTypeI8>,
    >: ApplyIndex_16,
{
    #[inline(always)]
    unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const tuple<VariantElementOfImplCorpusTypeI8>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        MappedPrinter::<ArbitraryBytesClosure<T>, OneOfImplI8>::print_corpus_value_i8_variant_tuple(
            this,
            corpus_value,
            out,
            mode,
        )
    }
}

impl PrintCorpusValue<tuple<i32>, ()> for MappedPrinterI32 {
    #[inline(always)]
    unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const tuple<i32>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        MappedPrinterI32::print_corpus_value_i32_tuple(this, corpus_value, out, mode)
    }
}

impl PrintCorpusValue<TupleElementOfImplCorpusTypeU8U8, ()> for MappedPrinterU8 {
    #[inline(always)]
    unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const TupleElementOfImplCorpusTypeU8U8,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        MappedPrinterU8::print_corpus_value(this, corpus_value, out, mode)
    }
}

impl PrintCorpusValue<TupleI32I32Tuple, ()> for MappedPrinterArbitraryBinopStructureClosure {
    #[inline(always)]
    unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const TupleI32I32Tuple,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        MappedPrinterArbitraryBinopStructureClosure::print_corpus_value(this, corpus_value, out, mode)
    }
}

impl PrintCorpusValue<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant, ()> for MappedPrinterNullability {
    #[inline(always)]
    unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        MappedPrinterNullability::print_corpus_value(this, corpus_value, out, mode)
    }
}

impl PrintCorpusValue<TupleBoolElementOfImplCorpusType, ()> for MappedPrinterU32ElementOfImplOneOfImpl {
    #[inline(always)]
    unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const TupleBoolElementOfImplCorpusType,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        MappedPrinterU32ElementOfImplOneOfImpl::print_corpus_value(this, corpus_value, out, mode)
    }
}

impl<U: Copy, T: Copy, Inner0: Copy, V: Copy> PrintCorpusValue<tuple<list<U, allocator<U>>>, V>
    for MappedPrinter<Option<unsafe fn(*mut Value, *const T)>, Inner0>
where
    T: rt::Destroy,
    ContainerOfImplBase<Inner0, T, V, list<U, allocator<U>>>: GetValue<T, list<U, allocator<U>>>,
    MappedPrinterPrintCorpusValueClosure<Option<unsafe fn(*mut Value, *const T)>, Inner0, tuple<list<U, allocator<U>>>>:
        ApplyIndex_15,
{
    #[inline(always)]
    unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const tuple<list<U, allocator<U>>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        MappedPrinter::<Option<unsafe fn(*mut Value, *const T)>, Inner0>::print_corpus_value_list_tuple::<U, V>(
            this,
            corpus_value,
            out,
            mode,
        )
    }
}

impl PrintCorpusValue<tuple<CopyableAny>, ()> for MappedPrinterValue {
    #[inline(always)]
    unsafe fn print_corpus_value(
        this: *const Self,
        corpus_value: *const tuple<CopyableAny>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        MappedPrinterValue::print_corpus_value_copyable_any(this, corpus_value, out, mode)
    }
}

pub type MappedPrinterPrintCorpusValueClosureI8Variant_2 = MappedPrinterPrintCorpusValueClosure_2<
    ArbitraryBytesClosure<u16>,
    OneOfImplI8,
    tuple<VariantElementOfImplCorpusTypeI8>,
>;

pub type MappedPrinterPrintCorpusValueClosureI8Variant = MappedPrinterPrintCorpusValueClosure_2<
    ArbitraryBytesClosure<u8>,
    OneOfImplI8,
    tuple<VariantElementOfImplCorpusTypeI8>,
>;

pub type MappedPrinterPrintCorpusValueClosureSharedFlag = MappedPrinterPrintCorpusValueClosureConstructorOfClosure_2<
    ConstructorOfClosureRefType,
    VariantOfImplGenericKind,
    ElementOfImplSharedFlag,
    ElementOfImpl<Nullability>,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
>;

pub type MappedPrinterPrintCorpusValueClosureU32 =
    MappedPrinterPrintCorpusValueClosure_2<ArbitraryFloat32Closure, ArbitraryImpl<u32>, tuple<u32>>;

pub type MappedPrinterPrintCorpusValueClosureElementOfImplCorpusTypeTupleVariant =
    MappedPrinterPrintCorpusValueClosure_2<
        ConstructorOfClosureValType<VariantOfImplNumType>,
        VariantOfImplNumType,
        tuple<VariantElementOfImplCorpusTypeVariantTuple>,
    >;

pub type MappedPrinterPrintCorpusValueClosureI8_2 =
    MappedPrinterPrintCorpusValueClosure_2<ArbitraryBytesClosure<u8>, InRangeImpl<i8>, tuple<i8>>;

pub type MappedPrinterPrintCorpusValueClosureI8 =
    MappedPrinterPrintCorpusValueClosure_2<ArbitraryBytesClosure<u16>, InRangeImpl<i8>, tuple<i8>>;

pub type MappedPrinterPrintCorpusValueClosureCopyableAny = MappedPrinterPrintCorpusValueClosure_2<
    Option<unsafe fn(*mut basic_string<i8>, *const Value)>,
    Domain<Value>,
    tuple<CopyableAny>,
>;

pub type MappedPrinterPrintCorpusValueClosureStringTupleList = MappedPrinterPrintCorpusValueClosure_2<
    Option<unsafe fn(*mut Value, *const MapValueString)>,
    AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
    tuple<ListString>,
>;

pub type MappedPrinterPrintCorpusValueClosureElementOfImplCorpusTypeTuple = MappedPrinterPrintCorpusValueClosure_2<
    ConstructorOfClosureValType<AggregateOfImplValueType>,
    AggregateOfImplValueType,
    tuple<tuple<usize>>,
>;

pub type MappedPrinterPrintCorpusValueClosureFlag =
    MappedPrinterPrintCorpusValueClosure_2<ArbitraryFlagsClosure, OneOfImplFlag, tuple<VariantFlag>>;

pub type MappedPrinterPrintCorpusValueClosureCopyableAnyList = MappedPrinterPrintCorpusValueClosure_2<
    Option<unsafe fn(*mut Value, *const VectorValueAllocator)>,
    SequenceContainerOfImplValue,
    tuple<ListCopyableAny>,
>;

pub type MappedPrinterPrintCorpusValueClosureI32 =
    MappedPrinterPrintCorpusValueClosure_2<ArbitraryBinopStructureClosure, InRangeImpl<i32>, tuple<i32>>;

pub type MappedPrinterPrintCorpusValueClosureStringBasicString = MappedPrinterPrintCorpusValueClosure_2<
    ArbitraryJsonPrimitiveClosure<basic_string<i8>>,
    ArbitraryImplString,
    tuple<basic_string<i8>>,
>;

pub type MappedPrinterPrintCorpusValueClosureBoolArbitraryImpl =
    MappedPrinterPrintCorpusValueClosureConstructorOfClosure_2<
        ConstructorOfClosureSubType,
        VariantOfImplFunctionType,
        ArbitraryImplBool,
        OneOfImplU32,
        TupleBoolElementOfImplCorpusType,
    >;

pub type MappedPrinterPrintCorpusValueClosureI32InRangeImpl =
    MappedPrinterPrintCorpusValueClosureConstructorOfClosure_2<
        ConstructorOfClosureFuzzBinopOp,
        InRangeImpl<i32>,
        InRangeImpl<i32>,
        MapImplI32,
        TupleI32I32Tuple,
    >;

pub type MappedPrinterPrintCorpusValueClosureBool =
    MappedPrinterPrintCorpusValueClosure_2<ArbitraryJsonPrimitiveClosure<bool>, ArbitraryImplBool, tuple<bool>>;

pub type MappedPrinterPrintCorpusValueClosureI32Array =
    MappedPrinterPrintCorpusValueClosure_2<ArbitrarySimdClosure, AggregateOfImplI32ArbitraryImplI32, TupleI32Array>;

pub type MappedPrinterPrintCorpusValueClosureF64 =
    MappedPrinterPrintCorpusValueClosure_2<ArbitraryJsonPrimitiveClosure<f64>, ArbitraryImplF64, tuple<f64>>;

impl<T: Copy, Inner0: Copy, U: Copy> Call_6<Value, U, (), (), ()>
    for MappedPrinterPrintCorpusValueClosure_2<ArbitraryJsonPrimitiveClosure<T>, Inner0, tuple<T>>
where
    ArbitraryJsonPrimitiveClosure<T>: json_unittest::Call<T>,
{
    #[inline(always)]
    unsafe fn call(ret: *mut Value, this: *const Self, i: integral_constant<usize>) {
        MappedPrinterPrintCorpusValueClosure_2::<ArbitraryJsonPrimitiveClosure<T>, Inner0, tuple<T>>::call_usize::<U>(
            ret, this, i,
        )
    }
}

impl<U: Copy, Mapper: Copy, Inner0: Copy, T: Copy> Call_5<U, (), ()>
    for MappedPrinterPrintCorpusValueClosure_2<Mapper, Inner0, tuple<T>>
where
    Mapper: regexp_fuzzer::Call<T, U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> U {
        MappedPrinterPrintCorpusValueClosure_2::<Mapper, Inner0, tuple<T>>::call::<U>(this, i)
    }
}

impl map_impl::Call_2<FuzzExtMulPairwiseTree> for MappedPrinterPrintCorpusValueClosureWasmOpcode_2 {
    #[inline(always)]
    unsafe fn call(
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
        MappedPrinterPrintCorpusValueClosureWasmOpcode_2::call(
            this, i, i_2, i_3, i_4, i_5, i_6, i_7, i_8, i_9, i_10, i_11, i_12, i_13,
        )
    }
}

impl Call_2<FuzzBinopOp> for MappedPrinterPrintCorpusValueClosureI32InRangeImpl {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> FuzzBinopOp {
        MappedPrinterPrintCorpusValueClosureI32InRangeImpl::call(this, i, i_2, i_3)
    }
}

impl Call_2<RefType> for MappedPrinterPrintCorpusValueClosureSharedFlag {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> RefType {
        MappedPrinterPrintCorpusValueClosureSharedFlag::call(this, i, i_2, i_3)
    }
}

impl domain_core::Call_2<SubType, ()> for MappedPrinterPrintCorpusValueClosureBoolArbitraryImpl {
    #[inline(always)]
    unsafe fn call(
        ret: *mut SubType,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        MappedPrinterPrintCorpusValueClosureBoolArbitraryImpl::call(ret, this, i, i_2, i_3)
    }
}

impl<T: Copy, Inner0: Copy, U: Copy, V: Copy> Call_6<Value, V, (), (), ()>
    for MappedPrinterPrintCorpusValueClosure_2<
        Option<unsafe fn(*mut Value, *const T)>,
        Inner0,
        tuple<list<U, allocator<U>>>,
    >
where
    T: rt::Destroy,
    ContainerOfImplBase<Inner0, T, V, list<U, allocator<U>>>: GetValue<T, list<U, allocator<U>>>,
{
    #[inline(always)]
    unsafe fn call(ret: *mut Value, this: *const Self, i: integral_constant<usize>) {
        MappedPrinterPrintCorpusValueClosure_2::<
            Option<unsafe fn(*mut Value, *const T)>,
            Inner0,
            tuple<list<U, allocator<U>>>,
        >::call_usize_4::<V>(ret, this, i)
    }
}

impl Call_6<basic_string<i8>, (), (), (), ()> for MappedPrinterPrintCorpusValueClosureCopyableAny {
    #[inline(always)]
    unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, i: integral_constant<usize>) {
        MappedPrinterPrintCorpusValueClosureCopyableAny::call_copyable_any(ret, this, i)
    }
}

pub type MappedPrinterPrintCorpusValueClosureI8Variant_4 = MappedPrinterPrintCorpusValueClosure_3<
    ArbitraryBytesClosure<u16>,
    OneOfImplI8,
    tuple<VariantElementOfImplCorpusTypeI8>,
>;

pub type MappedPrinterPrintCorpusValueClosureI8Variant_3 = MappedPrinterPrintCorpusValueClosure_3<
    ArbitraryBytesClosure<u8>,
    OneOfImplI8,
    tuple<VariantElementOfImplCorpusTypeI8>,
>;

pub type MappedPrinterPrintCorpusValueClosureSharedFlag_2 = MappedPrinterPrintCorpusValueClosureConstructorOfClosure<
    ConstructorOfClosureRefType,
    VariantOfImplGenericKind,
    ElementOfImplSharedFlag,
    ElementOfImpl<Nullability>,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
>;

pub type MappedPrinterPrintCorpusValueClosureU32_2 =
    MappedPrinterPrintCorpusValueClosure_3<ArbitraryFloat32Closure, ArbitraryImpl<u32>, tuple<u32>>;

pub type MappedPrinterPrintCorpusValueClosureElementOfImplCorpusTypeTupleVariant_2 =
    MappedPrinterPrintCorpusValueClosure_3<
        ConstructorOfClosureValType<VariantOfImplNumType>,
        VariantOfImplNumType,
        tuple<VariantElementOfImplCorpusTypeVariantTuple>,
    >;

pub type MappedPrinterPrintCorpusValueClosureI8_3 =
    MappedPrinterPrintCorpusValueClosure_3<ArbitraryBytesClosure<u8>, InRangeImpl<i8>, tuple<i8>>;

pub type MappedPrinterPrintCorpusValueClosureI8_4 =
    MappedPrinterPrintCorpusValueClosure_3<ArbitraryBytesClosure<u16>, InRangeImpl<i8>, tuple<i8>>;

pub type MappedPrinterPrintCorpusValueClosureCopyableAny_2 = MappedPrinterPrintCorpusValueClosure_3<
    Option<unsafe fn(*mut basic_string<i8>, *const Value)>,
    Domain<Value>,
    tuple<CopyableAny>,
>;

pub type MappedPrinterPrintCorpusValueClosureStringTupleList_2 = MappedPrinterPrintCorpusValueClosure_3<
    Option<unsafe fn(*mut Value, *const MapValueString)>,
    AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
    tuple<ListString>,
>;

pub type MappedPrinterPrintCorpusValueClosureElementOfImplCorpusTypeTuple_2 = MappedPrinterPrintCorpusValueClosure_3<
    ConstructorOfClosureValType<AggregateOfImplValueType>,
    AggregateOfImplValueType,
    tuple<tuple<usize>>,
>;

pub type MappedPrinterPrintCorpusValueClosureFlag_2 =
    MappedPrinterPrintCorpusValueClosure_3<ArbitraryFlagsClosure, OneOfImplFlag, tuple<VariantFlag>>;

pub type MappedPrinterPrintCorpusValueClosureCopyableAnyList_2 = MappedPrinterPrintCorpusValueClosure_3<
    Option<unsafe fn(*mut Value, *const VectorValueAllocator)>,
    SequenceContainerOfImplValue,
    tuple<ListCopyableAny>,
>;

pub type MappedPrinterPrintCorpusValueClosureI32_2 =
    MappedPrinterPrintCorpusValueClosure_3<ArbitraryBinopStructureClosure, InRangeImpl<i32>, tuple<i32>>;

pub type MappedPrinterPrintCorpusValueClosureStringBasicString_2 = MappedPrinterPrintCorpusValueClosure_3<
    ArbitraryJsonPrimitiveClosure<basic_string<i8>>,
    ArbitraryImplString,
    tuple<basic_string<i8>>,
>;

pub type MappedPrinterPrintCorpusValueClosureBoolArbitraryImpl_2 =
    MappedPrinterPrintCorpusValueClosureConstructorOfClosure<
        ConstructorOfClosureSubType,
        VariantOfImplFunctionType,
        ArbitraryImplBool,
        OneOfImplU32,
        TupleBoolElementOfImplCorpusType,
    >;

pub type MappedPrinterPrintCorpusValueClosureI32InRangeImpl_2 =
    MappedPrinterPrintCorpusValueClosureConstructorOfClosure<
        ConstructorOfClosureFuzzBinopOp,
        InRangeImpl<i32>,
        InRangeImpl<i32>,
        MapImplI32,
        TupleI32I32Tuple,
    >;

pub type MappedPrinterPrintCorpusValueClosureBool_2 =
    MappedPrinterPrintCorpusValueClosure_3<ArbitraryJsonPrimitiveClosure<bool>, ArbitraryImplBool, tuple<bool>>;

pub type MappedPrinterPrintCorpusValueClosureI32Array_2 =
    MappedPrinterPrintCorpusValueClosure_3<ArbitrarySimdClosure, AggregateOfImplI32ArbitraryImplI32, TupleI32Array>;

pub type MappedPrinterPrintCorpusValueClosureF64_2 =
    MappedPrinterPrintCorpusValueClosure_3<ArbitraryJsonPrimitiveClosure<f64>, ArbitraryImplF64, tuple<f64>>;

pub type MappedPrinterPrintCorpusValueClosureI8_5 =
    MappedPrinterPrintCorpusValueClosure<ArbitraryBytesClosure<u8>, InRangeImpl<i8>, tuple<i8>>;

pub type MappedPrinterPrintCorpusValueClosureStringTupleList_3 = MappedPrinterPrintCorpusValueClosure<
    Option<unsafe fn(*mut Value, *const MapValueString)>,
    AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
    tuple<ListString>,
>;

pub type MappedPrinterPrintCorpusValueClosureI32InRangeImpl_3 =
    MappedPrinterPrintCorpusValueClosureConstructorOfClosure_3<
        ConstructorOfClosureFuzzBinopOp,
        InRangeImpl<i32>,
        InRangeImpl<i32>,
        MapImplI32,
        TupleI32I32Tuple,
    >;

pub type MappedPrinterPrintCorpusValueClosureBool_3 =
    MappedPrinterPrintCorpusValueClosure<ArbitraryJsonPrimitiveClosure<bool>, ArbitraryImplBool, tuple<bool>>;

pub type MappedPrinterPrintCorpusValueClosureStringBasicString_3 = MappedPrinterPrintCorpusValueClosure<
    ArbitraryJsonPrimitiveClosure<basic_string<i8>>,
    ArbitraryImplString,
    tuple<basic_string<i8>>,
>;

pub type MappedPrinterPrintCorpusValueClosureElementOfImplCorpusTypeTupleVariant_3 =
    MappedPrinterPrintCorpusValueClosure<
        ConstructorOfClosureValType<VariantOfImplNumType>,
        VariantOfImplNumType,
        tuple<VariantElementOfImplCorpusTypeVariantTuple>,
    >;

pub type MappedPrinterPrintCorpusValueClosureF64_3 =
    MappedPrinterPrintCorpusValueClosure<ArbitraryJsonPrimitiveClosure<f64>, ArbitraryImplF64, tuple<f64>>;

pub type MappedPrinterPrintCorpusValueClosureCopyableAnyList_3 = MappedPrinterPrintCorpusValueClosure<
    Option<unsafe fn(*mut Value, *const VectorValueAllocator)>,
    SequenceContainerOfImplValue,
    tuple<ListCopyableAny>,
>;

pub type MappedPrinterPrintCorpusValueClosureFlag_3 =
    MappedPrinterPrintCorpusValueClosure<ArbitraryFlagsClosure, OneOfImplFlag, tuple<VariantFlag>>;

pub type MappedPrinterPrintCorpusValueClosureI32_3 =
    MappedPrinterPrintCorpusValueClosure<ArbitraryBinopStructureClosure, InRangeImpl<i32>, tuple<i32>>;

pub type MappedPrinterPrintCorpusValueClosureI8Variant_5 = MappedPrinterPrintCorpusValueClosure<
    ArbitraryBytesClosure<u8>,
    OneOfImplI8,
    tuple<VariantElementOfImplCorpusTypeI8>,
>;

pub type MappedPrinterPrintCorpusValueClosureSharedFlag_3 = MappedPrinterPrintCorpusValueClosureConstructorOfClosure_3<
    ConstructorOfClosureRefType,
    VariantOfImplGenericKind,
    ElementOfImplSharedFlag,
    ElementOfImpl<Nullability>,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
>;

pub type MappedPrinterPrintCorpusValueClosureI8_6 =
    MappedPrinterPrintCorpusValueClosure<ArbitraryBytesClosure<u16>, InRangeImpl<i8>, tuple<i8>>;

pub type MappedPrinterPrintCorpusValueClosureI32Array_3 =
    MappedPrinterPrintCorpusValueClosure<ArbitrarySimdClosure, AggregateOfImplI32ArbitraryImplI32, TupleI32Array>;

pub type MappedPrinterPrintCorpusValueClosureElementOfImplCorpusTypeTuple_3 = MappedPrinterPrintCorpusValueClosure<
    ConstructorOfClosureValType<AggregateOfImplValueType>,
    AggregateOfImplValueType,
    tuple<tuple<usize>>,
>;

pub type MappedPrinterPrintCorpusValueClosureU32_3 =
    MappedPrinterPrintCorpusValueClosure<ArbitraryFloat32Closure, ArbitraryImpl<u32>, tuple<u32>>;

pub type MappedPrinterPrintCorpusValueClosureI8Variant_6 = MappedPrinterPrintCorpusValueClosure<
    ArbitraryBytesClosure<u16>,
    OneOfImplI8,
    tuple<VariantElementOfImplCorpusTypeI8>,
>;

pub type MappedPrinterPrintCorpusValueClosureBoolArbitraryImpl_3 =
    MappedPrinterPrintCorpusValueClosureConstructorOfClosure_3<
        ConstructorOfClosureSubType,
        VariantOfImplFunctionType,
        ArbitraryImplBool,
        OneOfImplU32,
        TupleBoolElementOfImplCorpusType,
    >;

pub type MappedPrinterPrintCorpusValueClosureCopyableAny_3 = MappedPrinterPrintCorpusValueClosure<
    Option<unsafe fn(*mut basic_string<i8>, *const Value)>,
    Domain<Value>,
    tuple<CopyableAny>,
>;

impl map_impl::Call for MappedPrinterPrintCorpusValueClosureWasmOpcode_3 {
    #[inline(always)]
    unsafe fn call(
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
        MappedPrinterPrintCorpusValueClosureWasmOpcode_3::call(
            this, is, is_2, is_3, is_4, is_5, is_6, is_7, is_8, is_9, is_10, is_11, is_12, is_13,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinter {
    pub _empty: u8,
}

impl AutodetectAggregatePrinter {
    #[inline]
    pub unsafe fn print_user_value_i32_array(
        this: *mut Self,
        v: *const array<i32, 4>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<array<i32, 4>, TupleI32I32I32>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureI32Array {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_i32_array(),
        );
        apply_index::<
            AutodetectAggregatePrinterPrintUserValueClosureI32Array_2,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(AutodetectAggregatePrinterPrintUserValueClosureI32Array_2 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_u8(
        this: *mut Self,
        v: *const array<u8, 16>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<array<u8, 16>, tuple_13<*const u8>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureU8 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_u8(),
        );
        apply_index_16_2::<AutodetectAggregatePrinterPrintUserValueClosureU8_2>(
            AutodetectAggregatePrinterPrintUserValueClosureU8_2 {
                print_one: &raw const print_one,
                _of: std::marker::PhantomData,
            },
        );
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_simd128_array(
        this: *mut Self,
        v: *const array<Simd128, 2>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<array<Simd128, 2>, tuple_2<*const Simd128, *const Simd128>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureSimd128_2 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_simd128_array(),
        );
        apply_index_print_user_value_closure_2_3(AutodetectAggregatePrinterPrintUserValueClosureSimd128_2_2 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_simd128_array_2(
        this: *mut Self,
        v: *const array<Simd128, 3>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<array<Simd128, 3>, TupleSimd128>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureSimd128_3 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_simd128_array_2(),
        );
        apply_index_print_user_value_closure_3_2(AutodetectAggregatePrinterPrintUserValueClosureSimd128_3_2 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_simd128_array_3(
        this: *mut Self,
        v: *const array<Simd128, 4>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<array<Simd128, 4>, TupleSimd128Simd128>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureSimd128_4 {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_simd128_array_3(),
        );
        apply_index::<
            AutodetectAggregatePrinterPrintUserValueClosureSimd128_4_2,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(AutodetectAggregatePrinterPrintUserValueClosureSimd128_4_2 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_string_pair(
        this: *mut Self,
        v: *const PairStringBasicStringConstValue,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<PairStringBasicStringConstValue, TupleValue>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure::<PairStringBasicStringConstValue, TupleValue> {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_string_pair(),
        );
        apply_index_print_user_value_closure_2_8(AutodetectAggregatePrinterPrintUserValueClosure_2::<
            PairStringBasicStringConstValue,
            TupleValue,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_i32_tuple(
        this: *mut Self,
        v: *const TupleI32U8U8,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<TupleI32U8U8, TupleI32U8>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure::<TupleI32U8U8, TupleI32U8> {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_i32_tuple(),
        );
        apply_index::<
            AutodetectAggregatePrinterPrintUserValueClosure_2<TupleI32U8U8, TupleI32U8>,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(AutodetectAggregatePrinterPrintUserValueClosure_2::<TupleI32U8U8, TupleI32U8> {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_i32_tuple_2(
        this: *mut Self,
        v: *const TupleI32U8U8Allocator,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<TupleI32U8U8Allocator, TupleI32U8_2>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure::<TupleI32U8U8Allocator, TupleI32U8_2> {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_i32_tuple_2(),
        );
        apply_index_print_user_value_closure_3_3(AutodetectAggregatePrinterPrintUserValueClosure_2::<
            TupleI32U8U8Allocator,
            TupleI32U8_2,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_i32_tuple_3(
        this: *mut Self,
        v: *const tuple<i32>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<tuple<i32>, tuple<*const i32>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureI32Tuple {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_i32_tuple_3(),
        );
        apply_index_print_user_value_closure_1(AutodetectAggregatePrinterPrintUserValueClosureI32Tuple_2 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_simd128_array_tuple(
        this: *mut Self,
        v: *const TupleFuzzExtMulPairwiseTreeSimd128,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<TupleFuzzExtMulPairwiseTreeSimd128, TupleFuzzExtMulPairwiseTree>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleFuzzExtMulPairwiseTreeSimd128,
            TupleFuzzExtMulPairwiseTree,
        > {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_simd128_array_tuple(),
        );
        apply_index::<
            AutodetectAggregatePrinterPrintUserValueClosure_2<
                TupleFuzzExtMulPairwiseTreeSimd128,
                TupleFuzzExtMulPairwiseTree,
            >,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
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
            TupleFuzzExtMulPairwiseTreeSimd128,
            TupleFuzzExtMulPairwiseTree,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_i32_set_tuple(
        this: *mut Self,
        v: *const tuple_2<SetI32Allocator, SetI32Allocator>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<
            tuple_2<SetI32Allocator, SetI32Allocator>,
            tuple_2<*const SetI32Allocator, *const SetI32Allocator>,
        >(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureI32SetTuple {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_i32_set_tuple(),
        );
        apply_index_print_user_value_closure_2_6(AutodetectAggregatePrinterPrintUserValueClosureI32SetTuple_2 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_string_tuple(
        this: *mut Self,
        v: *const TupleStringBasicStringString,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<TupleStringBasicStringString, TupleString>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure::<TupleStringBasicStringString, TupleString> {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_string_tuple(),
        );
        apply_index_print_user_value_closure_2_7(AutodetectAggregatePrinterPrintUserValueClosure_2::<
            TupleStringBasicStringString,
            TupleString,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_string_tuple_2(
        this: *mut Self,
        v: *const TupleFlagsFlagsU8,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<TupleFlagsFlagsU8, TupleFlagsU8>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure::<TupleFlagsFlagsU8, TupleFlagsU8> {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_string_tuple_2(),
        );
        apply_index_print_user_value_closure_3_5(AutodetectAggregatePrinterPrintUserValueClosure_2::<
            TupleFlagsFlagsU8,
            TupleFlagsU8,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_string_tuple_3(
        this: *mut Self,
        v: *const TupleFlagsFlagsU16,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<TupleFlagsFlagsU16, TupleFlagsU16>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure::<TupleFlagsFlagsU16, TupleFlagsU16> {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_string_tuple_3(),
        );
        apply_index_print_user_value_closure_3_6(AutodetectAggregatePrinterPrintUserValueClosure_2::<
            TupleFlagsFlagsU16,
            TupleFlagsU16,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_string_tuple_4(
        this: *mut Self,
        v: *const tuple<basic_string<i8>>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<tuple<basic_string<i8>>, tuple<*const basic_string<i8>>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureString {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_string_tuple_4(),
        );
        apply_index_print_user_value_closure_1_6(AutodetectAggregatePrinterPrintUserValueClosureString_2 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_i32_vector_tuple(
        this: *mut Self,
        v: *const tuple_2<VectorI32Allocator, i32>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<
            tuple_2<VectorI32Allocator, i32>,
            tuple_2<*const VectorI32Allocator, *const i32>,
        >(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureI32VectorTuple {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_i32_vector_tuple(),
        );
        apply_index_print_user_value_closure_2_4(AutodetectAggregatePrinterPrintUserValueClosureI32VectorTuple_2 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_module_vector_tuple(
        this: *mut Self,
        v: *const tuple<VectorModuleAllocator>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<tuple<VectorModuleAllocator>, tuple<*const VectorModuleAllocator>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureModuleVectorTuple {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_module_vector_tuple(),
        );
        apply_index_print_user_value_closure_1_7(AutodetectAggregatePrinterPrintUserValueClosureModuleVectorTuple_2 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_module_graph_spec(
        this: *mut Self,
        v: *const tuple<ModuleGraphSpec>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<tuple<ModuleGraphSpec>, tuple<*const ModuleGraphSpec>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureModuleGraphSpec {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_module_graph_spec_tuple(),
        );
        apply_index_print_user_value_closure_1_5(AutodetectAggregatePrinterPrintUserValueClosureModuleGraphSpec_2 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_wasm_opcode(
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
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_wasm_opcode(),
        );
        apply_index::<
            AutodetectAggregatePrinterPrintUserValueClosure_2<TupleSimd128ArraySimd128, TupleSimd128Array>,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(AutodetectAggregatePrinterPrintUserValueClosure_2::<TupleSimd128ArraySimd128, TupleSimd128Array> {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_wasm_opcode_2(
        this: *mut Self,
        v: *const TupleFloat32_2,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<TupleFloat32_2, TupleFloat32>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure::<TupleFloat32_2, TupleFloat32> {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_wasm_opcode_2(),
        );
        apply_index_print_user_value_closure_3_4(AutodetectAggregatePrinterPrintUserValueClosure_2::<
            TupleFloat32_2,
            TupleFloat32,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_wasm_opcode_3(
        this: *mut Self,
        v: *const tuple_2<WasmOpcode, Float32>,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound =
            detect_bind_aggregate::<tuple_2<WasmOpcode, Float32>, tuple_2<*const WasmOpcode, *const Float32>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureWasmOpcode {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_wasm_opcode_3(),
        );
        apply_index_print_user_value_closure_2_5(AutodetectAggregatePrinterPrintUserValueClosureWasmOpcode_2 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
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
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_wasm_opcode_4(),
        );
        apply_index::<
            AutodetectAggregatePrinterPrintUserValueClosure_2<
                TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
                TupleWasmOpcodeFuzzBinopOp,
            >,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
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
            TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
            TupleWasmOpcodeFuzzBinopOp,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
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
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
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
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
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
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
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
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_fuzz_binop_op(
        this: *mut Self,
        v: *const FuzzBinopOp,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<FuzzBinopOp, TupleU8U8Bool>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure::<FuzzBinopOp, TupleU8U8Bool> {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_fuzz_binop_op(),
        );
        apply_index_print_user_value_closure_3(AutodetectAggregatePrinterPrintUserValueClosure_2::<
            FuzzBinopOp,
            TupleU8U8Bool,
        > {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_fuzz_ext_mul_pairwise_op(
        this: *mut Self,
        v: *const FuzzExtMulPairwiseOp,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<FuzzExtMulPairwiseOp, TupleWasmOpcodeU8>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure::<FuzzExtMulPairwiseOp, TupleWasmOpcodeU8> {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_fuzz_ext_mul_pairwise_op(),
        );
        apply_index::<
            AutodetectAggregatePrinterPrintUserValueClosure_2<FuzzExtMulPairwiseOp, TupleWasmOpcodeU8>,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(AutodetectAggregatePrinterPrintUserValueClosure_2::<FuzzExtMulPairwiseOp, TupleWasmOpcodeU8> {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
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
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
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
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_value_type(
        this: *mut Self,
        v: *const ValueType,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<ValueType, tuple_5>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosure::<ValueType, tuple_5> {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_value_type(),
        );
        apply_index_2::<AutodetectAggregatePrinterPrintUserValueClosure_2<ValueType, tuple_5>>(
            AutodetectAggregatePrinterPrintUserValueClosure_2::<ValueType, tuple_5> {
                print_one: &raw const print_one,
                _of: std::marker::PhantomData,
            },
        );
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_array_type(
        this: *mut Self,
        v: *const ArrayType,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<ArrayType, tuple<*const FieldType>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureArrayType {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_array_type(),
        );
        apply_index_print_user_value_closure_1_3::<ArrayType, FieldType>(
            AutodetectAggregatePrinterPrintUserValueClosureArrayType_2 {
                print_one: &raw const print_one,
                _of: std::marker::PhantomData,
            },
        );
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_field_type(
        this: *mut Self,
        v: *const FieldType,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<FieldType, tuple_2<*const ValType, *const bool>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureFieldType {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_field_type(),
        );
        apply_index_print_user_value_closure_2_2::<FieldType, ValType>(
            AutodetectAggregatePrinterPrintUserValueClosureFieldType_2 {
                print_one: &raw const print_one,
                _of: std::marker::PhantomData,
            },
        );
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_function_type(
        this: *mut Self,
        v: *const FunctionType,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<
            FunctionType,
            tuple_2<*const VectorValTypeAllocator, *const VectorValTypeAllocator>,
        >(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureFunctionType {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_function_type(),
        );
        apply_index_print_user_value_closure_2(AutodetectAggregatePrinterPrintUserValueClosureFunctionType_2 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_module(
        this: *mut Self,
        v: *const Module,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<Module, tuple<*const VectorRecursionGroupAllocator>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureModule {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_module(),
        );
        apply_index_print_user_value_closure_1_2(AutodetectAggregatePrinterPrintUserValueClosureModule_2 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_num_type(
        this: *mut Self,
        v: *const NumType,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<NumType, tuple<*const ValueType>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureNumType {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_num_type(),
        );
        apply_index_print_user_value_closure_1_3::<NumType, ValueType>(
            AutodetectAggregatePrinterPrintUserValueClosureNumType_2 {
                print_one: &raw const print_one,
                _of: std::marker::PhantomData,
            },
        );
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_recursion_group(
        this: *mut Self,
        v: *const RecursionGroup,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<RecursionGroup, tuple_2<*const VectorSubTypeAllocator, *const bool>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureRecursionGroup {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_recursion_group(),
        );
        apply_index_print_user_value_closure_2_2::<RecursionGroup, VectorSubTypeAllocator>(
            AutodetectAggregatePrinterPrintUserValueClosureRecursionGroup_2 {
                print_one: &raw const print_one,
                _of: std::marker::PhantomData,
            },
        );
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }

    #[inline]
    pub unsafe fn print_user_value_struct_type(
        this: *mut Self,
        v: *const StructType,
        mut out: FormatRawSink,
        mut mode: PrintMode,
    ) {
        let mut bound = detect_bind_aggregate::<StructType, tuple<*const VectorFieldTypeAllocator>>(v);
        let print_one = AutodetectAggregatePrinterPrintUserValueClosureStructType {
            out: &raw mut out,
            bound: &raw mut bound,
            mode: &raw mut mode,
            _of: std::marker::PhantomData,
        };
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"%s{".as_ptr()),
            &get_type_name_if_user_defined_struct_type(),
        );
        apply_index_print_user_value_closure_1_4(AutodetectAggregatePrinterPrintUserValueClosureStructType_2 {
            print_one: &raw const print_one,
            _of: std::marker::PhantomData,
        });
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"}".as_ptr()));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinterPrintUserValueClosure<T, U> {
    pub out: *mut FormatRawSink,
    pub bound: *mut U,
    pub mode: *mut PrintMode,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure<T, tuple_4<*const U, *const V, *const W, *const X>>
{
    #[inline]
    pub unsafe fn call_usize<const N: usize, Y: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        IntegralPrinter: PrintUserValue_2<Y>,
        *mut tuple_4<*const U, *const V, *const W, *const X>: Get_4<*const Y, N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        <IntegralPrinter as PrintUserValue_2<Y>>::print_user_value(
            &autodetect_type_printer(),
            *<*mut tuple_4<*const U, *const V, *const W, *const X> as Get_4<*const Y, N>>::get((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureU8 {
    #[inline]
    pub unsafe fn call<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *mut tuple_13<*const u8>: Get_9<*const u8, N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_u8(
            &autodetect_type_printer(),
            *<*mut tuple_13<*const u8> as Get_9<*const u8, N>>::get((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureSimd128_2 {
    #[inline]
    pub unsafe fn call_simd128(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<0>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::print_user_value::<Simd128>(
            &mut autodetect_type_printer_5(),
            get_0_tuple_ref_2::<*const Simd128, *const Simd128>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl<T: Copy, U: Copy, V: Copy> AutodetectAggregatePrinterPrintUserValueClosure<T, tuple_2<*const U, *const V>> {
    #[inline]
    pub unsafe fn call_usize_2(this: *const Self, i: integral_constant<usize>)
    where
        FormatArgImpl: Init<V>,
    {
        if i.to_usize::<1>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::print_user_value::<V>(
            &mut autodetect_type_printer_5(),
            get_1_tuple_ref_2::<*const U, *const V>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_usize_6(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<1>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::print_user_value::<V>(
            &mut autodetect_type_printer_2(),
            get_1_tuple_ref_2::<*const U, *const V>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_usize_12(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<0>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::print_user_value::<U>(
            &mut autodetect_type_printer_2(),
            get_0_tuple_ref_2::<*const U, *const V>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl<T: Copy, U: Copy, V: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure<T, tuple_3<*const U, *const V, *const V>>
{
    #[inline]
    pub unsafe fn call_usize_3<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        FormatArgImpl: Init<V>,
        *mut tuple_3<*const U, *const V, *const V>: Get_12<*const V, N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::print_user_value::<V>(
            &mut autodetect_type_printer_5(),
            <*mut tuple_3<*const U, *const V, *const V> as Get_12<*const V, N>>::get((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl<T: Copy, U: Copy, V: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure<T, tuple_4<*const U, *const U, *const Simd128, *const V>>
{
    #[inline]
    pub unsafe fn call_usize_4<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *mut tuple_4<*const U, *const U, *const Simd128, *const V>: Get_4<*const Simd128, N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::print_user_value::<Simd128>(
            &mut autodetect_type_printer_5(),
            <*mut tuple_4<*const U, *const U, *const Simd128, *const V> as Get_4<*const Simd128, N>>::get(
                (*this).bound,
            ),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl<T: Copy, U: Copy> AutodetectAggregatePrinterPrintUserValueClosure<T, tuple_2<*const basic_string<i8>, *const U>> {
    #[inline]
    pub unsafe fn call_usize_5(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<0>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        autodetect_type_printer_4().print_user_value_string(
            get_0_tuple_ref_2::<*const basic_string<i8>, *const U>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl<T: Copy, U: Copy, V: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure<
        tuple_4<T, T, U, V>,
        tuple_4<*const T, *const T, *const U, *const V>,
    >
{
    #[inline]
    pub unsafe fn call_usize_7<const N: usize, W: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        *mut tuple_4<*const T, *const T, *const U, *const V>: Get_4<*const vector<W, allocator<W>>, N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::print_user_value::<vector<W, allocator<W>>>(
            &mut autodetect_type_printer_2(),
            <*mut tuple_4<*const T, *const T, *const U, *const V> as Get_4<*const vector<W, allocator<W>>, N>>::get(
                (*this).bound,
            ),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl<T: Copy, U: Copy, V: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure<
        tuple_4<T, U, V, bool>,
        tuple_4<*const T, *const U, *const V, *const bool>,
    >
{
    #[inline]
    pub unsafe fn call_usize_8(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<3>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_bool(
            &autodetect_type_printer(),
            *get_3_tuple_ref_3::<*const T, *const U, *const V, *const bool>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl<T: Copy, U: Copy, V: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure<T, tuple_3<*const U, *const U, *const V>>
{
    #[inline]
    pub unsafe fn call_usize_9<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        IntegralPrinter: PrintUserValue_2<U>,
        *mut tuple_3<*const U, *const U, *const V>: Get_12<*const U, N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        <IntegralPrinter as PrintUserValue_2<U>>::print_user_value(
            &autodetect_type_printer(),
            *<*mut tuple_3<*const U, *const U, *const V> as Get_12<*const U, N>>::get((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl<T: Copy, U: Copy, V: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure<
        tuple_3<T, U, vector<V, allocator<V>>>,
        tuple_3<*const T, *const U, *const vector<V, allocator<V>>>,
    >
{
    #[inline]
    pub unsafe fn call_usize_10<const N: usize, W: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        *mut tuple_3<*const T, *const U, *const vector<V, allocator<V>>>: Get_12<*const W, N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::print_user_value::<W>(
            &mut autodetect_type_printer_2(),
            <*mut tuple_3<*const T, *const U, *const vector<V, allocator<V>>> as Get_12<*const W, N>>::get(
                (*this).bound,
            ),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureI32Tuple {
    #[inline]
    pub unsafe fn call_i32_tuple(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<0>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value::<i32, int128>(
            &autodetect_type_printer(),
            *get_0::<*const i32>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl<T: Copy, U: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure<
        tuple_4<T, U, i32, bool>,
        tuple_4<*const T, *const U, *const i32, *const bool>,
    >
{
    #[inline]
    pub unsafe fn call_usize_11<const N: usize, V: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        AutodetectAggregatePrinter: PrintUserValue<V>,
        *mut tuple_4<*const T, *const U, *const i32, *const bool>: Get_4<*const V, N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        <AutodetectAggregatePrinter as PrintUserValue<V>>::print_user_value(
            &mut autodetect_type_printer_3(),
            <*mut tuple_4<*const T, *const U, *const i32, *const bool> as Get_4<*const V, N>>::get((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure<TupleStringBasicStringString, TupleString> {
    #[inline]
    pub unsafe fn call_string(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<1>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        autodetect_type_printer_4().print_user_value_string(
            get_1_tuple_ref_2::<*const basic_string<i8>, *const basic_string<i8>>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl<T: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure<
        tuple_3<basic_string<i8>, FlagsPropertyHandlerFlags, vector<T, allocator<T>>>,
        tuple_3<*const basic_string<i8>, *const FlagsPropertyHandlerFlags, *const vector<T, allocator<T>>>,
    >
{
    #[inline]
    pub unsafe fn call_usize_13(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<0>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        autodetect_type_printer_4().print_user_value_string(
            get_0_4::<*const basic_string<i8>, *const FlagsPropertyHandlerFlags, *const vector<T, allocator<T>>>(
                (*this).bound,
            ),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureString {
    #[inline]
    pub unsafe fn call_string(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<0>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        autodetect_type_printer_4().print_user_value_string(
            get_0::<*const basic_string<i8>>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureI32VectorTuple {
    #[inline]
    pub unsafe fn call_i32_vector_tuple(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<1>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value::<i32, int128>(
            &autodetect_type_printer(),
            *get_1_tuple_ref_2::<*const VectorI32Allocator, *const i32>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl<T: Copy, U: Copy> AutodetectAggregatePrinterPrintUserValueClosure<T, tuple<*const vector<U, allocator<U>>>> {
    #[inline]
    pub unsafe fn call_usize_14(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<0>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        UnknownPrinter::print_user_value::<vector<U, allocator<U>>>(
            &mut autodetect_type_printer_2(),
            get_0::<*const vector<U, allocator<U>>>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureModuleGraphSpec {
    #[inline]
    pub unsafe fn call_module_graph_spec(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<0>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        CustomPrinter::print_user_value::<ModuleGraphSpec>(
            &mut autodetect_type_printer_5(),
            get_0::<*const ModuleGraphSpec>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure<T, tuple_4<*const WasmOpcode, *const U, *const V, *const W>>
{
    #[inline]
    pub unsafe fn call_usize_15<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *mut tuple_4<*const WasmOpcode, *const U, *const V, *const W>: Get_4<*const WasmOpcode, N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_wasm_opcode(
            &autodetect_type_printer(),
            *<*mut tuple_4<*const WasmOpcode, *const U, *const V, *const W> as Get_4<*const WasmOpcode, N>>::get(
                (*this).bound,
            ),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure<TupleFloat32_2, TupleFloat32> {
    #[inline]
    pub unsafe fn call_wasm_opcode_usize(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<0>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_wasm_opcode(
            &autodetect_type_printer(),
            *get_0_4::<*const WasmOpcode, *const Float32, *const Float32>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureWasmOpcode {
    #[inline]
    pub unsafe fn call_wasm_opcode(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<0>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_wasm_opcode(
            &autodetect_type_printer(),
            *get_0_tuple_ref_2::<*const WasmOpcode, *const Float32>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128> {
    #[inline]
    pub unsafe fn call_usize_16<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *mut TupleWasmOpcodeSimd128: Get_10<*const WasmOpcode, N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_wasm_opcode(
            &autodetect_type_printer(),
            *<*mut TupleWasmOpcodeSimd128 as Get_10<*const WasmOpcode, N>>::get((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_usize_17<const N: usize, T: Copy, const M: usize>(this: *const Self, i: integral_constant<usize>)
    where
        AutodetectAggregatePrinter: PrintUserValue<array<T, M>>,
        *mut TupleWasmOpcodeSimd128: Get_10<*const array<T, M>, N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        <AutodetectAggregatePrinter as PrintUserValue<array<T, M>>>::print_user_value(
            &mut autodetect_type_printer_3(),
            <*mut TupleWasmOpcodeSimd128 as Get_10<*const array<T, M>, N>>::get((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_wasm_opcode_simd128(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<10>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value::<i32, int128>(
            &autodetect_type_printer(),
            *get_10::<*const WasmOpcode, *const array<Simd128, 4>, *const array<u8, 16>, *const i32, *const bool>(
                (*this).bound,
            ),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_wasm_opcode_simd128_2(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<11>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_bool(
            &autodetect_type_printer(),
            *get_11::<*const WasmOpcode, *const array<Simd128, 4>, *const array<u8, 16>, *const i32, *const bool>(
                (*this).bound,
            ),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode> {
    #[inline]
    pub unsafe fn call_usize_16<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *mut TupleWasmOpcodeWasmOpcode: Get_14<*const WasmOpcode, N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_wasm_opcode(
            &autodetect_type_printer(),
            *<*mut TupleWasmOpcodeWasmOpcode as Get_14<*const WasmOpcode, N>>::get((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_usize_17<const N: usize, T: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        IntegralPrinter: PrintUserValue_2<T>,
        *mut TupleWasmOpcodeWasmOpcode: Get_14<*const T, N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        <IntegralPrinter as PrintUserValue_2<T>>::print_user_value(
            &autodetect_type_printer(),
            *<*mut TupleWasmOpcodeWasmOpcode as Get_14<*const T, N>>::get((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_wasm_opcode_wasm_opcode(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<4>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::print_user_value_simd128_array(
            &mut autodetect_type_printer_3(),
            get_4_3::<*const WasmOpcode, *const array<Simd128, 2>, *const i32, *const u8, *const i32, *const bool>(
                (*this).bound,
            ),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_wasm_opcode_wasm_opcode_2(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<8>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_bool(
            &autodetect_type_printer(),
            *get_8::<*const WasmOpcode, *const array<Simd128, 2>, *const i32, *const u8, *const i32, *const bool>(
                (*this).bound,
            ),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure<FuzzBinopOp, TupleU8U8Bool> {
    #[inline]
    pub unsafe fn call_fuzz_binop_op(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<2>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_bool(
            &autodetect_type_printer(),
            *get_2_3::<*const u8, *const u8, *const bool>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp> {
    #[inline]
    pub unsafe fn call_usize_16<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *mut TupleFuzzExtMulPairwiseOp: Get_23<N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        AutodetectAggregatePrinter::print_user_value_fuzz_ext_mul_pairwise_op(
            &mut autodetect_type_printer_3(),
            <*mut TupleFuzzExtMulPairwiseOp as Get_23<N>>::get((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_usize_17<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *mut TupleFuzzExtMulPairwiseOp: Get_24<N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_wasm_opcode(
            &autodetect_type_printer(),
            *<*mut TupleFuzzExtMulPairwiseOp as Get_24<N>>::get((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_usize_18<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *mut TupleFuzzExtMulPairwiseOp: Get_25<N>,
    {
        if i.to_usize::<N>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_bool(
            &autodetect_type_printer(),
            *<*mut TupleFuzzExtMulPairwiseOp as Get_25<N>>::get((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<3>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_u8(
            &autodetect_type_printer(),
            *get_3((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl<T: Copy, U: Copy> AutodetectAggregatePrinterPrintUserValueClosure<T, tuple<*const U>> {
    #[inline]
    pub unsafe fn call_usize_19(this: *const Self, i: integral_constant<usize>)
    where
        AutodetectAggregatePrinter: PrintUserValue<U>,
    {
        if i.to_usize::<0>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        <AutodetectAggregatePrinter as PrintUserValue<U>>::print_user_value(
            &mut autodetect_type_printer_3(),
            get_0::<*const U>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

impl<T: Copy, U: Copy> AutodetectAggregatePrinterPrintUserValueClosure<T, tuple_2<*const U, *const bool>> {
    #[inline]
    pub unsafe fn call_usize_20(this: *const Self, i: integral_constant<usize>) {
        if i.to_usize::<1>() > 0 {
            format_format_raw_sink(*(*this).out, &bind::FormatSpecTemplate::new(c", ".as_ptr()));
        }
        IntegralPrinter::print_user_value_bool(
            &autodetect_type_printer(),
            *get_1_tuple_ref_2::<*const U, *const bool>((*this).bound),
            *(*this).out,
            *(*this).mode,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutodetectAggregatePrinterPrintUserValueClosure_2<T, U> {
    pub print_one: *const AutodetectAggregatePrinterPrintUserValueClosure<T, U>,
    pub _of: std::marker::PhantomData<T>,
}

impl AutodetectAggregatePrinterPrintUserValueClosureI32Array_2 {
    #[inline]
    pub unsafe fn call_i32_array(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosureI32Array::call_usize::<0, i32>((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosureI32Array::call_usize::<1, i32>((*this).print_one, is_2);
        AutodetectAggregatePrinterPrintUserValueClosureI32Array::call_usize::<2, i32>((*this).print_one, is_3);
        AutodetectAggregatePrinterPrintUserValueClosureI32Array::call_usize::<3, i32>((*this).print_one, is_4);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureU8_2 {
    #[inline]
    pub unsafe fn call_usize_usize_2(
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
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<0>((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<1>((*this).print_one, is_2);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<2>((*this).print_one, is_3);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<3>((*this).print_one, is_4);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<4>((*this).print_one, is_5);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<5>((*this).print_one, is_6);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<6>((*this).print_one, is_7);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<7>((*this).print_one, is_8);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<8>((*this).print_one, is_9);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<9>((*this).print_one, is_10);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<10>((*this).print_one, is_11);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<11>((*this).print_one, is_12);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<12>((*this).print_one, is_13);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<13>((*this).print_one, is_14);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<14>((*this).print_one, is_15);
        AutodetectAggregatePrinterPrintUserValueClosureU8::call::<15>((*this).print_one, is_16);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureSimd128_2_2 {
    #[inline]
    pub unsafe fn call_2_2(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>) {
        AutodetectAggregatePrinterPrintUserValueClosureSimd128_2::call_simd128((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosureSimd128_2::call_usize_2((*this).print_one, is_2);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureSimd128_3_2 {
    #[inline]
    pub unsafe fn call_simd128(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosureSimd128_3::call_usize_3::<0>((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosureSimd128_3::call_usize_3::<1>((*this).print_one, is_2);
        AutodetectAggregatePrinterPrintUserValueClosureSimd128_3::call_usize_3::<2>((*this).print_one, is_3);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureSimd128_4_2 {
    #[inline]
    pub unsafe fn call_simd128_array(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosureSimd128_4::call_usize_4::<0>((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosureSimd128_4::call_usize_4::<1>((*this).print_one, is_2);
        AutodetectAggregatePrinterPrintUserValueClosureSimd128_4::call_usize_4::<2>((*this).print_one, is_3);
        AutodetectAggregatePrinterPrintUserValueClosureSimd128_4::call_usize_4::<3>((*this).print_one, is_4);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<PairStringBasicStringConstValue, TupleValue> {
    #[inline]
    pub unsafe fn call_value(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>) {
        AutodetectAggregatePrinterPrintUserValueClosure::<PairStringBasicStringConstValue, TupleValue>::call_usize_5(
            (*this).print_one,
            is,
        );
        AutodetectAggregatePrinterPrintUserValueClosure::<PairStringBasicStringConstValue, TupleValue>::call_usize_6(
            (*this).print_one,
            is_2,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<TupleI32U8U8, TupleI32U8> {
    #[inline]
    pub unsafe fn call_i32_tuple(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleI32U8U8, TupleI32U8>::call_usize::<0, i32>(
            (*this).print_one,
            is,
        );
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleI32U8U8, TupleI32U8>::call_usize::<1, i32>(
            (*this).print_one,
            is_2,
        );
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleI32U8U8, TupleI32U8>::call_usize_7::<2, u8>(
            (*this).print_one,
            is_3,
        );
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleI32U8U8, TupleI32U8>::call_usize_8(
            (*this).print_one,
            is_4,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<TupleI32U8U8Allocator, TupleI32U8_2> {
    #[inline]
    pub unsafe fn call_i32(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleI32U8U8Allocator, TupleI32U8_2>::call_usize_9::<0>(
            (*this).print_one,
            is,
        );
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleI32U8U8Allocator, TupleI32U8_2>::call_usize_9::<1>(
            (*this).print_one,
            is_2,
        );
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleI32U8U8Allocator, TupleI32U8_2>::call_usize_10::<
            2,
            VectorWasmType,
        >((*this).print_one, is_3);
    }
}

impl<T: Copy, U: Copy> AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple<*const U>> {
    #[inline]
    pub unsafe fn call(this: *const Self, is: integral_constant<usize>)
    where
        AutodetectAggregatePrinterPrintUserValueClosure<T, tuple<*const U>>: Call,
    {
        <AutodetectAggregatePrinterPrintUserValueClosure<T, tuple<*const U>> as Call>::call((*this).print_one, is);
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self, is: integral_constant<usize>)
    where
        AutodetectAggregatePrinter: PrintUserValue<U>,
    {
        AutodetectAggregatePrinterPrintUserValueClosure::<T, tuple<*const U>>::call_usize_19((*this).print_one, is);
    }
}

impl
    AutodetectAggregatePrinterPrintUserValueClosure_2<TupleFuzzExtMulPairwiseTreeSimd128, TupleFuzzExtMulPairwiseTree>
{
    #[inline]
    pub unsafe fn call_simd128_array_tuple(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleFuzzExtMulPairwiseTreeSimd128,
            TupleFuzzExtMulPairwiseTree,
        >::call_usize_11::<0, array<Simd128, 4>>((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleFuzzExtMulPairwiseTreeSimd128,
            TupleFuzzExtMulPairwiseTree,
        >::call_usize_11::<1, FuzzExtMulPairwiseTree>((*this).print_one, is_2);
        AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleFuzzExtMulPairwiseTreeSimd128,
            TupleFuzzExtMulPairwiseTree,
        >::call_usize::<2, i32>((*this).print_one, is_3);
        AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleFuzzExtMulPairwiseTreeSimd128,
            TupleFuzzExtMulPairwiseTree,
        >::call_usize_8((*this).print_one, is_4);
    }
}

impl<T: Copy, U: Copy> AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple_2<*const U, *const U>> {
    #[inline]
    pub unsafe fn call_usize(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>) {
        AutodetectAggregatePrinterPrintUserValueClosure::<T, tuple_2<*const U, *const U>>::call_usize_12(
            (*this).print_one,
            is,
        );
        AutodetectAggregatePrinterPrintUserValueClosure::<T, tuple_2<*const U, *const U>>::call_usize_6(
            (*this).print_one,
            is_2,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<TupleStringBasicStringString, TupleString> {
    #[inline]
    pub unsafe fn call_string(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>) {
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleStringBasicStringString, TupleString>::call_usize_5(
            (*this).print_one,
            is,
        );
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleStringBasicStringString, TupleString>::call_string(
            (*this).print_one,
            is_2,
        );
    }
}

impl<T: Copy>
    AutodetectAggregatePrinterPrintUserValueClosure_2<
        tuple_3<basic_string<i8>, FlagsPropertyHandlerFlags, vector<T, allocator<T>>>,
        tuple_3<*const basic_string<i8>, *const FlagsPropertyHandlerFlags, *const vector<T, allocator<T>>>,
    >
{
    #[inline]
    pub unsafe fn call_usize_usize(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosure::<
            tuple_3<basic_string<i8>, FlagsPropertyHandlerFlags, vector<T, allocator<T>>>,
            tuple_3<*const basic_string<i8>, *const FlagsPropertyHandlerFlags, *const vector<T, allocator<T>>>,
        >::call_usize_13((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosure::<
            tuple_3<basic_string<i8>, FlagsPropertyHandlerFlags, vector<T, allocator<T>>>,
            tuple_3<*const basic_string<i8>, *const FlagsPropertyHandlerFlags, *const vector<T, allocator<T>>>,
        >::call_usize_10::<1, FlagsPropertyHandlerFlags>((*this).print_one, is_2);
        AutodetectAggregatePrinterPrintUserValueClosure::<
            tuple_3<basic_string<i8>, FlagsPropertyHandlerFlags, vector<T, allocator<T>>>,
            tuple_3<*const basic_string<i8>, *const FlagsPropertyHandlerFlags, *const vector<T, allocator<T>>>,
        >::call_usize_10::<2, vector<T, allocator<T>>>((*this).print_one, is_3);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureI32VectorTuple_2 {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>) {
        AutodetectAggregatePrinterPrintUserValueClosureI32VectorTuple::call_usize_12((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosureI32VectorTuple::call_i32_vector_tuple((*this).print_one, is_2);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<TupleSimd128ArraySimd128, TupleSimd128Array> {
    #[inline]
    pub unsafe fn call_wasm_opcode_tuple(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleSimd128ArraySimd128, TupleSimd128Array>::call_usize_15::<
            0,
        >((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleSimd128ArraySimd128, TupleSimd128Array>::call_usize_11::<
            1,
            array<Simd128, 3>,
        >((*this).print_one, is_2);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleSimd128ArraySimd128, TupleSimd128Array>::call_usize::<
            2,
            i32,
        >((*this).print_one, is_3);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleSimd128ArraySimd128, TupleSimd128Array>::call_usize_8(
            (*this).print_one,
            is_4,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<TupleFloat32_2, TupleFloat32> {
    #[inline]
    pub unsafe fn call_wasm_opcode(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleFloat32_2, TupleFloat32>::call_wasm_opcode_usize(
            (*this).print_one,
            is,
        );
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleFloat32_2, TupleFloat32>::call_usize_3::<1>(
            (*this).print_one,
            is_2,
        );
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleFloat32_2, TupleFloat32>::call_usize_3::<2>(
            (*this).print_one,
            is_3,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosureWasmOpcode_2 {
    #[inline]
    pub unsafe fn call_float32(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>) {
        AutodetectAggregatePrinterPrintUserValueClosureWasmOpcode::call_wasm_opcode((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosureWasmOpcode::call_usize_2((*this).print_one, is_2);
    }
}

impl
    AutodetectAggregatePrinterPrintUserValueClosure_2<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeFuzzBinopOp>
{
    #[inline]
    pub unsafe fn call_wasm_opcode_tuple(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
            TupleWasmOpcodeFuzzBinopOp,
        >::call_usize_15::<0>((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
            TupleWasmOpcodeFuzzBinopOp,
        >::call_usize_15::<1>((*this).print_one, is_2);
        AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
            TupleWasmOpcodeFuzzBinopOp,
        >::call_usize_4::<2>((*this).print_one, is_3);
        AutodetectAggregatePrinterPrintUserValueClosure::<
            TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
            TupleWasmOpcodeFuzzBinopOp,
        >::call_usize_7::<3, FuzzBinopOp>((*this).print_one, is_4);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128> {
    #[inline]
    pub unsafe fn call_usize_wasm_opcode_tuple(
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
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128>::call_usize_16::<0>((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128>::call_usize_16::<1>((*this).print_one, is_2);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128>::call_usize_16::<2>((*this).print_one, is_3);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128>::call_usize_17::<3, Simd128, 4>((*this).print_one, is_4);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128>::call_usize_17::<4, u8, 16>((*this).print_one, is_5);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128>::call_usize_17::<5, u8, 16>((*this).print_one, is_6);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128>::call_usize_17::<6, u8, 16>((*this).print_one, is_7);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128>::call_usize_17::<7, u8, 16>((*this).print_one, is_8);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128>::call_usize_17::<8, u8, 16>((*this).print_one, is_9);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128>::call_usize_17::<9, u8, 16>((*this).print_one, is_10);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128>::call_wasm_opcode_simd128((*this).print_one, is_11);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128>::call_wasm_opcode_simd128_2((*this).print_one, is_12);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode> {
    #[inline]
    pub unsafe fn call_usize_wasm_opcode(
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
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode>::call_usize_16::<0>((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode>::call_usize_16::<1>((*this).print_one, is_2);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode>::call_usize_16::<2>((*this).print_one, is_3);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode>::call_usize_16::<3>((*this).print_one, is_4);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode>::call_wasm_opcode_wasm_opcode((*this).print_one, is_5);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode>::call_usize_17::<5, i32>((*this).print_one, is_6);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode>::call_usize_17::<6, u8>((*this).print_one, is_7);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode>::call_usize_17::<7, i32>((*this).print_one, is_8);
        AutodetectAggregatePrinterPrintUserValueClosure::<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode>::call_wasm_opcode_wasm_opcode_2((*this).print_one, is_9);
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<FuzzBinopOp, TupleU8U8Bool> {
    #[inline]
    pub unsafe fn call_usize_fuzz_binop_op(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosure::<FuzzBinopOp, TupleU8U8Bool>::call_usize_9::<0>(
            (*this).print_one,
            is,
        );
        AutodetectAggregatePrinterPrintUserValueClosure::<FuzzBinopOp, TupleU8U8Bool>::call_usize_9::<1>(
            (*this).print_one,
            is_2,
        );
        AutodetectAggregatePrinterPrintUserValueClosure::<FuzzBinopOp, TupleU8U8Bool>::call_fuzz_binop_op(
            (*this).print_one,
            is_3,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<FuzzExtMulPairwiseOp, TupleWasmOpcodeU8> {
    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_op(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosure::<FuzzExtMulPairwiseOp, TupleWasmOpcodeU8>::call_usize_15::<0>(
            (*this).print_one,
            is,
        );
        AutodetectAggregatePrinterPrintUserValueClosure::<FuzzExtMulPairwiseOp, TupleWasmOpcodeU8>::call_usize_15::<1>(
            (*this).print_one,
            is_2,
        );
        AutodetectAggregatePrinterPrintUserValueClosure::<FuzzExtMulPairwiseOp, TupleWasmOpcodeU8>::call_usize::<2, u8>(
            (*this).print_one,
            is_3,
        );
        AutodetectAggregatePrinterPrintUserValueClosure::<FuzzExtMulPairwiseOp, TupleWasmOpcodeU8>::call_usize::<3, u8>(
            (*this).print_one,
            is_4,
        );
    }
}

impl AutodetectAggregatePrinterPrintUserValueClosure_2<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp> {
    #[inline]
    pub unsafe fn call_usize_usize_2(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
        is_5: integral_constant<usize>,
        is_6: integral_constant<usize>,
        is_7: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosure::<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp>::call_usize_16::<0>((*this).print_one, is);
        AutodetectAggregatePrinterPrintUserValueClosure::<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp>::call_usize_16::<1>((*this).print_one, is_2);
        AutodetectAggregatePrinterPrintUserValueClosure::<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp>::call_usize_17::<2>((*this).print_one, is_3);
        AutodetectAggregatePrinterPrintUserValueClosure::<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp>::call_fuzz_ext_mul_pairwise_tree((*this).print_one, is_4);
        AutodetectAggregatePrinterPrintUserValueClosure::<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp>::call_usize_18::<4>((*this).print_one, is_5);
        AutodetectAggregatePrinterPrintUserValueClosure::<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp>::call_usize_17::<5>((*this).print_one, is_6);
        AutodetectAggregatePrinterPrintUserValueClosure::<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp>::call_usize_18::<6>((*this).print_one, is_7);
    }
}

impl<T: Copy, U: Copy> AutodetectAggregatePrinterPrintUserValueClosure_2<T, tuple_2<*const U, *const bool>> {
    #[inline]
    pub unsafe fn call_usize_2(this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>) {
        AutodetectAggregatePrinterPrintUserValueClosure::<T, tuple_2<*const U, *const bool>>::call_usize_12(
            (*this).print_one,
            is,
        );
        AutodetectAggregatePrinterPrintUserValueClosure::<T, tuple_2<*const U, *const bool>>::call_usize_20(
            (*this).print_one,
            is_2,
        );
    }
}

pub trait PrintUserValue<T>: Sized {
    unsafe fn print_user_value(this: *mut Self, v: *const T, out: FormatRawSink, mode: PrintMode);
}

impl PrintUserValue<array<i32, 4>> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *mut Self, v: *const array<i32, 4>, out: FormatRawSink, mode: PrintMode) {
        AutodetectAggregatePrinter::print_user_value_i32_array(this, v, out, mode)
    }
}

impl PrintUserValue<array<u8, 16>> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *mut Self, v: *const array<u8, 16>, out: FormatRawSink, mode: PrintMode) {
        AutodetectAggregatePrinter::print_user_value_u8(this, v, out, mode)
    }
}

impl PrintUserValue<array<Simd128, 2>> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *mut Self, v: *const array<Simd128, 2>, out: FormatRawSink, mode: PrintMode) {
        AutodetectAggregatePrinter::print_user_value_simd128_array(this, v, out, mode)
    }
}

impl PrintUserValue<array<Simd128, 3>> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *mut Self, v: *const array<Simd128, 3>, out: FormatRawSink, mode: PrintMode) {
        AutodetectAggregatePrinter::print_user_value_simd128_array_2(this, v, out, mode)
    }
}

impl PrintUserValue<array<Simd128, 4>> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *mut Self, v: *const array<Simd128, 4>, out: FormatRawSink, mode: PrintMode) {
        AutodetectAggregatePrinter::print_user_value_simd128_array_3(this, v, out, mode)
    }
}

impl PrintUserValue<PairStringBasicStringConstValue> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(
        this: *mut Self,
        v: *const PairStringBasicStringConstValue,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        AutodetectAggregatePrinter::print_user_value_string_pair(this, v, out, mode)
    }
}

impl PrintUserValue<TupleI32U8U8> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *mut Self, v: *const TupleI32U8U8, out: FormatRawSink, mode: PrintMode) {
        AutodetectAggregatePrinter::print_user_value_i32_tuple(this, v, out, mode)
    }
}

impl PrintUserValue<TupleI32U8U8Allocator> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *mut Self, v: *const TupleI32U8U8Allocator, out: FormatRawSink, mode: PrintMode) {
        AutodetectAggregatePrinter::print_user_value_i32_tuple_2(this, v, out, mode)
    }
}

impl PrintUserValue<tuple<i32>> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *mut Self, v: *const tuple<i32>, out: FormatRawSink, mode: PrintMode) {
        AutodetectAggregatePrinter::print_user_value_i32_tuple_3(this, v, out, mode)
    }
}

impl PrintUserValue<TupleFuzzExtMulPairwiseTreeSimd128> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(
        this: *mut Self,
        v: *const TupleFuzzExtMulPairwiseTreeSimd128,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        AutodetectAggregatePrinter::print_user_value_simd128_array_tuple(this, v, out, mode)
    }
}

impl PrintUserValue<tuple_2<SetI32Allocator, SetI32Allocator>> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(
        this: *mut Self,
        v: *const tuple_2<SetI32Allocator, SetI32Allocator>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        AutodetectAggregatePrinter::print_user_value_i32_set_tuple(this, v, out, mode)
    }
}

impl PrintUserValue<TupleStringBasicStringString> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(
        this: *mut Self,
        v: *const TupleStringBasicStringString,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        AutodetectAggregatePrinter::print_user_value_string_tuple(this, v, out, mode)
    }
}

impl PrintUserValue<TupleFlagsFlagsU8> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *mut Self, v: *const TupleFlagsFlagsU8, out: FormatRawSink, mode: PrintMode) {
        AutodetectAggregatePrinter::print_user_value_string_tuple_2(this, v, out, mode)
    }
}

impl PrintUserValue<TupleFlagsFlagsU16> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *mut Self, v: *const TupleFlagsFlagsU16, out: FormatRawSink, mode: PrintMode) {
        AutodetectAggregatePrinter::print_user_value_string_tuple_3(this, v, out, mode)
    }
}

impl PrintUserValue<tuple<basic_string<i8>>> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(
        this: *mut Self,
        v: *const tuple<basic_string<i8>>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        AutodetectAggregatePrinter::print_user_value_string_tuple_4(this, v, out, mode)
    }
}

impl PrintUserValue<tuple_2<VectorI32Allocator, i32>> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(
        this: *mut Self,
        v: *const tuple_2<VectorI32Allocator, i32>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        AutodetectAggregatePrinter::print_user_value_i32_vector_tuple(this, v, out, mode)
    }
}

impl PrintUserValue<tuple<VectorModuleAllocator>> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(
        this: *mut Self,
        v: *const tuple<VectorModuleAllocator>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        AutodetectAggregatePrinter::print_user_value_module_vector_tuple(this, v, out, mode)
    }
}

impl PrintUserValue<tuple<ModuleGraphSpec>> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *mut Self, v: *const tuple<ModuleGraphSpec>, out: FormatRawSink, mode: PrintMode) {
        AutodetectAggregatePrinter::print_user_value_module_graph_spec(this, v, out, mode)
    }
}

impl PrintUserValue<TupleSimd128ArraySimd128> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(
        this: *mut Self,
        v: *const TupleSimd128ArraySimd128,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        AutodetectAggregatePrinter::print_user_value_wasm_opcode(this, v, out, mode)
    }
}

impl PrintUserValue<TupleFloat32_2> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *mut Self, v: *const TupleFloat32_2, out: FormatRawSink, mode: PrintMode) {
        AutodetectAggregatePrinter::print_user_value_wasm_opcode_2(this, v, out, mode)
    }
}

impl PrintUserValue<tuple_2<WasmOpcode, Float32>> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(
        this: *mut Self,
        v: *const tuple_2<WasmOpcode, Float32>,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        AutodetectAggregatePrinter::print_user_value_wasm_opcode_3(this, v, out, mode)
    }
}

impl PrintUserValue<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(
        this: *mut Self,
        v: *const TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        AutodetectAggregatePrinter::print_user_value_wasm_opcode_4(this, v, out, mode)
    }
}

impl PrintUserValue<TupleWasmOpcodeSimd128Simd128> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(
        this: *mut Self,
        v: *const TupleWasmOpcodeSimd128Simd128,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        AutodetectAggregatePrinter::print_user_value_wasm_opcode_5(this, v, out, mode)
    }
}

impl PrintUserValue<TupleWasmOpcodeWasmOpcodeSimd128> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(
        this: *mut Self,
        v: *const TupleWasmOpcodeWasmOpcodeSimd128,
        out: FormatRawSink,
        mode: PrintMode,
    ) {
        AutodetectAggregatePrinter::print_user_value_wasm_opcode_6(this, v, out, mode)
    }
}

impl PrintUserValue<FuzzBinopOp> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *mut Self, v: *const FuzzBinopOp, out: FormatRawSink, mode: PrintMode) {
        AutodetectAggregatePrinter::print_user_value_fuzz_binop_op(this, v, out, mode)
    }
}

impl PrintUserValue<FuzzExtMulPairwiseTree> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *mut Self, v: *const FuzzExtMulPairwiseTree, out: FormatRawSink, mode: PrintMode) {
        AutodetectAggregatePrinter::print_user_value_fuzz_ext_mul_pairwise_tree(this, v, out, mode)
    }
}

impl PrintUserValue<ValueType> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *mut Self, v: *const ValueType, out: FormatRawSink, mode: PrintMode) {
        AutodetectAggregatePrinter::print_user_value_value_type(this, v, out, mode)
    }
}

impl PrintUserValue<ArrayType> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *mut Self, v: *const ArrayType, out: FormatRawSink, mode: PrintMode) {
        AutodetectAggregatePrinter::print_user_value_array_type(this, v, out, mode)
    }
}

impl PrintUserValue<FieldType> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *mut Self, v: *const FieldType, out: FormatRawSink, mode: PrintMode) {
        AutodetectAggregatePrinter::print_user_value_field_type(this, v, out, mode)
    }
}

impl PrintUserValue<FunctionType> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *mut Self, v: *const FunctionType, out: FormatRawSink, mode: PrintMode) {
        AutodetectAggregatePrinter::print_user_value_function_type(this, v, out, mode)
    }
}

impl PrintUserValue<Module> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *mut Self, v: *const Module, out: FormatRawSink, mode: PrintMode) {
        AutodetectAggregatePrinter::print_user_value_module(this, v, out, mode)
    }
}

impl PrintUserValue<NumType> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *mut Self, v: *const NumType, out: FormatRawSink, mode: PrintMode) {
        AutodetectAggregatePrinter::print_user_value_num_type(this, v, out, mode)
    }
}

impl PrintUserValue<RecursionGroup> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *mut Self, v: *const RecursionGroup, out: FormatRawSink, mode: PrintMode) {
        AutodetectAggregatePrinter::print_user_value_recursion_group(this, v, out, mode)
    }
}

impl PrintUserValue<StructType> for AutodetectAggregatePrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *mut Self, v: *const StructType, out: FormatRawSink, mode: PrintMode) {
        AutodetectAggregatePrinter::print_user_value_struct_type(this, v, out, mode)
    }
}

pub type AutodetectAggregatePrinterPrintUserValueClosureI32SetTuple = AutodetectAggregatePrinterPrintUserValueClosure<
    tuple_2<SetI32Allocator, SetI32Allocator>,
    tuple_2<*const SetI32Allocator, *const SetI32Allocator>,
>;

pub type AutodetectAggregatePrinterPrintUserValueClosureU8 =
    AutodetectAggregatePrinterPrintUserValueClosure<array<u8, 16>, tuple_13<*const u8>>;

pub type AutodetectAggregatePrinterPrintUserValueClosureStructType =
    AutodetectAggregatePrinterPrintUserValueClosure<StructType, tuple<*const VectorFieldTypeAllocator>>;

pub type AutodetectAggregatePrinterPrintUserValueClosureModule =
    AutodetectAggregatePrinterPrintUserValueClosure<Module, tuple<*const VectorRecursionGroupAllocator>>;

pub type AutodetectAggregatePrinterPrintUserValueClosureArrayType =
    AutodetectAggregatePrinterPrintUserValueClosure<ArrayType, tuple<*const FieldType>>;

pub type AutodetectAggregatePrinterPrintUserValueClosureWasmOpcode = AutodetectAggregatePrinterPrintUserValueClosure<
    tuple_2<WasmOpcode, Float32>,
    tuple_2<*const WasmOpcode, *const Float32>,
>;

pub type AutodetectAggregatePrinterPrintUserValueClosureFieldType =
    AutodetectAggregatePrinterPrintUserValueClosure<FieldType, tuple_2<*const ValType, *const bool>>;

pub type AutodetectAggregatePrinterPrintUserValueClosureSimd128_4 =
    AutodetectAggregatePrinterPrintUserValueClosure<array<Simd128, 4>, TupleSimd128Simd128>;

pub type AutodetectAggregatePrinterPrintUserValueClosureString =
    AutodetectAggregatePrinterPrintUserValueClosure<tuple<basic_string<i8>>, tuple<*const basic_string<i8>>>;

pub type AutodetectAggregatePrinterPrintUserValueClosureSimd128_3 =
    AutodetectAggregatePrinterPrintUserValueClosure<array<Simd128, 3>, TupleSimd128>;

pub type AutodetectAggregatePrinterPrintUserValueClosureI32Array =
    AutodetectAggregatePrinterPrintUserValueClosure<array<i32, 4>, TupleI32I32I32>;

pub type AutodetectAggregatePrinterPrintUserValueClosureSimd128_2 =
    AutodetectAggregatePrinterPrintUserValueClosure<array<Simd128, 2>, tuple_2<*const Simd128, *const Simd128>>;

pub type AutodetectAggregatePrinterPrintUserValueClosureNumType =
    AutodetectAggregatePrinterPrintUserValueClosure<NumType, tuple<*const ValueType>>;

pub type AutodetectAggregatePrinterPrintUserValueClosureI32VectorTuple =
    AutodetectAggregatePrinterPrintUserValueClosure<
        tuple_2<VectorI32Allocator, i32>,
        tuple_2<*const VectorI32Allocator, *const i32>,
    >;

pub type AutodetectAggregatePrinterPrintUserValueClosureModuleGraphSpec =
    AutodetectAggregatePrinterPrintUserValueClosure<tuple<ModuleGraphSpec>, tuple<*const ModuleGraphSpec>>;

pub type AutodetectAggregatePrinterPrintUserValueClosureModuleVectorTuple =
    AutodetectAggregatePrinterPrintUserValueClosure<tuple<VectorModuleAllocator>, tuple<*const VectorModuleAllocator>>;

pub type AutodetectAggregatePrinterPrintUserValueClosureI32Tuple =
    AutodetectAggregatePrinterPrintUserValueClosure<tuple<i32>, tuple<*const i32>>;

pub type AutodetectAggregatePrinterPrintUserValueClosureRecursionGroup =
    AutodetectAggregatePrinterPrintUserValueClosure<
        RecursionGroup,
        tuple_2<*const VectorSubTypeAllocator, *const bool>,
    >;

pub type AutodetectAggregatePrinterPrintUserValueClosureFunctionType = AutodetectAggregatePrinterPrintUserValueClosure<
    FunctionType,
    tuple_2<*const VectorValTypeAllocator, *const VectorValTypeAllocator>,
>;

pub trait Call: Sized {
    unsafe fn call(this: *const Self, i: integral_constant<usize>);
}

impl Call for AutodetectAggregatePrinterPrintUserValueClosureI32Tuple {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        AutodetectAggregatePrinterPrintUserValueClosureI32Tuple::call_i32_tuple(this, i)
    }
}

impl Call for AutodetectAggregatePrinterPrintUserValueClosureString {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        AutodetectAggregatePrinterPrintUserValueClosureString::call_string(this, i)
    }
}

impl<T: Copy, U: Copy> Call
    for AutodetectAggregatePrinterPrintUserValueClosure<T, tuple<*const vector<U, allocator<U>>>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        AutodetectAggregatePrinterPrintUserValueClosure::<T, tuple<*const vector<U, allocator<U>>>>::call_usize_14(
            this, i,
        )
    }
}

impl Call for AutodetectAggregatePrinterPrintUserValueClosureModuleGraphSpec {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        AutodetectAggregatePrinterPrintUserValueClosureModuleGraphSpec::call_module_graph_spec(this, i)
    }
}

pub type AutodetectAggregatePrinterPrintUserValueClosureModuleGraphSpec_2 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<tuple<ModuleGraphSpec>, tuple<*const ModuleGraphSpec>>;

pub type AutodetectAggregatePrinterPrintUserValueClosureModuleVectorTuple_2 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<
        tuple<VectorModuleAllocator>,
        tuple<*const VectorModuleAllocator>,
    >;

pub type AutodetectAggregatePrinterPrintUserValueClosureFieldType_2 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<FieldType, tuple_2<*const ValType, *const bool>>;

pub type AutodetectAggregatePrinterPrintUserValueClosureModule_2 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<Module, tuple<*const VectorRecursionGroupAllocator>>;

pub type AutodetectAggregatePrinterPrintUserValueClosureI32Tuple_2 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<tuple<i32>, tuple<*const i32>>;

pub type AutodetectAggregatePrinterPrintUserValueClosureSimd128_3_2 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<array<Simd128, 3>, TupleSimd128>;

pub type AutodetectAggregatePrinterPrintUserValueClosureU8_2 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<array<u8, 16>, tuple_13<*const u8>>;

pub type AutodetectAggregatePrinterPrintUserValueClosureWasmOpcode_2 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<
        tuple_2<WasmOpcode, Float32>,
        tuple_2<*const WasmOpcode, *const Float32>,
    >;

pub type AutodetectAggregatePrinterPrintUserValueClosureNumType_2 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<NumType, tuple<*const ValueType>>;

pub type AutodetectAggregatePrinterPrintUserValueClosureSimd128_4_2 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<array<Simd128, 4>, TupleSimd128Simd128>;

pub type AutodetectAggregatePrinterPrintUserValueClosureArrayType_2 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<ArrayType, tuple<*const FieldType>>;

pub type AutodetectAggregatePrinterPrintUserValueClosureFunctionType_2 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<
        FunctionType,
        tuple_2<*const VectorValTypeAllocator, *const VectorValTypeAllocator>,
    >;

pub type AutodetectAggregatePrinterPrintUserValueClosureI32Array_2 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<array<i32, 4>, TupleI32I32I32>;

pub type AutodetectAggregatePrinterPrintUserValueClosureRecursionGroup_2 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<
        RecursionGroup,
        tuple_2<*const VectorSubTypeAllocator, *const bool>,
    >;

pub type AutodetectAggregatePrinterPrintUserValueClosureSimd128_2_2 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<array<Simd128, 2>, tuple_2<*const Simd128, *const Simd128>>;

pub type AutodetectAggregatePrinterPrintUserValueClosureI32VectorTuple_2 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<
        tuple_2<VectorI32Allocator, i32>,
        tuple_2<*const VectorI32Allocator, *const i32>,
    >;

pub type AutodetectAggregatePrinterPrintUserValueClosureI32SetTuple_2 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<
        tuple_2<SetI32Allocator, SetI32Allocator>,
        tuple_2<*const SetI32Allocator, *const SetI32Allocator>,
    >;

pub type AutodetectAggregatePrinterPrintUserValueClosureString_2 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<tuple<basic_string<i8>>, tuple<*const basic_string<i8>>>;

pub type AutodetectAggregatePrinterPrintUserValueClosureStructType_2 =
    AutodetectAggregatePrinterPrintUserValueClosure_2<StructType, tuple<*const VectorFieldTypeAllocator>>;

impl
    Call_4<
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for AutodetectAggregatePrinterPrintUserValueClosureI32Array_2
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosureI32Array_2::call_i32_array(this, is, is_2, is_3, is_4)
    }
}

impl Call_17 for AutodetectAggregatePrinterPrintUserValueClosureU8_2 {
    #[inline(always)]
    unsafe fn call(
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
        AutodetectAggregatePrinterPrintUserValueClosureU8_2::call_usize_usize_2(
            this, is, is_2, is_3, is_4, is_5, is_6, is_7, is_8, is_9, is_10, is_11, is_12, is_13, is_14, is_15, is_16,
        )
    }
}

impl
    Call_4<
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for AutodetectAggregatePrinterPrintUserValueClosureSimd128_4_2
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosureSimd128_4_2::call_simd128_array(this, is, is_2, is_3, is_4)
    }
}

impl
    Call_4<
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for AutodetectAggregatePrinterPrintUserValueClosure_2<TupleI32U8U8, TupleI32U8>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosure_2::<TupleI32U8U8, TupleI32U8>::call_i32_tuple(
            this, is, is_2, is_3, is_4,
        )
    }
}

impl
    Call_4<
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    >
    for AutodetectAggregatePrinterPrintUserValueClosure_2<
        TupleFuzzExtMulPairwiseTreeSimd128,
        TupleFuzzExtMulPairwiseTree,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosure_2::<
            TupleFuzzExtMulPairwiseTreeSimd128,
            TupleFuzzExtMulPairwiseTree,
        >::call_simd128_array_tuple(this, is, is_2, is_3, is_4)
    }
}

impl
    Call_4<
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for AutodetectAggregatePrinterPrintUserValueClosure_2<TupleSimd128ArraySimd128, TupleSimd128Array>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosure_2::<TupleSimd128ArraySimd128, TupleSimd128Array>::call_wasm_opcode_tuple(this, is, is_2, is_3, is_4)
    }
}

impl
    Call_4<
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    >
    for AutodetectAggregatePrinterPrintUserValueClosure_2<
        TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
        TupleWasmOpcodeFuzzBinopOp,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosure_2::<
            TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
            TupleWasmOpcodeFuzzBinopOp,
        >::call_wasm_opcode_tuple(this, is, is_2, is_3, is_4)
    }
}

impl Call_15
    for AutodetectAggregatePrinterPrintUserValueClosure_2<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128>
{
    #[inline(always)]
    unsafe fn call(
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
        AutodetectAggregatePrinterPrintUserValueClosure_2::<TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeSimd128>::call_usize_wasm_opcode_tuple(this, is, is_2, is_3, is_4, is_5, is_6, is_7, is_8, is_9, is_10, is_11, is_12)
    }
}

impl Call_14
    for AutodetectAggregatePrinterPrintUserValueClosure_2<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode>
{
    #[inline(always)]
    unsafe fn call(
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
        AutodetectAggregatePrinterPrintUserValueClosure_2::<TupleWasmOpcodeWasmOpcodeSimd128, TupleWasmOpcodeWasmOpcode>::call_usize_wasm_opcode(this, is, is_2, is_3, is_4, is_5, is_6, is_7, is_8, is_9)
    }
}

impl
    Call_4<
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for AutodetectAggregatePrinterPrintUserValueClosure_2<FuzzExtMulPairwiseOp, TupleWasmOpcodeU8>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosure_2::<FuzzExtMulPairwiseOp, TupleWasmOpcodeU8>::call_fuzz_ext_mul_pairwise_op(this, is, is_2, is_3, is_4)
    }
}

impl in_grammar_impl::Call_2
    for AutodetectAggregatePrinterPrintUserValueClosure_2<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
        is_5: integral_constant<usize>,
        is_6: integral_constant<usize>,
        is_7: integral_constant<usize>,
    ) {
        AutodetectAggregatePrinterPrintUserValueClosure_2::<FuzzExtMulPairwiseTree, TupleFuzzExtMulPairwiseOp>::call_usize_usize_2(this, is, is_2, is_3, is_4, is_5, is_6, is_7)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnknownPrinter {
    pub _empty: u8,
}

impl UnknownPrinter {
    #[inline]
    pub unsafe fn print_user_value<T: Copy>(this: *mut Self, v: *const T, out: FormatRawSink, mode: PrintMode) {
        if matches!(mode, PrintMode::HumanReadable) {
            // Some standard types have operator<<.
        }
        format_format_raw_sink(out, &bind::FormatSpecTemplate::new(c"<unprintable value>".as_ptr()));
    }
}

impl<T: Copy> PrintUserValue<T> for UnknownPrinter {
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

pub unsafe fn autodetect_type_printer_4() -> StringPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    StringPrinter { _empty: 0 }
}

pub unsafe fn autodetect_type_printer_5() -> CustomPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    CustomPrinter { _empty: 0 }
}

pub unsafe fn autodetect_type_printer_f64() -> FloatingPrinter {
    // The order of these checks somewhat matters. Most of the concrete types have
    // AbslStringify, so they should come first not to be captured by the custom
    // printer case. The aggregate case comes after the custom case so that the
    // user can override the default aggregate printer.
    FloatingPrinter { _empty: 0 }
}

pub unsafe fn print_floating_point_literal<T: Copy>(
    v: T,
    out: FormatRawSink,
    suffix: basic_string_view<i8, CharTraitsI8>,
) where
    FormatArgImpl: Init<T>,
    numeric_limits<T>: MaxDigits10,
    T: Isfinite,
{
    // "%#.*gf" would get us a valid literal, but the result would be unreasonably
    // long. Unfortunately, both the retention of a decimal point and the
    // retention of trailing zeros are controlled by that flag for g, and that
    // format specifier is needed to reasonably choose between decimal and
    // exponential notation.
    let mut num_string = rt::room!(basic_string<i8>);
    str_format_3::<655355, 0x9fe00, i32, T>(
        &raw mut num_string,
        &FormatSpecTemplate_2::<655355, 0x9fe00>::new(c"%.*g".as_ptr()),
        <numeric_limits<T> as MaxDigits10>::value().p(),
        &raw const v,
    );
    let _num_string = rt::guard(&raw mut num_string);
    let needs_decimal = <T as Isfinite>::isfinite(v)
        && !str_contains_i8(<basic_string<i8>>::to_string_view(&raw const num_string), b'.' as i8)
        && !str_contains_i8(<basic_string<i8>>::to_string_view(&raw const num_string), b'e' as i8);
    let needs_suffix = <T as Isfinite>::isfinite(v);
    format_string(
        out,
        &FormatSpecTemplate524292_262148::new(c"%s%s%s".as_ptr()),
        &raw const num_string,
        if needs_decimal { c".".as_ptr() } else { rt::EMPTY.as_ptr() },
        &if needs_suffix {
            suffix
        } else {
            basic_string_view::<i8, CharTraitsI8> {
                __data: rt::EMPTY.as_ptr(),
                __size: 0,
                _of: std::marker::PhantomData,
            }
        },
    );
}

pub trait PrintUserValue_3<T>: Sized {
    unsafe fn print_user_value(this: *const Self, v: T, out: FormatRawSink, mode: PrintMode);
}

impl IntegralPrinter {
    pub unsafe fn print_user_value_bool(this: *const Self, v: bool, out: FormatRawSink, p3: PrintMode) {
        format_str_format_raw_sink(
            out,
            &FormatSpecTemplate::<262148>::new(c"%s".as_ptr()),
            if v { c"true".as_ptr() } else { c"false".as_ptr() },
        );
    }
}

impl PrintUserValue_3<bool> for IntegralPrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *const Self, v: bool, out: FormatRawSink, p3: PrintMode) {
        IntegralPrinter::print_user_value_bool(this, v, out, p3)
    }
}

pub trait PrintUserValue_4<T>: Sized {
    unsafe fn print_user_value(this: *const IntegralPrinter, v: T, out: FormatRawSink, p3: PrintMode);
}

impl IntegralPrinter {
    pub unsafe fn print_user_value_uint128(this: *const Self, v: uint128, out: FormatRawSink, p3: PrintMode) {
        format::<655355, uint128>(out, &FormatSpecTemplate::<655355>::new(c"%d".as_ptr()), &raw const v);
    }
}

impl PrintUserValue_4<uint128> for IntegralPrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *const Self, v: uint128, out: FormatRawSink, p3: PrintMode) {
        IntegralPrinter::print_user_value_uint128(this, v, out, p3)
    }
}

impl IntegralPrinter {
    pub unsafe fn print_user_value_int128(this: *const Self, v: int128, out: FormatRawSink, p3: PrintMode) {
        format::<655355, int128>(out, &FormatSpecTemplate::<655355>::new(c"%d".as_ptr()), &raw const v);
    }
}

impl PrintUserValue_4<int128> for IntegralPrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *const Self, v: int128, out: FormatRawSink, p3: PrintMode) {
        IntegralPrinter::print_user_value_int128(this, v, out, p3)
    }
}

impl IntegralPrinter {
    pub unsafe fn print_user_value_i8(this: *const Self, v: i8, out: FormatRawSink, mode: PrintMode) {
        let unsigned_v = v as u8;
        match mode {
            PrintMode::HumanReadable => {
                if isprint(v as i32) != 0 {
                    str_format::format_format_raw_sink::<0x1fffb, 0x1fffb, i8, i8>(
                        out,
                        &FormatSpecTemplate_2::<0x1fffb, 0x1fffb>::new(c"'%c' (%d)".as_ptr()),
                        &raw const v,
                        &raw const v,
                    );
                } else {
                    str_format::format_format_raw_sink::<655355, 655355, u8, u8>(
                        out,
                        &FormatSpecTemplate_2::<655355, 655355>::new(c"0x%02x (%u)".as_ptr()),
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

impl PrintUserValue_3<i8> for IntegralPrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *const Self, v: i8, out: FormatRawSink, mode: PrintMode) {
        IntegralPrinter::print_user_value_i8(this, v, out, mode)
    }
}

pub unsafe fn print_non_finite(
    v: f64,
    nan: basic_string_view<i8, CharTraitsI8>,
    type_: basic_string_view<i8, CharTraitsI8>,
    out: FormatRawSink,
) {
    if isnan_f64(v) {
        format::<524292, basic_string_view<i8, CharTraitsI8>>(
            out,
            &FormatSpecTemplate::<524292>::new(c"std::%s(\"\")".as_ptr()),
            &raw const nan,
        );
    } else {
        format_str_string_view(
            out,
            &FormatSpecTemplate_2::<262148, 524292>::new(c"%sstd::numeric_limits<%s>::infinity()".as_ptr()),
            if v > 0.0 { rt::EMPTY.as_ptr() } else { c"-".as_ptr() },
            &raw const type_,
        );
    }
}

impl FloatingPrinter {
    pub unsafe fn print_user_value(this: *const Self, v: f32, out: FormatRawSink, mode: PrintMode) {
        if matches!(mode, PrintMode::SourceCode) && !isfinite(v) {
            print_non_finite(
                v as f64,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"nanf".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"float".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                out,
            );
            return;
        }
        print_floating_point_literal::<f32>(
            v,
            out,
            basic_string_view::<i8, CharTraitsI8> { __data: c"f".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
    }

    pub unsafe fn print_user_value_f64(this: *const Self, v: f64, out: FormatRawSink, mode: PrintMode) {
        if matches!(mode, PrintMode::SourceCode) && !isfinite_f64(v) {
            print_non_finite(
                v,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"nan".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"double".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                out,
            );
            return;
        }
        print_floating_point_literal::<f64>(
            v,
            out,
            basic_string_view::<i8, CharTraitsI8> {
                __data: rt::EMPTY.as_ptr(),
                __size: 0,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl PrintUserValue_3<f64> for FloatingPrinter {
    #[inline(always)]
    unsafe fn print_user_value(this: *const Self, v: f64, out: FormatRawSink, mode: PrintMode) {
        FloatingPrinter::print_user_value_f64(this, v, out, mode)
    }
}

impl FloatingPrinter {
    pub unsafe fn print_user_value_rtf80(this: *const Self, v: rt::f80, out: FormatRawSink, mode: PrintMode) {
        if matches!(mode, PrintMode::SourceCode) && !isfinite_rtf80(v) {
            print_non_finite(
                rt::f80_to_f64(v),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"nanl".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"long double".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
                out,
            );
            return;
        }
        print_floating_point_literal::<rt::f80>(
            v,
            out,
            basic_string_view::<i8, CharTraitsI8> { __data: c"L".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
    }
}
