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
// From third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h

use crate::include::v8_maybe;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::array::array;
use crate::lib::functional::{Destroy, NewCopy, NewMove, __policy_func, __policy_storage, function};
use crate::lib::list::list;
use crate::lib::memory::allocator;
use crate::lib::optional::{
    OptionalMoveBaseTrue, __optional_copy_base, __optional_destruct_base, __optional_move_base, optional, optional_2,
};
use crate::lib::tuple::{TupleImplUsize_2, tuple, tuple_4};
use crate::lib::vector::{VectorConstructTransaction, vector};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl4, RequireCustomCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
#[cfg(feature = "unittests")]
use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, ModuleGraphSpec, OpKind,
    SourceModuleSpec, StmtSpec, SyntheticModuleKind, ThenExportSpec, ThenSettleKind, WrapperKind,
};
#[cfg(feature = "unittests")]
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
#[cfg(feature = "unittests")]
use crate::lib::absl::random::distributions::{bernoulli, uniform_bit_gen_ref, uniform_bit_gen_ref_u32};
#[cfg(feature = "unittests")]
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
#[cfg(feature = "unittests")]
use crate::lib::absl::strings::str_format::f_print_f;
#[cfg(feature = "unittests")]
use crate::lib::json::value::Value;
#[cfg(feature = "unittests")]
use crate::lib::map::MapValueString;
#[cfg(feature = "unittests")]
use crate::lib::optional::{
    OptionalASTNode, OptionalASTNodeTuple, OptionalCopyableAnyList, OptionalCopyableAnyListTuple,
    OptionalElementOfImplCorpusTypeListU8, OptionalElementOfImplCorpusTypeVariant,
    OptionalElementOfImplCorpusTypeVariantList, OptionalI8List, OptionalI8TupleList, OptionalList,
    OptionalMoveBaseCopyableAnyVariant, OptionalMoveBaseStringDictionaryEntry, OptionalStringList,
    OptionalTupleVariantList, OptionalTupleVariantVariant, OptionalU8List, OptionalU8ListTuple, OptionalU8TupleList,
    OptionalU8TupleList_2, OptionalU8TupleTuple, OptionalVariantList, OptionalVariantTuple,
};
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    TupleCopyableAnyTupleCopyableAny, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleElementOfImplCorpusTypeVariantList, TupleI8Variant,
    TupleSimd128ArraySimd128, TupleU8ListTupleU8, TupleU8ListU8, TupleWasmOpcodeBoolSimd128,
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128,
};
#[cfg(feature = "unittests")]
use crate::lib::variant::{
    CopyAssignmentArrayType, CopyAssignmentElementOfImplCorpusType, CopyAssignmentElementOfImplCorpusTypeTuple,
    CopyConstructorStringTuple, TraitsString, VariantElementOfImplCorpusType, VariantI8TupleU16, VariantI8TupleU8,
    VariantNumType, VariantVariant,
};
#[cfg(feature = "unittests")]
use crate::lib::vector::{VectorSimd128_3, VectorSimd128_4, VectorWasmOpcode};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate0;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::absl::strings::str_format::f_print_f_io_file;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleCopyableAny, TupleCopyableAnyCopyableAny, TupleElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeTuple, TupleElementOfImplCorpusTypeU8, TupleElementOfImplCorpusTypeVariant,
    TupleElementOfImplCorpusTypeVariantVariant, TupleF64, TupleI32Set, TupleI32VectorI32, TupleI8, TupleModule,
    TupleModuleGraphSpec, TupleStringBasicStringCopyableAny, TupleStringBasicStringI8, TupleStringBasicStringString,
    TupleU8ElementOfImplCorpusType, TupleU8Tuple, TupleVariant, TupleWasmOpcode,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplU8InRangeImplSourceModuleSpec, AggregateOfImplU8InRangeImplU8,
    AggregateOfImplWasmOpcodeElementOfImplSimd128, AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::PROBABILITY_TO_RETURN_SEED;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImplGenericKind, ElementOfImplWasmOpcode,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplConstructorOfClosure, OneOfImplFlag, OneOfImplI32, OneOfImplI8, OneOfImplRecursionGroup, OneOfImplU32,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::json::json_unittest::ArbitraryJsonPrimitiveClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::regexp::regexp_fuzzer::ArbitraryBytesClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, Module, NumType, RecursionGroup, RefType, StructType, SubType, ValType,
};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::status::status::invalid_argument_error;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::common::fuzztest_status_macros::fuzztest_return_if_not_ok;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::serialization;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl3, AggregateOfImplConstructorOfClosure, AggregateOfImplDriverActionKind,
    AggregateOfImplDriverActionSpec, AggregateOfImplFieldType, AggregateOfImplFloat32, AggregateOfImplFn,
    AggregateOfImplI32, AggregateOfImplI32ArbitraryImpl, AggregateOfImplI32InRangeImplSimd128,
    AggregateOfImplI32InRangeImplWasmOpcode, AggregateOfImplI32Set, AggregateOfImplI32Vector, AggregateOfImplModule,
    AggregateOfImplModuleGraphSpec, AggregateOfImplOpKind, AggregateOfImplRecursionGroup, AggregateOfImplSimd128,
    AggregateOfImplSimd128DomainFuzzBinopOp, AggregateOfImplSimd128DomainSimd128,
    AggregateOfImplSimd128DomainSimd128Domain, AggregateOfImplStringStringBasicString,
    AggregateOfImplStringStringSequenceContainerOfImpl, AggregateOfImplStringValue, AggregateOfImplSubType,
    AggregateOfImplU16, AggregateOfImplU8, AggregateOfImplU8ArbitraryImpl, AggregateOfImplU8Domain,
    AggregateOfImplU8SequenceContainerOfImplBool, AggregateOfImplU8SequenceContainerOfImplI32, AggregateOfImplValType,
    AggregateOfImplWasmOpcode, AggregateOfImplYes, AggregateOfImpl_2, InitWithTraversalCtx, MaybeGetRandomSeed_2,
    Mutate, MutateCopyableAny,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplF64,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, Grow, GrowOne, MaybeGetRandomSeed, MutateElement, MutateElementWithVal,
    SequenceContainerOfImplArbitraryBytesClosureU16, SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU8, SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl,
    SequenceContainerOfImplConstructorOfClosureSubType, SequenceContainerOfImplConstructorOfClosureValType,
    SequenceContainerOfImplDriverActionSpec, SequenceContainerOfImplEdgeSpec, SequenceContainerOfImplFieldType,
    SequenceContainerOfImplFuzzBinopOp, SequenceContainerOfImplI32, SequenceContainerOfImplI8ArbitraryImpl,
    SequenceContainerOfImplI8InRangeImpl, SequenceContainerOfImplModule, SequenceContainerOfImplRecursionGroup,
    SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplStmtSpec,
    SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplU16, SequenceContainerOfImplU8,
    SequenceContainerOfImplValue,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::DomainModel;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_regexp_impl::InRegexpImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    CallWithBits, CallWithVal, MapImpl, MapImplBool, MapImplBoolArbitraryImpl, MapImplF64, MapImplI32,
    MapImplI32InRangeImpl, MapImplI8, MapImplI8InRangeImpl, MapImplInitClosure, MapImplNumType, MapImplNumTypeVariant,
    MapImplSharedFlag, MapImplStringBasicString, MapImplStringMap, MapImplValue, MapImplValueVector, MapImplWasmOpcode,
    ReversibleMapImplArbitraryFloat32Closure, ReversibleMapImplArbitrarySimdClosure,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImpl, OneOfImplExtMulPairwiseTreeClosure, OneOfImplMapImpl, OneOfImplU16, OneOfImplU8,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFAEdge;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers::ParseCorpus;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::{
    InitTraversalContext, InitTraversalContextI32, TraversalContext,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImplFunctionType, VariantOfImplGenericKind, VariantOfImplNumType,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{CallWith3I, CallWithIs, SwitchClosure};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::printer::PrintMode;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::TablesOfRecentCompares;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;
#[cfg(not(feature = "libv8.so"))]
use crate::imports::{cerr, exit, stderr};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::{Assign, eq, invoke_fn};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::iterator::__wrap_iter;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::list::{CreateNode, DeleteNode, ListElementOfImplCorpusType, __list_imp};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::{
    NULLOPT, OptionalDestructBaseTrue, OptionalElementOfImplCorpusTypeList,
    OptionalElementOfImplCorpusTypeListElementOfImplCorpusType, OptionalI32List, __optional_storage_base, nullopt_t,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::ostream::ostream;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::set::SetI32Allocator;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::split_buffer::__split_buffer;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::string;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::{
    TupleArray, TupleI32I32U8, TupleI32I32U8Allocator, TupleInRangeImpl, TupleList, TupleListList, TupleOneOfImpl,
    TupleStringBasicStringFlagsU16, TupleStringBasicStringFlagsU8, TupleTuple, tuple_13, tuple_1_3, tuple_1_4,
    tuple_1_5,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::type_traits::CallWithAs;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::pair;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::{VectorI32Array, VectorI32Vector, VectorU16Vector, VectorU8Array16, VectorU8Vector};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::flags::Flags;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::template_utils::GetOperation;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::memory_pool::ConstructMove;
#[cfg(not(feature = "libv8.so"))]
use crate::src::maglev::maglev_known_node_aspects::{Begin, End};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::{StatusOrData, StatusOrData_2};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::status::status::status_to_string_mode;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl, AggregateOfImpl1, AggregateOfImplFromValueClosure, FromValueValue, GetI32Array,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::Size;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AutodetectAggregatePrinter, CustomPrinter, IntegralPrinter, UnknownPrinter, autodetect_type_printer,
    autodetect_type_printer_2, autodetect_type_printer_3, autodetect_type_printer_4, autodetect_type_printer_5,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::strings::internal::str_format::arg;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::strings::internal::str_format::arg::FormatArgImpl;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::strings::str_format::FormatRawSink;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::variant::{
    CopyConstructorElementOfImplCorpusType, DestroyClosure, GenericConstructClosure, TraitsElementOfImplCorpusType,
    UnionElementOfImplCorpusTypeI32, UnionElementOfImplCorpusTypeU32, UnionFlag, UnionGenericKind, UnionI8, VisitAlt,
    VisitAltAt, VisitAltAtCopyConstructor, VisitationBase, __copy_assignment, __copy_constructor, __copy_constructor_2,
    __dtor, __move_constructor, __traits_2, __traits_4, variant, variant_2, variant_3,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::strong_alias::SharedFlag;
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
use crate::src::wasm::value_type::{GenericKind, Nullability};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_opcodes::WasmOpcode;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    ContainerOfImplBase, Erase, SequenceContainerOfImpl, SequenceContainerOfImplBase,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    Call, Call_2, Call_3, Call_4, OneOfImplFromValueClosure, OneOfImplValidateCorpusValueClosure,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry,
};

/// `DomainBase` is the base class for all domain implementations.
///
/// The type parameters are as follows:
///
/// - `Derived`: Instead of virtual inheritance, the domain hierarchy uses the
///   Curiously Recurring Template Pattern (CRTP). A class `X` deriving from
///   `DomainBase` needs to instantiate the template with `Derived = X`.
/// - `ValueType`: The type of the user-facing values the domain represents.
///   If the deriving class is itself a template parameterized by its user value
///   type (as the first type parameter), you may omit this parameter.
/// - `CorpusType`: The type of the corpus values that the domain implementation
///   uses internally. Typically this is the same as `ValueType` (which is the
///   default), but sometimes the domain may need to maintain different or
///   additional information to be able to efficiently perform value mutation.
///
/// The domain implementation can access `ValueType` and `CorpusType` through
/// the type members `DomainBase::value_type` and `DomainBase::corpus_type`.
///
/// To implement a domain, a deriving class should implement at least the
/// following methods. See the documentation of the interface class `Domain<T>`
/// for a detailed description of each method.
///
/// - corpus_type Init(absl::BitGenRef prng)
///
///   The method that returns an initial value. To support seeding, this function
///   may first call `MaybeGetRandomSeed()` and return its non-nullopt result.
///   TODO(b/303324603): Move the call to `MaybeGetRandomSeed()` to a wrapper.
///
/// - void Mutate(corpus_type& val, absl::BitGenRef prng,
///               const MutationMetadata& metadata, bool only_shrink)
///
///   The method that mutates the corpus value.
///
/// - absl::Status ValidateCorpusValue(const corpus_type& val) const
///
///   The method to validate that the corpus value satisfies the domain's
///   constraints.
///
/// - auto GetPrinter() const
///
///   The method that returns the domain's printer---a class that provides one of
///   the following two methods for printing user/corpus values.
///   TODO(b/303324603): Add more documentation about printers.
///
///     void PrintUserValue(const value_type& val,
///                         RawSink out,
///                         PrintMode mode) const
///
///     void PrintCorpusValue(const corpus_type& val,
///                           RawSink out,
///                           PrintMode mode) const
///
/// In addition, if the domain has a custom `CorpusType`, it will need to
/// override (by shadowing) the methods `GetValue()`, `FromValue()`,
/// `ParseCorpus()`, and `SerializeCorpus()`. See the default implementations of
/// these methods below.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainBase<
    Derived,
    ValueType,
    CorpusType,
    T = vector<CorpusType, allocator<CorpusType>>,
    U = vector<ValueType, allocator<ValueType>>,
> {
    pub seeds: T,
    pub seed_provider: function<*mut U>,
    pub _of: std::marker::PhantomData<(Derived, ValueType, CorpusType)>,
}

impl<Derived: Copy, ValueType: Copy, CorpusType: Copy>
    DomainBase<
        Derived,
        ValueType,
        CorpusType,
        vector<CorpusType, allocator<CorpusType>>,
        vector<ValueType, allocator<ValueType>>,
    >
{
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self
    where
        VectorConstructTransaction<CorpusType, allocator<CorpusType>, vector<CorpusType, allocator<CorpusType>>>:
            rt::Destroy,
        CorpusType: NewWithZone<*const CorpusType, (), false, (), (), false>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: NewCopy,
    {
        Self {
            seeds: vector::<CorpusType, allocator<CorpusType>>::new_copy_vector_2(&raw const (*other).seeds),
            seed_provider: <function<*mut vector<ValueType, allocator<ValueType>>>>::new_copy(
                &raw const (*other).seed_provider,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Destroy,
        CorpusType: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    {
        <function<*mut vector<ValueType, allocator<ValueType>>>>::destroy(&raw mut (*this).seed_provider);
        vector::<CorpusType, allocator<CorpusType>>::destroy_2(&raw mut (*this).seeds);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_2() -> Self
    where
        DomainModel<Derived, ValueType>: rt::Destroy + New<Derived>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>:
            functional::New,
    {
        let this = Self {
            seeds: vector::<CorpusType, allocator<CorpusType>>::new(),
            seed_provider: <function<*mut vector<ValueType, allocator<ValueType>>>>::new(),
            _of: std::marker::PhantomData,
        };
        // Check that the interface of `Derived` matches the requirements for a
        // domain implementation. We check these inside the constructor of
        // `DomainBase`, where `Derived` is already fully defined. If we try to
        // check them at class scope we would see an incomplete `Derived` class and
        // the checks would not work.
        // Check that `Derived` type-checks against the type-erased `Domain<T>`
        // interface by forcing the `DomainModel` template specialization.
        let domain: *mut Derived = std::ptr::null_mut::<Derived>();
        if !domain.is_null() {
            &mut rt::scoped(<DomainModel<Derived, ValueType> as New<Derived>>::new(domain)).0
                as *mut DomainModel<Derived, ValueType>;
        }
        this
    }

    /// Returns a random user value from the domain. In general, doesn't provide
    /// guarantees on the distribution of the returned values. Provides the same
    /// stability/reproducibility guarantees as `prng`.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_random_value<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, const N: bool>(
        ret: *mut ValueType,
        this: *mut Self,
        prng: BitGenRef,
    ) where
        CorpusType: rt::Destroy,
        Derived: aggregate_of_impl::GetValue<ValueType, CorpusType, T>
            + container_of_impl::Init<CorpusType, U, V>
            + Mutate<CorpusType, W, X, Y, Z, N>,
    {
        {
            rt::temp!(t, CorpusType);
            <Derived as aggregate_of_impl::GetValue<ValueType, CorpusType, T>>::get_value(ret, Self::derived(this), {
                Self::get_random_corpus_value_bit_gen_ref::<U, V, W, X, Y, Z, N>(
                    t.p(),
                    Self::derived(this) as *mut Self,
                    prng,
                );
                t.live()
            });
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        const N: bool,
        const M: usize,
    >(
        ret: *mut ValueType,
        this: *mut Self,
        prng: BitGenRef,
    ) where
        CorpusType: rt::Destroy,
        ContainerOfImplBase<Derived, ValueType, T, CorpusType, U, V>: GetValue<ValueType, CorpusType>,
        Self: GetRandomCorpusValue_2<CorpusType, W, X, N, M>,
    {
        {
            rt::temp!(t, CorpusType);
            <ContainerOfImplBase<Derived, ValueType, T, CorpusType, U, V> as GetValue<ValueType, CorpusType>>::get_value(ret, Self::derived(this) as *const ContainerOfImplBase<Derived, ValueType, T, CorpusType, U, V>, {
                <Self as GetRandomCorpusValue_2<CorpusType, W, X, N, M>>::get_random_corpus_value(t.p(), Self::derived(this) as *mut Self, prng);
                t.live()
            });
        }
    }

    /// Stores `seeds` to be occasionally sampled from during value initialization.
    /// When called multiple times, appends to the previously added seeds.
    ///
    /// Note: Beware of the weird corner case when calling `.WithSeeds({0})`. This
    /// will result in an ambiguous call, since `{0}` can be interpreted as
    /// `std::function`. Use `.WithSeeds(std::vector{0})` instead.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_seeds<T: Copy>(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<CorpusType>: rt::Destroy,
        optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>: rt::Destroy,
        Derived: aggregate_of_impl::FromValue<CorpusType, ValueType, (), (), (), (), ()>
            + aggregate_of_impl::ValidateCorpusValue<CorpusType, T, (), (), (), ()>,
        Self: ReportBadSeedAndExit<ValueType>,
        CorpusType: NewWithZone<*mut CorpusType, (), false, (), (), false>,
    {
        vector::<CorpusType, allocator<CorpusType>>::reserve(
            &raw mut (*this).seeds,
            vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds).wrapping_add(vector::<
                ValueType,
                allocator<ValueType>,
            >::size(
                seeds
            )),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end(seeds).__i,
        ) {
            let mut corpus_value = rt::room::<
                optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>,
            >();
            <Derived as aggregate_of_impl::FromValue<CorpusType, ValueType, (), (), (), (), ()>>::from_value(
                &raw mut corpus_value,
                Self::derived(this),
                seed,
            );
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !__optional_storage_base::<CorpusType, __optional_destruct_base<CorpusType>>::has_value(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            <Derived as aggregate_of_impl::ValidateCorpusValue<CorpusType, T, (), (), (), ()>>::validate_corpus_value(&raw mut valid, Self::derived(this), optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::deref_mut(&raw mut corpus_value));
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<CorpusType, allocator<CorpusType>>::push_back(&raw mut (*this).seeds, optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::deref_move(&raw mut corpus_value));
        }
        Self::derived(this)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_seeds_vector_14(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<CorpusType>: rt::Destroy,
        Derived: FromValueWithValueI32Tuple<ValueType, CorpusType> + ValidateCorpusValue<CorpusType>,
        Self: ReportBadSeedAndExit<ValueType>,
    {
        vector::<CorpusType, allocator<CorpusType>>::reserve(
            &raw mut (*this).seeds,
            vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds).wrapping_add(vector::<
                ValueType,
                allocator<ValueType>,
            >::size(
                seeds
            )),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end(seeds).__i,
        ) {
            let mut corpus_value =
                <Derived as FromValueWithValueI32Tuple<ValueType, CorpusType>>::from_value(Self::derived(this), *seed);
            if !corpus_value.base.base.base.base.base.has_value() {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            <Derived as ValidateCorpusValue<CorpusType>>::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::deref_mut(
                    &raw mut corpus_value,
                ),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<CorpusType, allocator<CorpusType>>::push_back_move(&raw mut (*this).seeds, *optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::deref_move_2(&raw mut corpus_value));
        }
        Self::derived(this)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_seeds_vector_13(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<CorpusType>: rt::Destroy,
        Derived: FromValueValue<
                ValueType,
                optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>,
                (),
                (),
            > + aggregate_of_impl::ValidateCorpusValue<CorpusType, (), (), (), (), ()>,
        Self: ReportBadSeedAndExit<ValueType>,
    {
        vector::<CorpusType, allocator<CorpusType>>::reserve(
            &raw mut (*this).seeds,
            vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds).wrapping_add(vector::<
                ValueType,
                allocator<ValueType>,
            >::size(
                seeds
            )),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end(seeds).__i,
        ) {
            let mut corpus_value = <Derived as FromValueValue<
                ValueType,
                optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>,
                (),
                (),
            >>::from_value(Self::derived(this), seed);
            if !__optional_storage_base::<CorpusType, OptionalDestructBaseTrue<CorpusType>>::has_value_2(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            <Derived as aggregate_of_impl::ValidateCorpusValue<CorpusType, (), (), (), (), ()>>::validate_corpus_value(&raw mut valid, Self::derived(this), optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::deref_mut_2(&raw mut corpus_value));
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<CorpusType, allocator<CorpusType>>::push_back_move(&raw mut (*this).seeds, *optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::deref_move(&raw mut corpus_value));
        }
        Self::derived(this)
    }

    /// Default implementation of GetRandomCorpusValue() without guarantees on the
    /// distribution of the returned values. If possible, the derived domain should
    /// override this with a better implementation.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_random_corpus_value_bit_gen_ref<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        const N: bool,
    >(
        ret: *mut CorpusType,
        this: *mut Self,
        mut prng: BitGenRef,
    ) where
        CorpusType: rt::Destroy,
        Derived: container_of_impl::Init<CorpusType, T, U> + Mutate<CorpusType, V, W, X, Y, N>,
    {
        <Derived as container_of_impl::Init<CorpusType, T, U>>::init(ret, Self::derived(this), prng);
        let _corpus_val = rt::guard(ret);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(&raw mut prng, 0, max_mutations);
        while i > 0 {
            <Derived as Mutate<CorpusType, V, W, X, Y, N>>::mutate(
                Self::derived(this),
                ret,
                prng,
                &MutationMetadata { cmp_tables: std::ptr::null::<TablesOfRecentCompares>() },
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        core::mem::forget(_corpus_val);
    }

    /// `Derived::Init()` can use this to sample seeds for this domain.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn maybe_get_random_seed<T: Copy, U: Copy>(
        ret: *mut optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>,
        this: *mut Self,
        mut prng: BitGenRef,
    ) where
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        Self: WithSeeds<ValueType, Derived, T, U>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
        CorpusType: NewWithZone<*const CorpusType, (), false, (), (), false>,
    {
        if !eq::<function<*mut vector<ValueType, allocator<ValueType>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<ValueType, allocator<ValueType>>);
                invoke_fn::<vector<ValueType, allocator<ValueType>>>(t.p(), &raw mut (*this).seed_provider);
                <Self as WithSeeds<ValueType, Derived, T, U>>::with_seeds(this, t.live());
            }
            <function<*mut vector<ValueType, allocator<ValueType>>>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if vector::<CorpusType, allocator<CorpusType>>::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            *ret = optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::from_nullopt_t(NULLOPT);
            return;
        }
        *ret = optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::from_v_ref(vector::<CorpusType, allocator<CorpusType>>::index_mut(&raw mut (*this).seeds, uniform_bit_gen_ref_u32(&raw mut prng, 0, vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds))));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_5<T: Copy>(
        ret: *mut optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>,
        this: *mut Self,
        mut prng: BitGenRef,
    ) where
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        Self: WithSeeds<ValueType, Derived, T, ()>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
        optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>:
            NewWithV<CorpusType, *mut CorpusType>,
    {
        if !eq::<function<*mut vector<ValueType, allocator<ValueType>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<ValueType, allocator<ValueType>>);
                invoke_fn::<vector<ValueType, allocator<ValueType>>>(t.p(), &raw mut (*this).seed_provider);
                <Self as WithSeeds<ValueType, Derived, T, ()>>::with_seeds(this, t.live());
            }
            <function<*mut vector<ValueType, allocator<ValueType>>>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if vector::<CorpusType, allocator<CorpusType>>::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            *ret = optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::from_nullopt_t(NULLOPT);
            return;
        }
        *ret = <optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>> as NewWithV<CorpusType, *mut CorpusType>>::new(vector::<CorpusType, allocator<CorpusType>>::index_mut(&raw mut (*this).seeds, uniform_bit_gen_ref_u32(&raw mut prng, 0, vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds))));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_11(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>
    where
        __split_buffer<CorpusType>: rt::Destroy,
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        Derived: FromValueWithValueI32Tuple<ValueType, CorpusType> + ValidateCorpusValue<CorpusType>,
        Self: ReportBadSeedAndExit<ValueType>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
    {
        if !eq::<function<*mut vector<ValueType, allocator<ValueType>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<ValueType, allocator<ValueType>>);
                invoke_fn::<vector<ValueType, allocator<ValueType>>>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_vector_14(this, t.live());
            }
            <function<*mut vector<ValueType, allocator<ValueType>>>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if vector::<CorpusType, allocator<CorpusType>>::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::from_nullopt_t(NULLOPT);
        }
        optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::from_v_ref(
            *vector::<CorpusType, allocator<CorpusType>>::index_mut(
                &raw mut (*this).seeds,
                uniform_bit_gen_ref_u32(
                    &raw mut prng,
                    0,
                    vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds),
                ),
            ),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_10(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>
    where
        __split_buffer<CorpusType>: rt::Destroy,
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        Derived: FromValueValue<
                ValueType,
                optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>,
                (),
                (),
            > + aggregate_of_impl::ValidateCorpusValue<CorpusType, (), (), (), (), ()>,
        Self: ReportBadSeedAndExit<ValueType>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
    {
        if !eq::<function<*mut vector<ValueType, allocator<ValueType>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<ValueType, allocator<ValueType>>);
                invoke_fn::<vector<ValueType, allocator<ValueType>>>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_vector_13(this, t.live());
            }
            <function<*mut vector<ValueType, allocator<ValueType>>>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if vector::<CorpusType, allocator<CorpusType>>::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::from_nullopt_t(NULLOPT);
        }
        optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::from_v_ref(
            *vector::<CorpusType, allocator<CorpusType>>::index_mut(
                &raw mut (*this).seeds,
                uniform_bit_gen_ref_u32(
                    &raw mut prng,
                    0,
                    vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds),
                ),
            ),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn report_bad_seed_and_exit(seed: *const ValueType, status: *const Status)
    where
        AutodetectAggregatePrinter: PrintUserValue<ValueType>,
    {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, string);
            f_print_f::<524292, string>(
                *stderr.p(),
                &FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".as_ptr()),
                {
                    Status::to_string(t.p(), status, status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        <AutodetectAggregatePrinter as PrintUserValue<ValueType>>::print_user_value(
            &mut autodetect_type_printer_3(),
            seed,
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        f_print_f_io_file(*stderr.p(), &FormatSpecTemplate0::new(c"}\n".as_ptr()));
        exit(1)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn report_bad_seed_and_exit_3(seed: *const ValueType, status: *const Status)
    where
        IntegralPrinter: PrintUserValueI32<ValueType>,
    {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, string);
            f_print_f::<524292, string>(
                *stderr.p(),
                &FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".as_ptr()),
                {
                    Status::to_string(t.p(), status, status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        <IntegralPrinter as PrintUserValueI32<ValueType>>::print_user_value(
            &autodetect_type_printer(),
            *seed,
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        f_print_f_io_file(*stderr.p(), &FormatSpecTemplate0::new(c"}\n".as_ptr()));
        exit(1)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn report_bad_seed_and_exit_2(seed: *const ValueType, status: *const Status) {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, string);
            f_print_f::<524292, string>(
                *stderr.p(),
                &FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".as_ptr()),
                {
                    Status::to_string(t.p(), status, status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        UnknownPrinter::print_user_value::<ValueType>(
            &mut autodetect_type_printer_2(),
            seed,
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        f_print_f_io_file(*stderr.p(), &FormatSpecTemplate0::new(c"}\n".as_ptr()));
        exit(1)
    }
}

impl<Derived: Copy, ValueType: Copy, CorpusType: Copy, T: Copy, U: Copy>
    DomainBase<Derived, ValueType, CorpusType, T, U>
{
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self
    where
        T: NewWithZone<*mut T, (), false, (), (), false>,
        __policy_func<unsafe fn(*mut U, *const __policy_storage)>: NewMove,
    {
        Self {
            seeds: <T as NewWithZone<*mut T, (), false, (), (), false>>::new(&raw mut (*other).seeds),
            seed_provider: <function<*mut U>>::new_move(&raw mut (*other).seed_provider),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        __policy_func<unsafe fn(*mut U, *const __policy_storage)>: Destroy,
        T: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    {
        <function<*mut U>>::destroy(&raw mut (*this).seed_provider);
        <T as v8_maybe::Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).seeds);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new() -> Self
    where
        DomainModel<Derived, ValueType>: rt::Destroy + Construct<Derived>,
        T: v8_maybe::New,
        __policy_func<unsafe fn(*mut U, *const __policy_storage)>: functional::New,
    {
        let this = Self {
            seeds: <T as v8_maybe::New>::new(),
            seed_provider: <function<*mut U>>::new(),
            _of: std::marker::PhantomData,
        };
        // Check that the interface of `Derived` matches the requirements for a
        // domain implementation. We check these inside the constructor of
        // `DomainBase`, where `Derived` is already fully defined. If we try to
        // check them at class scope we would see an incomplete `Derived` class and
        // the checks would not work.
        // Check that `Derived` type-checks against the type-erased `Domain<T>`
        // interface by forcing the `DomainModel` template specialization.
        let domain: *mut Derived = std::ptr::null_mut::<Derived>();
        if !domain.is_null() {
            {
                rt::temp!(t, DomainModel<Derived, ValueType>);
                <DomainModel<Derived, ValueType> as Construct<Derived>>::construct(t.p(), domain);
                t.live();
            }
        }
        this
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init_with_traversal_ctx_3(
        ret: *mut StatusOr<CorpusType, StatusOrData_2<CorpusType>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<Derived>,
    ) where
        Derived: aggregate_of_impl::Init<CorpusType>,
    {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<Derived>::status(&raw mut status_value, ctx as *const TraversalContext<Derived>);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr::<CorpusType, StatusOrData_2<CorpusType>>::construct_from_status_status(
                    ret,
                    &raw const status_value,
                );
                return;
            }
        }
        StatusOr::<CorpusType, StatusOrData_2<CorpusType>>::construct_from_u_2::<CorpusType, CorpusType>(
            ret,
            <Derived as aggregate_of_impl::Init<CorpusType>>::init(Self::derived(this), prng),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn update_memory_dictionary(this: *mut Self, p1: *const CorpusType, p2: *const TablesOfRecentCompares) {}

    #[inline]
    pub unsafe fn count_number_of_fields(this: *mut Self, p1: *const CorpusType) -> usize { 0 }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn mutate_selected_field(
        this: *mut Self,
        p1: *mut CorpusType,
        p2: BitGenRef,
        p3: *const MutationMetadata,
        p4: bool,
        p5: usize,
    ) -> usize {
        0
    }

    #[inline]
    pub unsafe fn derived(this: *mut Self) -> *mut Derived { this as *mut Derived }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn report_bad_seed_and_exit_5(seed: *const ValueType, status: *const Status)
    where
        IntegralPrinter: PrintUserValueI8<ValueType>,
    {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, string);
            f_print_f::<524292, string>(
                *stderr.p(),
                &FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".as_ptr()),
                {
                    Status::to_string(t.p(), status, status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        <IntegralPrinter as PrintUserValueI8<ValueType>>::print_user_value(
            &autodetect_type_printer(),
            *seed,
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        f_print_f_io_file(*stderr.p(), &FormatSpecTemplate0::new(c"}\n".as_ptr()));
        exit(1)
    }
}

#[cfg(feature = "unittests")]
pub type DomainBaseI32Array =
    DomainBase<AggregateOfImplI32ArbitraryImpl, array<i32, 4>, array<i32, 4>, VectorI32Array, VectorI32Array>;

#[cfg(not(feature = "libv8.so"))]
impl<Derived: Copy, ValueType: Copy, CorpusType: Copy, T: Copy>
    DomainBase<Derived, ValueType, CorpusType, vector<CorpusType, allocator<CorpusType>>, T>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_copy_domain_base_2(other: *const Self) -> Self
    where
        VectorConstructTransaction<CorpusType, allocator<CorpusType>, vector<CorpusType, allocator<CorpusType>>>:
            rt::Destroy,
        __policy_func<unsafe fn(*mut T, *const __policy_storage)>: NewCopy,
    {
        Self {
            seeds: vector::<CorpusType, allocator<CorpusType>>::new_copy(&raw const (*other).seeds),
            seed_provider: <function<*mut T>>::new_copy(&raw const (*other).seed_provider),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_copy_domain_base_4(other: *const Self) -> Self
    where
        VectorConstructTransaction<CorpusType, allocator<CorpusType>, vector<CorpusType, allocator<CorpusType>>>:
            rt::Destroy,
        __policy_func<unsafe fn(*mut T, *const __policy_storage)>: NewCopy,
    {
        Self {
            seeds: vector::<CorpusType, allocator<CorpusType>>::new_copy_vector_4(&raw const (*other).seeds),
            seed_provider: <function<*mut T>>::new_copy(&raw const (*other).seed_provider),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref_3<U: Copy, V: Copy>(this: *mut Self, prng: BitGenRef) -> ValueType
    where
        Derived: GetValueElementOfImplCorpusType<CorpusType, ValueType>
            + aggregate_of_impl::Init<CorpusType>
            + Mutate<CorpusType, U, V, V, V, false>,
    {
        <Derived as GetValueElementOfImplCorpusType<CorpusType, ValueType>>::get_value(
            Self::derived(this),
            Self::get_random_corpus_value::<U, V, V, V>(Self::derived(this) as *mut Self, prng),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref<U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        prng: BitGenRef,
    ) -> ValueType
    where
        Derived: container_of_impl::GetValue<CorpusType, ValueType, ()>
            + aggregate_of_impl::Init<CorpusType>
            + Mutate<CorpusType, U, V, W, X, false>,
    {
        <Derived as container_of_impl::GetValue<CorpusType, ValueType, ()>>::get_value(
            Self::derived(this),
            &Self::get_random_corpus_value::<U, V, W, X>(Self::derived(this) as *mut Self, prng),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init_with_traversal_ctx<U: Copy>(
        ret: *mut StatusOr<CorpusType>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut U,
    ) where
        Derived: aggregate_of_impl::Init<CorpusType>,
    {
        fuzztest_return_if_not_ok!(ctx, ret);
        <StatusOr<CorpusType>>::construct_from_u_3(
            ret,
            <Derived as aggregate_of_impl::Init<CorpusType>>::init(Self::derived(this), prng),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_random_corpus_value<U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> CorpusType
    where
        Derived: aggregate_of_impl::Init<CorpusType> + Mutate<CorpusType, U, V, W, X, false>,
    {
        let mut corpus_val = <Derived as aggregate_of_impl::Init<CorpusType>>::init(Self::derived(this), prng);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(&raw mut prng, 0, max_mutations);
        while i > 0 {
            <Derived as Mutate<CorpusType, U, V, W, X, false>>::mutate(
                Self::derived(this),
                &raw mut corpus_val,
                prng,
                &MutationMetadata { cmp_tables: std::ptr::null::<TablesOfRecentCompares>() },
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        corpus_val
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_2<U: Copy>(this: *mut Self, mut prng: BitGenRef) -> U
    where
        T: rt::Destroy,
        Self: WithSeedsI32<T, Derived>,
        __policy_func<unsafe fn(*mut T, *const __policy_storage)>: Assign,
        U: NewWithZone<nullopt_t, (), false, (), (), false> + NewWithVUCollationResult<CorpusType, *mut CorpusType>,
    {
        if !eq::<function<*mut T>>(&raw const (*this).seed_provider, std::ptr::null_mut::<rt::c_void>()) {
            {
                rt::temp!(t, T);
                invoke_fn::<T>(t.p(), &raw mut (*this).seed_provider);
                <Self as WithSeedsI32<T, Derived>>::with_seeds(this, t.live());
            }
            <function<*mut T>>::assign_mutrtcvoid(&raw mut (*this).seed_provider, std::ptr::null_mut::<rt::c_void>());
        }
        if vector::<CorpusType, allocator<CorpusType>>::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return <U as NewWithZone<nullopt_t, (), false, (), (), false>>::new(NULLOPT);
        }
        <U as NewWithVUCollationResult<CorpusType, *mut CorpusType>>::new(
            *vector::<CorpusType, allocator<CorpusType>>::index_mut(
                &raw mut (*this).seeds,
                uniform_bit_gen_ref_u32(
                    &raw mut prng,
                    0,
                    vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds),
                ),
            ),
        )
    }
}

#[cfg(feature = "unittests")]
pub type DomainBaseU8AggregateOfImpl =
    DomainBase<AggregateOfImplU8InRangeImplU8, array<u8, 16>, array<u8, 16>, VectorU8Array16, VectorU8Array16>;

#[cfg(feature = "unittests")]
pub type DomainBaseSimd128_2 = DomainBase<AggregateOfImplSimd128, array<Simd128, 2>, TupleCopyableAnyCopyableAny>;

#[cfg(feature = "unittests")]
pub type DomainBaseSimd128Simd128 =
    DomainBase<AggregateOfImplSimd128DomainSimd128, array<Simd128, 3>, tuple<CopyableAny, CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type DomainBaseSimd128Simd128Domain = DomainBase<
    AggregateOfImplSimd128DomainSimd128Domain,
    array<Simd128, 4>,
    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseStringPair =
    DomainBase<AggregateOfImplStringValue, pair<string, Value>, TupleStringBasicStringCopyableAny>;

#[cfg(feature = "unittests")]
pub type DomainBaseI32TupleI32 = DomainBase<
    AggregateOfImplU8SequenceContainerOfImplBool,
    TupleI32I32U8Allocator,
    TupleI32I32U8Allocator,
    vector<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>,
    vector<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseI32TupleU8 = DomainBase<
    AggregateOfImplU8SequenceContainerOfImplI32,
    TupleI32I32U8,
    TupleI32I32U8,
    vector<TupleI32I32U8, allocator<TupleI32I32U8>>,
    vector<TupleI32I32U8, allocator<TupleI32I32U8>>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseI32Tuple = DomainBase<
    AggregateOfImplI32,
    tuple_1_3,
    tuple_1_3,
    vector<tuple_1_3, allocator<tuple_1_3>>,
    vector<tuple_1_3, allocator<tuple_1_3>>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseI32SetTuple =
    DomainBase<AggregateOfImplI32Set, TupleI32Set, TupleListList<list<i32, allocator<i32>>>>;

#[cfg(not(feature = "libv8.so"))]
impl<Derived: Copy, ValueType: Copy, CorpusType: Copy> DomainBase<Derived, ValueType, CorpusType> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_copy_domain_base(other: *const Self) -> Self
    where
        VectorConstructTransaction<CorpusType, allocator<CorpusType>, vector<CorpusType, allocator<CorpusType>>>:
            rt::Destroy,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: NewCopy,
        CorpusType: ConstructMove<*const CorpusType, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        Self {
            seeds: vector::<CorpusType, allocator<CorpusType>>::new_copy_vector_5(&raw const (*other).seeds),
            seed_provider: <function<*mut vector<ValueType, allocator<ValueType>>>>::new_copy(
                &raw const (*other).seed_provider,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_copy_domain_base_3(other: *const Self) -> Self
    where
        VectorConstructTransaction<CorpusType, allocator<CorpusType>, vector<CorpusType, allocator<CorpusType>>>:
            rt::Destroy,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: NewCopy,
    {
        Self {
            seeds: vector::<CorpusType, allocator<CorpusType>>::new_copy_vector_7(&raw const (*other).seeds),
            seed_provider: <function<*mut vector<ValueType, allocator<ValueType>>>>::new_copy(
                &raw const (*other).seed_provider,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref_4<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        prng: BitGenRef,
    ) -> ValueType
    where
        CorpusType: rt::Destroy,
        Derived: container_of_impl::GetValue<CorpusType, ValueType, ()>
            + container_of_impl::Init<CorpusType, T, U>
            + Mutate<CorpusType, V, W, X, Y, false>,
    {
        rt::temp!(t, CorpusType);
        <Derived as container_of_impl::GetValue<CorpusType, ValueType, ()>>::get_value(Self::derived(this), {
            Self::get_random_corpus_value_bit_gen_ref::<T, U, V, W, X, Y, false>(
                t.p(),
                Self::derived(this) as *mut Self,
                prng,
            );
            t.live()
        })
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init_with_traversal_ctx_2<T: Copy>(
        ret: *mut StatusOr<CorpusType>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<Derived>,
    ) where
        CorpusType: rt::Destroy + ConstructMove<*mut CorpusType, 0, (), (), (), (), (), (), (), (), (), ()>,
        Derived: container_of_impl::Init<CorpusType, T, ()>,
    {
        fuzztest_return_if_not_ok!(ctx, ret);
        {
            rt::temp!(t, CorpusType);
            <Derived as container_of_impl::Init<CorpusType, T, ()>>::init(t.p(), Self::derived(this), prng);
            <StatusOr<CorpusType>>::construct_from_u_2::<*mut CorpusType, CorpusType>(ret, t.live());
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init_with_traversal_ctx_5(
        ret: *mut StatusOr<CorpusType>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<Derived>,
    ) where
        CorpusType: rt::Destroy + NewWithZone<*mut CorpusType, (), false, (), (), false>,
        Derived: container_of_impl::Init<CorpusType, (), ()>,
    {
        fuzztest_return_if_not_ok!(ctx, ret);
        {
            rt::temp!(t, CorpusType);
            <Derived as container_of_impl::Init<CorpusType, (), ()>>::init(t.p(), Self::derived(this), prng);
            <StatusOr<CorpusType>>::construct_from_u(ret, t.live());
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init_with_traversal_ctx_4(
        ret: *mut StatusOr<CorpusType>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<Derived>,
    ) where
        Derived: aggregate_of_impl::Init<CorpusType>,
    {
        fuzztest_return_if_not_ok!(ctx, ret);
        <StatusOr<CorpusType>>::construct_from_u_move(
            ret,
            &mut <Derived as aggregate_of_impl::Init<CorpusType>>::init(Self::derived(this), prng),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_seeds_vector<T: Copy, U: Copy>(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<CorpusType>: rt::Destroy,
        optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>: rt::Destroy,
        CorpusType: NewWithZone<*mut CorpusType, (), false, (), (), false> + v8_maybe::Destroy<(), (), (), 0, 0, 0>,
        Derived: aggregate_of_impl::FromValue<CorpusType, ValueType, T, U, (), (), ()>
            + aggregate_of_impl::ValidateCorpusValue<CorpusType, (), (), (), (), ()>,
        Self: ReportBadSeedAndExit<ValueType>,
    {
        vector::<CorpusType, allocator<CorpusType>>::reserve_2(
            &raw mut (*this).seeds,
            vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds).wrapping_add(vector::<
                ValueType,
                allocator<ValueType>,
            >::size(
                seeds
            )),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end(seeds).__i,
        ) {
            let mut corpus_value = rt::room::<
                optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>,
            >();
            <Derived as aggregate_of_impl::FromValue<CorpusType, ValueType, T, U, (), (), ()>>::from_value(
                &raw mut corpus_value,
                Self::derived(this),
                seed,
            );
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !__optional_storage_base::<CorpusType, __optional_destruct_base<CorpusType>>::has_value(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            <Derived as aggregate_of_impl::ValidateCorpusValue<CorpusType, (), (), (), (), ()>>::validate_corpus_value(&raw mut valid, Self::derived(this), optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::deref_mut(&raw mut corpus_value));
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<CorpusType, allocator<CorpusType>>::push_back_move_6(&raw mut (*this).seeds, optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::deref_move(&raw mut corpus_value));
        }
        Self::derived(this)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_seeds_vector_6<T: Copy>(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<CorpusType>: rt::Destroy,
        optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>: rt::Destroy,
        CorpusType: v8_maybe::Destroy<(), (), (), 0, 0, 0>
            + ConstructMove<*mut CorpusType, 0, (), (), (), (), (), (), (), (), (), ()>,
        Derived: aggregate_of_impl::FromValue<CorpusType, ValueType, (), (), (), (), ()>
            + aggregate_of_impl::ValidateCorpusValue<CorpusType, T, (), (), (), ()>,
        Self: ReportBadSeedAndExit<ValueType>,
    {
        vector::<CorpusType, allocator<CorpusType>>::reserve_3(
            &raw mut (*this).seeds,
            vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds).wrapping_add(vector::<
                ValueType,
                allocator<ValueType>,
            >::size(
                seeds
            )),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end(seeds).__i,
        ) {
            let mut corpus_value = rt::room::<
                optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>,
            >();
            <Derived as aggregate_of_impl::FromValue<CorpusType, ValueType, (), (), (), (), ()>>::from_value(
                &raw mut corpus_value,
                Self::derived(this),
                seed,
            );
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !__optional_storage_base::<CorpusType, __optional_destruct_base<CorpusType>>::has_value(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            <Derived as aggregate_of_impl::ValidateCorpusValue<CorpusType, T, (), (), (), ()>>::validate_corpus_value(&raw mut valid, Self::derived(this), optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::deref_mut(&raw mut corpus_value));
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<CorpusType, allocator<CorpusType>>::push_back_move_2(&raw mut (*this).seeds, optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::deref_move(&raw mut corpus_value));
        }
        Self::derived(this)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_seeds_vector_12(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<CorpusType>: rt::Destroy,
        optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>: rt::Destroy,
        CorpusType: v8_maybe::Destroy<(), (), (), 0, 0, 0>
            + ConstructMove<*mut CorpusType, 0, (), (), (), (), (), (), (), (), (), ()>,
        Derived: aggregate_of_impl::FromValue<CorpusType, ValueType, (), (), (), (), ()>
            + aggregate_of_impl::ValidateCorpusValue<CorpusType, (), (), (), (), ()>,
        Self: ReportBadSeedAndExit<ValueType>,
    {
        vector::<CorpusType, allocator<CorpusType>>::reserve_3(
            &raw mut (*this).seeds,
            vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds).wrapping_add(vector::<
                ValueType,
                allocator<ValueType>,
            >::size(
                seeds
            )),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end(seeds).__i,
        ) {
            let mut corpus_value = rt::room::<
                optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>,
            >();
            <Derived as aggregate_of_impl::FromValue<CorpusType, ValueType, (), (), (), (), ()>>::from_value(
                &raw mut corpus_value,
                Self::derived(this),
                seed,
            );
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !__optional_storage_base::<CorpusType, __optional_destruct_base<CorpusType>>::has_value(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            <Derived as aggregate_of_impl::ValidateCorpusValue<CorpusType, (), (), (), (), ()>>::validate_corpus_value(&raw mut valid, Self::derived(this), optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::deref_mut_2(&raw mut corpus_value));
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<CorpusType, allocator<CorpusType>>::push_back_move_2(&raw mut (*this).seeds, optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::deref_move_2(&raw mut corpus_value));
        }
        Self::derived(this)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_seeds_vector_5(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<CorpusType>: rt::Destroy,
        optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>: rt::Destroy,
        CorpusType: v8_maybe::Destroy<(), (), (), 0, 0, 0>
            + ConstructMove<*mut CorpusType, 0, (), (), (), (), (), (), (), (), (), ()>,
        Derived: FromValueWithValueWasmOpcode<CorpusType, ValueType>
            + ValidateCorpusValueElementOfImplCorpusType<CorpusType>,
        Self: ReportBadSeedAndExit<ValueType>,
    {
        vector::<CorpusType, allocator<CorpusType>>::reserve_3(
            &raw mut (*this).seeds,
            vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds).wrapping_add(vector::<
                ValueType,
                allocator<ValueType>,
            >::size(
                seeds
            )),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end(seeds).__i,
        ) {
            rt::object!(optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>, corpus_value = <Derived as FromValueWithValueWasmOpcode<CorpusType, ValueType>>::from_value(Self::derived(this), seed));
            if !__optional_storage_base::<CorpusType, __optional_destruct_base<CorpusType>>::has_value(
                corpus_value as *const __optional_storage_base<CorpusType, __optional_destruct_base<CorpusType>>,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            <Derived as ValidateCorpusValueElementOfImplCorpusType<CorpusType>>::validate_corpus_value(&raw mut valid, Self::derived(this), optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::deref_mut_2(corpus_value));
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<CorpusType, allocator<CorpusType>>::push_back_move_2(&raw mut (*this).seeds, optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::deref_move_2(corpus_value));
        }
        Self::derived(this)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_seeds_vector_8(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<CorpusType>: rt::Destroy,
        Derived: FromValueValue<
                ValueType,
                optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>,
                (),
                (),
            > + aggregate_of_impl::ValidateCorpusValue<CorpusType, (), (), (), (), ()>,
        Self: ReportBadSeedAndExit<ValueType>,
    {
        vector::<CorpusType, allocator<CorpusType>>::reserve(
            &raw mut (*this).seeds,
            vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds).wrapping_add(vector::<
                ValueType,
                allocator<ValueType>,
            >::size(
                seeds
            )),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end(seeds).__i,
        ) {
            let mut corpus_value = <Derived as FromValueValue<
                ValueType,
                optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>,
                (),
                (),
            >>::from_value(Self::derived(this), seed);
            if !__optional_storage_base::<CorpusType, OptionalDestructBaseTrue<CorpusType>>::has_value_2(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            <Derived as aggregate_of_impl::ValidateCorpusValue<CorpusType, (), (), (), (), ()>>::validate_corpus_value(&raw mut valid, Self::derived(this), optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::deref_mut_2(&raw mut corpus_value));
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<CorpusType, allocator<CorpusType>>::push_back_move_4(&raw mut (*this).seeds, optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::deref_move(&raw mut corpus_value));
        }
        Self::derived(this)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_seeds_vector_9<T: Copy, U: Copy>(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<CorpusType>: rt::Destroy,
        Derived: FromValueValue<
                ValueType,
                optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>,
                T,
                U,
            > + aggregate_of_impl::ValidateCorpusValue<CorpusType, (), (), (), (), ()>,
        Self: ReportBadSeedAndExit<ValueType>,
    {
        vector::<CorpusType, allocator<CorpusType>>::reserve(
            &raw mut (*this).seeds,
            vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds).wrapping_add(vector::<
                ValueType,
                allocator<ValueType>,
            >::size(
                seeds
            )),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end(seeds).__i,
        ) {
            let mut corpus_value = <Derived as FromValueValue<
                ValueType,
                optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>,
                T,
                U,
            >>::from_value(Self::derived(this), seed);
            if !__optional_storage_base::<CorpusType, OptionalDestructBaseTrue<CorpusType>>::has_value_2(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            <Derived as aggregate_of_impl::ValidateCorpusValue<CorpusType, (), (), (), (), ()>>::validate_corpus_value(&raw mut valid, Self::derived(this), optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::deref_mut_3(&raw mut corpus_value));
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<CorpusType, allocator<CorpusType>>::push_back_move_4(&raw mut (*this).seeds, optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::deref_move_3(&raw mut corpus_value));
        }
        Self::derived(this)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_seeds_vector_10<T: Copy, U: Copy>(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<CorpusType>: rt::Destroy,
        Derived: FromValueValue<
                ValueType,
                optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>,
                T,
                U,
            > + aggregate_of_impl::ValidateCorpusValue<CorpusType, (), (), (), (), ()>,
        Self: ReportBadSeedAndExit<ValueType>,
    {
        vector::<CorpusType, allocator<CorpusType>>::reserve(
            &raw mut (*this).seeds,
            vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds).wrapping_add(vector::<
                ValueType,
                allocator<ValueType>,
            >::size(
                seeds
            )),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end(seeds).__i,
        ) {
            let mut corpus_value = <Derived as FromValueValue<
                ValueType,
                optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>,
                T,
                U,
            >>::from_value(Self::derived(this), seed);
            if !corpus_value.base.base.base.base.base.has_value() {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            <Derived as aggregate_of_impl::ValidateCorpusValue<CorpusType, (), (), (), (), ()>>::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::deref_mut(
                    &raw mut corpus_value,
                ),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<CorpusType, allocator<CorpusType>>::push_back_move(&raw mut (*this).seeds, *optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::deref_move_2(&raw mut corpus_value));
        }
        Self::derived(this)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref<T: Copy>(
        ret: *mut optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>,
        this: *mut Self,
        mut prng: BitGenRef,
    ) where
        __split_buffer<CorpusType>: rt::Destroy,
        optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>: rt::Destroy,
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        CorpusType: v8_maybe::Destroy<(), (), (), 0, 0, 0>
            + ConstructMove<*const CorpusType, 0, (), (), (), (), (), (), (), (), (), ()>
            + ConstructMove<*mut CorpusType, 0, (), (), (), (), (), (), (), (), (), ()>,
        Derived: aggregate_of_impl::FromValue<CorpusType, ValueType, (), (), (), (), ()>
            + aggregate_of_impl::ValidateCorpusValue<CorpusType, T, (), (), (), ()>,
        Self: ReportBadSeedAndExit<ValueType>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
    {
        if !eq::<function<*mut vector<ValueType, allocator<ValueType>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<ValueType, allocator<ValueType>>);
                invoke_fn::<vector<ValueType, allocator<ValueType>>>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_vector_6::<T>(this, t.live());
            }
            <function<*mut vector<ValueType, allocator<ValueType>>>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if vector::<CorpusType, allocator<CorpusType>>::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            *ret = optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::from_nullopt_t(NULLOPT);
            return;
        }
        optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::construct_from_v_ref(ret, vector::<CorpusType, allocator<CorpusType>>::index_mut(&raw mut (*this).seeds, uniform_bit_gen_ref_u32(&raw mut prng, 0, vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds))));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_8(
        ret: *mut optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>,
        this: *mut Self,
        mut prng: BitGenRef,
    ) where
        __split_buffer<CorpusType>: rt::Destroy,
        optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>: rt::Destroy,
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        CorpusType: v8_maybe::Destroy<(), (), (), 0, 0, 0>
            + ConstructMove<*const CorpusType, 0, (), (), (), (), (), (), (), (), (), ()>
            + ConstructMove<*mut CorpusType, 0, (), (), (), (), (), (), (), (), (), ()>,
        Derived: aggregate_of_impl::FromValue<CorpusType, ValueType, (), (), (), (), ()>
            + aggregate_of_impl::ValidateCorpusValue<CorpusType, (), (), (), (), ()>,
        Self: ReportBadSeedAndExit<ValueType>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
    {
        if !eq::<function<*mut vector<ValueType, allocator<ValueType>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<ValueType, allocator<ValueType>>);
                invoke_fn::<vector<ValueType, allocator<ValueType>>>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_vector_12(this, t.live());
            }
            <function<*mut vector<ValueType, allocator<ValueType>>>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if vector::<CorpusType, allocator<CorpusType>>::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            *ret = optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::from_nullopt_t(NULLOPT);
            return;
        }
        optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::construct_from_v_ref(ret, vector::<CorpusType, allocator<CorpusType>>::index_mut(&raw mut (*this).seeds, uniform_bit_gen_ref_u32(&raw mut prng, 0, vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds))));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_6(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>
    where
        __split_buffer<CorpusType>: rt::Destroy,
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        Derived: FromValueValue<
                ValueType,
                optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>,
                (),
                (),
            > + aggregate_of_impl::ValidateCorpusValue<CorpusType, (), (), (), (), ()>,
        Self: ReportBadSeedAndExit<ValueType>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
    {
        if !eq::<function<*mut vector<ValueType, allocator<ValueType>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<ValueType, allocator<ValueType>>);
                invoke_fn::<vector<ValueType, allocator<ValueType>>>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_vector_8(this, t.live());
            }
            <function<*mut vector<ValueType, allocator<ValueType>>>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if vector::<CorpusType, allocator<CorpusType>>::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::from_nullopt_t(NULLOPT);
        }
        optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::from_v_3(
            vector::<CorpusType, allocator<CorpusType>>::index_mut(
                &raw mut (*this).seeds,
                uniform_bit_gen_ref_u32(
                    &raw mut prng,
                    0,
                    vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds),
                ),
            ),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_7<T: Copy, U: Copy>(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>
    where
        __split_buffer<CorpusType>: rt::Destroy,
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        Derived: FromValueValue<
                ValueType,
                optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>,
                T,
                U,
            > + aggregate_of_impl::ValidateCorpusValue<CorpusType, (), (), (), (), ()>,
        Self: ReportBadSeedAndExit<ValueType>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
    {
        if !eq::<function<*mut vector<ValueType, allocator<ValueType>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<ValueType, allocator<ValueType>>);
                invoke_fn::<vector<ValueType, allocator<ValueType>>>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_vector_9::<T, U>(this, t.live());
            }
            <function<*mut vector<ValueType, allocator<ValueType>>>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if vector::<CorpusType, allocator<CorpusType>>::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::from_nullopt_t(NULLOPT);
        }
        optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::from_v_3(
            vector::<CorpusType, allocator<CorpusType>>::index_mut(
                &raw mut (*this).seeds,
                uniform_bit_gen_ref_u32(
                    &raw mut prng,
                    0,
                    vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds),
                ),
            ),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_9<T: Copy, U: Copy>(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>
    where
        __split_buffer<CorpusType>: rt::Destroy,
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        Derived: FromValueValue<
                ValueType,
                optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>,
                T,
                U,
            > + aggregate_of_impl::ValidateCorpusValue<CorpusType, (), (), (), (), ()>,
        Self: ReportBadSeedAndExit<ValueType>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
    {
        if !eq::<function<*mut vector<ValueType, allocator<ValueType>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<ValueType, allocator<ValueType>>);
                invoke_fn::<vector<ValueType, allocator<ValueType>>>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_vector_10::<T, U>(this, t.live());
            }
            <function<*mut vector<ValueType, allocator<ValueType>>>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if vector::<CorpusType, allocator<CorpusType>>::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::from_nullopt_t(NULLOPT);
        }
        optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::from_v_ref(
            *vector::<CorpusType, allocator<CorpusType>>::index_mut(
                &raw mut (*this).seeds,
                uniform_bit_gen_ref_u32(
                    &raw mut prng,
                    0,
                    vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds),
                ),
            ),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn report_bad_seed_and_exit_4(seed: *const ValueType, status: *const Status)
    where
        FormatArgImpl: arg::Init<ValueType>,
    {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, string);
            f_print_f::<524292, string>(
                *stderr.p(),
                &FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".as_ptr()),
                {
                    Status::to_string(t.p(), status, status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        CustomPrinter::print_user_value::<ValueType>(
            &mut autodetect_type_printer_4(),
            seed,
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        f_print_f_io_file(*stderr.p(), &FormatSpecTemplate0::new(c"}\n".as_ptr()));
        exit(1)
    }
}

#[cfg(feature = "unittests")]
pub type DomainBaseStringTupleString = DomainBase<
    AggregateOfImplStringStringSequenceContainerOfImpl,
    TupleStringBasicStringString,
    TupleStringBasicStringString,
    vector<TupleStringBasicStringString, allocator<TupleStringBasicStringString>>,
    vector<TupleStringBasicStringString, allocator<TupleStringBasicStringString>>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseStringTupleU8 =
    DomainBase<AggregateOfImplU8Domain, TupleStringBasicStringFlagsU8, tuple<ASTNode, CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type DomainBaseStringTupleU16 =
    DomainBase<AggregateOfImplU16, TupleStringBasicStringFlagsU16, tuple<ASTNode, CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type DomainBaseStringTupleVoid = DomainBase<
    AggregateOfImplStringStringBasicString,
    TupleStringBasicStringI8,
    TupleStringBasicStringI8,
    vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>,
    vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseI32VectorTuple = DomainBase<
    AggregateOfImplI32Vector,
    TupleI32VectorI32,
    TupleI32VectorI32,
    vector<TupleI32VectorI32, allocator<TupleI32VectorI32>>,
    vector<TupleI32VectorI32, allocator<TupleI32VectorI32>>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseModuleTuple =
    DomainBase<AggregateOfImplModule, TupleModule, TupleList<list<CopyableAny, allocator<CopyableAny>>>>;

#[cfg(feature = "unittests")]
pub type DomainBaseWasmOpcodeFloat32 = DomainBase<
    AggregateOfImplFloat32,
    tuple<WasmOpcode, Float32, Float32>,
    tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseWasmOpcodeWasmOpcode = DomainBase<
    AggregateOfImplSimd128DomainFuzzBinopOp,
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseStmtSpecAggregateOfImpl = DomainBase<
    AggregateOfImplOpKind,
    StmtSpec,
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseThenExportSpec = DomainBase<
    AggregateOfImplU8ArbitraryImpl,
    ThenExportSpec,
    tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseFunctionTypeAggregateOfImpl = DomainBase<
    AggregateOfImplValType,
    FunctionType,
    TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseModule =
    DomainBase<AggregateOfImplRecursionGroup, Module, TupleList<list<VariantVariant, allocator<VariantVariant>>>>;

#[cfg(feature = "unittests")]
pub type DomainBaseStructType = DomainBase<
    AggregateOfImplFieldType,
    StructType,
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseBoolArbitraryImpl = DomainBase<ArbitraryImplBool, bool, bool, VectorBool, VectorBool>;

#[cfg(feature = "unittests")]
pub type DomainBaseI8ArbitraryImpl =
    DomainBase<ArbitraryImpl<i8>, i8, i8, vector<i8, allocator<i8>>, vector<i8, allocator<i8>>>;

#[cfg(not(feature = "libv8.so"))]
impl<Derived: Copy, ValueType: Copy>
    DomainBase<
        Derived,
        ValueType,
        ValueType,
        vector<ValueType, allocator<ValueType>>,
        vector<ValueType, allocator<ValueType>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_copy_domain_base_6(other: *const Self) -> Self
    where
        VectorConstructTransaction<ValueType, allocator<ValueType>, vector<ValueType, allocator<ValueType>>>:
            rt::Destroy,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: NewCopy,
    {
        Self {
            seeds: vector::<ValueType, allocator<ValueType>>::new_copy_vector(&raw const (*other).seeds),
            seed_provider: <function<*mut vector<ValueType, allocator<ValueType>>>>::new_copy(
                &raw const (*other).seed_provider,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref_7(this: *mut Self, prng: BitGenRef) -> ValueType
    where
        Derived: aggregate_of_impl::Init<ValueType> + Mutate<ValueType, (), (), (), (), false>,
    {
        Self::get_value(
            Self::derived(this) as *const Self,
            Self::get_random_corpus_value::<(), (), (), ()>(Self::derived(this) as *mut Self, prng),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_seeds_vector_4(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<ValueType>: rt::Destroy,
        Self: ReportBadSeedAndExit<ValueType>,
        Derived: aggregate_of_impl::ValidateCorpusValue<ValueType, (), (), (), (), ()>,
    {
        vector::<ValueType, allocator<ValueType>>::reserve_4(
            &raw mut (*this).seeds,
            vector::<ValueType, allocator<ValueType>>::size(&raw const (*this).seeds).wrapping_add(vector::<
                ValueType,
                allocator<ValueType>,
            >::size(
                seeds
            )),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end(seeds).__i,
        ) {
            let mut corpus_value = Self::from_value(Self::derived(this) as *const Self, *seed);
            if !corpus_value.base.base.base.base.base.has_value() {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            <Derived as aggregate_of_impl::ValidateCorpusValue<ValueType, (), (), (), (), ()>>::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                optional::<ValueType>::deref_mut(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<ValueType, allocator<ValueType>>::push_back_move_3(
                &raw mut (*this).seeds,
                *optional::<ValueType>::deref_move(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_seeds_vector_2(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<ValueType>: rt::Destroy,
        Self: ReportBadSeedAndExit<ValueType>,
        Derived: aggregate_of_impl::ValidateCorpusValue<ValueType, (), (), (), (), ()>,
    {
        vector::<ValueType, allocator<ValueType>>::reserve(
            &raw mut (*this).seeds,
            vector::<ValueType, allocator<ValueType>>::size(&raw const (*this).seeds).wrapping_add(vector::<
                ValueType,
                allocator<ValueType>,
            >::size(
                seeds
            )),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end(seeds).__i,
        ) {
            let mut corpus_value = Self::from_value(Self::derived(this) as *const Self, *seed);
            if !corpus_value.base.base.base.base.base.has_value() {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            <Derived as aggregate_of_impl::ValidateCorpusValue<ValueType, (), (), (), (), ()>>::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                optional::<ValueType>::deref_mut(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<ValueType, allocator<ValueType>>::push_back_move(
                &raw mut (*this).seeds,
                *optional::<ValueType>::deref_move(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }
}

#[cfg(feature = "unittests")]
pub type DomainBaseF64 =
    DomainBase<ArbitraryImplF64, f64, f64, vector<f64, allocator<f64>>, vector<f64, allocator<f64>>>;

#[cfg(feature = "unittests")]
pub type DomainBaseI32ArbitraryImpl =
    DomainBase<ArbitraryImpl<i32>, i32, i32, vector<i32, allocator<i32>>, vector<i32, allocator<i32>>>;

#[cfg(feature = "unittests")]
pub type DomainBaseU8ArbitraryImpl =
    DomainBase<ArbitraryImpl<u8>, u8, u8, vector<u8, allocator<u8>>, vector<u8, allocator<u8>>>;

#[cfg(feature = "unittests")]
pub type DomainBaseU32ArbitraryImpl =
    DomainBase<ArbitraryImpl<u32>, u32, u32, vector<u32, allocator<u32>>, vector<u32, allocator<u32>>>;

#[cfg(feature = "unittests")]
pub type DomainBaseU16ArbitraryImpl =
    DomainBase<ArbitraryImpl<u16>, u16, u16, vector<u16, allocator<u16>>, vector<u16, allocator<u16>>>;

#[cfg(feature = "unittests")]
pub type DomainBaseStringMap = DomainBase<
    AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>,
    MapValueString,
    list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
>;

impl<Derived: Copy, ValueType: Copy, T: Copy> DomainBase<Derived, ValueType, list<T, allocator<T>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_copy_domain_base_5(other: *const Self) -> Self
    where
        VectorConstructTransaction<
            list<T, allocator<T>>,
            allocator<list<T, allocator<T>>>,
            vector<list<T, allocator<T>>, allocator<list<T, allocator<T>>>>,
        >: rt::Destroy,
        list<T, allocator<T>>: ConstructMove<*const list<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), ()>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: NewCopy,
    {
        Self {
            seeds: vector::<list<T, allocator<T>>, allocator<list<T, allocator<T>>>>::new_copy_list(
                &raw const (*other).seeds,
            ),
            seed_provider: <function<*mut vector<ValueType, allocator<ValueType>>>>::new_copy(
                &raw const (*other).seed_provider,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Destroy,
    {
        <function<*mut vector<ValueType, allocator<ValueType>>>>::destroy(&raw mut (*this).seed_provider);
        vector::<list<T, allocator<T>>, allocator<list<T, allocator<T>>>>::destroy_5(&raw mut (*this).seeds);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_seeds_vector_7<U: Copy>(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<list<T, allocator<T>>>: rt::Destroy,
        optional_2<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >: rt::Destroy,
        __list_imp<T, allocator<T>>: DeleteNode<T>,
        ContainerOfImplBase<Derived, ValueType, U, list<T, allocator<T>>>:
            aggregate_of_impl::FromValueWithValue<T, ValueType>,
        U: aggregate_of_impl::ValidateCorpusValue<T, (), (), (), (), ()>,
    {
        vector::<list<T, allocator<T>>, allocator<list<T, allocator<T>>>>::reserve_10(
            &raw mut (*this).seeds,
            vector::<list<T, allocator<T>>, allocator<list<T, allocator<T>>>>::size(&raw const (*this).seeds)
                .wrapping_add(vector::<ValueType, allocator<ValueType>>::size(seeds)),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end(seeds).__i,
        ) {
            let mut corpus_value = rt::room::<
                optional_2<
                    list<T, allocator<T>>,
                    __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
                >,
            >();
            <ContainerOfImplBase<Derived, ValueType, U, list<T, allocator<T>>> as aggregate_of_impl::FromValueWithValue<T, ValueType>>::from_value(&raw mut corpus_value, Self::derived(this) as *const ContainerOfImplBase<Derived, ValueType, U, list<T, allocator<T>>>, seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !__optional_storage_base::<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>::has_value(&raw const corpus_value.base.base.base.base.base) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(t.p(), string_view::of(c"Seed could not be converted to the internal corpus value"), SourceLocation::current(rt::zeroed!(PrivateTag), 190, c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr()));
                    Self::report_bad_seed_and_exit_2(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            <ContainerOfImplBase<Derived, ValueType, U, list<T, allocator<T>>>>::validate_corpus_value(
                &raw mut valid,
                Self::derived(this) as *const ContainerOfImplBase<Derived, ValueType, U, list<T, allocator<T>>>,
                optional_2::<
                    list<T, allocator<T>>,
                    __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
                >::deref_mut(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit_2(seed, &raw const valid);
            }
            vector::<list<T, allocator<T>>, allocator<list<T, allocator<T>>>>::push_back_list_2(
                &raw mut (*this).seeds,
                optional_2::<
                    list<T, allocator<T>>,
                    __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
                >::deref_move(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_seeds_vector_3<U: Copy>(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<list<T, allocator<T>>>: rt::Destroy,
        optional_2<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >: rt::Destroy,
        ContainerOfImplBase<Derived, ValueType, U, list<T, allocator<T>>>:
            aggregate_of_impl::FromValueWithValue<T, ValueType>,
        Self: ReportBadSeedAndExit<ValueType>,
        U: aggregate_of_impl::ValidateCorpusValue<T, (), (), (), (), ()>,
    {
        vector::<list<T, allocator<T>>, allocator<list<T, allocator<T>>>>::reserve_9(
            &raw mut (*this).seeds,
            vector::<list<T, allocator<T>>, allocator<list<T, allocator<T>>>>::size(&raw const (*this).seeds)
                .wrapping_add(vector::<ValueType, allocator<ValueType>>::size(seeds)),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end(seeds).__i,
        ) {
            let mut corpus_value = rt::room::<
                optional_2<
                    list<T, allocator<T>>,
                    __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
                >,
            >();
            <ContainerOfImplBase<Derived, ValueType, U, list<T, allocator<T>>> as aggregate_of_impl::FromValueWithValue<T, ValueType>>::from_value(&raw mut corpus_value, Self::derived(this) as *const ContainerOfImplBase<Derived, ValueType, U, list<T, allocator<T>>>, seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !__optional_storage_base::<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>::has_value(&raw const corpus_value.base.base.base.base.base) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(t.p(), string_view::of(c"Seed could not be converted to the internal corpus value"), SourceLocation::current(rt::zeroed!(PrivateTag), 190, c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr()));
                    <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            <ContainerOfImplBase<Derived, ValueType, U, list<T, allocator<T>>>>::validate_corpus_value(
                &raw mut valid,
                Self::derived(this) as *const ContainerOfImplBase<Derived, ValueType, U, list<T, allocator<T>>>,
                optional_2::<
                    list<T, allocator<T>>,
                    __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
                >::deref_mut(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<list<T, allocator<T>>, allocator<list<T, allocator<T>>>>::push_back_list(
                &raw mut (*this).seeds,
                optional_2::<
                    list<T, allocator<T>>,
                    __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
                >::deref_move(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_4<U: Copy>(
        ret: *mut optional_2<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >,
        this: *mut Self,
        mut prng: BitGenRef,
    ) where
        __split_buffer<list<T, allocator<T>>>: rt::Destroy,
        optional_2<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >: rt::Destroy,
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        __list_imp<T, allocator<T>>: DeleteNode<T>,
        ContainerOfImplBase<Derived, ValueType, U, list<T, allocator<T>>>:
            aggregate_of_impl::FromValueWithValue<T, ValueType>,
        U: aggregate_of_impl::ValidateCorpusValue<T, (), (), (), (), ()>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
        list<T, allocator<T>>: ConstructMove<*const list<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        if !eq::<function<*mut vector<ValueType, allocator<ValueType>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<ValueType, allocator<ValueType>>);
                invoke_fn::<vector<ValueType, allocator<ValueType>>>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_vector_7::<U>(this, t.live());
            }
            <function<*mut vector<ValueType, allocator<ValueType>>>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if vector::<list<T, allocator<T>>, allocator<list<T, allocator<T>>>>::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            *ret = optional_2::<
                list<T, allocator<T>>,
                __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
            >::from_nullopt_t(NULLOPT);
            return;
        }
        optional_2::<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >::construct_from_v_ref(
            ret,
            vector::<list<T, allocator<T>>, allocator<list<T, allocator<T>>>>::index_mut(
                &raw mut (*this).seeds,
                uniform_bit_gen_ref_u32(
                    &raw mut prng,
                    0,
                    vector::<list<T, allocator<T>>, allocator<list<T, allocator<T>>>>::size(&raw const (*this).seeds),
                ),
            ),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_3<U: Copy>(
        ret: *mut optional_2<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >,
        this: *mut Self,
        mut prng: BitGenRef,
    ) where
        __split_buffer<list<T, allocator<T>>>: rt::Destroy,
        optional_2<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >: rt::Destroy,
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        ContainerOfImplBase<Derived, ValueType, U, list<T, allocator<T>>>:
            aggregate_of_impl::FromValueWithValue<T, ValueType>,
        Self: ReportBadSeedAndExit<ValueType>,
        U: aggregate_of_impl::ValidateCorpusValue<T, (), (), (), (), ()>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
        list<T, allocator<T>>: ConstructMove<*const list<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        if !eq::<function<*mut vector<ValueType, allocator<ValueType>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<ValueType, allocator<ValueType>>);
                invoke_fn::<vector<ValueType, allocator<ValueType>>>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_vector_3::<U>(this, t.live());
            }
            <function<*mut vector<ValueType, allocator<ValueType>>>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if vector::<list<T, allocator<T>>, allocator<list<T, allocator<T>>>>::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            *ret = optional_2::<
                list<T, allocator<T>>,
                __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
            >::from_nullopt_t(NULLOPT);
            return;
        }
        optional_2::<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >::construct_from_v_ref(
            ret,
            vector::<list<T, allocator<T>>, allocator<list<T, allocator<T>>>>::index_mut(
                &raw mut (*this).seeds,
                uniform_bit_gen_ref_u32(
                    &raw mut prng,
                    0,
                    vector::<list<T, allocator<T>>, allocator<list<T, allocator<T>>>>::size(&raw const (*this).seeds),
                ),
            ),
        );
    }
}

#[cfg(feature = "unittests")]
pub type DomainBaseI32SetAssociativeContainerOfImpl = DomainBase<
    AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>,
    SetI32Allocator,
    list<i32, allocator<i32>>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseFlag =
    DomainBase<BitFlagCombinationOfImpl, Flag, Flag, vector<i32, allocator<i32>>, vector<i32, allocator<i32>>>;

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<Derived: Copy, CorpusType: Copy>
    DomainBase<Derived, Flag, CorpusType, vector<CorpusType, allocator<CorpusType>>, vector<i32, allocator<i32>>>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_copy_domain_base_7(other: *const Self) -> Self
    where
        VectorConstructTransaction<CorpusType, allocator<CorpusType>, vector<CorpusType, allocator<CorpusType>>>:
            rt::Destroy,
    {
        Self {
            seeds: vector::<CorpusType, allocator<CorpusType>>::new_copy(&raw const (*other).seeds),
            seed_provider: <function<*mut vector<i32, allocator<i32>>>>::new_copy_fn(&raw const (*other).seed_provider),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_move_domain_base_move(other: *mut Self) -> Self {
        Self {
            seeds: vector::<CorpusType, allocator<CorpusType>>::new_move(&raw mut (*other).seeds),
            seed_provider: <function<*mut vector<i32, allocator<i32>>>>::new_move_fn(&raw mut (*other).seed_provider),
            _of: std::marker::PhantomData,
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) {
        <function<*mut vector<i32, allocator<i32>>>>::destroy_fn(&raw mut (*this).seed_provider);
        vector::<CorpusType, allocator<CorpusType>>::destroy(&raw mut (*this).seeds);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn report_bad_seed_and_exit_flag(seed: *const Flag, status: *const Status) {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, string);
            f_print_f::<524292, string>(
                *stderr.p(),
                &FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".as_ptr()),
                {
                    Status::to_string(t.p(), status, status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        IntegralPrinter::print_user_value_flag(
            &autodetect_type_printer(),
            *seed,
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        f_print_f_io_file(*stderr.p(), &FormatSpecTemplate0::new(c"}\n".as_ptr()));
        exit(1)
    }
}

#[cfg(feature = "unittests")]
pub type DomainBaseBoolElementOfImpl = DomainBase<
    ElementOfImpl<bool, VectorBool>,
    bool,
    ElementOfImplCorpusType,
    vector<usize, allocator<usize>>,
    VectorBool,
>;

pub type DomainBaseU8ElementOfImpl =
    DomainBase<ElementOfImpl<vector<u8, allocator<u8>>>, vector<u8, allocator<u8>>, ElementOfImplCorpusType>;

pub type DomainBaseU16ElementOfImpl =
    DomainBase<ElementOfImpl<vector<u16, allocator<u16>>>, vector<u16, allocator<u16>>, ElementOfImplCorpusType>;

#[cfg(feature = "unittests")]
pub type DomainBaseFuzzBinopOpFilterImpl = DomainBase<
    FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
    vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
    CopyableAny,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseI8InRangeImpl =
    DomainBase<InRangeImpl<i8>, i8, i8, vector<i8, allocator<i8>>, vector<i8, allocator<i8>>>;

#[cfg(feature = "unittests")]
pub type DomainBaseI32InRangeImpl =
    DomainBase<InRangeImpl<i32>, i32, i32, vector<i32, allocator<i32>>, vector<i32, allocator<i32>>>;

#[cfg(feature = "unittests")]
pub type DomainBaseU8InRangeImpl =
    DomainBase<InRangeImpl<u8>, u8, u8, vector<u8, allocator<u8>>, vector<u8, allocator<u8>>>;

#[cfg(feature = "unittests")]
pub type DomainBaseU32InRangeImpl =
    DomainBase<InRangeImpl<u32>, u32, u32, vector<u32, allocator<u32>>, vector<u32, allocator<u32>>>;

#[cfg(feature = "unittests")]
pub type DomainBaseInRegexpImpl = DomainBase<InRegexpImpl, string, vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>;

#[cfg(not(feature = "libv8.so"))]
impl<Derived: Copy, ValueType: Copy, T: Copy>
    DomainBase<
        Derived,
        ValueType,
        vector<T, allocator<T>>,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
        vector<ValueType, allocator<ValueType>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_copy_domain_base_5(other: *const Self) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        VectorConstructTransaction<
            vector<T, allocator<T>>,
            allocator<vector<T, allocator<T>>>,
            vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
        >: rt::Destroy,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: NewCopy,
    {
        Self {
            seeds: vector::<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>::new_copy_vector_vector(
                &raw const (*other).seeds,
            ),
            seed_provider: <function<*mut vector<ValueType, allocator<ValueType>>>>::new_copy(
                &raw const (*other).seed_provider,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, ValueType: Copy, CorpusType: Copy, V: Copy>
    DomainBase<
        MapImpl<T, U, ValueType, CorpusType, V, vector<ValueType, allocator<ValueType>>>,
        ValueType,
        CorpusType,
        vector<CorpusType, allocator<CorpusType>>,
        vector<ValueType, allocator<ValueType>>,
    >
{
    #[inline]
    pub unsafe fn new_copy_map_impl(other: *const Self) -> Self
    where
        VectorConstructTransaction<CorpusType, allocator<CorpusType>, vector<CorpusType, allocator<CorpusType>>>:
            rt::Destroy,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: NewCopy,
    {
        Self {
            seeds: vector::<CorpusType, allocator<CorpusType>>::new_copy_tuple(&raw const (*other).seeds),
            seed_provider: <function<*mut vector<ValueType, allocator<ValueType>>>>::new_copy(
                &raw const (*other).seed_provider,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_seeds_vector_11(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut MapImpl<T, U, ValueType, CorpusType, V, vector<ValueType, allocator<ValueType>>>
    where
        __split_buffer<CorpusType>: rt::Destroy,
        Self: ReportBadSeedAndExit<ValueType>,
        MapImpl<T, U, ValueType, CorpusType, V, vector<ValueType, allocator<ValueType>>>:
            aggregate_of_impl::ValidateCorpusValue<CorpusType, (), (), (), (), ()>,
    {
        vector::<CorpusType, allocator<CorpusType>>::reserve_4(
            &raw mut (*this).seeds,
            vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds).wrapping_add(vector::<
                ValueType,
                allocator<ValueType>,
            >::size(
                seeds
            )),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end(seeds).__i,
        ) {
            let mut corpus_value =
                MapImpl::<T, U, ValueType, CorpusType, V, vector<ValueType, allocator<ValueType>>>::from_value(
                    Self::derived(this),
                    seed,
                );
            if !corpus_value.base.base.base.base.base.has_value() {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            <MapImpl<T, U, ValueType, CorpusType, V, vector<ValueType, allocator<ValueType>>> as aggregate_of_impl::ValidateCorpusValue<CorpusType, (), (), (), (), ()>>::validate_corpus_value(&raw mut valid, Self::derived(this), optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::deref_mut(&raw mut corpus_value));
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<CorpusType, allocator<CorpusType>>::push_back_move_3(&raw mut (*this).seeds, *optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::deref_move_2(&raw mut corpus_value));
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_12(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>
    where
        __split_buffer<CorpusType>: rt::Destroy,
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        Self: ReportBadSeedAndExit<ValueType>,
        MapImpl<T, U, ValueType, CorpusType, V, vector<ValueType, allocator<ValueType>>>:
            aggregate_of_impl::ValidateCorpusValue<CorpusType, (), (), (), (), ()>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
    {
        if !eq::<function<*mut vector<ValueType, allocator<ValueType>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<ValueType, allocator<ValueType>>);
                invoke_fn::<vector<ValueType, allocator<ValueType>>>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_vector_11(this, t.live());
            }
            <function<*mut vector<ValueType, allocator<ValueType>>>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if vector::<CorpusType, allocator<CorpusType>>::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::from_nullopt_t(NULLOPT);
        }
        optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::from_v_ref(
            *vector::<CorpusType, allocator<CorpusType>>::index_mut(
                &raw mut (*this).seeds,
                uniform_bit_gen_ref_u32(
                    &raw mut prng,
                    0,
                    vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds),
                ),
            ),
        )
    }
}

#[cfg(feature = "unittests")]
pub type DomainBaseArbitraryBytesClosureTuple =
    DomainBase<MapImplI8, u8, TupleI8, vector<TupleI8, allocator<TupleI8>>, vector<u8, allocator<u8>>>;

#[cfg(feature = "unittests")]
pub type DomainBaseArbitraryBytesClosureVariant = DomainBase<
    MapImplI8InRangeImpl,
    u8,
    TupleI8Variant,
    vector<TupleI8Variant, allocator<TupleI8Variant>>,
    vector<u8, allocator<u8>>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseArbitraryBinopStructureClosure =
    DomainBase<MapImplI32, bool, tuple_1_3, vector<tuple_1_3, allocator<tuple_1_3>>, VectorBool>;

#[cfg(feature = "unittests")]
pub type DomainBaseExtMulPairwiseTreeClosure =
    DomainBase<MapImplWasmOpcode, FuzzExtMulPairwiseTree, tuple_13<ElementOfImplCorpusType, u8, bool>>;

#[cfg(feature = "unittests")]
pub type DomainBaseConstructorOfClosure = DomainBase<MapImplI32InRangeImpl, FuzzBinopOp, tuple<i32, i32, tuple_1_3>>;

#[cfg(feature = "unittests")]
pub type DomainBaseFnString = DomainBase<
    MapImplStringMap,
    Value,
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseFnCopyableAny =
    DomainBase<MapImplValueVector, Value, TupleList<list<CopyableAny, allocator<CopyableAny>>>>;

#[cfg(feature = "unittests")]
pub type DomainBaseValueDomain = DomainBase<
    OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>,
    Value,
    variant<TraitsString, CopyConstructorStringTuple>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseFlagOneOfImpl = DomainBase<OneOfImplFlag, Flag, variant_2<__traits_2<Flag, Flag>, UnionFlag>>;

#[cfg(feature = "unittests")]
pub type DomainBaseI32ElementOfImpl =
    DomainBase<OneOfImplI32, i32, variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>;

#[cfg(feature = "unittests")]
pub type DomainBaseU8OneOfImpl = DomainBase<OneOfImplU8, vector<u8, allocator<u8>>, VariantI8TupleU8>;

#[cfg(feature = "unittests")]
pub type DomainBaseU16OneOfImpl = DomainBase<OneOfImplU16, vector<u16, allocator<u16>>, VariantI8TupleU16>;

#[cfg(feature = "unittests")]
pub type DomainBaseU32ElementOfImpl =
    DomainBase<OneOfImplU32, u32, variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>;

#[cfg(feature = "unittests")]
pub type DomainBaseFuzzExtMulPairwiseTree = DomainBase<
    OneOfImplExtMulPairwiseTreeClosure,
    FuzzExtMulPairwiseTree,
    variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseI8OneOfImpl =
    DomainBase<OneOfImplI8, i8, variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type DomainBaseConstructorOfClosureOneOfImpl =
    DomainBase<OneOfImplConstructorOfClosure, ValType, variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>>;

#[cfg(feature = "unittests")]
pub type DomainBaseArbitrarySimdClosure =
    DomainBase<ReversibleMapImplArbitrarySimdClosure, Simd128, TupleArray<array<i32, 4>>>;

#[cfg(feature = "unittests")]
pub type DomainBaseStringSequenceContainerOfImplArbitraryImpl = DomainBase<
    SequenceContainerOfImplI8ArbitraryImpl,
    string,
    string,
    vector<string, allocator<string>>,
    vector<string, allocator<string>>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseStringSequenceContainerOfImplInRangeImpl = DomainBase<
    SequenceContainerOfImplI8InRangeImpl,
    string,
    string,
    vector<string, allocator<string>>,
    vector<string, allocator<string>>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseValueVector = DomainBase<
    SequenceContainerOfImplValue,
    vector<Value, allocator<Value>>,
    list<CopyableAny, allocator<CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseI32VectorSequenceContainerOfImpl = DomainBase<
    SequenceContainerOfImplI32,
    vector<i32, allocator<i32>>,
    vector<i32, allocator<i32>>,
    VectorI32Vector,
    VectorI32Vector,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseU8SequenceContainerOfImplU8 = DomainBase<
    SequenceContainerOfImplU8,
    vector<u8, allocator<u8>>,
    vector<u8, allocator<u8>>,
    VectorU8Vector,
    VectorU8Vector,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseU8SequenceContainerOfImplI8Tuple = DomainBase<
    SequenceContainerOfImplArbitraryBytesClosureU8,
    vector<u8, allocator<u8>>,
    list<TupleI8, allocator<TupleI8>>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseU8SequenceContainerOfImplI8Variant = DomainBase<
    SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl,
    vector<u8, allocator<u8>>,
    list<TupleI8Variant, allocator<TupleI8Variant>>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseU16SequenceContainerOfImplU16 = DomainBase<
    SequenceContainerOfImplU16,
    vector<u16, allocator<u16>>,
    vector<u16, allocator<u16>>,
    VectorU16Vector,
    VectorU16Vector,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseU16SequenceContainerOfImplI8Tuple = DomainBase<
    SequenceContainerOfImplArbitraryBytesClosureU16,
    vector<u16, allocator<u16>>,
    list<TupleI8, allocator<TupleI8>>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseU16SequenceContainerOfImplI8Variant = DomainBase<
    SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl,
    vector<u16, allocator<u16>>,
    list<TupleI8Variant, allocator<TupleI8Variant>>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseDriverActionSpec = DomainBase<
    SequenceContainerOfImplDriverActionSpec,
    vector<DriverActionSpec, allocator<DriverActionSpec>>,
    list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseEdgeSpec = DomainBase<
    SequenceContainerOfImplEdgeSpec,
    vector<EdgeSpec, allocator<EdgeSpec>>,
    list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseSourceModuleSpec = DomainBase<
    SequenceContainerOfImplSourceModuleSpec,
    vector<SourceModuleSpec, allocator<SourceModuleSpec>>,
    list<TupleU8ListU8, allocator<TupleU8ListU8>>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseStmtSpecVector =
    DomainBase<SequenceContainerOfImplStmtSpec, vector<StmtSpec, allocator<StmtSpec>>, ListElementOfImplCorpusType>;

#[cfg(feature = "unittests")]
pub type DomainBaseSyntheticModuleKind = DomainBase<
    SequenceContainerOfImplSyntheticModuleKind,
    vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
    list<ElementOfImplCorpusType, allocator<usize>>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseFuzzBinopOpSequenceContainerOfImpl = DomainBase<
    SequenceContainerOfImplFuzzBinopOp,
    vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
    list<CopyableAny, allocator<CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseFieldType = DomainBase<
    SequenceContainerOfImplFieldType,
    vector<FieldType, allocator<FieldType>>,
    list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseModuleSequenceContainerOfImpl = DomainBase<
    SequenceContainerOfImplModule,
    vector<Module, allocator<Module>>,
    list<CopyableAny, allocator<CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseRecursionGroup = DomainBase<
    SequenceContainerOfImplRecursionGroup,
    vector<RecursionGroup, allocator<RecursionGroup>>,
    list<VariantVariant, allocator<VariantVariant>>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseSubType = DomainBase<
    SequenceContainerOfImplConstructorOfClosureSubType,
    vector<SubType, allocator<SubType>>,
    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseValType = DomainBase<
    SequenceContainerOfImplConstructorOfClosureValType,
    vector<ValType, allocator<ValType>>,
    list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseGenericKind = DomainBase<
    VariantOfImplGenericKind,
    variant_2<__traits_2<GenericKind, u32>, UnionGenericKind>,
    variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

#[cfg(feature = "unittests")]
pub type DomainBaseFunctionTypeVariant =
    DomainBase<VariantOfImplFunctionType, variant_3<8, CopyAssignmentArrayType>, VariantElementOfImplCorpusType>;

#[cfg(feature = "unittests")]
pub type DomainBaseNumType =
    DomainBase<VariantOfImplNumType, VariantNumType, variant_3<8, CopyAssignmentElementOfImplCorpusType>>;

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> aggregate_of_impl::NewCopy for DomainBase<T, U, CopyableAny>
where
    __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: NewCopy,
{
    #[inline(always)]
    unsafe fn new_copy(other: *const Self) -> Self { <DomainBase<T, U, CopyableAny>>::new_copy(other) }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBaseSimd128_2 as aggregate_of_impl::NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseSimd128Simd128 as aggregate_of_impl::NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy> aggregate_of_impl::NewCopy
    for DomainBase<
        AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, U, V, W, X, tuple_4<Y, Z, T2, T2_2>>,
        T,
        tuple_4<Y, Z, T2, T2_2>,
        vector<tuple_4<Y, Z, T2, T2_2>, allocator<tuple_4<Y, Z, T2, T2_2>>>,
        vector<T, allocator<T>>,
    >
where
    VectorConstructTransaction<
        tuple_4<Y, Z, T2, T2_2>,
        allocator<tuple_4<Y, Z, T2, T2_2>>,
        vector<tuple_4<Y, Z, T2, T2_2>, allocator<tuple_4<Y, Z, T2, T2_2>>>,
    >: rt::Destroy,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    TupleImplUsize_2<Y, Z, T2, T2_2>: crate::lib::tuple::NewCopy,
{
    #[inline(always)]
    unsafe fn new_copy(other: *const Self) -> Self {
        DomainBase::<
            AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, U, V, W, X, tuple_4<Y, Z, T2, T2_2>>,
            T,
            tuple_4<Y, Z, T2, T2_2>,
            vector<tuple_4<Y, Z, T2, T2_2>, allocator<tuple_4<Y, Z, T2, T2_2>>>,
            vector<T, allocator<T>>,
        >::new_copy(other)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBaseStringPair as aggregate_of_impl::NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseStringTupleString as aggregate_of_impl::NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> aggregate_of_impl::NewCopy
    for DomainBase<
        T,
        U,
        TupleStringBasicStringI8,
        vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>,
        vector<U, allocator<U>>,
    >
where
    __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: NewCopy,
{
    #[inline(always)]
    unsafe fn new_copy(other: *const Self) -> Self {
        DomainBase::<
            T,
            U,
            TupleStringBasicStringI8,
            vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>,
            vector<U, allocator<U>>,
        >::new_copy(other)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBase<AggregateOfImplFn, TupleStringBasicStringI8, TupleTuple<TupleCopyableAny>> as aggregate_of_impl::NewCopy: new_copy(other: *const Self) -> Self = <DomainBase<AggregateOfImplFn, TupleStringBasicStringI8, TupleTuple<TupleCopyableAny>>>::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseI32VectorTuple as aggregate_of_impl::NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<AggregateOfImplWasmOpcode, TupleWasmOpcode, TupleElementOfImplCorpusTypeCopyableAny> as aggregate_of_impl::NewCopy: new_copy(other: *const Self) -> Self = <DomainBase<AggregateOfImplWasmOpcode, TupleWasmOpcode, TupleElementOfImplCorpusTypeCopyableAny>>::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeWasmOpcodeSimd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny> as aggregate_of_impl::NewCopy: new_copy(other: *const Self) -> Self = <DomainBase<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeWasmOpcodeSimd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>>::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<MapImplValue, string, TupleCopyableAny> as aggregate_of_impl::NewCopy: new_copy(other: *const Self) -> Self = <DomainBase<MapImplValue, string, TupleCopyableAny>>::new_copy);

#[cfg(feature = "unittests")]
impl<T: Copy> aggregate_of_impl::NewCopy
    for DomainBase<
        SequenceContainerOfImpl<
            string,
            T,
            string,
            ContainerDictionary<string>,
            optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >,
        string,
        string,
        vector<string, allocator<string>>,
        vector<string, allocator<string>>,
    >
{
    #[inline(always)]
    unsafe fn new_copy(other: *const Self) -> Self {
        DomainBase::<
            SequenceContainerOfImpl<
                string,
                T,
                string,
                ContainerDictionary<string>,
                optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
            >,
            string,
            string,
            vector<string, allocator<string>>,
            vector<string, allocator<string>>,
        >::new_copy(other)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBaseI32TupleU8 as aggregate_of_impl::NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy_i32);

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy> aggregate_of_impl::NewCopy
    for DomainBase<
        AggregateOfImpl<T, N, U, U, TupleListList<list<V, allocator<V>>>, W>,
        T,
        TupleListList<list<V, allocator<V>>>,
    >
where
    VectorConstructTransaction<
        TupleListList<list<V, allocator<V>>>,
        allocator<TupleListList<list<V, allocator<V>>>>,
        vector<TupleListList<list<V, allocator<V>>>, allocator<TupleListList<list<V, allocator<V>>>>>,
    >: rt::Destroy,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    list<V, allocator<V>>: ConstructMove<*const list<V, allocator<V>>, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn new_copy(other: *const Self) -> Self {
        <DomainBase<
            AggregateOfImpl<T, N, U, U, TupleListList<list<V, allocator<V>>>, W>,
            T,
            TupleListList<list<V, allocator<V>>>,
        >>::new_copy_domain_base(other)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> aggregate_of_impl::NewCopy
    for DomainBase<
        AggregateOfImpl3<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >,
        tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        tuple<ASTNode, CopyableAny, CopyableAny>,
    >
where
    __policy_func<
        unsafe fn(
            *mut vector<
                tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                allocator<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
            >,
            *const __policy_storage,
        ),
    >: NewCopy,
{
    #[inline(always)]
    unsafe fn new_copy(other: *const Self) -> Self {
        <DomainBase<
            AggregateOfImpl3<
                tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                { RequireCustomCorpusType::No as i32 },
                InGrammarImpl,
                Domain<Flags<i32, i32, i32>>,
                Domain<vector<T, allocator<T>>>,
                ASTNode,
            >,
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            tuple<ASTNode, CopyableAny, CopyableAny>,
        >>::new_copy_domain_base(other)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> aggregate_of_impl::NewCopy for DomainBase<T, U, TupleList<list<V, allocator<V>>>>
where
    VectorConstructTransaction<
        TupleList<list<V, allocator<V>>>,
        allocator<TupleList<list<V, allocator<V>>>>,
        vector<TupleList<list<V, allocator<V>>>, allocator<TupleList<list<V, allocator<V>>>>>,
    >: rt::Destroy,
    __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: NewCopy,
    list<V, allocator<V>>: ConstructMove<*const list<V, allocator<V>>, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn new_copy(other: *const Self) -> Self {
        <DomainBase<T, U, TupleList<list<V, allocator<V>>>>>::new_copy_domain_base(other)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBase<AggregateOfImplModuleGraphSpec, TupleModuleGraphSpec, TupleU8Tuple> as aggregate_of_impl::NewCopy: new_copy(other: *const Self) -> Self = <DomainBase<AggregateOfImplModuleGraphSpec, TupleModuleGraphSpec, TupleU8Tuple>>::new_copy_domain_base);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeSimd128Simd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2> as aggregate_of_impl::NewCopy: new_copy(other: *const Self) -> Self = <DomainBase<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeSimd128Simd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>>::new_copy_domain_base);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<AggregateOfImplDriverActionSpec, ModuleGraphSpec, TupleU8ListTupleU8> as aggregate_of_impl::NewCopy: new_copy(other: *const Self) -> Self = <DomainBase<AggregateOfImplDriverActionSpec, ModuleGraphSpec, TupleU8ListTupleU8>>::new_copy_domain_base);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<AggregateOfImplU8InRangeImplSourceModuleSpec, SourceModuleSpec, TupleU8ListU8> as aggregate_of_impl::NewCopy: new_copy(other: *const Self) -> Self = <DomainBase<AggregateOfImplU8InRangeImplSourceModuleSpec, SourceModuleSpec, TupleU8ListU8>>::new_copy_domain_base);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<AggregateOfImplSubType, RecursionGroup, TupleVariant> as aggregate_of_impl::NewCopy: new_copy(other: *const Self) -> Self = <DomainBase<AggregateOfImplSubType, RecursionGroup, TupleVariant>>::new_copy_domain_base);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<MapImplBoolArbitraryImpl, SubType, TupleElementOfImplCorpusTypeVariantList> as aggregate_of_impl::NewCopy: new_copy(other: *const Self) -> Self = <DomainBase<MapImplBoolArbitraryImpl, SubType, TupleElementOfImplCorpusTypeVariantList>>::new_copy_domain_base);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy> aggregate_of_impl::NewCopy
    for DomainBase<T, U, variant<V, __copy_constructor<V, W>>>
where
    VectorConstructTransaction<
        variant<V, __copy_constructor<V, W>>,
        allocator<variant<V, __copy_constructor<V, W>>>,
        vector<variant<V, __copy_constructor<V, W>>, allocator<variant<V, __copy_constructor<V, W>>>>,
    >: rt::Destroy,
    __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: NewCopy,
    W: crate::lib::variant::New,
    VisitationBase: VisitAlt<V, W, DestroyClosure<V>, *mut __dtor<V, W>>
        + VisitAltAtCopyConstructor<V, W, GenericConstructClosure<V, *const __copy_constructor<V, W>, W>>,
{
    #[inline(always)]
    unsafe fn new_copy(other: *const Self) -> Self {
        <DomainBase<T, U, variant<V, __copy_constructor<V, W>>>>::new_copy_domain_base(other)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBaseFunctionTypeVariant as aggregate_of_impl::NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy_domain_base);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<InGrammarImpl, string, ASTNode> as aggregate_of_impl::NewCopy: new_copy(other: *const Self) -> Self = <DomainBase<InGrammarImpl, string, ASTNode>>::new_copy_domain_base);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseWasmOpcodeFloat32 as aggregate_of_impl::NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy_wasm_opcode_tuple);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseStmtSpecAggregateOfImpl as aggregate_of_impl::NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy_domain_base_3);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseThenExportSpec as aggregate_of_impl::NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy_domain_base_3);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<AggregateOfImplYes, ArrayType, TupleElementOfImplCorpusTypeTuple> as aggregate_of_impl::NewCopy: new_copy(other: *const Self) -> Self = <DomainBase<AggregateOfImplYes, ArrayType, TupleElementOfImplCorpusTypeTuple>>::new_copy_domain_base_3);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<AggregateOfImplConstructorOfClosure, FieldType, TupleElementOfImplCorpusTypeVariantVariant> as aggregate_of_impl::NewCopy: new_copy(other: *const Self) -> Self = <DomainBase<AggregateOfImplConstructorOfClosure, FieldType, TupleElementOfImplCorpusTypeVariantVariant>>::new_copy_domain_base_3);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseExtMulPairwiseTreeClosure as aggregate_of_impl::NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy_domain_base_3);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<MapImplSharedFlag, RefType, crate::lib::tuple::TupleElementOfImplCorpusTypeVariant> as aggregate_of_impl::NewCopy: new_copy(other: *const Self) -> Self = <DomainBase<MapImplSharedFlag, RefType, crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>>::new_copy_domain_base_3);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<MapImplNumTypeVariant, ValType, TupleElementOfImplCorpusTypeVariant> as aggregate_of_impl::NewCopy: new_copy(other: *const Self) -> Self = <DomainBase<MapImplNumTypeVariant, ValType, TupleElementOfImplCorpusTypeVariant>>::new_copy_domain_base_3);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseFuzzExtMulPairwiseTree as aggregate_of_impl::NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy_domain_base_3);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> aggregate_of_impl::NewCopy
    for DomainBase<T, U, variant_3<8, __copy_assignment<__traits_2<V, W>, __copy_constructor_2<__traits_2<V, W>, X>>>>
where
    VectorConstructTransaction<
        variant_3<8, __copy_assignment<__traits_2<V, W>, __copy_constructor_2<__traits_2<V, W>, X>>>,
        allocator<variant_3<8, __copy_assignment<__traits_2<V, W>, __copy_constructor_2<__traits_2<V, W>, X>>>>,
        vector<
            variant_3<8, __copy_assignment<__traits_2<V, W>, __copy_constructor_2<__traits_2<V, W>, X>>>,
            allocator<variant_3<8, __copy_assignment<__traits_2<V, W>, __copy_constructor_2<__traits_2<V, W>, X>>>>,
        >,
    >: rt::Destroy,
    __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: NewCopy,
{
    #[inline(always)]
    unsafe fn new_copy(other: *const Self) -> Self {
        <DomainBase<T, U, variant_3<8, __copy_assignment<__traits_2<V, W>, __copy_constructor_2<__traits_2<V, W>, X>>>>>::new_copy_domain_base_3(other)
    }
}

#[cfg(feature = "unittests")]
impl<Derived: Copy, ValueType: Copy, T: Copy> aggregate_of_impl::NewCopy
    for DomainBase<
        Derived,
        ValueType,
        vector<T, allocator<T>>,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
        vector<ValueType, allocator<ValueType>>,
    >
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    VectorConstructTransaction<
        vector<T, allocator<T>>,
        allocator<vector<T, allocator<T>>>,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
    >: rt::Destroy,
    __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: NewCopy,
{
    #[inline(always)]
    unsafe fn new_copy(other: *const Self) -> Self {
        DomainBase::<
            Derived,
            ValueType,
            vector<T, allocator<T>>,
            vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
            vector<ValueType, allocator<ValueType>>,
        >::new_copy_domain_base_5(other)
    }
}

impl<Derived: Copy, ValueType: Copy, T: Copy> DomainBase<Derived, ValueType, ValueType, T, T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref_5(this: *mut Self, prng: BitGenRef) -> ValueType
    where
        Derived: GetRandomCorpusValue<ValueType>,
    {
        Self::get_value(
            Self::derived(this) as *const Self,
            <Derived as GetRandomCorpusValue<ValueType>>::get_random_corpus_value(Self::derived(this), prng),
        )
    }

    /// Default GetValue and FromValue functions for !has_custom_corpus_type
    /// domains.
    #[inline]
    pub unsafe fn get_value(this: *const Self, v: ValueType) -> ValueType { v }

    #[inline]
    pub unsafe fn from_value(this: *const Self, v: ValueType) -> optional<ValueType> {
        optional::<ValueType>::from_v_2(v)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> optional<ValueType>
    where
        IRObject: ToCorpus<ValueType>,
    {
        <IRObject as ToCorpus<ValueType>>::to_corpus(obj)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: ValueType)
    where
        IRObject: serialization::New<ValueType>,
    {
        IRObject::from_corpus::<ValueType>(ret, v);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<ValueType: Copy> DomainBase<ElementOfImpl<ValueType>, ValueType, ElementOfImplCorpusType> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref_6(ret: *mut ValueType, this: *mut Self, prng: BitGenRef)
    where
        ElementOfImpl<ValueType>:
            GetValueElementOfImplCorpusType_2<ValueType> + aggregate_of_impl::Init<ElementOfImplCorpusType>,
    {
        <ElementOfImpl<ValueType> as GetValueElementOfImplCorpusType_2<ValueType>>::get_value(
            ret,
            Self::derived(this),
            Self::get_random_corpus_value::<(), (), (), ()>(Self::derived(this) as *mut Self, prng),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_seeds_vector_7(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut ElementOfImpl<ValueType>
    where
        Self: ReportBadSeedAndExit<ValueType>,
    {
        vector::<usize, allocator<usize>>::reserve(
            &raw mut (*this).seeds,
            vector::<usize, allocator<usize>>::size(&raw const (*this).seeds)
                .wrapping_add(vector::<ValueType, allocator<ValueType>>::size(seeds)),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end(seeds).__i,
        ) {
            let mut corpus_value = <ElementOfImpl<ValueType>>::from_value_2(Self::derived(this), seed);
            if !corpus_value.base.base.base.base.base.has_value() {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            <ElementOfImpl<ValueType>>::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                *optional::<usize>::deref_mut(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<usize, allocator<usize>>::push_back_move(
                &raw mut (*this).seeds,
                *optional::<usize>::deref_move(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_4(this: *mut Self, mut prng: BitGenRef) -> optional<usize>
    where
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        Self: ReportBadSeedAndExit<ValueType>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
    {
        if !eq::<function<*mut vector<ValueType, allocator<ValueType>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<ValueType, allocator<ValueType>>);
                invoke_fn::<vector<ValueType, allocator<ValueType>>>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_vector_7(this, t.live());
            }
            <function<*mut vector<ValueType, allocator<ValueType>>>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if vector::<usize, allocator<usize>>::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        optional::from_v_ref(*vector::<usize, allocator<usize>>::index_mut(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(
                &raw mut prng,
                0,
                vector::<usize, allocator<usize>>::size(&raw const (*this).seeds),
            ),
        ))
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, CorpusType: Copy, V: Copy>
    DomainBase<MapImpl<ArbitraryJsonPrimitiveClosure<T>, U, Value, CorpusType, V>, Value, CorpusType>
{
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref_6<W: Copy>(ret: *mut Value, this: *mut Self, prng: BitGenRef)
    where
        ArbitraryJsonPrimitiveClosure<T>: CallWithVal<T>,
        *const V: GetI32Array<U>,
        *const CorpusType: GetOperation<*const T, T>,
        MapImpl<ArbitraryJsonPrimitiveClosure<T>, U, Value, CorpusType, V>:
            aggregate_of_impl::Init<CorpusType> + Mutate<CorpusType, (), (), (), (), false>,
    {
        <MapImpl<ArbitraryJsonPrimitiveClosure<T>, U, Value, CorpusType, V>>::get_value_tuple::<W>(
            ret,
            Self::derived(this),
            &Self::get_random_corpus_value::<(), (), (), ()>(Self::derived(this) as *mut Self, prng),
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, ValueType: Copy, CorpusType: Copy, V: Copy>
    DomainBase<MapImpl<T, U, ValueType, CorpusType, V>, ValueType, CorpusType>
{
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref_8<W: Copy, X: Copy>(this: *mut Self, prng: BitGenRef) -> ValueType
    where
        T: CallWithBits<W, ValueType>,
        U: container_of_impl::GetValue<X, W, ()>,
        *const V: GetI32Array<U>,
        *const CorpusType: GetOperation<*const X, X>,
        MapImpl<T, U, ValueType, CorpusType, V>:
            aggregate_of_impl::Init<CorpusType> + Mutate<CorpusType, (), (), (), (), false>,
    {
        <MapImpl<T, U, ValueType, CorpusType, V>>::get_value_tuple_2::<W, X>(
            Self::derived(this),
            &Self::get_random_corpus_value::<(), (), (), ()>(Self::derived(this) as *mut Self, prng),
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy>
    DomainBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, U, list<V, allocator<V>>>,
        vector<T, allocator<T>>,
        list<V, allocator<V>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref_6(ret: *mut vector<T, allocator<T>>, this: *mut Self, prng: BitGenRef)
    where
        __split_buffer<list<V, allocator<V>>>: rt::Destroy,
        optional_2<
            list<V, allocator<V>>,
            __optional_move_base<list<V, allocator<V>>, __optional_destruct_base<list<V, allocator<V>>>>,
        >: rt::Destroy,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        list<V, allocator<V>>: rt::Destroy
            + ConstructMove<*const list<V, allocator<V>>, 0, (), (), (), (), (), (), (), (), (), ()>
            + Erase<V>,
        V: rt::Destroy,
        ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, U, list<V, allocator<V>>>,
            vector<T, allocator<T>>,
            U,
            list<V, allocator<V>>,
        >: GetValue<vector<T, allocator<T>>, list<V, allocator<V>>>
            + aggregate_of_impl::FromValueWithValue<V, vector<T, allocator<T>>>,
        __list_imp<V, allocator<V>>: DeleteNode<V> + CreateNode<V, *const V, *const V> + CreateNode<V, *mut V, V>,
        U: aggregate_of_impl::ValidateCorpusValue<V, (), (), (), (), ()> + container_of_impl::Init<V, (), ()>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: Assign,
        SequenceContainerOfImplBase<vector<T, allocator<T>>, U, list<V, allocator<V>>>:
            GrowOne<V> + MutateElement<V, (), ()>,
    {
        {
            rt::temp!(t, list<V, allocator<V>>);
            <ContainerOfImplBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, U, list<V, allocator<V>>>,
                vector<T, allocator<T>>,
                U,
                list<V, allocator<V>>,
            > as GetValue<vector<T, allocator<T>>, list<V, allocator<V>>>>::get_value(
                ret,
                Self::derived(this)
                    as *const ContainerOfImplBase<
                        SequenceContainerOfImpl<vector<T, allocator<T>>, U, list<V, allocator<V>>>,
                        vector<T, allocator<T>>,
                        U,
                        list<V, allocator<V>>,
                    >,
                {
                    Self::get_random_corpus_value_bit_gen_ref_3(t.p(), Self::derived(this) as *mut Self, prng);
                    t.live()
                },
            );
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_random_corpus_value_bit_gen_ref_3(
        ret: *mut list<V, allocator<V>>,
        this: *mut Self,
        mut prng: BitGenRef,
    ) where
        __split_buffer<list<V, allocator<V>>>: rt::Destroy,
        optional_2<
            list<V, allocator<V>>,
            __optional_move_base<list<V, allocator<V>>, __optional_destruct_base<list<V, allocator<V>>>>,
        >: rt::Destroy,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        list<V, allocator<V>>: rt::Destroy
            + ConstructMove<*const list<V, allocator<V>>, 0, (), (), (), (), (), (), (), (), (), ()>
            + Erase<V>,
        V: rt::Destroy,
        __list_imp<V, allocator<V>>: DeleteNode<V> + CreateNode<V, *const V, *const V> + CreateNode<V, *mut V, V>,
        ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, U, list<V, allocator<V>>>,
            vector<T, allocator<T>>,
            U,
            list<V, allocator<V>>,
        >: aggregate_of_impl::FromValueWithValue<V, vector<T, allocator<T>>>,
        U: aggregate_of_impl::ValidateCorpusValue<V, (), (), (), (), ()> + container_of_impl::Init<V, (), ()>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: Assign,
        SequenceContainerOfImplBase<vector<T, allocator<T>>, U, list<V, allocator<V>>>:
            GrowOne<V> + MutateElement<V, (), ()>,
    {
        <SequenceContainerOfImplBase<vector<T, allocator<T>>, U, list<V, allocator<V>>>>::init_bit_gen_ref(
            ret,
            Self::derived(this) as *mut SequenceContainerOfImplBase<vector<T, allocator<T>>, U, list<V, allocator<V>>>,
            prng,
        );
        let _corpus_val = rt::guard(ret);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(&raw mut prng, 0, max_mutations);
        while i > 0 {
            <ContainerOfImplBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, U, list<V, allocator<V>>>,
                vector<T, allocator<T>>,
                U,
                list<V, allocator<V>>,
            >>::mutate::<(), ()>(
                Self::derived(this)
                    as *mut ContainerOfImplBase<
                        SequenceContainerOfImpl<vector<T, allocator<T>>, U, list<V, allocator<V>>>,
                        vector<T, allocator<T>>,
                        U,
                        list<V, allocator<V>>,
                    >,
                ret,
                prng,
                &MutationMetadata { cmp_tables: std::ptr::null::<TablesOfRecentCompares>() },
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        core::mem::forget(_corpus_val);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<Derived: Copy, T: Copy, const N: usize>
    DomainBase<
        Derived,
        array<T, N>,
        array<T, N>,
        vector<array<T, N>, allocator<array<T, N>>>,
        vector<array<T, N>, allocator<array<T, N>>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_seeds_array(
        this: *mut Self,
        seeds: *const vector<array<T, N>, allocator<array<T, N>>>,
    ) -> *mut Derived
    where
        __split_buffer<array<T, N>>: rt::Destroy,
        Derived: FromValueWithValueI32<T, N> + aggregate_of_impl::ValidateCorpusValue<array<T, N>, (), (), (), (), ()>,
        AutodetectAggregatePrinter: PrintUserValue<array<T, N>>,
    {
        vector::<array<T, N>, allocator<array<T, N>>>::reserve(
            &raw mut (*this).seeds,
            vector::<array<T, N>, allocator<array<T, N>>>::size(&raw const (*this).seeds).wrapping_add(vector::<
                array<T, N>,
                allocator<array<T, N>>,
            >::size(
                seeds
            )),
        );
        for seed in rt::each(
            vector::<array<T, N>, allocator<array<T, N>>>::begin(seeds).__i,
            vector::<array<T, N>, allocator<array<T, N>>>::end(seeds).__i,
        ) {
            let mut corpus_value = <Derived as FromValueWithValueI32<T, N>>::from_value(Self::derived(this), *seed);
            if !__optional_storage_base::<array<T, N>, OptionalDestructBaseTrue<array<T, N>>>::has_value_2(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    Self::report_bad_seed_and_exit(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            <Derived as aggregate_of_impl::ValidateCorpusValue<array<T, N>, (), (), (), (), ()>>::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                optional::<array<T, N>>::deref_mut_2(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<array<T, N>, allocator<array<T, N>>>::push_back_move(
                &raw mut (*this).seeds,
                *optional::<array<T, N>>::deref_move_2(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<Derived: Copy, ValueType: Copy> DomainBase<Derived, ValueType, ElementOfImplCorpusType> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_seeds_vector_3(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        Derived: FromValue<ValueType> + aggregate_of_impl::ValidateCorpusValueElementOfImplCorpusType,
        Self: ReportBadSeedAndExit<ValueType>,
    {
        vector::<usize, allocator<usize>>::reserve(
            &raw mut (*this).seeds,
            vector::<usize, allocator<usize>>::size(&raw const (*this).seeds)
                .wrapping_add(vector::<ValueType, allocator<ValueType>>::size(seeds)),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end(seeds).__i,
        ) {
            let mut corpus_value = <Derived as FromValue<ValueType>>::from_value(Self::derived(this), *seed);
            if !corpus_value.base.base.base.base.base.has_value() {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            <Derived as aggregate_of_impl::ValidateCorpusValueElementOfImplCorpusType>::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                *optional::<usize>::deref_mut(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<usize, allocator<usize>>::push_back_move(
                &raw mut (*this).seeds,
                *optional::<usize>::deref_move(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<Derived: Copy, ValueType: Copy, T: Copy, U: Copy, V: Copy>
    DomainBase<Derived, ValueType, variant_2<__traits_2<T, U>, V>>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_seeds_vector_3(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<variant_2<__traits_2<T, U>, V>>: rt::Destroy,
        Derived: FromValueI32<ValueType, T, U, V>
            + aggregate_of_impl::ValidateCorpusValue<variant_2<__traits_2<T, U>, V>, (), (), (), (), ()>,
        Self: ReportBadSeedAndExit<ValueType>,
    {
        vector::<variant_2<__traits_2<T, U>, V>, allocator<variant_2<__traits_2<T, U>, V>>>::reserve(
            &raw mut (*this).seeds,
            vector::<variant_2<__traits_2<T, U>, V>, allocator<variant_2<__traits_2<T, U>, V>>>::size(
                &raw const (*this).seeds,
            )
            .wrapping_add(vector::<ValueType, allocator<ValueType>>::size(seeds)),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end(seeds).__i,
        ) {
            let mut corpus_value = <Derived as FromValueI32<ValueType, T, U, V>>::from_value(Self::derived(this), seed);
            if !__optional_storage_base::<
                variant_2<__traits_2<T, U>, V>,
                OptionalDestructBaseTrue<variant_2<__traits_2<T, U>, V>>,
            >::has_value_2(&raw const corpus_value.base.base.base.base.base)
            {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            <Derived as aggregate_of_impl::ValidateCorpusValue<variant_2<__traits_2<T, U>, V>, (), (), (), (), ()>>::validate_corpus_value(&raw mut valid, Self::derived(this), optional::<variant_2<__traits_2<T, U>, V>>::deref_mut_2(&raw mut corpus_value));
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<variant_2<__traits_2<T, U>, V>, allocator<variant_2<__traits_2<T, U>, V>>>::push_back_move(
                &raw mut (*this).seeds,
                *optional::<variant_2<__traits_2<T, U>, V>>::deref_move_2(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<ValueType: Copy, T: Copy>
    DomainBase<
        SequenceContainerOfImpl<
            ValueType,
            T,
            ValueType,
            ContainerDictionary<ValueType>,
            optional_2<
                DictionaryEntry<ValueType>,
                __optional_move_base<DictionaryEntry<ValueType>, __optional_destruct_base<DictionaryEntry<ValueType>>>,
            >,
        >,
        ValueType,
        ValueType,
        vector<ValueType, allocator<ValueType>>,
        vector<ValueType, allocator<ValueType>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_seeds_vector_11<U: Copy>(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut SequenceContainerOfImpl<
        ValueType,
        T,
        ValueType,
        ContainerDictionary<ValueType>,
        optional_2<
            DictionaryEntry<ValueType>,
            __optional_move_base<DictionaryEntry<ValueType>, __optional_destruct_base<DictionaryEntry<ValueType>>>,
        >,
    >
    where
        __split_buffer<ValueType>: rt::Destroy,
        optional_2<ValueType, __optional_move_base<ValueType, __optional_destruct_base<ValueType>>>: rt::Destroy,
        ContainerOfImplBase<
            SequenceContainerOfImpl<
                ValueType,
                T,
                ValueType,
                ContainerDictionary<ValueType>,
                optional_2<
                    DictionaryEntry<ValueType>,
                    __optional_move_base<
                        DictionaryEntry<ValueType>,
                        __optional_destruct_base<DictionaryEntry<ValueType>>,
                    >,
                >,
            >,
            ValueType,
            T,
            ValueType,
            ContainerDictionary<ValueType>,
            optional_2<
                DictionaryEntry<ValueType>,
                __optional_move_base<DictionaryEntry<ValueType>, __optional_destruct_base<DictionaryEntry<ValueType>>>,
            >,
        >: FromValueWithValue<ValueType>,
        Self: ReportBadSeedAndExit<ValueType>,
        ValueType: Size
            + Begin<*const ValueType, __wrap_iter<*const U>>
            + End<*const ValueType, __wrap_iter<*const U>>
            + NewWithZone<*mut ValueType, (), false, (), (), false>,
        T: aggregate_of_impl::ValidateCorpusValue<U, (), (), (), (), ()>,
    {
        vector::<ValueType, allocator<ValueType>>::reserve(
            &raw mut (*this).seeds,
            vector::<ValueType, allocator<ValueType>>::size(&raw const (*this).seeds).wrapping_add(vector::<
                ValueType,
                allocator<ValueType>,
            >::size(
                seeds
            )),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end(seeds).__i,
        ) {
            let mut corpus_value = rt::room::<
                optional_2<ValueType, __optional_move_base<ValueType, __optional_destruct_base<ValueType>>>,
            >();
            <ContainerOfImplBase<
                SequenceContainerOfImpl<
                    ValueType,
                    T,
                    ValueType,
                    ContainerDictionary<ValueType>,
                    optional_2<
                        DictionaryEntry<ValueType>,
                        __optional_move_base<
                            DictionaryEntry<ValueType>,
                            __optional_destruct_base<DictionaryEntry<ValueType>>,
                        >,
                    >,
                >,
                ValueType,
                T,
                ValueType,
                ContainerDictionary<ValueType>,
                optional_2<
                    DictionaryEntry<ValueType>,
                    __optional_move_base<
                        DictionaryEntry<ValueType>,
                        __optional_destruct_base<DictionaryEntry<ValueType>>,
                    >,
                >,
            > as FromValueWithValue<ValueType>>::from_value(
                &raw mut corpus_value,
                Self::derived(this)
                    as *const ContainerOfImplBase<
                        SequenceContainerOfImpl<
                            ValueType,
                            T,
                            ValueType,
                            ContainerDictionary<ValueType>,
                            optional_2<
                                DictionaryEntry<ValueType>,
                                __optional_move_base<
                                    DictionaryEntry<ValueType>,
                                    __optional_destruct_base<DictionaryEntry<ValueType>>,
                                >,
                            >,
                        >,
                        ValueType,
                        T,
                        ValueType,
                        ContainerDictionary<ValueType>,
                        optional_2<
                            DictionaryEntry<ValueType>,
                            __optional_move_base<
                                DictionaryEntry<ValueType>,
                                __optional_destruct_base<DictionaryEntry<ValueType>>,
                            >,
                        >,
                    >,
                seed,
            );
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !__optional_storage_base::<ValueType, __optional_destruct_base<ValueType>>::has_value(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            ContainerOfImplBase::<SequenceContainerOfImpl<ValueType, T, ValueType, ContainerDictionary<ValueType>, optional_2<DictionaryEntry<ValueType>, __optional_move_base<DictionaryEntry<ValueType>, __optional_destruct_base<DictionaryEntry<ValueType>>>>>, ValueType, T, ValueType, ContainerDictionary<ValueType>, optional_2<DictionaryEntry<ValueType>, __optional_move_base<DictionaryEntry<ValueType>, __optional_destruct_base<DictionaryEntry<ValueType>>>>>::validate_corpus_value::<U>(&raw mut valid, Self::derived(this) as *const ContainerOfImplBase<SequenceContainerOfImpl<ValueType, T, ValueType, ContainerDictionary<ValueType>, optional_2<DictionaryEntry<ValueType>, __optional_move_base<DictionaryEntry<ValueType>, __optional_destruct_base<DictionaryEntry<ValueType>>>>>, ValueType, T, ValueType, ContainerDictionary<ValueType>, optional_2<DictionaryEntry<ValueType>, __optional_move_base<DictionaryEntry<ValueType>, __optional_destruct_base<DictionaryEntry<ValueType>>>>>, optional_2::<ValueType, __optional_move_base<ValueType, __optional_destruct_base<ValueType>>>::deref_mut(&raw mut corpus_value));
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<ValueType, allocator<ValueType>>::push_back(&raw mut (*this).seeds, optional_2::<ValueType, __optional_move_base<ValueType, __optional_destruct_base<ValueType>>>::deref_move(&raw mut corpus_value));
        }
        Self::derived(this)
    }
}

#[cfg(feature = "unittests")]
impl<ValueType: Copy, T: Copy, U: Copy>
    DomainBase<AssociativeContainerOfImpl<ValueType, T, U>, ValueType, list<U, allocator<U>>>
{
    #[inline]
    pub unsafe fn get_random_corpus_value_bit_gen_ref_2<const N: bool>(
        ret: *mut list<U, allocator<U>>,
        this: *mut Self,
        mut prng: BitGenRef,
    ) where
        optional_2<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >: rt::Destroy,
        list<U, allocator<U>>: rt::Destroy
            + ConstructMove<*const list<U, allocator<U>>, 0, (), (), (), (), (), (), (), (), (), ()>
            + Erase<U>,
        Self: MaybeGetRandomSeed<U>,
        AssociativeContainerOfImpl<ValueType, T, U>: Grow<U> + MutateElementWithVal<U>,
    {
        AssociativeContainerOfImpl::<ValueType, T, U>::init(ret, Self::derived(this), prng);
        let _corpus_val = rt::guard(ret);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(&raw mut prng, 0, max_mutations);
        while i > 0 {
            <ContainerOfImplBase<AssociativeContainerOfImpl<ValueType, T, U>, ValueType, T, list<U, allocator<U>>>>::mutate::<N>(Self::derived(this) as *mut ContainerOfImplBase<AssociativeContainerOfImpl<ValueType, T, U>, ValueType, T, list<U, allocator<U>>>, ret, prng, &MutationMetadata { cmp_tables: std::ptr::null::<TablesOfRecentCompares>() }, /* only_shrink= */ false);
            i -= 1;
        }
        core::mem::forget(_corpus_val);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<ValueType: Copy, T: Copy, CorpusType: Copy, U: Copy, V: Copy>
    DomainBase<
        SequenceContainerOfImpl<ValueType, T, CorpusType, U, V>,
        ValueType,
        CorpusType,
        vector<CorpusType, allocator<CorpusType>>,
        vector<ValueType, allocator<ValueType>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_random_corpus_value_bit_gen_ref_2<W: Copy, X: Copy, const N: bool, const M: usize>(
        ret: *mut CorpusType,
        this: *mut Self,
        mut prng: BitGenRef,
    ) where
        CorpusType: rt::Destroy,
        SequenceContainerOfImplBase<ValueType, T, CorpusType, U, V>: Init<CorpusType>,
        ContainerOfImplBase<SequenceContainerOfImpl<ValueType, T, CorpusType, U, V>, ValueType, T, CorpusType, U, V>:
            MutateCopyableAny<CorpusType, W, X, N, M>,
    {
        <SequenceContainerOfImplBase<ValueType, T, CorpusType, U, V> as Init<CorpusType>>::init(
            ret,
            Self::derived(this) as *mut SequenceContainerOfImplBase<ValueType, T, CorpusType, U, V>,
            prng,
        );
        let _corpus_val = rt::guard(ret);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(&raw mut prng, 0, max_mutations);
        while i > 0 {
            <ContainerOfImplBase<
                SequenceContainerOfImpl<ValueType, T, CorpusType, U, V>,
                ValueType,
                T,
                CorpusType,
                U,
                V,
            > as MutateCopyableAny<CorpusType, W, X, N, M>>::mutate(
                Self::derived(this)
                    as *mut ContainerOfImplBase<
                        SequenceContainerOfImpl<ValueType, T, CorpusType, U, V>,
                        ValueType,
                        T,
                        CorpusType,
                        U,
                        V,
                    >,
                ret,
                prng,
                &MutationMetadata { cmp_tables: std::ptr::null::<TablesOfRecentCompares>() },
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        core::mem::forget(_corpus_val);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<Derived: Copy> DomainBase<Derived, i8, i8, vector<i8, allocator<i8>>, vector<i8, allocator<i8>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_3(this: *mut Self, mut prng: BitGenRef) -> optional<i8>
    where
        Derived: aggregate_of_impl::ValidateCorpusValue<i8, (), (), (), (), ()>,
    {
        if !eq::<function<*mut vector<i8, allocator<i8>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<i8, allocator<i8>>);
                invoke_fn::<vector<i8, allocator<i8>>>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_vector_4(this, t.live());
            }
            <function<*mut vector<i8, allocator<i8>>>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if vector::<i8, allocator<i8>>::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return optional::<i8>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        optional::from_v_ref(*vector::<i8, allocator<i8>>::index_mut(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(&raw mut prng, 0, vector::<i8, allocator<i8>>::size(&raw const (*this).seeds)),
        ))
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<Derived: Copy> DomainBase<Derived, i32, i32, vector<i32, allocator<i32>>, vector<i32, allocator<i32>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_3(this: *mut Self, mut prng: BitGenRef) -> optional<i32>
    where
        Derived: aggregate_of_impl::ValidateCorpusValue<i32, (), (), (), (), ()>,
    {
        if !eq::<function<*mut vector<i32, allocator<i32>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<i32, allocator<i32>>);
                invoke_fn::<vector<i32, allocator<i32>>>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_vector_2(this, t.live());
            }
            <function<*mut vector<i32, allocator<i32>>>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if vector::<i32, allocator<i32>>::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        optional::from_v_ref(*vector::<i32, allocator<i32>>::index_mut(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(&raw mut prng, 0, vector::<i32, allocator<i32>>::size(&raw const (*this).seeds)),
        ))
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<Derived: Copy> DomainBase<Derived, u8, u8, vector<u8, allocator<u8>>, vector<u8, allocator<u8>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_3(this: *mut Self, mut prng: BitGenRef) -> optional<u8>
    where
        Derived: aggregate_of_impl::ValidateCorpusValue<u8, (), (), (), (), ()>,
    {
        if !eq::<function<*mut vector<u8, allocator<u8>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<u8, allocator<u8>>);
                invoke_fn::<vector<u8, allocator<u8>>>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_vector_4(this, t.live());
            }
            <function<*mut vector<u8, allocator<u8>>>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if vector::<u8, allocator<u8>>::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return optional::<u8>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        optional::from_v_ref(*vector::<u8, allocator<u8>>::index_mut(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(&raw mut prng, 0, vector::<u8, allocator<u8>>::size(&raw const (*this).seeds)),
        ))
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<Derived: Copy> DomainBase<Derived, u32, u32, vector<u32, allocator<u32>>, vector<u32, allocator<u32>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_3(this: *mut Self, mut prng: BitGenRef) -> optional<u32>
    where
        Derived: aggregate_of_impl::ValidateCorpusValue<u32, (), (), (), (), ()>,
    {
        if !eq::<function<*mut vector<u32, allocator<u32>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<u32, allocator<u32>>);
                invoke_fn::<vector<u32, allocator<u32>>>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_vector_2(this, t.live());
            }
            <function<*mut vector<u32, allocator<u32>>>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if vector::<u32, allocator<u32>>::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return optional::<u32>::from_nullopt_t_u32(NULLOPT);
        }
        optional::from_v_ref(*vector::<u32, allocator<u32>>::index_mut(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(&raw mut prng, 0, vector::<u32, allocator<u32>>::size(&raw const (*this).seeds)),
        ))
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<ValueType: Copy, T: Copy>
    DomainBase<ElementOfImpl<ValueType, T>, ValueType, ElementOfImplCorpusType, vector<usize, allocator<usize>>, T>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_3(this: *mut Self, mut prng: BitGenRef) -> optional<usize>
    where
        T: rt::Destroy,
        Self: WithSeedsI8<T, ElementOfImpl<ValueType, T>>,
        __policy_func<unsafe fn(*mut T, *const __policy_storage)>: Assign,
    {
        if !eq::<function<*mut T>>(&raw const (*this).seed_provider, std::ptr::null_mut::<rt::c_void>()) {
            {
                rt::temp!(t, T);
                invoke_fn::<T>(t.p(), &raw mut (*this).seed_provider);
                <Self as WithSeedsI8<T, ElementOfImpl<ValueType, T>>>::with_seeds(this, t.live());
            }
            <function<*mut T>>::assign_mutrtcvoid(&raw mut (*this).seed_provider, std::ptr::null_mut::<rt::c_void>());
        }
        if vector::<usize, allocator<usize>>::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        optional::from_v_ref(*vector::<usize, allocator<usize>>::index_mut(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(
                &raw mut prng,
                0,
                vector::<usize, allocator<usize>>::size(&raw const (*this).seeds),
            ),
        ))
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<Derived: Copy, CorpusType: Copy>
    DomainBase<
        Derived,
        vector<u8, allocator<u8>>,
        CorpusType,
        vector<CorpusType, allocator<CorpusType>>,
        VectorU8Vector,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn report_bad_seed_and_exit_u8(seed: *const vector<u8, allocator<u8>>, status: *const Status) {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, string);
            f_print_f::<524292, string>(
                *stderr.p(),
                &FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".as_ptr()),
                {
                    Status::to_string(t.p(), status, status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        autodetect_type_printer_5().print_user_value_u8(
            seed,
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        f_print_f_io_file(*stderr.p(), &FormatSpecTemplate0::new(c"}\n".as_ptr()));
        exit(1)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<Derived: Copy, CorpusType: Copy>
    DomainBase<
        Derived,
        string,
        CorpusType,
        vector<CorpusType, allocator<CorpusType>>,
        vector<string, allocator<string>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn report_bad_seed_and_exit_string(seed: *const string, status: *const Status) {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, string);
            f_print_f::<524292, string>(
                *stderr.p(),
                &FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".as_ptr()),
                {
                    Status::to_string(t.p(), status, status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        autodetect_type_printer_5().print_user_value_string(
            seed,
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        f_print_f_io_file(*stderr.p(), &FormatSpecTemplate0::new(c"}\n".as_ptr()));
        exit(1)
    }
}

pub trait New<D>: Sized {
    unsafe fn new(domain: *const D) -> Self;
}

pub trait Construct<D>: Sized {
    unsafe fn construct(this: *mut Self, domain: *const D);
}

pub trait GetValueElementOfImplCorpusType<T, T_2>: Sized {
    unsafe fn get_value(this: *const Self, value: T) -> T_2;
}

#[cfg(feature = "unittests")]
pub trait GetRandomCorpusValue<T>: Sized {
    unsafe fn get_random_corpus_value(this: *mut Self, prng: BitGenRef) -> T;
}

pub trait GetValue<T, U>: Sized {
    unsafe fn get_value(ret: *mut T, this: *const Self, value: *const U);
}

#[cfg(feature = "unittests")]
pub trait GetRandomCorpusValue_2<CorpusType, T, U, const N: bool, const M: usize>: Sized {
    unsafe fn get_random_corpus_value(ret: *mut CorpusType, this: *mut Self, prng: BitGenRef);
}

pub trait GetValueElementOfImplCorpusType_2<T>: Sized {
    unsafe fn get_value(ret: *mut T, this: *const Self, value: ElementOfImplCorpusType);
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBaseBoolArbitraryImpl as InitWithTraversalCtx<bool, StatusOrData_2<bool>, InitTraversalContext<ArbitraryImplBool>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<bool, StatusOrData_2<bool>>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<ArbitraryImplBool>) = Self::init_with_traversal_ctx_3);

#[cfg(feature = "unittests")]
impl<T: Copy> InitWithTraversalCtx<i8, StatusOrData_2<i8>, InitTraversalContext<T>, ()>
    for DomainBase<T, i8, i8, vector<i8, allocator<i8>>, vector<i8, allocator<i8>>>
where
    T: aggregate_of_impl::Init<i8>,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<i8, StatusOrData_2<i8>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<T>,
    ) {
        DomainBase::<T, i8, i8, vector<i8, allocator<i8>>, vector<i8, allocator<i8>>>::init_with_traversal_ctx_3(
            ret, this, prng, ctx,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> InitWithTraversalCtx<u8, StatusOrData_2<u8>, InitTraversalContext<T>, ()>
    for DomainBase<T, u8, u8, vector<u8, allocator<u8>>, vector<u8, allocator<u8>>>
where
    T: aggregate_of_impl::Init<u8>,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<u8, StatusOrData_2<u8>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<T>,
    ) {
        DomainBase::<T, u8, u8, vector<u8, allocator<u8>>, vector<u8, allocator<u8>>>::init_with_traversal_ctx_3(
            ret, this, prng, ctx,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBase<MapImplBool, Value, TupleBool> as InitWithTraversalCtx<TupleBool, StatusOrData_2<TupleBool>, InitTraversalContext<MapImplBool>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<TupleBool, StatusOrData_2<TupleBool>>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<MapImplBool>) = <DomainBase<MapImplBool, Value, TupleBool>>::init_with_traversal_ctx_3);

#[cfg(feature = "unittests")]
impl<T: Copy>
    InitWithTraversalCtx<
        TupleI8,
        StatusOrData_2<TupleI8>,
        InitTraversalContext<
            MapImpl<
                ArbitraryBytesClosure<T>,
                InRangeImpl<i8>,
                T,
                TupleI8,
                TupleInRangeImpl<InRangeImpl<i8>>,
                vector<T, allocator<T>>,
            >,
        >,
        (),
    >
    for DomainBase<
        MapImpl<
            ArbitraryBytesClosure<T>,
            InRangeImpl<i8>,
            T,
            TupleI8,
            TupleInRangeImpl<InRangeImpl<i8>>,
            vector<T, allocator<T>>,
        >,
        T,
        TupleI8,
        vector<TupleI8, allocator<TupleI8>>,
        vector<T, allocator<T>>,
    >
where
    vector<T, allocator<T>>: rt::Destroy,
    Self: ReportBadSeedAndExit<T>,
    MapImpl<
        ArbitraryBytesClosure<T>,
        InRangeImpl<i8>,
        T,
        TupleI8,
        TupleInRangeImpl<InRangeImpl<i8>>,
        vector<T, allocator<T>>,
    >: aggregate_of_impl::ValidateCorpusValue<TupleI8, (), (), (), (), ()>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<TupleI8, StatusOrData_2<TupleI8>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<
            MapImpl<
                ArbitraryBytesClosure<T>,
                InRangeImpl<i8>,
                T,
                TupleI8,
                TupleInRangeImpl<InRangeImpl<i8>>,
                vector<T, allocator<T>>,
            >,
        >,
    ) {
        DomainBase::<
            MapImpl<
                ArbitraryBytesClosure<T>,
                InRangeImpl<i8>,
                T,
                TupleI8,
                TupleInRangeImpl<InRangeImpl<i8>>,
                vector<T, allocator<T>>,
            >,
            T,
            TupleI8,
            vector<TupleI8, allocator<TupleI8>>,
            vector<T, allocator<T>>,
        >::init_with_traversal_ctx_3(ret, this, prng, ctx)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBaseF64 as InitWithTraversalCtx<f64, StatusOrData<f64>, InitTraversalContext<ArbitraryImplF64>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<f64>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<ArbitraryImplF64>) = Self::init_with_traversal_ctx::<InitTraversalContext<ArbitraryImplF64>>);

#[cfg(feature = "unittests")]
impl<T: Copy> InitWithTraversalCtx<i32, StatusOrData<i32>, InitTraversalContext<T>, ()>
    for DomainBase<T, i32, i32, vector<i32, allocator<i32>>, vector<i32, allocator<i32>>>
where
    T: aggregate_of_impl::Init<i32>,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<i32>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<T>,
    ) {
        DomainBase::<T, i32, i32, vector<i32, allocator<i32>>, vector<i32, allocator<i32>>>::init_with_traversal_ctx::<
            InitTraversalContext<T>,
        >(ret, this, prng, ctx)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> InitWithTraversalCtx<u32, StatusOrData<u32>, InitTraversalContext<T>, ()>
    for DomainBase<T, u32, u32, vector<u32, allocator<u32>>, vector<u32, allocator<u32>>>
where
    T: aggregate_of_impl::Init<u32>,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<u32>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<T>,
    ) {
        DomainBase::<T, u32, u32, vector<u32, allocator<u32>>, vector<u32, allocator<u32>>>::init_with_traversal_ctx::<
            InitTraversalContext<T>,
        >(ret, this, prng, ctx)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBaseU16ArbitraryImpl as InitWithTraversalCtx<u16, StatusOrData<u16>, InitTraversalContext<ArbitraryImpl<u16>>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<u16>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<ArbitraryImpl<u16>>) = Self::init_with_traversal_ctx::<InitTraversalContext<ArbitraryImpl<u16>>>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy> InitWithTraversalCtx<ElementOfImplCorpusType, StatusOrData<usize>, T, ()>
    for DomainBase<U, V, ElementOfImplCorpusType, vector<usize, allocator<usize>>, W>
where
    U: aggregate_of_impl::Init<ElementOfImplCorpusType>,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(ret: *mut StatusOr<usize>, this: *mut Self, prng: BitGenRef, ctx: *mut T) {
        DomainBase::<U, V, ElementOfImplCorpusType, vector<usize, allocator<usize>>, W>::init_with_traversal_ctx::<T>(
            ret, this, prng, ctx,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBase<MapImplF64, Value, TupleF64> as InitWithTraversalCtx<TupleF64, StatusOrData<TupleF64>, InitTraversalContext<MapImplF64>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<TupleF64>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<MapImplF64>) = <DomainBase<MapImplF64, Value, TupleF64>>::init_with_traversal_ctx::<InitTraversalContext<MapImplF64>>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    InitWithTraversalCtx<
        crate::lib::tuple::TupleVariant<variant_2<__traits_2<T, U>, V>>,
        StatusOrData<crate::lib::tuple::TupleVariant<variant_2<__traits_2<T, U>, V>>>,
        InitTraversalContext<
            MapImpl<
                W,
                X,
                Y,
                crate::lib::tuple::TupleVariant<variant_2<__traits_2<T, U>, V>>,
                TupleOneOfImpl<X>,
                vector<Y, allocator<Y>>,
            >,
        >,
        (),
    >
    for DomainBase<
        MapImpl<
            W,
            X,
            Y,
            crate::lib::tuple::TupleVariant<variant_2<__traits_2<T, U>, V>>,
            TupleOneOfImpl<X>,
            vector<Y, allocator<Y>>,
        >,
        Y,
        crate::lib::tuple::TupleVariant<variant_2<__traits_2<T, U>, V>>,
        vector<
            crate::lib::tuple::TupleVariant<variant_2<__traits_2<T, U>, V>>,
            allocator<crate::lib::tuple::TupleVariant<variant_2<__traits_2<T, U>, V>>>,
        >,
        vector<Y, allocator<Y>>,
    >
where
    MapImpl<
        W,
        X,
        Y,
        crate::lib::tuple::TupleVariant<variant_2<__traits_2<T, U>, V>>,
        TupleOneOfImpl<X>,
        vector<Y, allocator<Y>>,
    >: aggregate_of_impl::Init<crate::lib::tuple::TupleVariant<variant_2<__traits_2<T, U>, V>>>,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<crate::lib::tuple::TupleVariant<variant_2<__traits_2<T, U>, V>>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<
            MapImpl<
                W,
                X,
                Y,
                crate::lib::tuple::TupleVariant<variant_2<__traits_2<T, U>, V>>,
                TupleOneOfImpl<X>,
                vector<Y, allocator<Y>>,
            >,
        >,
    ) {
        DomainBase::<
            MapImpl<
                W,
                X,
                Y,
                crate::lib::tuple::TupleVariant<variant_2<__traits_2<T, U>, V>>,
                TupleOneOfImpl<X>,
                vector<Y, allocator<Y>>,
            >,
            Y,
            crate::lib::tuple::TupleVariant<variant_2<__traits_2<T, U>, V>>,
            vector<
                crate::lib::tuple::TupleVariant<variant_2<__traits_2<T, U>, V>>,
                allocator<crate::lib::tuple::TupleVariant<variant_2<__traits_2<T, U>, V>>>,
            >,
            vector<Y, allocator<Y>>,
        >::init_with_traversal_ctx::<
            InitTraversalContext<
                MapImpl<
                    W,
                    X,
                    Y,
                    crate::lib::tuple::TupleVariant<variant_2<__traits_2<T, U>, V>>,
                    TupleOneOfImpl<X>,
                    vector<Y, allocator<Y>>,
                >,
            >,
        >(ret, this, prng, ctx)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBaseArbitraryBinopStructureClosure as InitWithTraversalCtx<tuple_1_3, StatusOrData<tuple_1_3>, InitTraversalContext<MapImplI32>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<tuple_1_3>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<MapImplI32>) = Self::init_with_traversal_ctx::<InitTraversalContext<MapImplI32>>);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<MapImplNumType, ValType, TupleTuple<tuple_1_4>> as InitWithTraversalCtx<TupleTuple<tuple_1_4>, StatusOrData<TupleTuple<tuple_1_4>>, InitTraversalContext<MapImplNumType>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<TupleTuple<tuple_1_4>>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<MapImplNumType>) = <DomainBase<MapImplNumType, ValType, TupleTuple<tuple_1_4>>>::init_with_traversal_ctx::<InitTraversalContext<MapImplNumType>>);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseConstructorOfClosure as InitWithTraversalCtx<tuple<i32, i32, tuple_1_3>, StatusOrData<tuple<i32, i32, tuple_1_3>>, InitTraversalContext<MapImplI32InRangeImpl>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<tuple<i32, i32, tuple_1_3>>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<MapImplI32InRangeImpl>) = Self::init_with_traversal_ctx::<InitTraversalContext<MapImplI32InRangeImpl>>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    InitWithTraversalCtx<
        variant_2<__traits_2<T, U>, V>,
        StatusOrData<variant_2<__traits_2<T, U>, V>>,
        InitTraversalContext<W>,
        (),
    > for DomainBase<W, X, variant_2<__traits_2<T, U>, V>>
where
    W: aggregate_of_impl::Init<variant_2<__traits_2<T, U>, V>>,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<variant_2<__traits_2<T, U>, V>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<W>,
    ) {
        <DomainBase<W, X, variant_2<__traits_2<T, U>, V>>>::init_with_traversal_ctx::<InitTraversalContext<W>>(
            ret, this, prng, ctx,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBase<ReversibleMapImplArbitraryFloat32Closure, Float32, tuple_1_5> as InitWithTraversalCtx<tuple_1_5, StatusOrData<tuple_1_5>, InitTraversalContext<ReversibleMapImplArbitraryFloat32Closure>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<tuple_1_5>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<ReversibleMapImplArbitraryFloat32Closure>) = <DomainBase<ReversibleMapImplArbitraryFloat32Closure, Float32, tuple_1_5>>::init_with_traversal_ctx::<InitTraversalContext<ReversibleMapImplArbitraryFloat32Closure>>);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseArbitrarySimdClosure as InitWithTraversalCtx<TupleArray<array<i32, 4>>, StatusOrData<TupleArray<array<i32, 4>>>, InitTraversalContext<ReversibleMapImplArbitrarySimdClosure>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<TupleArray<array<i32, 4>>>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<ReversibleMapImplArbitrarySimdClosure>) = Self::init_with_traversal_ctx::<InitTraversalContext<ReversibleMapImplArbitrarySimdClosure>>);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseStringMap as InitWithTraversalCtx<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>, StatusOrData<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>, InitTraversalContext<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>) = Self::init_with_traversal_ctx_2::<()>);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseI32SetAssociativeContainerOfImpl as InitWithTraversalCtx<list<i32, allocator<i32>>, StatusOrData<list<i32, allocator<i32>>>, InitTraversalContextI32, ()>: init_with_traversal_ctx(ret: *mut StatusOr<list<i32, allocator<i32>>>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContextI32) = Self::init_with_traversal_ctx_2::<()>);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<MapImplBoolArbitraryImpl, SubType, TupleElementOfImplCorpusTypeVariantList> as InitWithTraversalCtx<TupleElementOfImplCorpusTypeVariantList, StatusOrData<TupleElementOfImplCorpusTypeVariantList>, InitTraversalContext<MapImplBoolArbitraryImpl>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<TupleElementOfImplCorpusTypeVariantList>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<MapImplBoolArbitraryImpl>) = <DomainBase<MapImplBoolArbitraryImpl, SubType, TupleElementOfImplCorpusTypeVariantList>>::init_with_traversal_ctx_2::<()>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    InitWithTraversalCtx<
        TupleList<list<T, allocator<T>>>,
        StatusOrData<TupleList<list<T, allocator<T>>>>,
        InitTraversalContext<
            MapImpl<Option<unsafe fn(*mut Value, *const U)>, V, Value, TupleList<list<T, allocator<T>>>, W>,
        >,
        X,
    >
    for DomainBase<
        MapImpl<Option<unsafe fn(*mut Value, *const U)>, V, Value, TupleList<list<T, allocator<T>>>, W>,
        Value,
        TupleList<list<T, allocator<T>>>,
    >
where
    TupleList<list<T, allocator<T>>>: rt::Destroy,
    __split_buffer<TupleList<list<T, allocator<T>>>>: rt::Destroy,
    optional_2<
        TupleList<list<T, allocator<T>>>,
        __optional_move_base<
            TupleList<list<T, allocator<T>>>,
            __optional_destruct_base<TupleList<list<T, allocator<T>>>>,
        >,
    >: rt::Destroy,
    list<T, allocator<T>>: ConstructMove<*const list<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), ()>,
    *mut W: GetOperation<*mut V, V>,
    MapImplInitClosure<Option<unsafe fn(*mut Value, *const U)>, V>:
        CallWithAs<TupleList<list<T, allocator<T>>>, *mut V, V>,
    X: aggregate_of_impl::ValidateCorpusValue<T, (), (), (), (), ()>,
    *const W: GetI32Array<V>,
    __list_imp<T, allocator<T>>: DeleteNode<T>,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<TupleList<list<T, allocator<T>>>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<
            MapImpl<Option<unsafe fn(*mut Value, *const U)>, V, Value, TupleList<list<T, allocator<T>>>, W>,
        >,
    ) {
        <DomainBase<
            MapImpl<Option<unsafe fn(*mut Value, *const U)>, V, Value, TupleList<list<T, allocator<T>>>, W>,
            Value,
            TupleList<list<T, allocator<T>>>,
        >>::init_with_traversal_ctx_2::<X>(ret, this, prng, ctx)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy>
    InitWithTraversalCtx<
        variant<T, __copy_constructor<T, U>>,
        StatusOrData<variant<T, __copy_constructor<T, U>>>,
        InitTraversalContext<V>,
        (),
    > for DomainBase<V, W, variant<T, __copy_constructor<T, U>>>
where
    variant<T, __copy_constructor<T, U>>: rt::Destroy,
    V: container_of_impl::Init<variant<T, __copy_constructor<T, U>>, (), ()>,
    U: crate::lib::variant::New,
    VisitationBase: VisitAlt<T, U, DestroyClosure<T>, *mut __dtor<T, U>>
        + VisitAltAt<T, U, GenericConstructClosure<T, __move_constructor<T, U>, U>>,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<variant<T, __copy_constructor<T, U>>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<V>,
    ) {
        <DomainBase<V, W, variant<T, __copy_constructor<T, U>>>>::init_with_traversal_ctx_2::<()>(ret, this, prng, ctx)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBaseFunctionTypeVariant as InitWithTraversalCtx<VariantElementOfImplCorpusType, StatusOrData<VariantElementOfImplCorpusType>, InitTraversalContext<VariantOfImplFunctionType>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<VariantElementOfImplCorpusType>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<VariantOfImplFunctionType>) = Self::init_with_traversal_ctx_2::<()>);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<InGrammarImpl, string, ASTNode> as InitWithTraversalCtx<ASTNode, StatusOrData<ASTNode>, InitTraversalContext<InGrammarImpl>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<ASTNode>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<InGrammarImpl>) = <DomainBase<InGrammarImpl, string, ASTNode>>::init_with_traversal_ctx_2::<()>);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseInRegexpImpl as InitWithTraversalCtx<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, StatusOrData<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>, InitTraversalContext<InRegexpImpl>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<InRegexpImpl>) = Self::init_with_traversal_ctx_5);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<MapImplStringBasicString, Value, TupleStringBasicStringI8> as InitWithTraversalCtx<TupleStringBasicStringI8, StatusOrData<TupleStringBasicStringI8>, InitTraversalContext<MapImplStringBasicString>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<TupleStringBasicStringI8>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<MapImplStringBasicString>) = <DomainBase<MapImplStringBasicString, Value, TupleStringBasicStringI8>>::init_with_traversal_ctx_5);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<MapImplValue, string, TupleCopyableAny> as InitWithTraversalCtx<TupleCopyableAny, StatusOrData<TupleCopyableAny>, InitTraversalContext<MapImplValue>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<TupleCopyableAny>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<MapImplValue>) = <DomainBase<MapImplValue, string, TupleCopyableAny>>::init_with_traversal_ctx_5);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseExtMulPairwiseTreeClosure as InitWithTraversalCtx<tuple_13<ElementOfImplCorpusType, u8, bool>, StatusOrData<tuple_13<ElementOfImplCorpusType, u8, bool>>, InitTraversalContext<MapImplWasmOpcode>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<tuple_13<ElementOfImplCorpusType, u8, bool>>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<MapImplWasmOpcode>) = Self::init_with_traversal_ctx_4);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<MapImplSharedFlag, RefType, crate::lib::tuple::TupleElementOfImplCorpusTypeVariant> as InitWithTraversalCtx<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant, StatusOrData<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>, InitTraversalContext<MapImplSharedFlag>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<MapImplSharedFlag>) = <DomainBase<MapImplSharedFlag, RefType, crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>>::init_with_traversal_ctx_4);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<MapImplNumTypeVariant, ValType, TupleElementOfImplCorpusTypeVariant> as InitWithTraversalCtx<TupleElementOfImplCorpusTypeVariant, StatusOrData<TupleElementOfImplCorpusTypeVariant>, InitTraversalContext<MapImplNumTypeVariant>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<TupleElementOfImplCorpusTypeVariant>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<MapImplNumTypeVariant>) = <DomainBase<MapImplNumTypeVariant, ValType, TupleElementOfImplCorpusTypeVariant>>::init_with_traversal_ctx_4);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseFuzzExtMulPairwiseTree as InitWithTraversalCtx<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>, StatusOrData<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>, InitTraversalContext<OneOfImplExtMulPairwiseTreeClosure>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<OneOfImplExtMulPairwiseTreeClosure>) = Self::init_with_traversal_ctx_4);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    InitWithTraversalCtx<
        variant_3<8, __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>,
        StatusOrData<variant_3<8, __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>>,
        InitTraversalContext<W>,
        (),
    > for DomainBase<W, X, variant_3<8, __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>>
where
    W: aggregate_of_impl::Init<
            variant_3<8, __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>,
        >,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<
            variant_3<8, __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>,
        >,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<W>,
    ) {
        <DomainBase<W, X, variant_3<8, __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>>>::init_with_traversal_ctx_4(ret, this, prng, ctx)
    }
}

#[cfg(feature = "unittests")]
pub trait ToCorpus<T>: Sized {
    unsafe fn to_corpus(this: *const IRObject) -> optional<T>;
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBaseBoolArbitraryImpl as ParseCorpus<bool>: parse_corpus(this: *const Self, obj: *const IRObject) -> optional<bool> = Self::parse_corpus);

#[cfg(feature = "unittests")]
impl<T: Copy> ParseCorpus<T> for DomainBase<ArbitraryImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>
where
    IRObject: ToCorpus<T>,
{
    #[inline(always)]
    unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> optional<T> {
        DomainBase::<ArbitraryImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::parse_corpus(this, obj)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBaseF64 as ParseCorpus<f64>: parse_corpus(this: *const Self, obj: *const IRObject) -> optional<f64> = Self::parse_corpus);

#[cfg(feature = "unittests")]
impl<T: Copy> ParseCorpus<T> for DomainBase<InRangeImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>
where
    IRObject: ToCorpus<T>,
{
    #[inline(always)]
    unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> optional<T> {
        DomainBase::<InRangeImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::parse_corpus(this, obj)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBaseFlag as ParseCorpus<Flag>: parse_corpus(this: *const Self, obj: *const IRObject) -> optional<i32> = Self::parse_corpus_flag);

pub trait FromValueWithValueI32<T, const N: usize>: Sized {
    unsafe fn from_value(this: *const Self, value: array<T, N>) -> optional<array<T, N>>;
}

pub trait FromValueWithValueI32Tuple<T, U>: Sized {
    unsafe fn from_value(
        this: *const Self,
        value: T,
    ) -> optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>;
}

pub trait FromValueWithValueWasmOpcode<T, T_2>: Sized {
    unsafe fn from_value(
        ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        this: *const Self,
        value: *const T_2,
    );
}

pub trait ValidateCorpusValue<T>: Sized {
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const T);
}

pub trait ValidateCorpusValueElementOfImplCorpusType<T>: Sized {
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const T);
}

pub trait FromValueWithValue<T>: Sized {
    unsafe fn from_value(
        ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        this: *const Self,
        value: *const T,
    );
}

pub trait ReportBadSeedAndExit<ValueType>: Sized {
    unsafe fn report_bad_seed_and_exit(seed: *const ValueType, status: *const Status);
}

pub trait FromValue<T>: Sized {
    unsafe fn from_value(this: *const Self, v: T) -> optional<usize>;
}

#[cfg(feature = "unittests")]
pub trait FromValueI32<T, U, V, W>: Sized {
    unsafe fn from_value(this: *const Self, v: *const T) -> optional<variant_2<__traits_2<U, V>, W>>;
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: usize, Derived: Copy> WithSeedsI32<vector<array<T, N>, allocator<array<T, N>>>, Derived>
    for DomainBase<
        Derived,
        array<T, N>,
        array<T, N>,
        vector<array<T, N>, allocator<array<T, N>>>,
        vector<array<T, N>, allocator<array<T, N>>>,
    >
where
    __split_buffer<array<T, N>>: rt::Destroy,
    Derived: FromValueWithValueI32<T, N> + aggregate_of_impl::ValidateCorpusValue<array<T, N>, (), (), (), (), ()>,
    AutodetectAggregatePrinter: PrintUserValue<array<T, N>>,
{
    #[inline(always)]
    unsafe fn with_seeds(this: *mut Self, seeds: *const vector<array<T, N>, allocator<array<T, N>>>) -> *mut Derived {
        DomainBase::<
            Derived,
            array<T, N>,
            array<T, N>,
            vector<array<T, N>, allocator<array<T, N>>>,
            vector<array<T, N>, allocator<array<T, N>>>,
        >::with_seeds_array(this, seeds)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    WithSeeds<T, AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, U, Domain<V>, W, X>, (), ()>
    for DomainBase<AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, U, Domain<V>, W, X>, T, W>
where
    __split_buffer<W>: rt::Destroy,
    optional_2<W, __optional_move_base<W, __optional_destruct_base<W>>>: rt::Destroy,
    W: NewWithZone<*mut W, (), false, (), (), false> + v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    AggregateOfImplFromValueClosure<T, AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, U, Domain<V>, W, X>>:
        CallWithIs<optional_2<W, __optional_move_base<W, __optional_destruct_base<W>>>, (), (), (), (), (), ()>,
    Self: ReportBadSeedAndExit<T>,
    AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, U, Domain<V>, W, X>:
        aggregate_of_impl::ValidateCorpusValue<W, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const vector<T, allocator<T>>,
    ) -> *mut AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, U, Domain<V>, W, X> {
        <DomainBase<AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, U, Domain<V>, W, X>, T, W>>::with_seeds_vector::<(), ()>(this, seeds)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBase<AggregateOfImplFn, TupleStringBasicStringI8, TupleTuple<TupleCopyableAny>> as WithSeeds<TupleStringBasicStringI8, AggregateOfImplFn, (), ()>: with_seeds(this: *mut Self, seeds: *const vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>) -> *mut AggregateOfImplFn = <DomainBase<AggregateOfImplFn, TupleStringBasicStringI8, TupleTuple<TupleCopyableAny>>>::with_seeds_vector::<(), ()>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> WithSeeds<T, FilterImpl<T>, U, V> for DomainBase<FilterImpl<T>, T, CopyableAny>
where
    Self: ReportBadSeedAndExit<T>,
    FilterImpl<T>: aggregate_of_impl::ValidateCorpusValue<CopyableAny, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn with_seeds(this: *mut Self, seeds: *const vector<T, allocator<T>>) -> *mut FilterImpl<T> {
        <DomainBase<FilterImpl<T>, T, CopyableAny>>::with_seeds_vector::<U, V>(this, seeds)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBase<MapImplValue, string, TupleCopyableAny> as WithSeeds<string, MapImplValue, (), ()>: with_seeds(this: *mut Self, seeds: *const vector<string, allocator<string>>) -> *mut MapImplValue = <DomainBase<MapImplValue, string, TupleCopyableAny>>::with_seeds_vector::<(), ()>);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseSimd128Simd128 as WithSeeds<array<Simd128, 3>, AggregateOfImplSimd128DomainSimd128, (), ()>: with_seeds(this: *mut Self, seeds: *const VectorSimd128_3) -> *mut AggregateOfImplSimd128DomainSimd128 = Self::with_seeds_simd128);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseSimd128Simd128Domain as WithSeeds<array<Simd128, 4>, AggregateOfImplSimd128DomainSimd128Domain, (), ()>: with_seeds(this: *mut Self, seeds: *const VectorSimd128_4) -> *mut AggregateOfImplSimd128DomainSimd128Domain = Self::with_seeds_simd128_domain);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseI32TupleI32 as WithSeeds<TupleI32I32U8Allocator, AggregateOfImplU8SequenceContainerOfImplBool, (), ()>: with_seeds(this: *mut Self, seeds: *const vector<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>) -> *mut AggregateOfImplU8SequenceContainerOfImplBool = Self::with_seeds::<()>);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseI32TupleU8 as WithSeeds<TupleI32I32U8, AggregateOfImplU8SequenceContainerOfImplI32, (), ()>: with_seeds(this: *mut Self, seeds: *const vector<TupleI32I32U8, allocator<TupleI32I32U8>>) -> *mut AggregateOfImplU8SequenceContainerOfImplI32 = Self::with_seeds::<()>);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseStringTupleString as WithSeeds<TupleStringBasicStringString, AggregateOfImplStringStringSequenceContainerOfImpl, (), ()>: with_seeds(this: *mut Self, seeds: *const vector<TupleStringBasicStringString, allocator<TupleStringBasicStringString>>) -> *mut AggregateOfImplStringStringSequenceContainerOfImpl = Self::with_seeds::<i8>);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseStringTupleVoid as WithSeeds<TupleStringBasicStringI8, AggregateOfImplStringStringBasicString, (), ()>: with_seeds(this: *mut Self, seeds: *const vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>) -> *mut AggregateOfImplStringStringBasicString = Self::with_seeds::<()>);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseI32VectorTuple as WithSeeds<TupleI32VectorI32, AggregateOfImplI32Vector, (), ()>: with_seeds(this: *mut Self, seeds: *const vector<TupleI32VectorI32, allocator<TupleI32VectorI32>>) -> *mut AggregateOfImplI32Vector = Self::with_seeds::<()>);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<MapImplStringBasicString, Value, TupleStringBasicStringI8> as WithSeeds<Value, MapImplStringBasicString, (), ()>: with_seeds(this: *mut Self, seeds: *const vector<Value, allocator<Value>>) -> *mut MapImplStringBasicString = <DomainBase<MapImplStringBasicString, Value, TupleStringBasicStringI8>>::with_seeds::<()>);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<AggregateOfImplI32InRangeImplSimd128, TupleSimd128ArraySimd128, TupleCopyableAnyTupleCopyableAny> as WithSeeds<TupleSimd128ArraySimd128, AggregateOfImplI32InRangeImplSimd128, (), ()>: with_seeds(this: *mut Self, seeds: *const vector<TupleSimd128ArraySimd128, allocator<TupleSimd128ArraySimd128>>) -> *mut AggregateOfImplI32InRangeImplSimd128 = <DomainBase<AggregateOfImplI32InRangeImplSimd128, TupleSimd128ArraySimd128, TupleCopyableAnyTupleCopyableAny>>::with_seeds_bool_arbitrary_impl);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<AggregateOfImplI32InRangeImplWasmOpcode, TupleWasmOpcodeBoolSimd128, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny> as WithSeeds<TupleWasmOpcodeBoolSimd128, AggregateOfImplI32InRangeImplWasmOpcode, (), ()>: with_seeds(this: *mut Self, seeds: *const vector<TupleWasmOpcodeBoolSimd128, allocator<TupleWasmOpcodeBoolSimd128>>) -> *mut AggregateOfImplI32InRangeImplWasmOpcode = <DomainBase<AggregateOfImplI32InRangeImplWasmOpcode, TupleWasmOpcodeBoolSimd128, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>>::with_seeds_bool_arbitrary_impl);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseWasmOpcodeFloat32 as WithSeeds<tuple<WasmOpcode, Float32, Float32>, AggregateOfImplFloat32, (), ()>: with_seeds(this: *mut Self, seeds: *const VectorWasmOpcode) -> *mut AggregateOfImplFloat32 = Self::with_seeds_wasm_opcode);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseWasmOpcodeWasmOpcode as WithSeeds<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, AggregateOfImplSimd128DomainFuzzBinopOp, (), ()>: with_seeds(this: *mut Self, seeds: *const vector<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>) -> *mut AggregateOfImplSimd128DomainFuzzBinopOp = Self::with_seeds_fuzz_binop_op);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeWasmOpcodeSimd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny> as WithSeeds<TupleWasmOpcodeWasmOpcodeSimd128, AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, (), ()>: with_seeds(this: *mut Self, seeds: *const vector<TupleWasmOpcodeWasmOpcodeSimd128, allocator<TupleWasmOpcodeWasmOpcodeSimd128>>) -> *mut AggregateOfImplWasmOpcodeElementOfImplWasmOpcode = <DomainBase<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeWasmOpcodeSimd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>>::with_seeds_wasm_opcode_element_of_impl);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseBoolElementOfImpl as WithSeedsI8<VectorBool, ElementOfImpl<bool, VectorBool>>: with_seeds(this: *mut Self, seeds: *const VectorBool) -> *mut ElementOfImpl<bool, VectorBool> = Self::with_seeds);

#[cfg(feature = "unittests")]
impl<ValueType: Copy, Derived: Copy> WithSeedsI8<vector<ValueType, allocator<ValueType>>, Derived>
    for DomainBase<Derived, ValueType, ElementOfImplCorpusType>
where
    Derived: FromValue<ValueType> + aggregate_of_impl::ValidateCorpusValueElementOfImplCorpusType,
    Self: ReportBadSeedAndExit<ValueType>,
{
    #[inline(always)]
    unsafe fn with_seeds(this: *mut Self, seeds: *const vector<ValueType, allocator<ValueType>>) -> *mut Derived {
        <DomainBase<Derived, ValueType, ElementOfImplCorpusType>>::with_seeds_vector_3(this, seeds)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBaseInRegexpImpl as WithSeeds<string, InRegexpImpl, (), ()>: with_seeds(this: *mut Self, seeds: *const vector<string, allocator<string>>) -> *mut InRegexpImpl = Self::with_seeds_i8);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseArbitraryBinopStructureClosure as WithSeedsI32<VectorBool, MapImplI32>: with_seeds(this: *mut Self, seeds: *const VectorBool) -> *mut MapImplI32 = Self::with_seeds);

#[cfg(feature = "unittests")]
impl<ValueType: Copy, Derived: Copy, T: Copy, U: Copy, V: Copy>
    WithSeedsI32<vector<ValueType, allocator<ValueType>>, Derived>
    for DomainBase<Derived, ValueType, variant_2<__traits_2<T, U>, V>>
where
    __split_buffer<variant_2<__traits_2<T, U>, V>>: rt::Destroy,
    Derived: FromValueI32<ValueType, T, U, V>
        + aggregate_of_impl::ValidateCorpusValue<variant_2<__traits_2<T, U>, V>, (), (), (), (), ()>,
    Self: ReportBadSeedAndExit<ValueType>,
{
    #[inline(always)]
    unsafe fn with_seeds(this: *mut Self, seeds: *const vector<ValueType, allocator<ValueType>>) -> *mut Derived {
        <DomainBase<Derived, ValueType, variant_2<__traits_2<T, U>, V>>>::with_seeds_vector_3(this, seeds)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBaseArbitrarySimdClosure as WithSeedsI32<vector<Simd128, allocator<Simd128>>, ReversibleMapImplArbitrarySimdClosure>: with_seeds(this: *mut Self, seeds: *const vector<Simd128, allocator<Simd128>>) -> *mut ReversibleMapImplArbitrarySimdClosure = Self::with_seeds_no);

#[cfg(feature = "unittests")]
impl<ValueType: Copy, T: Copy, U: Copy>
    WithSeeds<
        ValueType,
        SequenceContainerOfImpl<
            ValueType,
            T,
            ValueType,
            ContainerDictionary<ValueType>,
            optional_2<
                DictionaryEntry<ValueType>,
                __optional_move_base<DictionaryEntry<ValueType>, __optional_destruct_base<DictionaryEntry<ValueType>>>,
            >,
        >,
        U,
        (),
    >
    for DomainBase<
        SequenceContainerOfImpl<
            ValueType,
            T,
            ValueType,
            ContainerDictionary<ValueType>,
            optional_2<
                DictionaryEntry<ValueType>,
                __optional_move_base<DictionaryEntry<ValueType>, __optional_destruct_base<DictionaryEntry<ValueType>>>,
            >,
        >,
        ValueType,
        ValueType,
        vector<ValueType, allocator<ValueType>>,
        vector<ValueType, allocator<ValueType>>,
    >
where
    __split_buffer<ValueType>: rt::Destroy,
    optional_2<ValueType, __optional_move_base<ValueType, __optional_destruct_base<ValueType>>>: rt::Destroy,
    ContainerOfImplBase<
        SequenceContainerOfImpl<
            ValueType,
            T,
            ValueType,
            ContainerDictionary<ValueType>,
            optional_2<
                DictionaryEntry<ValueType>,
                __optional_move_base<DictionaryEntry<ValueType>, __optional_destruct_base<DictionaryEntry<ValueType>>>,
            >,
        >,
        ValueType,
        T,
        ValueType,
        ContainerDictionary<ValueType>,
        optional_2<
            DictionaryEntry<ValueType>,
            __optional_move_base<DictionaryEntry<ValueType>, __optional_destruct_base<DictionaryEntry<ValueType>>>,
        >,
    >: FromValueWithValue<ValueType>,
    Self: ReportBadSeedAndExit<ValueType>,
    ValueType: Size
        + Begin<*const ValueType, __wrap_iter<*const U>>
        + End<*const ValueType, __wrap_iter<*const U>>
        + NewWithZone<*mut ValueType, (), false, (), (), false>,
    T: aggregate_of_impl::ValidateCorpusValue<U, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut SequenceContainerOfImpl<
        ValueType,
        T,
        ValueType,
        ContainerDictionary<ValueType>,
        optional_2<
            DictionaryEntry<ValueType>,
            __optional_move_base<DictionaryEntry<ValueType>, __optional_destruct_base<DictionaryEntry<ValueType>>>,
        >,
    > {
        DomainBase::<
            SequenceContainerOfImpl<
                ValueType,
                T,
                ValueType,
                ContainerDictionary<ValueType>,
                optional_2<
                    DictionaryEntry<ValueType>,
                    __optional_move_base<
                        DictionaryEntry<ValueType>,
                        __optional_destruct_base<DictionaryEntry<ValueType>>,
                    >,
                >,
            >,
            ValueType,
            ValueType,
            vector<ValueType, allocator<ValueType>>,
            vector<ValueType, allocator<ValueType>>,
        >::with_seeds_vector_11::<U>(this, seeds)
    }
}

#[cfg(feature = "unittests")]
pub trait Init<T>: Sized {
    unsafe fn init(ret: *mut T, this: *mut Self, prng: BitGenRef);
}

#[cfg(feature = "unittests")]
impl<U: Copy, ValueType: Copy, T: Copy, const N: bool> GetRandomCorpusValue_2<list<U, allocator<U>>, (), (), N, 0>
    for DomainBase<AssociativeContainerOfImpl<ValueType, T, U>, ValueType, list<U, allocator<U>>>
where
    optional_2<
        list<U, allocator<U>>,
        __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
    >: rt::Destroy,
    list<U, allocator<U>>:
        rt::Destroy + ConstructMove<*const list<U, allocator<U>>, 0, (), (), (), (), (), (), (), (), (), ()> + Erase<U>,
    Self: MaybeGetRandomSeed<U>,
    AssociativeContainerOfImpl<ValueType, T, U>: Grow<U> + MutateElementWithVal<U>,
{
    #[inline(always)]
    unsafe fn get_random_corpus_value(ret: *mut list<U, allocator<U>>, this: *mut Self, prng: BitGenRef) {
        <DomainBase<AssociativeContainerOfImpl<ValueType, T, U>, ValueType, list<U, allocator<U>>>>::get_random_corpus_value_bit_gen_ref_2::<N>(ret, this, prng)
    }
}

#[cfg(feature = "unittests")]
impl<CorpusType: Copy, ValueType: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const N: bool, const M: usize>
    GetRandomCorpusValue_2<CorpusType, W, X, N, M>
    for DomainBase<
        SequenceContainerOfImpl<ValueType, T, CorpusType, U, V>,
        ValueType,
        CorpusType,
        vector<CorpusType, allocator<CorpusType>>,
        vector<ValueType, allocator<ValueType>>,
    >
where
    CorpusType: rt::Destroy,
    SequenceContainerOfImplBase<ValueType, T, CorpusType, U, V>: Init<CorpusType>,
    ContainerOfImplBase<SequenceContainerOfImpl<ValueType, T, CorpusType, U, V>, ValueType, T, CorpusType, U, V>:
        MutateCopyableAny<CorpusType, W, X, N, M>,
{
    #[inline(always)]
    unsafe fn get_random_corpus_value(ret: *mut CorpusType, this: *mut Self, prng: BitGenRef) {
        DomainBase::<
            SequenceContainerOfImpl<ValueType, T, CorpusType, U, V>,
            ValueType,
            CorpusType,
            vector<CorpusType, allocator<CorpusType>>,
            vector<ValueType, allocator<ValueType>>,
        >::get_random_corpus_value_bit_gen_ref_2::<W, X, N, M>(ret, this, prng)
    }
}

pub trait WithSeedsI32<T, Derived>: Sized {
    unsafe fn with_seeds(this: *mut Self, seeds: *const T) -> *mut Derived;
}

pub trait WithSeeds<ValueType, Derived, T, U>: Sized {
    unsafe fn with_seeds(this: *mut Self, seeds: *const vector<ValueType, allocator<ValueType>>) -> *mut Derived;
}

pub trait WithSeedsI8<T, Derived>: Sized {
    unsafe fn with_seeds(this: *mut Self, seeds: *const T) -> *mut Derived;
}

pub trait NewWithVUCollationResult<_Tp, _Up>: Sized {
    unsafe fn new(__v: _Tp) -> Self;
}

#[cfg(not(feature = "libv8.so"))]
pub trait NewWithV<_Tp, _Up>: Sized {
    unsafe fn new(__v: _Up) -> Self;
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, const N: i32, V: Copy, W: Copy, X: Copy> aggregate_of_impl::MaybeGetRandomSeed<T, ()>
    for DomainBase<AggregateOfImpl<U, N, V, W, T, X>, U, T>
where
    __split_buffer<T>: rt::Destroy,
    optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>: rt::Destroy,
    vector<U, allocator<U>>: rt::Destroy,
    T: v8_maybe::Destroy<(), (), (), 0, 0, 0>
        + ConstructMove<*const T, 0, (), (), (), (), (), (), (), (), (), ()>
        + ConstructMove<*mut T, 0, (), (), (), (), (), (), (), (), (), ()>,
    AggregateOfImpl<U, N, V, W, T, X>: aggregate_of_impl::FromValue<T, U, (), (), (), (), ()>
        + aggregate_of_impl::ValidateCorpusValue<T, (), (), (), (), ()>,
    Self: ReportBadSeedAndExit<U>,
    __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: Assign,
{
    #[inline(always)]
    unsafe fn maybe_get_random_seed(
        ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        this: *mut Self,
        prng: BitGenRef,
    ) {
        <DomainBase<AggregateOfImpl<U, N, V, W, T, X>, U, T>>::maybe_get_random_seed_bit_gen_ref::<()>(ret, this, prng)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBaseModuleTuple as aggregate_of_impl::MaybeGetRandomSeed<TupleList<list<CopyableAny, allocator<CopyableAny>>>, ()>: maybe_get_random_seed(ret: *mut OptionalCopyableAnyListTuple, this: *mut Self, prng: BitGenRef) = Self::maybe_get_random_seed_bit_gen_ref::<()>);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseModule as aggregate_of_impl::MaybeGetRandomSeed<TupleList<list<VariantVariant, allocator<VariantVariant>>>, ()>: maybe_get_random_seed(ret: *mut OptionalVariantList, this: *mut Self, prng: BitGenRef) = Self::maybe_get_random_seed_bit_gen_ref::<()>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    aggregate_of_impl::MaybeGetRandomSeed<TupleList<list<T, allocator<T>>>, X>
    for DomainBase<
        MapImpl<Option<unsafe fn(*mut Value, *const U)>, V, Value, TupleList<list<T, allocator<T>>>, W>,
        Value,
        TupleList<list<T, allocator<T>>>,
    >
where
    __split_buffer<TupleList<list<T, allocator<T>>>>: rt::Destroy,
    optional_2<
        TupleList<list<T, allocator<T>>>,
        __optional_move_base<
            TupleList<list<T, allocator<T>>>,
            __optional_destruct_base<TupleList<list<T, allocator<T>>>>,
        >,
    >: rt::Destroy,
    list<T, allocator<T>>: ConstructMove<*const list<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), ()>,
    X: aggregate_of_impl::ValidateCorpusValue<T, (), (), (), (), ()>,
    *const W: GetI32Array<V>,
    __list_imp<T, allocator<T>>: DeleteNode<T>,
{
    #[inline(always)]
    unsafe fn maybe_get_random_seed(
        ret: *mut optional_2<
            TupleList<list<T, allocator<T>>>,
            __optional_move_base<
                TupleList<list<T, allocator<T>>>,
                __optional_destruct_base<TupleList<list<T, allocator<T>>>>,
            >,
        >,
        this: *mut Self,
        prng: BitGenRef,
    ) {
        <DomainBase<
            MapImpl<Option<unsafe fn(*mut Value, *const U)>, V, Value, TupleList<list<T, allocator<T>>>, W>,
            Value,
            TupleList<list<T, allocator<T>>>,
        >>::maybe_get_random_seed_bit_gen_ref::<X>(ret, this, prng)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy>
    aggregate_of_impl::MaybeGetRandomSeed<
        variant<__traits_4<T, U, V, W>, __copy_constructor<__traits_4<T, U, V, W>, X>>,
        (),
    >
    for DomainBase<
        OneOfImpl<Y, Z, T2, T2_2, T2_3, T, U, V, W, X>,
        T2_3,
        variant<__traits_4<T, U, V, W>, __copy_constructor<__traits_4<T, U, V, W>, X>>,
    >
where
    __split_buffer<variant<__traits_4<T, U, V, W>, __copy_constructor<__traits_4<T, U, V, W>, X>>>: rt::Destroy,
    optional_2<
        variant<__traits_4<T, U, V, W>, __copy_constructor<__traits_4<T, U, V, W>, X>>,
        __optional_move_base<
            variant<__traits_4<T, U, V, W>, __copy_constructor<__traits_4<T, U, V, W>, X>>,
            __optional_destruct_base<variant<__traits_4<T, U, V, W>, __copy_constructor<__traits_4<T, U, V, W>, X>>>,
        >,
    >: rt::Destroy,
    vector<T2_3, allocator<T2_3>>: rt::Destroy,
    VisitationBase: VisitAlt<
            __traits_4<T, U, V, W>,
            X,
            DestroyClosure<__traits_4<T, U, V, W>>,
            *mut __dtor<__traits_4<T, U, V, W>, X>,
        > + VisitAltAtCopyConstructor<
            __traits_4<T, U, V, W>,
            X,
            GenericConstructClosure<__traits_4<T, U, V, W>, *const __copy_constructor<__traits_4<T, U, V, W>, X>, X>,
        > + VisitAltAt<
            __traits_4<T, U, V, W>,
            X,
            GenericConstructClosure<__traits_4<T, U, V, W>, __move_constructor<__traits_4<T, U, V, W>, X>, X>,
        >,
    X: crate::lib::variant::Destroy + crate::lib::variant::New,
    Self: ReportBadSeedAndExit<T2_3>,
    __policy_func<unsafe fn(*mut vector<T2_3, allocator<T2_3>>, *const __policy_storage)>: Assign,
    OneOfImplFromValueClosure<
        OneOfImpl<Y, Z, T2, T2_2, T2_3, T, U, V, W, X>,
        T2_3,
        optional_2<
            variant<__traits_4<T, U, V, W>, __copy_constructor<__traits_4<T, U, V, W>, X>>,
            __optional_move_base<
                variant<__traits_4<T, U, V, W>, __copy_constructor<__traits_4<T, U, V, W>, X>>,
                __optional_destruct_base<
                    variant<__traits_4<T, U, V, W>, __copy_constructor<__traits_4<T, U, V, W>, X>>,
                >,
            >,
        >,
    >: Call + Call_2 + Call_3 + Call_4,
    SwitchClosure<
        4,
        OneOfImplValidateCorpusValueClosure<
            OneOfImpl<Y, Z, T2, T2_2, T2_3, T, U, V, W, X>,
            variant<__traits_4<T, U, V, W>, __copy_constructor<__traits_4<T, U, V, W>, X>>,
        >,
    >: CallWith3I<
        *const Option<
            unsafe fn(
                *mut Status,
                *mut OneOfImplValidateCorpusValueClosure<
                    OneOfImpl<Y, Z, T2, T2_2, T2_3, T, U, V, W, X>,
                    variant<__traits_4<T, U, V, W>, __copy_constructor<__traits_4<T, U, V, W>, X>>,
                >,
            ),
        >,
    >,
{
    #[inline(always)]
    unsafe fn maybe_get_random_seed(
        ret: *mut optional_2<
            variant<__traits_4<T, U, V, W>, __copy_constructor<__traits_4<T, U, V, W>, X>>,
            __optional_move_base<
                variant<__traits_4<T, U, V, W>, __copy_constructor<__traits_4<T, U, V, W>, X>>,
                __optional_destruct_base<
                    variant<__traits_4<T, U, V, W>, __copy_constructor<__traits_4<T, U, V, W>, X>>,
                >,
            >,
        >,
        this: *mut Self,
        prng: BitGenRef,
    ) {
        <DomainBase<
            OneOfImpl<Y, Z, T2, T2_2, T2_3, T, U, V, W, X>,
            T2_3,
            variant<__traits_4<T, U, V, W>, __copy_constructor<__traits_4<T, U, V, W>, X>>,
        >>::maybe_get_random_seed_bit_gen_ref::<()>(ret, this, prng)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBaseValueDomain as aggregate_of_impl::MaybeGetRandomSeed<variant<TraitsString, CopyConstructorStringTuple>, ()>: maybe_get_random_seed(ret: *mut optional_2<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>, this: *mut Self, prng: BitGenRef) = Self::maybe_get_random_seed_bit_gen_ref::<()>);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<OneOfImplRecursionGroup, RecursionGroup, VariantVariant> as aggregate_of_impl::MaybeGetRandomSeed<VariantVariant, ()>: maybe_get_random_seed(ret: *mut OptionalList, this: *mut Self, prng: BitGenRef) = <DomainBase<OneOfImplRecursionGroup, RecursionGroup, VariantVariant>>::maybe_get_random_seed_bit_gen_ref::<()>);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<InGrammarImpl, string, ASTNode> as aggregate_of_impl::MaybeGetRandomSeed<ASTNode, ()>: maybe_get_random_seed(ret: *mut OptionalASTNode, this: *mut Self, prng: BitGenRef) = <DomainBase<InGrammarImpl, string, ASTNode>>::maybe_get_random_seed_bit_gen_ref::<()>);

#[cfg(feature = "unittests")]
impl<T: Copy> MaybeGetRandomSeed_2<tuple<ASTNode, CopyableAny, CopyableAny>>
    for DomainBase<
        AggregateOfImpl3<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >,
        tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        tuple<ASTNode, CopyableAny, CopyableAny>,
    >
where
    vector<
        tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        allocator<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
    >: rt::Destroy,
    AggregateOfImpl3<
        tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        { RequireCustomCorpusType::No as i32 },
        InGrammarImpl,
        Domain<Flags<i32, i32, i32>>,
        Domain<vector<T, allocator<T>>>,
        ASTNode,
    >: aggregate_of_impl::ValidateCorpusValue<tuple<ASTNode, CopyableAny, CopyableAny>, (), (), (), (), ()>,
    __policy_func<
        unsafe fn(
            *mut vector<
                tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                allocator<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
            >,
            *const __policy_storage,
        ),
    >: Assign,
    AutodetectAggregatePrinter: PrintUserValue<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
{
    #[inline(always)]
    unsafe fn maybe_get_random_seed(ret: *mut OptionalASTNodeTuple, this: *mut Self, prng: BitGenRef) {
        <DomainBase<
            AggregateOfImpl3<
                tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                { RequireCustomCorpusType::No as i32 },
                InGrammarImpl,
                Domain<Flags<i32, i32, i32>>,
                Domain<vector<T, allocator<T>>>,
                ASTNode,
            >,
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            tuple<ASTNode, CopyableAny, CopyableAny>,
        >>::maybe_get_random_seed_bit_gen_ref_8(ret, this, prng)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBase<AggregateOfImplModuleGraphSpec, TupleModuleGraphSpec, TupleU8Tuple> as MaybeGetRandomSeed_2<TupleU8Tuple>: maybe_get_random_seed(ret: *mut OptionalU8TupleTuple, this: *mut Self, prng: BitGenRef) = <DomainBase<AggregateOfImplModuleGraphSpec, TupleModuleGraphSpec, TupleU8Tuple>>::maybe_get_random_seed_bit_gen_ref_8);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<AggregateOfImplU8InRangeImplSourceModuleSpec, SourceModuleSpec, TupleU8ListU8> as MaybeGetRandomSeed_2<TupleU8ListU8>: maybe_get_random_seed(ret: *mut OptionalU8TupleList_2, this: *mut Self, prng: BitGenRef) = <DomainBase<AggregateOfImplU8InRangeImplSourceModuleSpec, SourceModuleSpec, TupleU8ListU8>>::maybe_get_random_seed_bit_gen_ref_8);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<AggregateOfImplDriverActionSpec, ModuleGraphSpec, TupleU8ListTupleU8> as MaybeGetRandomSeed_2<TupleU8ListTupleU8>: maybe_get_random_seed(ret: *mut OptionalU8TupleList, this: *mut Self, prng: BitGenRef) = <DomainBase<AggregateOfImplDriverActionSpec, ModuleGraphSpec, TupleU8ListTupleU8>>::maybe_get_random_seed_module_graph_spec);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseStructType as aggregate_of_impl::MaybeGetRandomSeed<TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>, ()>: maybe_get_random_seed(ret: *mut OptionalTupleVariantVariant, this: *mut Self, prng: BitGenRef) = Self::maybe_get_random_seed_struct_type);

#[cfg(feature = "unittests")]
impl<Derived: Copy> arbitrary_impl::MaybeGetRandomSeed<i32>
    for DomainBase<Derived, i32, i32, vector<i32, allocator<i32>>, vector<i32, allocator<i32>>>
where
    Derived: aggregate_of_impl::ValidateCorpusValue<i32, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn maybe_get_random_seed(this: *mut Self, prng: BitGenRef) -> optional<i32> {
        DomainBase::<Derived, i32, i32, vector<i32, allocator<i32>>, vector<i32, allocator<i32>>>::maybe_get_random_seed_bit_gen_ref_3(this, prng)
    }
}

#[cfg(feature = "unittests")]
impl<Derived: Copy> arbitrary_impl::MaybeGetRandomSeed<u32>
    for DomainBase<Derived, u32, u32, vector<u32, allocator<u32>>, vector<u32, allocator<u32>>>
where
    Derived: aggregate_of_impl::ValidateCorpusValue<u32, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn maybe_get_random_seed(this: *mut Self, prng: BitGenRef) -> optional<u32> {
        DomainBase::<Derived, u32, u32, vector<u32, allocator<u32>>, vector<u32, allocator<u32>>>::maybe_get_random_seed_bit_gen_ref_3(this, prng)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBaseU16ArbitraryImpl as arbitrary_impl::MaybeGetRandomSeed<u16>: maybe_get_random_seed(this: *mut Self, prng: BitGenRef) -> optional<u16> = Self::maybe_get_random_seed_u16);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseStringMap as MaybeGetRandomSeed<TupleStringBasicStringCopyableAny>: maybe_get_random_seed(ret: *mut OptionalStringList, this: *mut Self, prng: BitGenRef) = Self::maybe_get_random_seed_bit_gen_ref_4::<AggregateOfImplStringValue>);

#[cfg(feature = "unittests")]
impl<T: Copy> MaybeGetRandomSeed<CopyableAny>
    for DomainBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        vector<T, allocator<T>>,
        list<CopyableAny, allocator<CopyableAny>>,
    >
where
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
    Domain<T>: aggregate_of_impl::FromValue<CopyableAny, T, (), (), (), (), ()>
        + aggregate_of_impl::ValidateCorpusValue<CopyableAny, (), (), (), (), ()>,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: Assign,
{
    #[inline(always)]
    unsafe fn maybe_get_random_seed(ret: *mut OptionalCopyableAnyList, this: *mut Self, prng: BitGenRef) {
        <DomainBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            vector<T, allocator<T>>,
            list<CopyableAny, allocator<CopyableAny>>,
        >>::maybe_get_random_seed_bit_gen_ref_4::<Domain<T>>(ret, this, prng)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBaseSourceModuleSpec as MaybeGetRandomSeed<TupleU8ListU8>: maybe_get_random_seed(ret: *mut OptionalU8ListTuple, this: *mut Self, prng: BitGenRef) = Self::maybe_get_random_seed_bit_gen_ref_4::<AggregateOfImplU8InRangeImplSourceModuleSpec>);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseRecursionGroup as MaybeGetRandomSeed<VariantVariant>: maybe_get_random_seed(ret: *mut OptionalTupleVariantList, this: *mut Self, prng: BitGenRef) = Self::maybe_get_random_seed_bit_gen_ref_4::<OneOfImplRecursionGroup>);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseSubType as MaybeGetRandomSeed<TupleElementOfImplCorpusTypeVariantList>: maybe_get_random_seed(ret: *mut OptionalVariantTuple, this: *mut Self, prng: BitGenRef) = Self::maybe_get_random_seed_bit_gen_ref_4::<MapImplBoolArbitraryImpl>);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseI32SetAssociativeContainerOfImpl as MaybeGetRandomSeed<i32>: maybe_get_random_seed(ret: *mut OptionalI32List, this: *mut Self, prng: BitGenRef) = Self::maybe_get_random_seed_bit_gen_ref_3::<InRangeImpl<i32>>);

#[cfg(feature = "unittests")]
impl<T: Copy> MaybeGetRandomSeed<TupleI8>
    for DomainBase<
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
        vector<T, allocator<T>>,
        list<TupleI8, allocator<TupleI8>>,
    >
where
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
    Self: ReportBadSeedAndExit<vector<T, allocator<T>>>,
    MapImpl<
        ArbitraryBytesClosure<T>,
        InRangeImpl<i8>,
        T,
        TupleI8,
        TupleInRangeImpl<InRangeImpl<i8>>,
        vector<T, allocator<T>>,
    >: aggregate_of_impl::ValidateCorpusValue<TupleI8, (), (), (), (), ()>,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: Assign,
{
    #[inline(always)]
    unsafe fn maybe_get_random_seed(ret: *mut OptionalI8List, this: *mut Self, prng: BitGenRef) {
        <DomainBase<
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
            vector<T, allocator<T>>,
            list<TupleI8, allocator<TupleI8>>,
        >>::maybe_get_random_seed_bit_gen_ref_3::<
            MapImpl<
                ArbitraryBytesClosure<T>,
                InRangeImpl<i8>,
                T,
                TupleI8,
                TupleInRangeImpl<InRangeImpl<i8>>,
                vector<T, allocator<T>>,
            >,
        >(ret, this, prng)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> MaybeGetRandomSeed<TupleI8Variant>
    for DomainBase<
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
        vector<T, allocator<T>>,
        list<TupleI8Variant, allocator<TupleI8Variant>>,
    >
where
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
    Self: ReportBadSeedAndExit<vector<T, allocator<T>>>,
    MapImpl<
        ArbitraryBytesClosure<T>,
        OneOfImplI8,
        T,
        TupleI8Variant,
        TupleOneOfImpl<OneOfImplI8>,
        vector<T, allocator<T>>,
    >: aggregate_of_impl::ValidateCorpusValue<TupleI8Variant, (), (), (), (), ()>,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: Assign,
{
    #[inline(always)]
    unsafe fn maybe_get_random_seed(ret: *mut OptionalI8TupleList, this: *mut Self, prng: BitGenRef) {
        <DomainBase<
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
            vector<T, allocator<T>>,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
        >>::maybe_get_random_seed_bit_gen_ref_3::<
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                TupleI8Variant,
                TupleOneOfImpl<OneOfImplI8>,
                vector<T, allocator<T>>,
            >,
        >(ret, this, prng)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBaseDriverActionSpec as MaybeGetRandomSeed<TupleElementOfImplCorpusTypeU8>: maybe_get_random_seed(ret: *mut OptionalElementOfImplCorpusTypeListU8, this: *mut Self, prng: BitGenRef) = Self::maybe_get_random_seed_bit_gen_ref_3::<AggregateOfImplDriverActionKind>);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseEdgeSpec as MaybeGetRandomSeed<TupleU8ElementOfImplCorpusType>: maybe_get_random_seed(ret: *mut OptionalU8List, this: *mut Self, prng: BitGenRef) = Self::maybe_get_random_seed_bit_gen_ref_3::<AggregateOfImplU8>);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseStmtSpecVector as MaybeGetRandomSeed<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>: maybe_get_random_seed(ret: *mut OptionalElementOfImplCorpusTypeListElementOfImplCorpusType, this: *mut Self, prng: BitGenRef) = Self::maybe_get_random_seed_bit_gen_ref_3::<AggregateOfImplOpKind>);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseFieldType as MaybeGetRandomSeed<TupleElementOfImplCorpusTypeVariantVariant>: maybe_get_random_seed(ret: *mut OptionalElementOfImplCorpusTypeVariantList, this: *mut Self, prng: BitGenRef) = Self::maybe_get_random_seed_bit_gen_ref_3::<AggregateOfImplConstructorOfClosure>);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseValType as MaybeGetRandomSeed<TupleElementOfImplCorpusTypeVariant>: maybe_get_random_seed(ret: *mut OptionalElementOfImplCorpusTypeVariant, this: *mut Self, prng: BitGenRef) = Self::maybe_get_random_seed_bit_gen_ref_3::<MapImplNumTypeVariant>);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseSyntheticModuleKind as MaybeGetRandomSeed<ElementOfImplCorpusType>: maybe_get_random_seed(ret: *mut OptionalElementOfImplCorpusTypeList, this: *mut Self, prng: BitGenRef) = Self::maybe_get_random_seed_synthetic_module_kind);

#[cfg(feature = "unittests")]
pub trait PrintUserValueI8<T>: Sized {
    unsafe fn print_user_value(this: *const Self, v: T, out: FormatRawSink, mode: PrintMode);
}

#[cfg(feature = "unittests")]
pub trait PrintUserValueI32<T>: Sized {
    unsafe fn print_user_value(this: *const IntegralPrinter, v: T, out: FormatRawSink, mode: PrintMode);
}

#[cfg(feature = "unittests")]
pub trait PrintUserValue<T>: Sized {
    unsafe fn print_user_value(this: *mut Self, v: *const T, out: FormatRawSink, mode: PrintMode);
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: usize, U: Copy, V: Copy> ReportBadSeedAndExit<array<T, N>>
    for DomainBase<U, array<T, N>, V, vector<V, allocator<V>>, vector<array<T, N>, allocator<array<T, N>>>>
where
    AutodetectAggregatePrinter: PrintUserValue<array<T, N>>,
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const array<T, N>, status: *const Status) {
        DomainBase::<U, array<T, N>, V, vector<V, allocator<V>>, vector<array<T, N>, allocator<array<T, N>>>>::report_bad_seed_and_exit(seed, status)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBaseStringPair as ReportBadSeedAndExit<pair<string, Value>>: report_bad_seed_and_exit(seed: *const pair<string, Value>, status: *const Status) = Self::report_bad_seed_and_exit);

#[cfg(feature = "unittests")]
impl<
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
    T2_4: Copy,
    T2_5: Copy,
> ReportBadSeedAndExit<tuple_4<T, U, V, W>>
    for DomainBase<
        AggregateOfImpl4<
            tuple_4<T, U, V, W>,
            { RequireCustomCorpusType::No as i32 },
            X,
            Y,
            Z,
            T2,
            tuple_4<T2_2, T2_3, T2_4, T2_5>,
        >,
        tuple_4<T, U, V, W>,
        tuple_4<T2_2, T2_3, T2_4, T2_5>,
        vector<tuple_4<T2_2, T2_3, T2_4, T2_5>, allocator<tuple_4<T2_2, T2_3, T2_4, T2_5>>>,
        vector<tuple_4<T, U, V, W>, allocator<tuple_4<T, U, V, W>>>,
    >
where
    AutodetectAggregatePrinter: PrintUserValue<tuple_4<T, U, V, W>>,
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const tuple_4<T, U, V, W>, status: *const Status) {
        DomainBase::<
            AggregateOfImpl4<
                tuple_4<T, U, V, W>,
                { RequireCustomCorpusType::No as i32 },
                X,
                Y,
                Z,
                T2,
                tuple_4<T2_2, T2_3, T2_4, T2_5>,
            >,
            tuple_4<T, U, V, W>,
            tuple_4<T2_2, T2_3, T2_4, T2_5>,
            vector<tuple_4<T2_2, T2_3, T2_4, T2_5>, allocator<tuple_4<T2_2, T2_3, T2_4, T2_5>>>,
            vector<tuple_4<T, U, V, W>, allocator<tuple_4<T, U, V, W>>>,
        >::report_bad_seed_and_exit(seed, status)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>
    ReportBadSeedAndExit<tuple<T, U, V>>
    for DomainBase<
        AggregateOfImpl3<tuple<T, U, V>, { RequireCustomCorpusType::No as i32 }, W, X, Y, Z, T2, T2_2>,
        tuple<T, U, V>,
        tuple<Z, T2, T2_2>,
        vector<tuple<Z, T2, T2_2>, allocator<tuple<Z, T2, T2_2>>>,
        vector<tuple<T, U, V>, allocator<tuple<T, U, V>>>,
    >
where
    AutodetectAggregatePrinter: PrintUserValue<tuple<T, U, V>>,
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const tuple<T, U, V>, status: *const Status) {
        DomainBase::<
            AggregateOfImpl3<tuple<T, U, V>, { RequireCustomCorpusType::No as i32 }, W, X, Y, Z, T2, T2_2>,
            tuple<T, U, V>,
            tuple<Z, T2, T2_2>,
            vector<tuple<Z, T2, T2_2>, allocator<tuple<Z, T2, T2_2>>>,
            vector<tuple<T, U, V>, allocator<tuple<T, U, V>>>,
        >::report_bad_seed_and_exit(seed, status)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBaseI32Tuple as ReportBadSeedAndExit<tuple_1_3>: report_bad_seed_and_exit(seed: *const tuple_1_3, status: *const Status) = Self::report_bad_seed_and_exit);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseI32SetTuple as ReportBadSeedAndExit<TupleI32Set>: report_bad_seed_and_exit(seed: *const TupleI32Set, status: *const Status) = Self::report_bad_seed_and_exit);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseStringTupleString as ReportBadSeedAndExit<TupleStringBasicStringString>: report_bad_seed_and_exit(seed: *const TupleStringBasicStringString, status: *const Status) = Self::report_bad_seed_and_exit);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> ReportBadSeedAndExit<TupleStringBasicStringI8>
    for DomainBase<
        AggregateOfImpl1<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, T, U, V>,
        TupleStringBasicStringI8,
        U,
        vector<U, allocator<U>>,
        vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>,
    >
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const TupleStringBasicStringI8, status: *const Status) {
        DomainBase::<
            AggregateOfImpl1<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, T, U, V>,
            TupleStringBasicStringI8,
            U,
            vector<U, allocator<U>>,
            vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>,
        >::report_bad_seed_and_exit(seed, status)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBaseI32VectorTuple as ReportBadSeedAndExit<TupleI32VectorI32>: report_bad_seed_and_exit(seed: *const TupleI32VectorI32, status: *const Status) = Self::report_bad_seed_and_exit);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseModuleTuple as ReportBadSeedAndExit<TupleModule>: report_bad_seed_and_exit(seed: *const TupleModule, status: *const Status) = Self::report_bad_seed_and_exit);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<AggregateOfImplModuleGraphSpec, TupleModuleGraphSpec, TupleU8Tuple> as ReportBadSeedAndExit<TupleModuleGraphSpec>: report_bad_seed_and_exit(seed: *const TupleModuleGraphSpec, status: *const Status) = <DomainBase<AggregateOfImplModuleGraphSpec, TupleModuleGraphSpec, TupleU8Tuple>>::report_bad_seed_and_exit);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<AggregateOfImplWasmOpcode, TupleWasmOpcode, TupleElementOfImplCorpusTypeCopyableAny> as ReportBadSeedAndExit<TupleWasmOpcode>: report_bad_seed_and_exit(seed: *const TupleWasmOpcode, status: *const Status) = <DomainBase<AggregateOfImplWasmOpcode, TupleWasmOpcode, TupleElementOfImplCorpusTypeCopyableAny>>::report_bad_seed_and_exit);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeSimd128Simd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2> as ReportBadSeedAndExit<TupleWasmOpcodeSimd128Simd128>: report_bad_seed_and_exit(seed: *const TupleWasmOpcodeSimd128Simd128, status: *const Status) = <DomainBase<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeSimd128Simd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>>::report_bad_seed_and_exit);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeWasmOpcodeSimd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny> as ReportBadSeedAndExit<TupleWasmOpcodeWasmOpcodeSimd128>: report_bad_seed_and_exit(seed: *const TupleWasmOpcodeWasmOpcodeSimd128, status: *const Status) = <DomainBase<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeWasmOpcodeSimd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>>::report_bad_seed_and_exit);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<AggregateOfImplYes, ArrayType, TupleElementOfImplCorpusTypeTuple> as ReportBadSeedAndExit<ArrayType>: report_bad_seed_and_exit(seed: *const ArrayType, status: *const Status) = <DomainBase<AggregateOfImplYes, ArrayType, TupleElementOfImplCorpusTypeTuple>>::report_bad_seed_and_exit);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<AggregateOfImplConstructorOfClosure, FieldType, TupleElementOfImplCorpusTypeVariantVariant> as ReportBadSeedAndExit<FieldType>: report_bad_seed_and_exit(seed: *const FieldType, status: *const Status) = <DomainBase<AggregateOfImplConstructorOfClosure, FieldType, TupleElementOfImplCorpusTypeVariantVariant>>::report_bad_seed_and_exit);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseFunctionTypeAggregateOfImpl as ReportBadSeedAndExit<FunctionType>: report_bad_seed_and_exit(seed: *const FunctionType, status: *const Status) = Self::report_bad_seed_and_exit);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseModule as ReportBadSeedAndExit<Module>: report_bad_seed_and_exit(seed: *const Module, status: *const Status) = Self::report_bad_seed_and_exit);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<AggregateOfImpl_2, NumType, tuple_1_4> as ReportBadSeedAndExit<NumType>: report_bad_seed_and_exit(seed: *const NumType, status: *const Status) = <DomainBase<AggregateOfImpl_2, NumType, tuple_1_4>>::report_bad_seed_and_exit);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ReportBadSeedAndExit<RecursionGroup> for DomainBase<T, RecursionGroup, U> {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const RecursionGroup, status: *const Status) {
        <DomainBase<T, RecursionGroup, U>>::report_bad_seed_and_exit(seed, status)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBaseStructType as ReportBadSeedAndExit<StructType>: report_bad_seed_and_exit(seed: *const StructType, status: *const Status) = Self::report_bad_seed_and_exit);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ReportBadSeedAndExit<FuzzExtMulPairwiseTree> for DomainBase<T, FuzzExtMulPairwiseTree, U> {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const FuzzExtMulPairwiseTree, status: *const Status) {
        <DomainBase<T, FuzzExtMulPairwiseTree, U>>::report_bad_seed_and_exit(seed, status)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBase<ElementOfImpl<ValueType>, ValueType, ElementOfImplCorpusType> as ReportBadSeedAndExit<ValueType>: report_bad_seed_and_exit(seed: *const ValueType, status: *const Status) = <DomainBase<ElementOfImpl<ValueType>, ValueType, ElementOfImplCorpusType>>::report_bad_seed_and_exit);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseConstructorOfClosure as ReportBadSeedAndExit<FuzzBinopOp>: report_bad_seed_and_exit(seed: *const FuzzBinopOp, status: *const Status) = Self::report_bad_seed_and_exit);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<AggregateOfImplDriverActionKind, DriverActionSpec, TupleElementOfImplCorpusTypeU8> as ReportBadSeedAndExit<DriverActionSpec>: report_bad_seed_and_exit(seed: *const DriverActionSpec, status: *const Status) = <DomainBase<AggregateOfImplDriverActionKind, DriverActionSpec, TupleElementOfImplCorpusTypeU8>>::report_bad_seed_and_exit_4);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<AggregateOfImplU8, EdgeSpec, TupleU8ElementOfImplCorpusType> as ReportBadSeedAndExit<EdgeSpec>: report_bad_seed_and_exit(seed: *const EdgeSpec, status: *const Status) = <DomainBase<AggregateOfImplU8, EdgeSpec, TupleU8ElementOfImplCorpusType>>::report_bad_seed_and_exit_4);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<AggregateOfImplDriverActionSpec, ModuleGraphSpec, TupleU8ListTupleU8> as ReportBadSeedAndExit<ModuleGraphSpec>: report_bad_seed_and_exit(seed: *const ModuleGraphSpec, status: *const Status) = <DomainBase<AggregateOfImplDriverActionSpec, ModuleGraphSpec, TupleU8ListTupleU8>>::report_bad_seed_and_exit_4);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<AggregateOfImplU8InRangeImplSourceModuleSpec, SourceModuleSpec, TupleU8ListU8> as ReportBadSeedAndExit<SourceModuleSpec>: report_bad_seed_and_exit(seed: *const SourceModuleSpec, status: *const Status) = <DomainBase<AggregateOfImplU8InRangeImplSourceModuleSpec, SourceModuleSpec, TupleU8ListU8>>::report_bad_seed_and_exit_4);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseStmtSpecAggregateOfImpl as ReportBadSeedAndExit<StmtSpec>: report_bad_seed_and_exit(seed: *const StmtSpec, status: *const Status) = Self::report_bad_seed_and_exit_4);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseThenExportSpec as ReportBadSeedAndExit<ThenExportSpec>: report_bad_seed_and_exit(seed: *const ThenExportSpec, status: *const Status) = Self::report_bad_seed_and_exit_4);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<ReversibleMapImplArbitraryFloat32Closure, Float32, tuple_1_5> as ReportBadSeedAndExit<Float32>: report_bad_seed_and_exit(seed: *const Float32, status: *const Status) = <DomainBase<ReversibleMapImplArbitraryFloat32Closure, Float32, tuple_1_5>>::report_bad_seed_and_exit_4);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseArbitrarySimdClosure as ReportBadSeedAndExit<Simd128>: report_bad_seed_and_exit(seed: *const Simd128, status: *const Status) = Self::report_bad_seed_and_exit_4);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> ReportBadSeedAndExit<bool> for DomainBase<T, bool, U, V, VectorBool> {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const bool, status: *const Status) {
        DomainBase::<T, bool, U, V, VectorBool>::report_bad_seed_and_exit_5(seed, status)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ReportBadSeedAndExit<i8>
    for DomainBase<T, i8, U, vector<U, allocator<U>>, vector<i8, allocator<i8>>>
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const i8, status: *const Status) {
        DomainBase::<T, i8, U, vector<U, allocator<U>>, vector<i8, allocator<i8>>>::report_bad_seed_and_exit_5(
            seed, status,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBaseF64 as ReportBadSeedAndExit<f64>: report_bad_seed_and_exit(seed: *const f64, status: *const Status) = Self::report_bad_seed_and_exit_f64);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ReportBadSeedAndExit<i32>
    for DomainBase<T, i32, U, vector<U, allocator<U>>, vector<i32, allocator<i32>>>
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const i32, status: *const Status) {
        DomainBase::<T, i32, U, vector<U, allocator<U>>, vector<i32, allocator<i32>>>::report_bad_seed_and_exit_3(
            seed, status,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ReportBadSeedAndExit<u8>
    for DomainBase<T, u8, U, vector<U, allocator<U>>, vector<u8, allocator<u8>>>
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const u8, status: *const Status) {
        DomainBase::<T, u8, U, vector<U, allocator<U>>, vector<u8, allocator<u8>>>::report_bad_seed_and_exit_3(
            seed, status,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> ReportBadSeedAndExit<u32>
    for DomainBase<T, u32, u32, vector<u32, allocator<u32>>, vector<u32, allocator<u32>>>
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const u32, status: *const Status) {
        DomainBase::<T, u32, u32, vector<u32, allocator<u32>>, vector<u32, allocator<u32>>>::report_bad_seed_and_exit_3(
            seed, status,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ReportBadSeedAndExit<u16>
    for DomainBase<T, u16, U, vector<U, allocator<U>>, vector<u16, allocator<u16>>>
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const u16, status: *const Status) {
        DomainBase::<T, u16, U, vector<U, allocator<U>>, vector<u16, allocator<u16>>>::report_bad_seed_and_exit_3(
            seed, status,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBase<ElementOfImpl<u32>, u32, ElementOfImplCorpusType> as ReportBadSeedAndExit<u32>: report_bad_seed_and_exit(seed: *const u32, status: *const Status) = <DomainBase<ElementOfImpl<u32>, u32, ElementOfImplCorpusType>>::report_bad_seed_and_exit_3);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<ElementOfImpl<DefaultExportKind>, DefaultExportKind, ElementOfImplCorpusType> as ReportBadSeedAndExit<DefaultExportKind>: report_bad_seed_and_exit(seed: *const DefaultExportKind, status: *const Status) = <DomainBase<ElementOfImpl<DefaultExportKind>, DefaultExportKind, ElementOfImplCorpusType>>::report_bad_seed_and_exit_3);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<ElementOfImpl<DriverActionKind>, DriverActionKind, ElementOfImplCorpusType> as ReportBadSeedAndExit<DriverActionKind>: report_bad_seed_and_exit(seed: *const DriverActionKind, status: *const Status) = <DomainBase<ElementOfImpl<DriverActionKind>, DriverActionKind, ElementOfImplCorpusType>>::report_bad_seed_and_exit_3);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<ElementOfImpl<EdgeKind>, EdgeKind, ElementOfImplCorpusType> as ReportBadSeedAndExit<EdgeKind>: report_bad_seed_and_exit(seed: *const EdgeKind, status: *const Status) = <DomainBase<ElementOfImpl<EdgeKind>, EdgeKind, ElementOfImplCorpusType>>::report_bad_seed_and_exit_3);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<ElementOfImpl<OpKind>, OpKind, ElementOfImplCorpusType> as ReportBadSeedAndExit<OpKind>: report_bad_seed_and_exit(seed: *const OpKind, status: *const Status) = <DomainBase<ElementOfImpl<OpKind>, OpKind, ElementOfImplCorpusType>>::report_bad_seed_and_exit_3);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<ElementOfImpl<SyntheticModuleKind>, SyntheticModuleKind, ElementOfImplCorpusType> as ReportBadSeedAndExit<SyntheticModuleKind>: report_bad_seed_and_exit(seed: *const SyntheticModuleKind, status: *const Status) = <DomainBase<ElementOfImpl<SyntheticModuleKind>, SyntheticModuleKind, ElementOfImplCorpusType>>::report_bad_seed_and_exit_3);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<ElementOfImpl<ThenSettleKind>, ThenSettleKind, ElementOfImplCorpusType> as ReportBadSeedAndExit<ThenSettleKind>: report_bad_seed_and_exit(seed: *const ThenSettleKind, status: *const Status) = <DomainBase<ElementOfImpl<ThenSettleKind>, ThenSettleKind, ElementOfImplCorpusType>>::report_bad_seed_and_exit_3);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<ElementOfImpl<WrapperKind>, WrapperKind, ElementOfImplCorpusType> as ReportBadSeedAndExit<WrapperKind>: report_bad_seed_and_exit(seed: *const WrapperKind, status: *const Status) = <DomainBase<ElementOfImpl<WrapperKind>, WrapperKind, ElementOfImplCorpusType>>::report_bad_seed_and_exit_3);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<ElementOfImpl<Nullability>, Nullability, ElementOfImplCorpusType> as ReportBadSeedAndExit<Nullability>: report_bad_seed_and_exit(seed: *const Nullability, status: *const Status) = <DomainBase<ElementOfImpl<Nullability>, Nullability, ElementOfImplCorpusType>>::report_bad_seed_and_exit_3);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseU32ElementOfImpl as ReportBadSeedAndExit<u32>: report_bad_seed_and_exit(seed: *const u32, status: *const Status) = Self::report_bad_seed_and_exit_3);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseStringMap as ReportBadSeedAndExit<MapValueString>: report_bad_seed_and_exit(seed: *const MapValueString, status: *const Status) = Self::report_bad_seed_and_exit_2);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseI32SetAssociativeContainerOfImpl as ReportBadSeedAndExit<SetI32Allocator>: report_bad_seed_and_exit(seed: *const SetI32Allocator, status: *const Status) = Self::report_bad_seed_and_exit_2);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ReportBadSeedAndExit<Value> for DomainBase<T, Value, U> {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const Value, status: *const Status) {
        <DomainBase<T, Value, U>>::report_bad_seed_and_exit_2(seed, status)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ReportBadSeedAndExit<vector<u16, allocator<u16>>>
    for DomainBase<T, vector<u16, allocator<u16>>, U, vector<U, allocator<U>>, VectorU16Vector>
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const vector<u16, allocator<u16>>, status: *const Status) {
        DomainBase::<T, vector<u16, allocator<u16>>, U, vector<U, allocator<U>>, VectorU16Vector>::report_bad_seed_and_exit_2(seed, status)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBase<ElementOfImpl<SharedFlag>, SharedFlag, ElementOfImplCorpusType> as ReportBadSeedAndExit<SharedFlag>: report_bad_seed_and_exit(seed: *const SharedFlag, status: *const Status) = <DomainBase<ElementOfImpl<SharedFlag>, SharedFlag, ElementOfImplCorpusType>>::report_bad_seed_and_exit_2);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ReportBadSeedAndExit<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>
    for DomainBase<T, vector<FuzzBinopOp, allocator<FuzzBinopOp>>, U>
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(
        seed: *const vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
        status: *const Status,
    ) {
        <DomainBase<T, vector<FuzzBinopOp, allocator<FuzzBinopOp>>, U>>::report_bad_seed_and_exit_2(seed, status)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ReportBadSeedAndExit<Flags<i32, i32, i32>> for DomainBase<T, Flags<i32, i32, i32>, U> {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const Flags<i32, i32, i32>, status: *const Status) {
        <DomainBase<T, Flags<i32, i32, i32>, U>>::report_bad_seed_and_exit_2(seed, status)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ReportBadSeedAndExit<ValType> for DomainBase<T, ValType, U> {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const ValType, status: *const Status) {
        <DomainBase<T, ValType, U>>::report_bad_seed_and_exit_2(seed, status)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBase<MapImplSharedFlag, RefType, crate::lib::tuple::TupleElementOfImplCorpusTypeVariant> as ReportBadSeedAndExit<RefType>: report_bad_seed_and_exit(seed: *const RefType, status: *const Status) = <DomainBase<MapImplSharedFlag, RefType, crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>>::report_bad_seed_and_exit_2);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<MapImplBoolArbitraryImpl, SubType, TupleElementOfImplCorpusTypeVariantList> as ReportBadSeedAndExit<SubType>: report_bad_seed_and_exit(seed: *const SubType, status: *const Status) = <DomainBase<MapImplBoolArbitraryImpl, SubType, TupleElementOfImplCorpusTypeVariantList>>::report_bad_seed_and_exit_2);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseValueVector as ReportBadSeedAndExit<vector<Value, allocator<Value>>>: report_bad_seed_and_exit(seed: *const vector<Value, allocator<Value>>, status: *const Status) = Self::report_bad_seed_and_exit_2);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseI32VectorSequenceContainerOfImpl as ReportBadSeedAndExit<vector<i32, allocator<i32>>>: report_bad_seed_and_exit(seed: *const vector<i32, allocator<i32>>, status: *const Status) = Self::report_bad_seed_and_exit_2);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseDriverActionSpec as ReportBadSeedAndExit<vector<DriverActionSpec, allocator<DriverActionSpec>>>: report_bad_seed_and_exit(seed: *const vector<DriverActionSpec, allocator<DriverActionSpec>>, status: *const Status) = Self::report_bad_seed_and_exit_2);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseEdgeSpec as ReportBadSeedAndExit<vector<EdgeSpec, allocator<EdgeSpec>>>: report_bad_seed_and_exit(seed: *const vector<EdgeSpec, allocator<EdgeSpec>>, status: *const Status) = Self::report_bad_seed_and_exit_2);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseSourceModuleSpec as ReportBadSeedAndExit<vector<SourceModuleSpec, allocator<SourceModuleSpec>>>: report_bad_seed_and_exit(seed: *const vector<SourceModuleSpec, allocator<SourceModuleSpec>>, status: *const Status) = Self::report_bad_seed_and_exit_2);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseStmtSpecVector as ReportBadSeedAndExit<vector<StmtSpec, allocator<StmtSpec>>>: report_bad_seed_and_exit(seed: *const vector<StmtSpec, allocator<StmtSpec>>, status: *const Status) = Self::report_bad_seed_and_exit_2);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseSyntheticModuleKind as ReportBadSeedAndExit<vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>>: report_bad_seed_and_exit(seed: *const vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>, status: *const Status) = Self::report_bad_seed_and_exit_2);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseFieldType as ReportBadSeedAndExit<vector<FieldType, allocator<FieldType>>>: report_bad_seed_and_exit(seed: *const vector<FieldType, allocator<FieldType>>, status: *const Status) = Self::report_bad_seed_and_exit_2);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseModuleSequenceContainerOfImpl as ReportBadSeedAndExit<vector<Module, allocator<Module>>>: report_bad_seed_and_exit(seed: *const vector<Module, allocator<Module>>, status: *const Status) = Self::report_bad_seed_and_exit_2);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseRecursionGroup as ReportBadSeedAndExit<vector<RecursionGroup, allocator<RecursionGroup>>>: report_bad_seed_and_exit(seed: *const vector<RecursionGroup, allocator<RecursionGroup>>, status: *const Status) = Self::report_bad_seed_and_exit_2);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseSubType as ReportBadSeedAndExit<vector<SubType, allocator<SubType>>>: report_bad_seed_and_exit(seed: *const vector<SubType, allocator<SubType>>, status: *const Status) = Self::report_bad_seed_and_exit_2);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseValType as ReportBadSeedAndExit<vector<ValType, allocator<ValType>>>: report_bad_seed_and_exit(seed: *const vector<ValType, allocator<ValType>>, status: *const Status) = Self::report_bad_seed_and_exit_2);
#[cfg(feature = "unittests")]
rt::forward!(DomainBaseGenericKind as ReportBadSeedAndExit<variant_2<__traits_2<GenericKind, u32>, UnionGenericKind>>: report_bad_seed_and_exit(seed: *const variant_2<__traits_2<GenericKind, u32>, UnionGenericKind>, status: *const Status) = Self::report_bad_seed_and_exit_2);

#[cfg(feature = "unittests")]
impl<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy> ReportBadSeedAndExit<variant_3<N, T>>
    for DomainBase<U, variant_3<N, T>, variant_3<8, __copy_assignment<V, W>>>
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const variant_3<N, T>, status: *const Status) {
        <DomainBase<U, variant_3<N, T>, variant_3<8, __copy_assignment<V, W>>>>::report_bad_seed_and_exit_2(
            seed, status,
        )
    }
}

#[cfg(feature = "unittests")]
impl<Derived: Copy, CorpusType: Copy> ReportBadSeedAndExit<vector<u8, allocator<u8>>>
    for DomainBase<
        Derived,
        vector<u8, allocator<u8>>,
        CorpusType,
        vector<CorpusType, allocator<CorpusType>>,
        VectorU8Vector,
    >
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const vector<u8, allocator<u8>>, status: *const Status) {
        DomainBase::<
            Derived,
            vector<u8, allocator<u8>>,
            CorpusType,
            vector<CorpusType, allocator<CorpusType>>,
            VectorU8Vector,
        >::report_bad_seed_and_exit_u8(seed, status)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainBase<ElementOfImplGenericKind, GenericKind, ElementOfImplCorpusType> as ReportBadSeedAndExit<GenericKind>: report_bad_seed_and_exit(seed: *const GenericKind, status: *const Status) = <DomainBase<ElementOfImplGenericKind, GenericKind, ElementOfImplCorpusType>>::report_bad_seed_and_exit_generic_kind);
#[cfg(feature = "unittests")]
rt::forward!(DomainBase<ElementOfImplWasmOpcode, WasmOpcode, ElementOfImplCorpusType> as ReportBadSeedAndExit<WasmOpcode>: report_bad_seed_and_exit(seed: *const WasmOpcode, status: *const Status) = <DomainBase<ElementOfImplWasmOpcode, WasmOpcode, ElementOfImplCorpusType>>::report_bad_seed_and_exit_wasm_opcode);

#[cfg(feature = "unittests")]
impl<Derived: Copy, CorpusType: Copy> ReportBadSeedAndExit<string>
    for DomainBase<
        Derived,
        string,
        CorpusType,
        vector<CorpusType, allocator<CorpusType>>,
        vector<string, allocator<string>>,
    >
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const string, status: *const Status) {
        DomainBase::<
            Derived,
            string,
            CorpusType,
            vector<CorpusType, allocator<CorpusType>>,
            vector<string, allocator<string>>,
        >::report_bad_seed_and_exit_string(seed, status)
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../../../../embed/third_party/fuzztest/src/fuzztest/internal/domains/domain_base.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
