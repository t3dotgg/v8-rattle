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

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, ModuleGraphSpec, New, OpKind,
    SourceModuleSpec, StmtSpec, SyntheticModuleKind, ThenExportSpec, ThenSettleKind, WrapperKind,
};
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::fast::scope;
use crate::imports::{cerr, exit, stderr};
use crate::include::v8_local_handle::Size;
use crate::lib::{bit_reference, functional};
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::{bernoulli, uniform_bit_gen_ref, uniform_bit_gen_ref_u32};
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::absl::strings::internal::str_format::arg;
use crate::lib::absl::strings::internal::str_format::arg::FormatArgImpl;
use crate::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate;
use crate::lib::absl::strings::str_format::{FormatRawSink, f_print_f};
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::array::array;
use crate::lib::bit_reference::__bit_iterator;
use crate::lib::functional::{Assign, Destroy, NewCopy, NewMove, __policy_func, __policy_storage, eq, function, invoke_fn};
use crate::lib::iterator::__wrap_iter;
use crate::lib::json::value::Value;
use crate::lib::list::{
    Begin, DeleteNode, End_2, Erase, ListCopyableAny, ListElementOfImplCorpusTypeAllocator,
    ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType, ListElementOfImplCorpusTypeTupleAllocatorU8,
    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator, ListI32Allocator, ListI8TupleAllocator,
    ListI8VariantTupleAllocator, ListString, ListU8TupleAllocator, ListU8TupleListTupleAllocator, ListVariant,
    __list_imp, list,
};
use crate::lib::map::MapValueString;
use crate::lib::memory::allocator;
use crate::lib::optional::{
    NULLOPT, New_7, OptionalDestructBaseTrue, OptionalElementOfImplCorpusTypeTupleCopyableAny, OptionalI32Tuple,
    OptionalMoveBaseCopyableAny, OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny,
    OptionalMoveBaseCopyableAnyTupleTupleI32, OptionalMoveBaseElementOfImplCorpusTypeTupleBool,
    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny,
    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyTuple,
    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_3,
    OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
    OptionalMoveBaseElementOfImplCorpusTypeVariantI8U16, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U8,
    OptionalMoveBaseI32ArrayTuple, OptionalMoveBaseRegexpDFAEdgeVector, OptionalMoveBaseStringTupleI8,
    OptionalMoveBaseTrue, OptionalMoveBaseTupleVariantTupleListTupleVariantTuple,
    OptionalMoveBaseU8TupleListTupleListTuple, OptionalStorageBaseCopyableAnyTupleTupleI32,
    OptionalStorageBaseElementOfImplCorpusTypeTupleBool, OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAny,
    OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAny_2,
    OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAny_3,
    OptionalStorageBaseElementOfImplCorpusTypeVariantI8U16, OptionalStorageBaseElementOfImplCorpusTypeVariantI8U8,
    OptionalStorageBaseI32ArrayTuple, OptionalStorageBaseRegexpDFAEdgeVector,
    OptionalStorageBaseTupleListTupleVariantTupleListTuple, OptionalStorageBaseTupleVariantTupleListTupleVariantTuple,
    OptionalStorageBaseTupleVariantTupleVariantTupleListTuple, OptionalStorageBaseU8TupleListTupleListTuple,
    OptionalStorageBaseU8TupleListTupleListTupleTuple, OptionalStringDictionaryEntry,
    OptionalTupleListTupleVariantTupleListTuple, OptionalTupleVariantTupleVariantTupleListTuple,
    OptionalU8TupleListTupleListTupleTuple, __optional_copy_base, __optional_destruct_base, __optional_move_base,
    __optional_storage_base, nullopt_t, optional, optional_2,
};
use crate::lib::ostream::basic_ostream;
use crate::lib::set::SetI32Allocator;
use crate::lib::split_buffer::__split_buffer;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{
    TupleBoolElementOfImplCorpusType, TupleCopyableAnyASTNode_2, TupleCopyableAnyCopyableAnyCopyableAny_2,
    TupleCopyableAnyCopyableAnyTupleCopyableAny, TupleCopyableAnyCopyableAny_2,
    TupleCopyableAnyElementOfImplCorpusType_2, TupleCopyableAnyStringBasicString, TupleCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny, TupleElementOfImplCorpusTypeCopyableAny_2,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
    TupleElementOfImplCorpusTypeListU8,
    TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
    TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2, TupleElementOfImplCorpusTypeU8U8, TupleFlagsFlagsU16,
    TupleFlagsFlagsU8, TupleFloat32_2, TupleFuzzExtMulPairwiseTreeSimd128, TupleI32Array, TupleI32I32Tuple,
    TupleI32U8U8, TupleI32U8U8Allocator, TupleSimd128ArraySimd128, TupleStringBasicStringString,
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128, tuple,
    tuple_2, tuple_3, tuple_4,
};
use crate::lib::utility::PairStringBasicStringConstValue;
use crate::lib::variant::{
    VariantCopyableAny, VariantCopyableAnyListTuple, VariantElementOfImplCorpusTypeElementOfImplCorpusType,
    VariantElementOfImplCorpusTypeI8, VariantFlag, VariantI32, VariantI8U16, VariantI8U8, VariantStructType,
    VariantTupleListTupleVariantTupleListTuple, VariantTupleVariantTupleVariantTupleListTuple,
    VariantU32ElementOfImplCorpusType, VariantU32GenericKind, variant_2,
};
use crate::lib::vector::{
    PushBack, VectorConstructTransaction, VectorCopyableAnyTupleTupleAllocatorCopyableAny,
    VectorDriverActionSpecAllocator, VectorEdgeSpecAllocator, VectorElementOfImplCorpusTypeAllocator,
    VectorElementOfImplCorpusTypeTupleAllocatorBool, VectorElementOfImplCorpusTypeTupleAllocatorCopyableAny,
    VectorElementOfImplCorpusTypeTupleAllocatorCopyableAnyTuple,
    VectorElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny,
    VectorElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny,
    VectorElementOfImplCorpusTypeVariantAllocatorI8U16, VectorElementOfImplCorpusTypeVariantAllocatorI8U8,
    VectorF64Allocator, VectorFieldTypeAllocator, VectorFlagVariantAllocator, VectorFunctionTypeVariantAllocator,
    VectorFuzzBinopOpAllocator, VectorI32Allocator, VectorI32ArrayAllocator, VectorI32ArrayTupleAllocator,
    VectorI32SetAllocator, VectorI32TupleAllocator, VectorI32TupleAllocatorI32Tuple, VectorI32TupleAllocatorU8,
    VectorI32VectorAllocator, VectorI32VectorTupleAllocator, VectorI8Allocator, VectorI8TupleAllocator,
    VectorI8VariantTupleAllocator, VectorList, VectorModuleAllocator, VectorModuleGraphSpecAllocator,
    VectorModuleGraphSpecTupleAllocator, VectorModuleVectorTupleAllocator, VectorRecursionGroupAllocator,
    VectorRecursionGroupVectorAllocator, VectorRegexpDFAEdgeAllocator, VectorRegexpDFAEdgeVectorAllocator,
    VectorSimd128Allocator, VectorSimd128ArrayAllocator2, VectorSimd128ArrayAllocator3,
    VectorSimd128ArrayTupleAllocator, VectorSourceModuleSpecAllocator, VectorSourceModuleSpecVectorAllocator,
    VectorStmtSpecAllocator, VectorStmtSpecVectorAllocator, VectorStringAllocator, VectorStringMapAllocator,
    VectorStringPairAllocatorValue, VectorStringTupleAllocatorI8Allocator, VectorStringTupleAllocatorString,
    VectorStructType, VectorSubTypeAllocator, VectorSubTypeVectorAllocator, VectorSyntheticModuleKindAllocator,
    VectorSyntheticModuleKindVectorAllocator, VectorTupleListTupleListTupleTupleAllocator, VectorU16Allocator,
    VectorU16VectorAllocator, VectorU32Allocator, VectorU8ArrayAllocator16, VectorU8TupleListTupleListTupleAllocator,
    VectorU8VectorAllocator, VectorValTypeAllocator, VectorValueAllocator,
    VectorVariantTupleListTupleVariantTupleAllocator, VectorVariantTupleVariantTupleListTupleAllocator,
    VectorWasmOpcode, VectorWasmOpcodeFloat32, VectorWasmOpcodeFuzzBinopOp, VectorWasmOpcodeSimd128,
    VectorWasmOpcodeU8, VectorWasmType, vector,
};
use crate::opaque::SharedFlagTag;
use crate::src::base::small_vector;
use crate::src::base::flags::FlagsPropertyHandlerFlags;
use crate::src::base::small_vector::End;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::turboshaft::assembler::Call_2;
use crate::src::copies::lib::vector::VectorBoolAllocator;
use crate::src::regexp::regexp_flags::Flag;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{GenericKind, Nullability, ValueType};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind;
use crate::test_::unittests::copies::lib::absl::strings::str_format::f_print_f_io_file;
use crate::test_::unittests::copies::lib::list::ListTuple;
use crate::test_::unittests::copies::lib::optional::{OptionalMoveBaseList, OptionalStorageBaseList};
use crate::test_::unittests::copies::lib::variant::{
    VariantElementOfImplCorpusTypeTupleTuple, VariantElementOfImplCorpusTypeVariantTuple, VariantRefType,
};
use crate::test_::unittests::copies::lib::vector::VectorTupleVariantTupleListTupleVariantAllocatorList;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::statusor::StatusOrList;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImplGenericKind, ElementOfImplWasmOpcode,
};
use crate::test_::unittests::json::json_unittest::{ArbitraryJsonPrimitiveClosure, Call};
use crate::test_::unittests::regexp::regexp_fuzzer;
use crate::test_::unittests::regexp::regexp_fuzzer::ArbitraryBytesClosure;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, Module, NumType, RecursionGroup, RefType, StructType, SubType, ValType,
};
use crate::third_party::abseil_cpp::absl::status::statusor;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::StatusOrData_2;
use crate::third_party::abseil_cpp::absl::status::status::{Status, invalid_argument_error, status_to_string_mode};
use crate::third_party::abseil_cpp::absl::status::statusor::{
    Construct_2, StatusOr, StatusOrBool, StatusOrBoolTuple, StatusOrElementOfImplCorpusTypeTupleTuple, StatusOrI8,
    StatusOrI8Tuple, StatusOrString, StatusOrU8,
};
use crate::third_party::fuzztest::src::common::fuzztest_status_macros::fuzztest_return_if_not_ok;
use crate::third_party::fuzztest::src::fuzztest::domain_core;
use crate::third_party::fuzztest::src::fuzztest::domain_core::{IndirectDomain, Mutate, OwningDomain};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{
    aggregate_of_impl, arbitrary_impl, bit_flag_combination_of_impl, container_of_impl, element_of_impl, one_of_impl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl, AggregateOfImplConstructorOfClosure, AggregateOfImplDriverActionKind, AggregateOfImplEdgeSpec,
    AggregateOfImplFieldTypeAggregateOfImpl, AggregateOfImplFieldTypeVectorSequenceContainerOfImpl, AggregateOfImplFn,
    AggregateOfImplI32ArbitraryImpl, AggregateOfImplI32ArbitraryImplBool, AggregateOfImplI32ArbitraryImplI32,
    AggregateOfImplI32InRangeImpl, AggregateOfImplI32SetAssociativeContainerOfImpl,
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
    AggregateOfImpl_4, FromValue, FromValue_2, FromValue_3, FromValue_4, FromValue_5, FromValue_6, GetValue_2, Init,
    RequireCustomCorpusType, ValidateCorpusValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplF64, ChooseFromAll_2,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, AssociativeContainerOfImplI32, ContainerOfImplBase, GetValue, Grow,
    InitWithTraversalCtx, MutateElement_2, SequenceContainerOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl, SequenceContainerOfImplBase,
    SequenceContainerOfImplConstructorOfClosureSubType, SequenceContainerOfImplConstructorOfClosureValType,
    SequenceContainerOfImplDriverActionSpec, SequenceContainerOfImplEdgeSpec, SequenceContainerOfImplFieldType,
    SequenceContainerOfImplFuzzBinopOp, SequenceContainerOfImplI32, SequenceContainerOfImplI8ArbitraryImpl,
    SequenceContainerOfImplI8InRangeImpl, SequenceContainerOfImplModule, SequenceContainerOfImplRecursionGroup,
    SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplStmtSpec,
    SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplU16, SequenceContainerOfImplU8,
    SequenceContainerOfImplValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    Construct, Construct_3, DomainModel, DomainModelGenericKind, DomainModelWasmOpcodeElementOfImpl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType, ElementOfImplSharedFlag,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_regexp_impl::InRegexpImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl, MapImplArbitraryBinopStructureClosure, MapImplBool, MapImplF64, MapImplFlag, MapImplI32, MapImplI8,
    MapImplI8InRangeImpl, MapImplI8InRangeImpl_2, MapImplI8_2, MapImplInitClosure, MapImplMutateClosure,
    MapImplNullability, MapImplNumType, MapImplNumTypeVariant, MapImplStringBasicString, MapImplStringMap, MapImplU32,
    MapImplU8, MapImplValidateCorpusValueClosure, MapImplValue, MapImplValueVector,
    ReversibleMapImplArbitraryFloat32Closure, ReversibleMapImplArbitrarySimdClosure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImpl, OneOfImplConstructorOfClosure, OneOfImplFlag, OneOfImplFn, OneOfImplFuzzExtMulPairwiseTree,
    OneOfImplI32, OneOfImplI8, OneOfImplRecursionGroup, OneOfImplU16, OneOfImplU32, OneOfImplU8, OneOfImplValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::{
    InitTraversalContext, TraversalContext,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImplFunctionType, VariantOfImplGenericKind, VariantOfImplNumType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{ApplyIndex_3, ApplyIndex_4, BindAggregate};
use crate::third_party::fuzztest::src::fuzztest::internal::printer::PrintMode;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::{IRObject, ToCorpus};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry, TablesOfRecentCompares,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AutodetectAggregatePrinter, CustomPrinter, FloatingPrinter, IntegralPrinter, PrintUserValue, PrintUserValue_2,
    PrintUserValue_3, UnknownPrinter, autodetect_type_printer, autodetect_type_printer_2, autodetect_type_printer_3,
    autodetect_type_printer_4, autodetect_type_printer_5, autodetect_type_printer_f64,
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

pub type DomainBaseValueIndirectDomain = DomainBase<IndirectDomain, Value, CopyableAny>;

impl<Derived: Copy, ValueType: Copy, CorpusType: Copy, T: Copy, U: Copy>
    DomainBase<Derived, ValueType, CorpusType, T, U>
{
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self
    where
        T: New<*mut T, false, (), (), (), false>,
        __policy_func<unsafe fn(*mut U, *const __policy_storage)>: NewMove,
    {
        Self {
            seeds: <T as New<*mut T, false, (), (), (), false>>::new(&raw mut (*p1).seeds),
            seed_provider: <function<*mut U>>::new_move(&raw mut (*p1).seed_provider),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        T: ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        __policy_func<unsafe fn(*mut U, *const __policy_storage)>: NewCopy,
    {
        <T as ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).seeds,
            &raw const (*p1).seeds,
        );
        (*this).seed_provider = <function<*mut U>>::new_copy(&raw const (*p1).seed_provider);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        __policy_func<unsafe fn(*mut U, *const __policy_storage)>: Destroy,
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        <function<*mut U>>::destroy(&raw mut (*this).seed_provider);
        <T as modules_fuzztest::Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).seeds);
    }

    #[inline]
    pub unsafe fn new() -> Self
    where
        DomainModel<Derived, ValueType>: rt::Destroy + Construct<Derived>,
        T: scope::New,
        __policy_func<unsafe fn(*mut U, *const __policy_storage)>: functional::New,
    {
        let this = Self {
            seeds: <T as scope::New>::new(),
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

    #[inline]
    pub unsafe fn init_with_traversal_ctx_2(
        ret: *mut StatusOr<CorpusType, StatusOrData_2<CorpusType>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<Derived>,
    ) where
        Derived: Init<CorpusType>,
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
        StatusOr::<CorpusType, StatusOrData_2<CorpusType>>::construct_from_u_3::<CorpusType, CorpusType>(
            ret,
            <Derived as Init<CorpusType>>::init(Self::derived(this), prng),
        );
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(this: *mut Self, p1: *const CorpusType, p2: *const TablesOfRecentCompares) {}

    #[inline]
    pub unsafe fn count_number_of_fields(this: *mut Self, p1: *const CorpusType) -> usize { 0 }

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

    #[inline]
    pub unsafe fn report_bad_seed_and_exit_3(seed: *const ValueType, status: *const Status)
    where
        IntegralPrinter: PrintUserValue_3<ValueType>,
    {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, basic_string<i8>);
            f_print_f::<524292, basic_string<i8>>(
                *stderr.p(),
                &FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".as_ptr()),
                {
                    Status::to_string(t.p(), status, status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        <IntegralPrinter as PrintUserValue_3<ValueType>>::print_user_value(
            &autodetect_type_printer(),
            *seed,
            FormatRawSink::new::<basic_ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        f_print_f_io_file(*stderr.p(), &bind::FormatSpecTemplate::new(c"}\n".as_ptr()));
        exit(1)
    }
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
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Destroy,
        CorpusType: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        <function<*mut vector<ValueType, allocator<ValueType>>>>::destroy(&raw mut (*this).seed_provider);
        vector::<CorpusType, allocator<CorpusType>>::destroy_2(&raw mut (*this).seeds);
    }

    /// Returns a random user value from the domain. In general, doesn't provide
    /// guarantees on the distribution of the returned values. Provides the same
    /// stability/reproducibility guarantees as `prng`.
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref_7<T: Copy, U: Copy, V: Copy, W: Copy, const N: bool, const M: usize>(
        ret: *mut ValueType,
        this: *mut Self,
        prng: BitGenRef,
    ) where
        CorpusType: rt::Destroy,
        ContainerOfImplBase<Derived, ValueType, T, CorpusType, U, V>: GetValue<ValueType, CorpusType>,
        Self: GetRandomCorpusValue<CorpusType, W, N, M>,
    {
        {
            rt::temp!(t, CorpusType);
            <ContainerOfImplBase<Derived, ValueType, T, CorpusType, U, V> as GetValue<ValueType, CorpusType>>::get_value(ret, Self::derived(this) as *const ContainerOfImplBase<Derived, ValueType, T, CorpusType, U, V>, {
                <Self as GetRandomCorpusValue<CorpusType, W, N, M>>::get_random_corpus_value(t.p(), Self::derived(this) as *mut Self, prng);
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
    #[inline]
    pub unsafe fn with_seeds_vector_3(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<CorpusType>: rt::Destroy,
        optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>: rt::Destroy,
        Derived: FromValue<
                CorpusType,
                __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>,
                ValueType,
                (),
                (),
                (),
                (),
                (),
            > + ValidateCorpusValue<CorpusType, (), (), (), (), ()>,
        Self: ReportBadSeedAndExit<ValueType>,
        vector<CorpusType, allocator<CorpusType>>: PushBack<CorpusType>,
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
            vector::<ValueType, allocator<ValueType>>::begin_const(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end_const(seeds).__i,
        ) {
            let mut corpus_value = rt::room::<
                optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>,
            >();
            <Derived as FromValue<
                CorpusType,
                __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>,
                ValueType,
                (),
                (),
                (),
                (),
                (),
            >>::from_value(&raw mut corpus_value, Self::derived(this), seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !__optional_storage_base::<CorpusType, __optional_destruct_base<CorpusType>>::has_value_2(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            <Derived as ValidateCorpusValue<CorpusType, (), (), (), (), ()>>::validate_corpus_value(&raw mut valid, Self::derived(this), optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::deref_mut(&raw mut corpus_value));
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            <vector<CorpusType, allocator<CorpusType>> as PushBack<CorpusType>>::push_back(&raw mut (*this).seeds, optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::deref_mut_6(&raw mut corpus_value));
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn with_seeds_vector_8(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<CorpusType>: rt::Destroy,
        Derived: FromValue_2<
                ValueType,
                optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>,
                (),
                (),
            > + ValidateCorpusValue<CorpusType, (), (), (), (), ()>,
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
            vector::<ValueType, allocator<ValueType>>::begin_const(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end_const(seeds).__i,
        ) {
            let mut corpus_value = <Derived as FromValue_2<
                ValueType,
                optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>,
                (),
                (),
            >>::from_value(Self::derived(this), seed);
            if !__optional_storage_base::<CorpusType, OptionalDestructBaseTrue<CorpusType>>::has_value_3(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            <Derived as ValidateCorpusValue<CorpusType, (), (), (), (), ()>>::validate_corpus_value(&raw mut valid, Self::derived(this), optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::deref_mut_4(&raw mut corpus_value));
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<CorpusType, allocator<CorpusType>>::push_back_move_move(&raw mut (*this).seeds, *optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::deref_mut_9(&raw mut corpus_value));
        }
        Self::derived(this)
    }

    /// `Derived::Init()` can use this to sample seeds for this domain.
    #[inline]
    pub unsafe fn maybe_get_random_seed<T: Copy, U: Copy, V: Copy>(
        ret: *mut optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>,
        this: *mut Self,
        mut prng: BitGenRef,
    ) where
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        Self: WithSeeds<ValueType, Derived, V, U>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
        CorpusType: ConstructCopy<*const CorpusType, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        if !eq::<function<*mut vector<ValueType, allocator<ValueType>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<ValueType, allocator<ValueType>>);
                invoke_fn::<vector<ValueType, allocator<ValueType>>>(t.p(), &raw mut (*this).seed_provider);
                <Self as WithSeeds<ValueType, Derived, V, U>>::with_seeds(this, t.live());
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
        optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::construct_from_v_ref(ret, vector::<CorpusType, allocator<CorpusType>>::index(&raw mut (*this).seeds, uniform_bit_gen_ref_u32(&raw mut prng, 0, vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds))));
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_4(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>
    where
        __split_buffer<CorpusType>: rt::Destroy,
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        Derived: FromValue_2<
                ValueType,
                optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>,
                (),
                (),
            > + ValidateCorpusValue<CorpusType, (), (), (), (), ()>,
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
        optional_2::from_v_ref_2(*vector::<CorpusType, allocator<CorpusType>>::index(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(
                &raw mut prng,
                0,
                vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds),
            ),
        ))
    }

    #[inline]
    pub unsafe fn report_bad_seed_and_exit_4(seed: *const ValueType, status: *const Status)
    where
        IntegralPrinter: PrintUserValue_2<ValueType>,
    {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, basic_string<i8>);
            f_print_f::<524292, basic_string<i8>>(
                *stderr.p(),
                &FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".as_ptr()),
                {
                    Status::to_string(t.p(), status, status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        <IntegralPrinter as PrintUserValue_2<ValueType>>::print_user_value(
            &autodetect_type_printer(),
            *seed,
            FormatRawSink::new::<basic_ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        f_print_f_io_file(*stderr.p(), &bind::FormatSpecTemplate::new(c"}\n".as_ptr()));
        exit(1)
    }

    #[inline]
    pub unsafe fn report_bad_seed_and_exit_5(seed: *const ValueType, status: *const Status) {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, basic_string<i8>);
            f_print_f::<524292, basic_string<i8>>(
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
            FormatRawSink::new::<basic_ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        f_print_f_io_file(*stderr.p(), &bind::FormatSpecTemplate::new(c"}\n".as_ptr()));
        exit(1)
    }
}

pub type DomainBaseValueOwningDomain = DomainBase<OwningDomain, Value, CopyableAny>;

pub type DomainBaseI32ArrayAggregateOfImpl = DomainBase<
    AggregateOfImplI32ArbitraryImplI32,
    array<i32, 4>,
    array<i32, 4>,
    VectorI32ArrayAllocator,
    VectorI32ArrayAllocator,
>;

pub type DomainBaseU8ArrayAggregateOfImpl = DomainBase<
    AggregateOfImplU8InRangeImpl,
    array<u8, 16>,
    array<u8, 16>,
    VectorU8ArrayAllocator16,
    VectorU8ArrayAllocator16,
>;

pub type DomainBaseSimd128ArrayAggregateOfImpl2 =
    DomainBase<AggregateOfImplSimd128DomainSimd128, array<Simd128, 2>, tuple_2<CopyableAny, CopyableAny>>;

pub type DomainBaseSimd128ArrayAggregateOfImplSimd128 =
    DomainBase<AggregateOfImplSimd128Domain, array<Simd128, 3>, TupleCopyableAnyCopyableAny_2>;

pub type DomainBaseSimd128ArrayAggregateOfImplSimd128Domain =
    DomainBase<AggregateOfImplSimd128DomainSimd128Domain, array<Simd128, 4>, TupleCopyableAnyCopyableAnyCopyableAny_2>;

pub type DomainBaseStringPairAggregateOfImpl = DomainBase<
    AggregateOfImplStringArbitraryImplStringPair,
    PairStringBasicStringConstValue,
    TupleCopyableAnyStringBasicString,
>;

pub type DomainBaseI32TupleAggregateOfImplI32 = DomainBase<
    AggregateOfImplI32ArbitraryImplBool,
    TupleI32U8U8,
    TupleI32U8U8,
    VectorI32TupleAllocatorI32Tuple,
    VectorI32TupleAllocatorI32Tuple,
>;

impl DomainBaseI32TupleAggregateOfImplI32 {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        <function<*mut VectorI32TupleAllocatorI32Tuple>>::destroy(&raw mut (*this).seed_provider);
        VectorI32TupleAllocatorI32Tuple::destroy_i32_tuple(&raw mut (*this).seeds);
    }
}

pub type DomainBaseI32TupleAggregateOfImplU8 = DomainBase<
    AggregateOfImplI32ArbitraryImpl,
    TupleI32U8U8Allocator,
    TupleI32U8U8Allocator,
    VectorI32TupleAllocatorU8,
    VectorI32TupleAllocatorU8,
>;

impl DomainBaseI32TupleAggregateOfImplU8 {
    #[inline]
    pub unsafe fn destroy_u8(this: *mut Self) {
        <function<*mut VectorI32TupleAllocatorU8>>::destroy(&raw mut (*this).seed_provider);
        VectorI32TupleAllocatorU8::destroy_i32_tuple(&raw mut (*this).seeds);
    }
}

pub type DomainBaseI32TupleAggregateOfImpl =
    DomainBase<AggregateOfImplI32InRangeImpl, tuple<i32>, tuple<i32>, VectorI32TupleAllocator, VectorI32TupleAllocator>;

pub type DomainBaseSimd128ArrayTupleAggregateOfImpl = DomainBase<
    AggregateOfImplSimd128ArrayAggregateOfImpl,
    TupleFuzzExtMulPairwiseTreeSimd128,
    TupleCopyableAnyCopyableAnyTupleCopyableAny,
>;

impl DomainBaseSimd128ArrayTupleAggregateOfImpl {
    #[inline]
    pub unsafe fn destroy_fuzz_ext_mul_pairwise_tree(this: *mut Self) {
        <function<*mut VectorSimd128ArrayTupleAllocator>>::destroy(&raw mut (*this).seed_provider);
        VectorCopyableAnyTupleTupleAllocatorCopyableAny::destroy_copyable_any(&raw mut (*this).seeds);
    }

    #[inline]
    pub unsafe fn with_seeds_simd128(
        this: *mut Self,
        seeds: *const VectorSimd128ArrayTupleAllocator,
    ) -> *mut AggregateOfImplSimd128ArrayAggregateOfImpl {
        VectorCopyableAnyTupleTupleAllocatorCopyableAny::reserve_copyable_any(
            &raw mut (*this).seeds,
            VectorCopyableAnyTupleTupleAllocatorCopyableAny::size(&raw const (*this).seeds)
                .wrapping_add(VectorSimd128ArrayTupleAllocator::size(seeds)),
        );
        for seed in rt::each(
            VectorSimd128ArrayTupleAllocator::begin_const(seeds).__i,
            VectorSimd128ArrayTupleAllocator::end_const(seeds).__i,
        ) {
            let mut corpus_value = rt::room!(optional_2<TupleCopyableAnyCopyableAnyTupleCopyableAny, OptionalMoveBaseCopyableAnyTupleTupleI32>);
            AggregateOfImplSimd128ArrayAggregateOfImpl::from_value(&raw mut corpus_value, Self::derived(this), seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !OptionalStorageBaseCopyableAnyTupleTupleI32::has_value_2(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            AggregateOfImplSimd128ArrayAggregateOfImpl::validate_corpus_value::<(), ()>(&raw mut valid, Self::derived(this), optional_2::<TupleCopyableAnyCopyableAnyTupleCopyableAny, OptionalMoveBaseCopyableAnyTupleTupleI32>::deref_mut_2(&raw mut corpus_value));
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit(seed, &raw const valid);
            }
            VectorCopyableAnyTupleTupleAllocatorCopyableAny::push_back_move_copyable_any(&raw mut (*this).seeds, optional_2::<TupleCopyableAnyCopyableAnyTupleCopyableAny, OptionalMoveBaseCopyableAnyTupleTupleI32>::deref_mut_8(&raw mut corpus_value));
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_simd128(
        ret: *mut optional_2<TupleCopyableAnyCopyableAnyTupleCopyableAny, OptionalMoveBaseCopyableAnyTupleTupleI32>,
        this: *mut Self,
        mut prng: BitGenRef,
    ) {
        if !eq::<function<*mut VectorSimd128ArrayTupleAllocator>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, VectorSimd128ArrayTupleAllocator);
                invoke_fn::<VectorSimd128ArrayTupleAllocator>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_simd128(this, t.live());
            }
            <function<*mut VectorSimd128ArrayTupleAllocator>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if VectorCopyableAnyTupleTupleAllocatorCopyableAny::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            *ret = optional_2::<TupleCopyableAnyCopyableAnyTupleCopyableAny, OptionalMoveBaseCopyableAnyTupleTupleI32>::from_nullopt_t(NULLOPT);
            return;
        }
        *ret = optional_2::<TupleCopyableAnyCopyableAnyTupleCopyableAny, OptionalMoveBaseCopyableAnyTupleTupleI32>::from_v_ref(VectorCopyableAnyTupleTupleAllocatorCopyableAny::index(&raw mut (*this).seeds, uniform_bit_gen_ref_u32(&raw mut prng, 0, VectorCopyableAnyTupleTupleAllocatorCopyableAny::size(&raw const (*this).seeds))));
    }
}

pub type DomainBaseI32SetTupleAggregateOfImpl = DomainBase<
    AggregateOfImplI32SetAssociativeContainerOfImpl,
    tuple_2<SetI32Allocator, SetI32Allocator>,
    tuple_2<ListI32Allocator, ListI32Allocator>,
>;

impl<ValueType: Copy, const N: i32, T: Copy, U: Copy>
    DomainBase<
        AggregateOfImpl<ValueType, N, T, T, list<U, allocator<U>>>,
        ValueType,
        tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Destroy,
    {
        <function<*mut vector<ValueType, allocator<ValueType>>>>::destroy(&raw mut (*this).seed_provider);
        vector::<
            tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>,
            allocator<tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>>,
        >::destroy_9(&raw mut (*this).seeds);
    }

    #[inline]
    pub unsafe fn with_seeds_vector_5<V: Copy, W: Copy>(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut AggregateOfImpl<ValueType, N, T, T, list<U, allocator<U>>>
    where
        __split_buffer<tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>>: rt::Destroy,
        optional_2<
            tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>,
            __optional_move_base<
                tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>,
                __optional_destruct_base<tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>>,
            >,
        >: rt::Destroy,
        tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>: rt::Destroy
            + ConstructCopy<
                *mut tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>,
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
                0,
            >,
        optional_2<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >: rt::Destroy,
        AggregateOfImpl<ValueType, N, T, T, list<U, allocator<U>>>:
            ValidateCorpusValue<tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>, (), (), (), (), ()>,
        *const ValueType: BindAggregate<tuple_2<*const V, *const V>>,
        ContainerOfImplBase<T, V, W, list<U, allocator<U>>>: container_of_impl::FromValue<list<U, allocator<U>>, V>,
        AutodetectAggregatePrinter: PrintUserValue<ValueType>,
    {
        vector::<
            tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>,
            allocator<tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>>,
        >::reserve_10(
            &raw mut (*this).seeds,
            vector::<
                tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>,
                allocator<tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>>,
            >::size(&raw const (*this).seeds)
            .wrapping_add(vector::<ValueType, allocator<ValueType>>::size(seeds)),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin_const(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end_const(seeds).__i,
        ) {
            let mut corpus_value = rt::room::<
                optional_2<
                    tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>,
                    __optional_move_base<
                        tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>,
                        __optional_destruct_base<tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>>,
                    >,
                >,
            >();
            <AggregateOfImpl<ValueType, N, T, T, list<U, allocator<U>>>>::from_value::<V, W>(
                &raw mut corpus_value,
                Self::derived(this),
                seed,
            );
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !__optional_storage_base::<
                tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>,
                __optional_destruct_base<tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>>,
            >::has_value_2(&raw const corpus_value.base.base.base.base.base)
            {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            <AggregateOfImpl<ValueType, N, T, T, list<U, allocator<U>>> as ValidateCorpusValue<
                tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>,
                (),
                (),
                (),
                (),
                (),
            >>::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                optional_2::<
                    tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>,
                    __optional_move_base<
                        tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>,
                        __optional_destruct_base<tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>>,
                    >,
                >::deref_mut(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<
                tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>,
                allocator<tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>>,
            >::push_back_move_list_tuple_move(
                &raw mut (*this).seeds,
                optional_2::<
                    tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>,
                    __optional_move_base<
                        tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>,
                        __optional_destruct_base<tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>>,
                    >,
                >::deref_mut_6(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }
}

pub type DomainBaseStringTupleAggregateOfImplString = DomainBase<
    AggregateOfImplStringSequenceContainerOfImpl,
    TupleStringBasicStringString,
    TupleStringBasicStringString,
    VectorStringTupleAllocatorString,
    VectorStringTupleAllocatorString,
>;

pub type DomainBaseStringTupleAggregateOfImplU8 =
    DomainBase<AggregateOfImplPatternNodeU8, TupleFlagsFlagsU8, TupleCopyableAnyASTNode_2>;

pub type DomainBaseStringTupleAggregateOfImplU16 =
    DomainBase<AggregateOfImplPatternNodeU16, TupleFlagsFlagsU16, TupleCopyableAnyASTNode_2>;

pub type DomainBaseStringTupleAggregateOfImplVoid = DomainBase<
    AggregateOfImplStringArbitraryImplStringTuple,
    tuple<basic_string<i8>>,
    tuple<basic_string<i8>>,
    VectorStringTupleAllocatorI8Allocator,
    VectorStringTupleAllocatorI8Allocator,
>;

pub type DomainBaseStringTupleAggregateOfImplValue =
    DomainBase<AggregateOfImplFn, tuple<basic_string<i8>>, tuple<tuple<CopyableAny>>>;

pub type DomainBaseI32VectorTupleAggregateOfImpl = DomainBase<
    AggregateOfImplI32VectorSequenceContainerOfImpl,
    tuple_2<VectorI32Allocator, i32>,
    tuple_2<VectorI32Allocator, i32>,
    VectorI32VectorTupleAllocator,
    VectorI32VectorTupleAllocator,
>;

impl<ValueType: Copy, const N: i32, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    DomainBase<
        AggregateOfImpl<ValueType, N, SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>, Y, V, Z>,
        ValueType,
        tuple_2<V, Z>,
        vector<tuple_2<V, Z>, allocator<tuple_2<V, Z>>>,
        vector<ValueType, allocator<ValueType>>,
    >
{
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Destroy,
        V: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        <function<*mut vector<ValueType, allocator<ValueType>>>>::destroy(&raw mut (*this).seed_provider);
        vector::<tuple_2<V, Z>, allocator<tuple_2<V, Z>>>::destroy_10(&raw mut (*this).seeds);
    }
}

pub type DomainBaseModuleVectorTupleAggregateOfImpl =
    DomainBase<AggregateOfImplModule, tuple<VectorModuleAllocator>, tuple<ListCopyableAny>>;

pub type DomainBaseModuleGraphSpecTupleAggregateOfImpl =
    DomainBase<AggregateOfImplModuleGraphSpec, tuple<ModuleGraphSpec>, tuple<TupleElementOfImplCorpusTypeListU8>>;

impl DomainBaseModuleGraphSpecTupleAggregateOfImpl {
    #[inline]
    pub unsafe fn destroy_yes(this: *mut Self) {
        <function<*mut VectorModuleGraphSpecTupleAllocator>>::destroy(&raw mut (*this).seed_provider);
        VectorTupleListTupleListTupleTupleAllocator::destroy_u8_tuple_list_tuple_list_tuple_tuple(
            &raw mut (*this).seeds,
        );
    }

    #[inline]
    pub unsafe fn with_seeds_module_graph_spec_tuple_aggregate_of_impl(
        this: *mut Self,
        seeds: *const VectorModuleGraphSpecTupleAllocator,
    ) -> *mut AggregateOfImplModuleGraphSpec {
        VectorTupleListTupleListTupleTupleAllocator::reserve_tuple(
            &raw mut (*this).seeds,
            VectorTupleListTupleListTupleTupleAllocator::size(&raw const (*this).seeds)
                .wrapping_add(VectorModuleGraphSpecTupleAllocator::size(seeds)),
        );
        for seed in rt::each(
            VectorModuleGraphSpecTupleAllocator::begin_const(seeds).__i,
            VectorModuleGraphSpecTupleAllocator::end_const(seeds).__i,
        ) {
            let mut corpus_value = rt::room!(OptionalU8TupleListTupleListTupleTuple);
            AggregateOfImplModuleGraphSpec::from_value_tuple(&raw mut corpus_value, Self::derived(this), seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !OptionalStorageBaseU8TupleListTupleListTupleTuple::has_value_2(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            AggregateOfImplModuleGraphSpec::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                OptionalU8TupleListTupleListTupleTuple::deref_mut_2(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit(seed, &raw const valid);
            }
            VectorTupleListTupleListTupleTupleAllocator::push_back_move_u8_tuple_list_tuple_list_tuple_tuple(
                &raw mut (*this).seeds,
                OptionalU8TupleListTupleListTupleTuple::deref_mut_8(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }
}

pub type DomainBaseWasmOpcodeTupleAggregateOfImplBool =
    DomainBase<AggregateOfImplWasmOpcodeBool, TupleSimd128ArraySimd128, TupleCopyableAnyTupleCopyableAny>;

impl DomainBaseWasmOpcodeTupleAggregateOfImplBool {
    #[inline]
    pub unsafe fn destroy_simd128(this: *mut Self) {
        <function<*mut VectorWasmOpcodeSimd128>>::destroy(&raw mut (*this).seed_provider);
        VectorElementOfImplCorpusTypeTupleAllocatorBool::destroy_element_of_impl_corpus_type_tuple(
            &raw mut (*this).seeds,
        );
    }

    #[inline]
    pub unsafe fn with_seeds_wasm_opcode(
        this: *mut Self,
        seeds: *const VectorWasmOpcodeSimd128,
    ) -> *mut AggregateOfImplWasmOpcodeBool {
        VectorElementOfImplCorpusTypeTupleAllocatorBool::reserve_element_of_impl_corpus_type(
            &raw mut (*this).seeds,
            VectorElementOfImplCorpusTypeTupleAllocatorBool::size(&raw const (*this).seeds)
                .wrapping_add(VectorWasmOpcodeSimd128::size(seeds)),
        );
        for seed in
            rt::each(VectorWasmOpcodeSimd128::begin_const(seeds).__i, VectorWasmOpcodeSimd128::end_const(seeds).__i)
        {
            let mut corpus_value = rt::room!(optional_2<TupleCopyableAnyTupleCopyableAny, OptionalMoveBaseElementOfImplCorpusTypeTupleBool>);
            AggregateOfImplWasmOpcodeBool::from_value(&raw mut corpus_value, Self::derived(this), seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !OptionalStorageBaseElementOfImplCorpusTypeTupleBool::has_value_2(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            AggregateOfImplWasmOpcodeBool::validate_corpus_value::<(), ()>(&raw mut valid, Self::derived(this), optional_2::<TupleCopyableAnyTupleCopyableAny, OptionalMoveBaseElementOfImplCorpusTypeTupleBool>::deref_mut_2(&raw mut corpus_value));
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit(seed, &raw const valid);
            }
            VectorElementOfImplCorpusTypeTupleAllocatorBool::push_back_move_element_of_impl_corpus_type(&raw mut (*this).seeds, optional_2::<TupleCopyableAnyTupleCopyableAny, OptionalMoveBaseElementOfImplCorpusTypeTupleBool>::deref_mut_8(&raw mut corpus_value));
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_wasm_opcode_tuple_aggregate_of_impl(
        ret: *mut optional_2<TupleCopyableAnyTupleCopyableAny, OptionalMoveBaseElementOfImplCorpusTypeTupleBool>,
        this: *mut Self,
        mut prng: BitGenRef,
    ) {
        if !eq::<function<*mut VectorWasmOpcodeSimd128>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, VectorWasmOpcodeSimd128);
                invoke_fn::<VectorWasmOpcodeSimd128>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_wasm_opcode(this, t.live());
            }
            <function<*mut VectorWasmOpcodeSimd128>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if VectorElementOfImplCorpusTypeTupleAllocatorBool::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            *ret = optional_2::<TupleCopyableAnyTupleCopyableAny, OptionalMoveBaseElementOfImplCorpusTypeTupleBool>::from_nullopt_t(NULLOPT);
            return;
        }
        *ret = optional_2::<TupleCopyableAnyTupleCopyableAny, OptionalMoveBaseElementOfImplCorpusTypeTupleBool>::from_v_ref(VectorElementOfImplCorpusTypeTupleAllocatorBool::index(&raw mut (*this).seeds, uniform_bit_gen_ref_u32(&raw mut prng, 0, VectorElementOfImplCorpusTypeTupleAllocatorBool::size(&raw const (*this).seeds))));
    }
}

pub type DomainBaseWasmOpcodeTupleAggregateOfImplWasmOpcode =
    DomainBase<AggregateOfImplWasmOpcode, TupleFloat32_2, TupleCopyableAnyElementOfImplCorpusType_2>;

impl DomainBaseWasmOpcodeTupleAggregateOfImplWasmOpcode {
    #[inline]
    pub unsafe fn destroy_float32(this: *mut Self) {
        <function<*mut VectorWasmOpcodeFloat32>>::destroy(&raw mut (*this).seed_provider);
        VectorElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::destroy_element_of_impl_corpus_type_tuple(&raw mut (*this).seeds);
    }

    #[inline]
    pub unsafe fn with_seeds_wasm_opcode(
        this: *mut Self,
        seeds: *const VectorWasmOpcodeFloat32,
    ) -> *mut AggregateOfImplWasmOpcode {
        VectorElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::reserve_element_of_impl_corpus_type(&raw mut (*this).seeds, VectorElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::size(&raw const (*this).seeds).wrapping_add(VectorWasmOpcodeFloat32::size(seeds)));
        for seed in
            rt::each(VectorWasmOpcodeFloat32::begin_const(seeds).__i, VectorWasmOpcodeFloat32::end_const(seeds).__i)
        {
            let mut corpus_value = rt::room!(optional_2<TupleCopyableAnyElementOfImplCorpusType_2, OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny>);
            AggregateOfImplWasmOpcode::from_value_wasm_opcode(&raw mut corpus_value, Self::derived(this), seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAny::has_value_2(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            AggregateOfImplWasmOpcode::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                optional_2::<
                    TupleCopyableAnyElementOfImplCorpusType_2,
                    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny,
                >::deref_mut(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit(seed, &raw const valid);
            }
            VectorElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeTupleCopyableAny::push_back_move_element_of_impl_corpus_type(&raw mut (*this).seeds, optional_2::<TupleCopyableAnyElementOfImplCorpusType_2, OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny>::deref_mut_6(&raw mut corpus_value));
        }
        Self::derived(this)
    }
}

pub type DomainBaseWasmOpcodeTupleAggregateOfImplFloat32 = DomainBase<
    AggregateOfImplWasmOpcodeWasmOpcode,
    tuple_2<WasmOpcode, Float32>,
    tuple_2<ElementOfImplCorpusType, CopyableAny>,
>;

impl DomainBaseWasmOpcodeTupleAggregateOfImplFloat32 {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        <function<*mut VectorWasmOpcode>>::destroy(&raw mut (*this).seed_provider);
        VectorElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny::destroy_element_of_impl_corpus_type_tuple(&raw mut (*this).seeds);
    }

    #[inline]
    pub unsafe fn with_seeds_wasm_opcode(
        this: *mut Self,
        seeds: *const VectorWasmOpcode,
    ) -> *mut AggregateOfImplWasmOpcodeWasmOpcode {
        VectorElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny::reserve_element_of_impl_corpus_type(&raw mut (*this).seeds, VectorElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny::size(&raw const (*this).seeds).wrapping_add(VectorWasmOpcode::size(seeds)));
        for seed in rt::each(VectorWasmOpcode::begin_const(seeds).__i, VectorWasmOpcode::end_const(seeds).__i) {
            let mut corpus_value = rt::room!(OptionalElementOfImplCorpusTypeTupleCopyableAny);
            AggregateOfImplWasmOpcodeWasmOpcode::from_value::<(), ()>(&raw mut corpus_value, Self::derived(this), seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAny_2::has_value_2(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            AggregateOfImplWasmOpcodeWasmOpcode::validate_corpus_value_element_of_impl_corpus_type(
                &raw mut valid,
                Self::derived(this),
                OptionalElementOfImplCorpusTypeTupleCopyableAny::deref_mut(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit(seed, &raw const valid);
            }
            VectorElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusTypeCopyableAny::push_back_move_element_of_impl_corpus_type(&raw mut (*this).seeds, OptionalElementOfImplCorpusTypeTupleCopyableAny::deref_mut_6(&raw mut corpus_value));
        }
        Self::derived(this)
    }
}

pub type DomainBaseWasmOpcodeTupleAggregateOfImplFuzzBinopOp = DomainBase<
    AggregateOfImplWasmOpcodeFuzzBinopOp,
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
    TupleElementOfImplCorpusTypeCopyableAny_2,
>;

impl DomainBaseWasmOpcodeTupleAggregateOfImplFuzzBinopOp {
    #[inline]
    pub unsafe fn destroy_wasm_opcode(this: *mut Self) {
        <function<*mut VectorWasmOpcodeFuzzBinopOp>>::destroy(&raw mut (*this).seed_provider);
        VectorElementOfImplCorpusTypeTupleAllocatorCopyableAny::destroy_element_of_impl_corpus_type_tuple(
            &raw mut (*this).seeds,
        );
    }

    #[inline]
    pub unsafe fn with_seeds_wasm_opcode(
        this: *mut Self,
        seeds: *const VectorWasmOpcodeFuzzBinopOp,
    ) -> *mut AggregateOfImplWasmOpcodeFuzzBinopOp {
        VectorElementOfImplCorpusTypeTupleAllocatorCopyableAny::reserve_element_of_impl_corpus_type(
            &raw mut (*this).seeds,
            VectorElementOfImplCorpusTypeTupleAllocatorCopyableAny::size(&raw const (*this).seeds)
                .wrapping_add(VectorWasmOpcodeFuzzBinopOp::size(seeds)),
        );
        for seed in rt::each(
            VectorWasmOpcodeFuzzBinopOp::begin_const(seeds).__i,
            VectorWasmOpcodeFuzzBinopOp::end_const(seeds).__i,
        ) {
            let mut corpus_value = rt::room!(optional_2<TupleElementOfImplCorpusTypeCopyableAny_2, OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_3>);
            AggregateOfImplWasmOpcodeFuzzBinopOp::from_value(&raw mut corpus_value, Self::derived(this), seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAny_3::has_value_2(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            AggregateOfImplWasmOpcodeFuzzBinopOp::validate_corpus_value::<(), ()>(
                &raw mut valid,
                Self::derived(this),
                optional_2::<
                    TupleElementOfImplCorpusTypeCopyableAny_2,
                    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_3,
                >::deref_mut(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit(seed, &raw const valid);
            }
            VectorElementOfImplCorpusTypeTupleAllocatorCopyableAny::push_back_move_element_of_impl_corpus_type(
                &raw mut (*this).seeds,
                optional_2::<
                    TupleElementOfImplCorpusTypeCopyableAny_2,
                    OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAny_3,
                >::deref_mut_6(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }
}

pub type DomainBaseWasmOpcodeTupleAggregateOfImplSimd128 = DomainBase<
    AggregateOfImplWasmOpcodeSimd128,
    TupleWasmOpcodeSimd128Simd128,
    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
>;

pub type DomainBaseWasmOpcodeTupleAggregateOfImplWasmOpcodeElementOfImpl = DomainBase<
    AggregateOfImplWasmOpcodeWasmOpcodeElementOfImpl,
    TupleWasmOpcodeWasmOpcodeSimd128,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
>;

pub type DomainBaseDriverActionSpecAggregateOfImpl =
    DomainBase<AggregateOfImplDriverActionKind, DriverActionSpec, tuple_2<ElementOfImplCorpusType, u8>>;

pub type DomainBaseEdgeSpecAggregateOfImpl =
    DomainBase<AggregateOfImplU8ArbitraryImpl, EdgeSpec, tuple_2<u8, ElementOfImplCorpusType>>;

pub type DomainBaseModuleGraphSpecAggregateOfImpl =
    DomainBase<AggregateOfImplSourceModuleSpec, ModuleGraphSpec, TupleElementOfImplCorpusTypeListU8>;

impl DomainBaseModuleGraphSpecAggregateOfImpl {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type_tuple_list(this: *mut Self) {
        <function<*mut VectorModuleGraphSpecAllocator>>::destroy(&raw mut (*this).seed_provider);
        VectorU8TupleListTupleListTupleAllocator::destroy_u8_tuple_list_tuple_list_tuple(&raw mut (*this).seeds);
    }

    #[inline]
    pub unsafe fn with_seeds_module_graph_spec_aggregate_of_impl(
        this: *mut Self,
        seeds: *const VectorModuleGraphSpecAllocator,
    ) -> *mut AggregateOfImplSourceModuleSpec {
        VectorU8TupleListTupleListTupleAllocator::reserve_u8(
            &raw mut (*this).seeds,
            VectorU8TupleListTupleListTupleAllocator::size(&raw const (*this).seeds)
                .wrapping_add(VectorModuleGraphSpecAllocator::size(seeds)),
        );
        for seed in rt::each(
            VectorModuleGraphSpecAllocator::begin_const(seeds).__i,
            VectorModuleGraphSpecAllocator::end_const(seeds).__i,
        ) {
            let mut corpus_value =
                rt::room!(optional_2<TupleElementOfImplCorpusTypeListU8, OptionalMoveBaseU8TupleListTupleListTuple>);
            AggregateOfImplSourceModuleSpec::from_value::<()>(&raw mut corpus_value, Self::derived(this), seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !OptionalStorageBaseU8TupleListTupleListTuple::has_value_2(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    Self::report_bad_seed_and_exit_2(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            AggregateOfImplSourceModuleSpec::validate_corpus_value(&raw mut valid, Self::derived(this), optional_2::<TupleElementOfImplCorpusTypeListU8, OptionalMoveBaseU8TupleListTupleListTuple>::deref_mut_2(&raw mut corpus_value));
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit_2(seed, &raw const valid);
            }
            VectorU8TupleListTupleListTupleAllocator::push_back_move_u8_tuple_list_tuple_list_tuple(&raw mut (*this).seeds, optional_2::<TupleElementOfImplCorpusTypeListU8, OptionalMoveBaseU8TupleListTupleListTuple>::deref_mut_8(&raw mut corpus_value));
        }
        Self::derived(this)
    }
}

pub type DomainBaseSourceModuleSpecAggregateOfImpl =
    DomainBase<AggregateOfImplEdgeSpec, SourceModuleSpec, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8>;

pub type DomainBaseStmtSpecAggregateOfImpl =
    DomainBase<AggregateOfImplWrapperKind, StmtSpec, TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2>;

pub type DomainBaseThenExportSpec =
    DomainBase<AggregateOfImplThenSettleKind, ThenExportSpec, TupleElementOfImplCorpusTypeElementOfImplCorpusType_3>;

pub type DomainBaseArrayType = DomainBase<
    AggregateOfImplFieldTypeAggregateOfImpl,
    ArrayType,
    TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
>;

pub type DomainBaseFieldTypeAggregateOfImpl =
    DomainBase<AggregateOfImplConstructorOfClosure, FieldType, tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>>;

pub type DomainBaseFunctionTypeAggregateOfImpl = DomainBase<
    AggregateOfImplValType,
    FunctionType,
    tuple_2<
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    >,
>;

pub type DomainBaseModuleAggregateOfImpl = DomainBase<AggregateOfImplRecursionGroup, Module, tuple<ListTuple>>;

pub type DomainBaseNumTypeAggregateOfImpl = DomainBase<AggregateOfImplValueType, NumType, tuple<usize>>;

pub type DomainBaseRecursionGroupAggregateOfImpl =
    DomainBase<AggregateOfImplSubType, RecursionGroup, tuple_2<ListVariant, ElementOfImplCorpusType>>;

pub type DomainBaseStructType = DomainBase<
    AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
    StructType,
    tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
>;

impl DomainBaseStructType {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type_tuple_variant_tuple_variant_tuple_allocator(this: *mut Self) {
        <function<*mut VectorStructType>>::destroy(&raw mut (*this).seed_provider);
        VectorVariantTupleVariantTupleListTupleAllocator::destroy_tuple_variant_tuple_variant_tuple_list_tuple(
            &raw mut (*this).seeds,
        );
    }

    #[inline]
    pub unsafe fn with_seeds_struct_type(
        this: *mut Self,
        seeds: *const VectorStructType,
    ) -> *mut AggregateOfImplFieldTypeVectorSequenceContainerOfImpl {
        VectorVariantTupleVariantTupleListTupleAllocator::reserve_variant_tuple_variant_tuple_list_tuple_allocator(
            &raw mut (*this).seeds,
            VectorVariantTupleVariantTupleListTupleAllocator::size(&raw const (*this).seeds)
                .wrapping_add(VectorStructType::size(seeds)),
        );
        for seed in rt::each(VectorStructType::begin_const(seeds).__i, VectorStructType::end_const(seeds).__i) {
            let mut corpus_value = rt::room!(OptionalTupleVariantTupleVariantTupleListTuple);
            AggregateOfImplFieldTypeVectorSequenceContainerOfImpl::from_value(
                &raw mut corpus_value,
                Self::derived(this),
                seed,
            );
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !OptionalStorageBaseTupleVariantTupleVariantTupleListTuple::has_value_2(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            AggregateOfImplFieldTypeVectorSequenceContainerOfImpl::validate_corpus_value_tuple::<
                VectorFieldTypeAllocator,
                AggregateOfImplConstructorOfClosure,
                bool,
                optional<bool>,
            >(
                &raw mut valid,
                Self::derived(this),
                OptionalTupleVariantTupleVariantTupleListTuple::deref_mut(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit(seed, &raw const valid);
            }
            VectorVariantTupleVariantTupleListTupleAllocator::push_back_move_tuple_variant_tuple_variant_tuple_list_tuple(&raw mut (*this).seeds, OptionalTupleVariantTupleVariantTupleListTuple::deref_mut_6(&raw mut corpus_value));
        }
        Self::derived(this)
    }
}

pub type DomainBaseBoolArbitraryImpl =
    DomainBase<ArbitraryImplBool, bool, bool, VectorBoolAllocator, VectorBoolAllocator>;

pub type DomainBaseI8ArbitraryImpl = DomainBase<ArbitraryImpl<i8>, i8, i8, VectorI8Allocator, VectorI8Allocator>;

pub type DomainBaseF64 = DomainBase<ArbitraryImplF64, f64, f64, VectorF64Allocator, VectorF64Allocator>;

pub type DomainBaseI32ArbitraryImpl = DomainBase<ArbitraryImpl<i32>, i32, i32, VectorI32Allocator, VectorI32Allocator>;

pub type DomainBaseU8ArbitraryImpl = DomainBase<ArbitraryImpl<u8>, u8, u8, VectorWasmType, VectorWasmType>;

pub type DomainBaseU32ArbitraryImpl = DomainBase<ArbitraryImpl<u32>, u32, u32, VectorU32Allocator, VectorU32Allocator>;

pub type DomainBaseU16ArbitraryImpl = DomainBase<ArbitraryImpl<u16>, u16, u16, VectorU16Allocator, VectorU16Allocator>;

pub type DomainBaseStringMapAssociativeContainerOfImpl = DomainBase<
    AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
    MapValueString,
    ListString,
>;

pub type DomainBaseI32SetAssociativeContainerOfImpl =
    DomainBase<AssociativeContainerOfImplI32, SetI32Allocator, ListI32Allocator>;

impl<Derived: Copy, ValueType: Copy, T: Copy> DomainBase<Derived, ValueType, list<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_5(this: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Destroy,
    {
        <function<*mut vector<ValueType, allocator<ValueType>>>>::destroy(&raw mut (*this).seed_provider);
        vector::<list<T, allocator<T>>, allocator<list<T, allocator<T>>>>::destroy_4(&raw mut (*this).seeds);
    }

    #[inline]
    pub unsafe fn with_seeds_vector_15<U: Copy>(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<list<T, allocator<T>>>: rt::Destroy,
        optional_2<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >: rt::Destroy,
        ContainerOfImplBase<Derived, ValueType, U, list<T, allocator<T>>>: container_of_impl::FromValue<list<T, allocator<T>>, ValueType>
            + container_of_impl::ValidateCorpusValue<list<T, allocator<T>>>,
        Self: ReportBadSeedAndExit<ValueType>,
    {
        vector::<list<T, allocator<T>>, allocator<list<T, allocator<T>>>>::reserve_9(
            &raw mut (*this).seeds,
            vector::<list<T, allocator<T>>, allocator<list<T, allocator<T>>>>::size(&raw const (*this).seeds)
                .wrapping_add(vector::<ValueType, allocator<ValueType>>::size(seeds)),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin_const(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end_const(seeds).__i,
        ) {
            let mut corpus_value = rt::room::<
                optional_2<
                    list<T, allocator<T>>,
                    __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
                >,
            >();
            <ContainerOfImplBase<Derived, ValueType, U, list<T, allocator<T>>> as container_of_impl::FromValue<
                list<T, allocator<T>>,
                ValueType,
            >>::from_value(
                &raw mut corpus_value,
                Self::derived(this) as *const ContainerOfImplBase<Derived, ValueType, U, list<T, allocator<T>>>,
                seed,
            );
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !__optional_storage_base::<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>::has_value_2(&raw const corpus_value.base.base.base.base.base) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(t.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"Seed could not be converted to the internal corpus value".as_ptr(), __size: 56, _of: std::marker::PhantomData }, SourceLocation::current(rt::zeroed!(PrivateTag), 190, c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr()));
                    <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            <ContainerOfImplBase<Derived, ValueType, U, list<T, allocator<T>>> as container_of_impl::ValidateCorpusValue<list<T, allocator<T>>>>::validate_corpus_value(&raw mut valid, Self::derived(this) as *const ContainerOfImplBase<Derived, ValueType, U, list<T, allocator<T>>>, optional_2::<list<T, allocator<T>>, __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>>::deref_mut(&raw mut corpus_value));
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<list<T, allocator<T>>, allocator<list<T, allocator<T>>>>::push_back_move_list_move_2(
                &raw mut (*this).seeds,
                optional_2::<
                    list<T, allocator<T>>,
                    __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
                >::deref_mut_6(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }
}

pub type DomainBaseFlagBitFlagCombinationOfImpl =
    DomainBase<BitFlagCombinationOfImpl, Flag, Flag, VectorI32Allocator, VectorI32Allocator>;

impl<Derived: Copy, CorpusType: Copy>
    DomainBase<Derived, Flag, CorpusType, vector<CorpusType, allocator<CorpusType>>, VectorI32Allocator>
{
    #[inline]
    pub unsafe fn new_move_domain_base_move(p1: *mut Self) -> Self {
        Self {
            seeds: vector::<CorpusType, allocator<CorpusType>>::new_move(&raw mut (*p1).seeds),
            seed_provider: <function<*mut VectorI32Allocator>>::new_move_fn(&raw mut (*p1).seed_provider),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_copy_domain_base(this: *mut Self, p1: *const Self)
    where
        VectorConstructTransaction<CorpusType, allocator<CorpusType>, vector<CorpusType, allocator<CorpusType>>>:
            rt::Destroy,
    {
        vector::<CorpusType, allocator<CorpusType>>::construct_copy(&raw mut (*this).seeds, &raw const (*p1).seeds);
        (*this).seed_provider = <function<*mut VectorI32Allocator>>::new_copy_fn(&raw const (*p1).seed_provider);
    }

    #[inline]
    pub unsafe fn destroy_6(this: *mut Self) {
        <function<*mut VectorI32Allocator>>::destroy_fn(&raw mut (*this).seed_provider);
        vector::<CorpusType, allocator<CorpusType>>::destroy(&raw mut (*this).seeds);
    }

    #[inline]
    pub unsafe fn new_2() -> Self
    where
        DomainModel<Derived, Flag>: rt::Destroy + Construct_3<Derived>,
    {
        let this = Self {
            seeds: vector::<CorpusType, allocator<CorpusType>>::new(),
            seed_provider: <function<*mut VectorI32Allocator>>::new_fn(),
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
                rt::temp!(t, DomainModel<Derived, Flag>);
                <DomainModel<Derived, Flag> as Construct_3<Derived>>::construct(t.p(), domain);
                t.live();
            }
        }
        this
    }

    #[inline]
    pub unsafe fn report_bad_seed_and_exit_flag(seed: *const Flag, status: *const Status) {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, basic_string<i8>);
            f_print_f::<524292, basic_string<i8>>(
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
            FormatRawSink::new::<basic_ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        f_print_f_io_file(*stderr.p(), &bind::FormatSpecTemplate::new(c"}\n".as_ptr()));
        exit(1)
    }
}

pub type DomainBaseValueElementOfImpl = DomainBase<ElementOfImpl<Value>, Value, ElementOfImplCorpusType>;

pub type DomainBaseBoolElementOfImpl = DomainBase<
    ElementOfImpl<bool, VectorBoolAllocator>,
    bool,
    ElementOfImplCorpusType,
    VectorElementOfImplCorpusTypeAllocator,
    VectorBoolAllocator,
>;

pub type DomainBaseI8ElementOfImpl = DomainBase<ElementOfImpl<i8>, i8, ElementOfImplCorpusType>;

pub type DomainBaseI32ElementOfImpl = DomainBase<ElementOfImpl<i32>, i32, ElementOfImplCorpusType>;

pub type DomainBaseU8VectorElementOfImpl =
    DomainBase<ElementOfImpl<VectorWasmType>, VectorWasmType, ElementOfImplCorpusType>;

pub type DomainBaseU16VectorElementOfImpl =
    DomainBase<ElementOfImpl<VectorU16Allocator>, VectorU16Allocator, ElementOfImplCorpusType>;

pub type DomainBaseU32ElementOfImpl = DomainBase<ElementOfImpl<u32>, u32, ElementOfImplCorpusType>;

pub type DomainBaseDefaultExportKind =
    DomainBase<ElementOfImpl<DefaultExportKind>, DefaultExportKind, ElementOfImplCorpusType>;

pub type DomainBaseDriverActionKind =
    DomainBase<ElementOfImpl<DriverActionKind>, DriverActionKind, ElementOfImplCorpusType>;

pub type DomainBaseEdgeKind = DomainBase<ElementOfImpl<EdgeKind>, EdgeKind, ElementOfImplCorpusType>;

pub type DomainBaseOpKind = DomainBase<ElementOfImpl<OpKind>, OpKind, ElementOfImplCorpusType>;

pub type DomainBaseSyntheticModuleKindElementOfImpl =
    DomainBase<ElementOfImpl<SyntheticModuleKind>, SyntheticModuleKind, ElementOfImplCorpusType>;

pub type DomainBaseThenSettleKind = DomainBase<ElementOfImpl<ThenSettleKind>, ThenSettleKind, ElementOfImplCorpusType>;

pub type DomainBaseWrapperKind = DomainBase<ElementOfImpl<WrapperKind>, WrapperKind, ElementOfImplCorpusType>;

pub type DomainBaseSharedFlag =
    DomainBase<ElementOfImplSharedFlag, StrongAlias<SharedFlagTag, bool>, ElementOfImplCorpusType>;

pub type DomainBaseFuzzExtMulPairwiseTreeElementOfImpl =
    DomainBase<ElementOfImpl<FuzzExtMulPairwiseTree>, FuzzExtMulPairwiseTree, ElementOfImplCorpusType>;

pub type DomainBaseGenericKindElementOfImpl =
    DomainBase<ElementOfImplGenericKind, GenericKind, ElementOfImplCorpusType>;

impl DomainBaseGenericKindElementOfImpl {
    #[inline]
    pub unsafe fn new_move_generic_kind(p1: *mut Self) -> Self {
        Self {
            seeds: VectorElementOfImplCorpusTypeAllocator::new_move(&raw mut (*p1).seeds),
            seed_provider: <function<*mut VectorU32Allocator>>::new_move_fn(&raw mut (*p1).seed_provider),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_copy_generic_kind(this: *mut Self, p1: *const Self) {
        VectorElementOfImplCorpusTypeAllocator::construct_copy(&raw mut (*this).seeds, &raw const (*p1).seeds);
        (*this).seed_provider = <function<*mut VectorU32Allocator>>::new_copy_fn(&raw const (*p1).seed_provider);
    }

    #[inline]
    pub unsafe fn destroy_generic_kind(this: *mut Self) {
        <function<*mut VectorU32Allocator>>::destroy_fn(&raw mut (*this).seed_provider);
        VectorElementOfImplCorpusTypeAllocator::destroy(&raw mut (*this).seeds);
    }

    #[inline]
    pub unsafe fn new_generic_kind() -> Self {
        let this = Self {
            seeds: VectorElementOfImplCorpusTypeAllocator::new(),
            seed_provider: <function<*mut VectorU32Allocator>>::new_fn(),
            _of: std::marker::PhantomData,
        };
        // Check that the interface of `Derived` matches the requirements for a
        // domain implementation. We check these inside the constructor of
        // `DomainBase`, where `Derived` is already fully defined. If we try to
        // check them at class scope we would see an incomplete `Derived` class and
        // the checks would not work.
        // Check that `Derived` type-checks against the type-erased `Domain<T>`
        // interface by forcing the `DomainModel` template specialization.
        let domain: *mut ElementOfImplGenericKind = std::ptr::null_mut::<ElementOfImplGenericKind>();
        if !domain.is_null() {
            {
                rt::temp!(t, DomainModelGenericKind);
                DomainModelGenericKind::construct(t.p(), domain);
                t.live();
            }
        }
        this
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_generic_kind(this: *mut Self, mut prng: BitGenRef) -> optional<usize> {
        if !eq::<function<*mut VectorU32Allocator>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, VectorU32Allocator);
                invoke_fn::<VectorU32Allocator>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_vector_17(this, t.live());
            }
            <function<*mut VectorU32Allocator>>::assign_mutrtcvoid_fn(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if VectorElementOfImplCorpusTypeAllocator::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        optional::from_v_ref(*VectorElementOfImplCorpusTypeAllocator::index(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(
                &raw mut prng,
                0,
                VectorElementOfImplCorpusTypeAllocator::size(&raw const (*this).seeds),
            ),
        ))
    }

    #[inline]
    pub unsafe fn report_bad_seed_and_exit_generic_kind(seed: *const GenericKind, status: *const Status) {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, basic_string<i8>);
            f_print_f::<524292, basic_string<i8>>(
                *stderr.p(),
                &FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".as_ptr()),
                {
                    Status::to_string(t.p(), status, status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        IntegralPrinter::print_user_value_generic_kind(
            &autodetect_type_printer(),
            *seed,
            FormatRawSink::new::<basic_ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        f_print_f_io_file(*stderr.p(), &bind::FormatSpecTemplate::new(c"}\n".as_ptr()));
        exit(1)
    }
}

pub type DomainBaseNullability = DomainBase<ElementOfImpl<Nullability>, Nullability, ElementOfImplCorpusType>;

pub type DomainBaseValueType = DomainBase<ElementOfImpl<ValueType>, ValueType, ElementOfImplCorpusType>;

pub type DomainBaseWasmOpcodeElementOfImpl = DomainBase<ElementOfImplWasmOpcode, WasmOpcode, ElementOfImplCorpusType>;

impl DomainBaseWasmOpcodeElementOfImpl {
    #[inline]
    pub unsafe fn new_move_wasm_opcode(p1: *mut Self) -> Self {
        Self {
            seeds: VectorElementOfImplCorpusTypeAllocator::new_move(&raw mut (*p1).seeds),
            seed_provider: <function<*mut VectorU32Allocator>>::new_move_fn_2(&raw mut (*p1).seed_provider),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_copy_wasm_opcode(this: *mut Self, p1: *const Self) {
        VectorElementOfImplCorpusTypeAllocator::construct_copy(&raw mut (*this).seeds, &raw const (*p1).seeds);
        (*this).seed_provider = <function<*mut VectorU32Allocator>>::new_copy_fn_2(&raw const (*p1).seed_provider);
    }

    #[inline]
    pub unsafe fn destroy_wasm_opcode(this: *mut Self) {
        <function<*mut VectorU32Allocator>>::destroy_fn_2(&raw mut (*this).seed_provider);
        VectorElementOfImplCorpusTypeAllocator::destroy(&raw mut (*this).seeds);
    }

    #[inline]
    pub unsafe fn new_wasm_opcode() -> Self {
        let this = Self {
            seeds: VectorElementOfImplCorpusTypeAllocator::new(),
            seed_provider: <function<*mut VectorU32Allocator>>::new_fn_2(),
            _of: std::marker::PhantomData,
        };
        // Check that the interface of `Derived` matches the requirements for a
        // domain implementation. We check these inside the constructor of
        // `DomainBase`, where `Derived` is already fully defined. If we try to
        // check them at class scope we would see an incomplete `Derived` class and
        // the checks would not work.
        // Check that `Derived` type-checks against the type-erased `Domain<T>`
        // interface by forcing the `DomainModel` template specialization.
        let domain: *mut ElementOfImplWasmOpcode = std::ptr::null_mut::<ElementOfImplWasmOpcode>();
        if !domain.is_null() {
            {
                rt::temp!(t, DomainModelWasmOpcodeElementOfImpl);
                DomainModelWasmOpcodeElementOfImpl::construct(t.p(), domain);
                t.live();
            }
        }
        this
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_wasm_opcode_element_of_impl(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> optional<usize> {
        if !eq::<function<*mut VectorU32Allocator>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, VectorU32Allocator);
                invoke_fn::<VectorU32Allocator>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_vector_17(this, t.live());
            }
            <function<*mut VectorU32Allocator>>::assign_mutrtcvoid_fn_2(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if VectorElementOfImplCorpusTypeAllocator::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        optional::from_v_ref(*VectorElementOfImplCorpusTypeAllocator::index(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(
                &raw mut prng,
                0,
                VectorElementOfImplCorpusTypeAllocator::size(&raw const (*this).seeds),
            ),
        ))
    }

    #[inline]
    pub unsafe fn report_bad_seed_and_exit_wasm_opcode(seed: *const WasmOpcode, status: *const Status) {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, basic_string<i8>);
            f_print_f::<524292, basic_string<i8>>(
                *stderr.p(),
                &FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".as_ptr()),
                {
                    Status::to_string(t.p(), status, status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        IntegralPrinter::print_user_value_wasm_opcode(
            &autodetect_type_printer(),
            *seed,
            FormatRawSink::new::<basic_ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        f_print_f_io_file(*stderr.p(), &bind::FormatSpecTemplate::new(c"}\n".as_ptr()));
        exit(1)
    }
}

pub type DomainBaseFuzzBinopOpVectorFilterImpl =
    DomainBase<FilterImpl<VectorFuzzBinopOpAllocator>, VectorFuzzBinopOpAllocator, CopyableAny>;

pub type DomainBaseFlags = DomainBase<FilterImpl<FlagsPropertyHandlerFlags>, FlagsPropertyHandlerFlags, CopyableAny>;

pub type DomainBaseI8InRangeImpl = DomainBase<InRangeImpl<i8>, i8, i8, VectorI8Allocator, VectorI8Allocator>;

pub type DomainBaseI32InRangeImpl = DomainBase<InRangeImpl<i32>, i32, i32, VectorI32Allocator, VectorI32Allocator>;

pub type DomainBaseU8InRangeImpl = DomainBase<InRangeImpl<u8>, u8, u8, VectorWasmType, VectorWasmType>;

pub type DomainBaseU32InRangeImpl = DomainBase<InRangeImpl<u32>, u32, u32, VectorU32Allocator, VectorU32Allocator>;

pub type DomainBaseInRegexpImpl = DomainBase<InRegexpImpl, basic_string<i8>, VectorRegexpDFAEdgeAllocator>;

pub type DomainBaseArbitraryJsonPrimitiveClosureBool = DomainBase<MapImplBool, Value, tuple<bool>>;

pub type DomainBaseArbitraryJsonPrimitiveClosureF64 = DomainBase<MapImplF64, Value, tuple<f64>>;

pub type DomainBaseArbitraryJsonPrimitiveClosureString =
    DomainBase<MapImplStringBasicString, Value, tuple<basic_string<i8>>>;

pub type DomainBaseArbitraryFlagsClosure = DomainBase<MapImplFlag, FlagsPropertyHandlerFlags, tuple<VariantFlag>>;

pub type DomainBaseArbitraryBytesClosureU8I8Tuple =
    DomainBase<MapImplI8, u8, tuple<i8>, VectorI8TupleAllocator, VectorWasmType>;

pub type DomainBaseArbitraryBytesClosureU16I8Tuple = DomainBase<MapImplI8_2, u16, tuple<i8>>;

pub type DomainBaseArbitraryBytesClosureU8I8VariantTuple = DomainBase<
    MapImplI8InRangeImpl,
    u8,
    tuple<VariantElementOfImplCorpusTypeI8>,
    VectorI8VariantTupleAllocator,
    VectorWasmType,
>;

pub type DomainBaseArbitraryBytesClosureU16I8VariantTuple =
    DomainBase<MapImplI8InRangeImpl_2, u16, tuple<VariantElementOfImplCorpusTypeI8>>;

pub type DomainBaseArbitraryBinopStructureClosure =
    DomainBase<MapImplI32, bool, tuple<i32>, VectorI32TupleAllocator, VectorBoolAllocator>;

pub type DomainBaseExtMulPairwiseTreeClosure =
    DomainBase<MapImplU8, FuzzExtMulPairwiseTree, TupleElementOfImplCorpusTypeU8U8>;

pub type DomainBaseConstructorOfClosureMapImplElementOfImplCorpusTypeTupleTuple =
    DomainBase<MapImplNumType, ValType, tuple<tuple<usize>>>;

pub type DomainBaseConstructorOfClosureMapImplI32 =
    DomainBase<MapImplArbitraryBinopStructureClosure, FuzzBinopOp, TupleI32I32Tuple>;

pub type DomainBaseConstructorOfClosureMapImplElementOfImplCorpusTypeVariantTuple =
    DomainBase<MapImplNullability, RefType, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant>;

pub type DomainBaseConstructorOfClosureMapImplTuple = DomainBase<MapImplU32, SubType, TupleBoolElementOfImplCorpusType>;

impl DomainBaseConstructorOfClosureMapImplTuple {
    #[inline]
    pub unsafe fn destroy_function_type(this: *mut Self) {
        <function<*mut VectorSubTypeAllocator>>::destroy(&raw mut (*this).seed_provider);
        VectorVariantTupleListTupleVariantTupleAllocator::destroy_tuple_variant_tuple_list_tuple_variant_tuple(
            &raw mut (*this).seeds,
        );
    }

    #[inline]
    pub unsafe fn with_seeds_constructor_of_closure(
        this: *mut Self,
        seeds: *const VectorSubTypeAllocator,
    ) -> *mut MapImplU32 {
        VectorVariantTupleListTupleVariantTupleAllocator::reserve_variant_tuple_list_tuple_variant_tuple_allocator(
            &raw mut (*this).seeds,
            VectorVariantTupleListTupleVariantTupleAllocator::size(&raw const (*this).seeds)
                .wrapping_add(VectorSubTypeAllocator::size(seeds)),
        );
        for seed in
            rt::each(VectorSubTypeAllocator::begin_const(seeds).__i, VectorSubTypeAllocator::end_const(seeds).__i)
        {
            rt::object!(optional_2<TupleBoolElementOfImplCorpusType, OptionalMoveBaseTupleVariantTupleListTupleVariantTuple>, corpus_value = MapImplU32::from_value_constructor_of_closure(Self::derived(this), seed));
            if !OptionalStorageBaseTupleVariantTupleListTupleVariantTuple::has_value_2(
                corpus_value as *const OptionalStorageBaseTupleVariantTupleListTupleVariantTuple,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    Self::report_bad_seed_and_exit_5(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            MapImplU32::validate_corpus_value(&raw mut valid, Self::derived(this), optional_2::<TupleBoolElementOfImplCorpusType, OptionalMoveBaseTupleVariantTupleListTupleVariantTuple>::deref_mut_2(corpus_value));
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit_5(seed, &raw const valid);
            }
            VectorVariantTupleListTupleVariantTupleAllocator::push_back_move_tuple_variant_tuple_list_tuple_variant_tuple(&raw mut (*this).seeds, optional_2::<TupleBoolElementOfImplCorpusType, OptionalMoveBaseTupleVariantTupleListTupleVariantTuple>::deref_mut_8(corpus_value));
        }
        Self::derived(this)
    }
}

pub type DomainBaseConstructorOfClosureMapImplElementOfImplCorpusTypeTupleVariantTuple =
    DomainBase<MapImplNumTypeVariant, ValType, tuple<VariantElementOfImplCorpusTypeVariantTuple>>;

pub type DomainBaseFnString = DomainBase<MapImplStringMap, Value, tuple<ListString>>;

pub type DomainBaseFnCopyableAnyListTuple = DomainBase<MapImplValueVector, Value, tuple<ListCopyableAny>>;

pub type DomainBaseFnCopyableAnyTuple = DomainBase<MapImplValue, basic_string<i8>, tuple<CopyableAny>>;

pub type DomainBaseValueDomainOneOfImplValue = DomainBase<OneOfImplValue, Value, VariantCopyableAny>;

pub type DomainBaseValueDomainOneOfImplFn = DomainBase<OneOfImplFn, Value, VariantCopyableAnyListTuple>;

pub type DomainBaseRecursionGroupAggregateOfImplOneOfImpl = DomainBase<
    OneOfImplRecursionGroup,
    RecursionGroup,
    VariantTupleListTupleVariantTupleListTuple,
    VectorTupleVariantTupleListTupleVariantAllocatorList,
>;

pub type DomainBaseFlagBitFlagCombinationOfImplOneOfImpl = DomainBase<OneOfImplFlag, Flag, VariantFlag>;

pub type DomainBaseI32ElementOfImplOneOfImpl = DomainBase<OneOfImplI32, i32, VariantI32>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainBaseU8VectorElementOfImplOneOfImpl {
    pub seeds: VectorElementOfImplCorpusTypeVariantAllocatorI8U8,
    pub seed_provider: function<*mut VectorU8VectorAllocator>,
}

impl DomainBaseU8VectorElementOfImplOneOfImpl {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            seeds: VectorElementOfImplCorpusTypeVariantAllocatorI8U8::new_move(&raw mut (*p1).seeds),
            seed_provider: <function<*mut VectorU8VectorAllocator>>::new_move(&raw mut (*p1).seed_provider),
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        VectorElementOfImplCorpusTypeVariantAllocatorI8U8::construct_copy_element_of_impl_corpus_type(
            &raw mut (*this).seeds,
            &raw const (*p1).seeds,
        );
        (*this).seed_provider = <function<*mut VectorU8VectorAllocator>>::new_copy(&raw const (*p1).seed_provider);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <function<*mut VectorU8VectorAllocator>>::destroy(&raw mut (*this).seed_provider);
        VectorElementOfImplCorpusTypeVariantAllocatorI8U8::destroy_element_of_impl_corpus_type_variant(
            &raw mut (*this).seeds,
        );
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self {
            seeds: VectorElementOfImplCorpusTypeVariantAllocatorI8U8::new(),
            seed_provider: <function<*mut VectorU8VectorAllocator>>::new(),
        };
        // Check that the interface of `Derived` matches the requirements for a
        // domain implementation. We check these inside the constructor of
        // `DomainBase`, where `Derived` is already fully defined. If we try to
        // check them at class scope we would see an incomplete `Derived` class and
        // the checks would not work.
        // Check that `Derived` type-checks against the type-erased `Domain<T>`
        // interface by forcing the `DomainModel` template specialization.
        let domain: *mut OneOfImplU8 = std::ptr::null_mut::<OneOfImplU8>();
        if !domain.is_null() {
            {
                rt::temp!(t, DomainModel<OneOfImplU8, VectorWasmType>);
                DomainModel::<OneOfImplU8, VectorWasmType>::construct(t.p(), domain);
                t.live();
            }
        }
        this
    }

    #[inline]
    pub unsafe fn get_random_value(ret: *mut VectorWasmType, this: *mut Self, prng: BitGenRef) {
        {
            rt::temp!(t, VariantI8U8);
            OneOfImplU8::get_value(ret, Self::derived(this), {
                Self::get_random_corpus_value(t.p(), Self::derived(this) as *mut Self, prng);
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<VariantI8U8>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<OneOfImplU8>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<OneOfImplU8>::status(&raw mut status_value, ctx as *const TraversalContext<OneOfImplU8>);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                <StatusOr<VariantI8U8>>::construct_from_status_status(ret, &raw const status_value);
                return;
            }
        }
        {
            rt::temp!(t, VariantI8U8);
            OneOfImplU8::init(t.p(), Self::derived(this), prng);
            <StatusOr<VariantI8U8>>::construct_from_u_3::<*mut VariantI8U8, VariantI8U8>(ret, t.live());
        }
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(this: *mut Self, p1: *const VariantI8U8, p2: *const TablesOfRecentCompares) {
    }

    #[inline]
    pub unsafe fn count_number_of_fields(this: *mut Self, p1: *const VariantI8U8) -> usize { 0 }

    #[inline]
    pub unsafe fn mutate_selected_field(
        this: *mut Self,
        p1: *mut VariantI8U8,
        p2: BitGenRef,
        p3: *const MutationMetadata,
        p4: bool,
        p5: usize,
    ) -> usize {
        0
    }

    #[inline]
    pub unsafe fn with_seeds(this: *mut Self, seeds: *const VectorU8VectorAllocator) -> *mut OneOfImplU8 {
        VectorElementOfImplCorpusTypeVariantAllocatorI8U8::reserve_2(
            &raw mut (*this).seeds,
            VectorElementOfImplCorpusTypeVariantAllocatorI8U8::size(&raw const (*this).seeds)
                .wrapping_add(VectorU8VectorAllocator::size(seeds)),
        );
        for seed in
            rt::each(VectorU8VectorAllocator::begin_const(seeds).__i, VectorU8VectorAllocator::end_const(seeds).__i)
        {
            let mut corpus_value =
                rt::room!(optional_2<VariantI8U8, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U8>);
            OneOfImplU8::from_value(&raw mut corpus_value, Self::derived(this), seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !OptionalStorageBaseElementOfImplCorpusTypeVariantI8U8::has_value_2(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            OneOfImplU8::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                optional_2::<VariantI8U8, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U8>::deref_mut(
                    &raw mut corpus_value,
                ),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit(seed, &raw const valid);
            }
            VectorElementOfImplCorpusTypeVariantAllocatorI8U8::push_back_move_move_3(
                &raw mut (*this).seeds,
                optional_2::<VariantI8U8, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U8>::deref_mut_6(
                    &raw mut corpus_value,
                ),
            );
        }
        Self::derived(this)
    }

    /// Default implementation of GetRandomCorpusValue() without guarantees on the
    /// distribution of the returned values. If possible, the derived domain should
    /// override this with a better implementation.
    #[inline]
    pub unsafe fn get_random_corpus_value(ret: *mut VariantI8U8, this: *mut Self, mut prng: BitGenRef) {
        OneOfImplU8::init(ret, Self::derived(this), prng);
        let _corpus_val = rt::guard(ret);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(&raw mut prng, 0, max_mutations);
        while i > 0 {
            OneOfImplU8::mutate(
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

    #[inline]
    pub unsafe fn maybe_get_random_seed(
        ret: *mut optional_2<VariantI8U8, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U8>,
        this: *mut Self,
        mut prng: BitGenRef,
    ) {
        if !eq::<function<*mut VectorU8VectorAllocator>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, VectorU8VectorAllocator);
                invoke_fn::<VectorU8VectorAllocator>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds(this, t.live());
            }
            <function<*mut VectorU8VectorAllocator>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if VectorElementOfImplCorpusTypeVariantAllocatorI8U8::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            *ret =
                optional_2::<VariantI8U8, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U8>::from_nullopt_t(NULLOPT);
            return;
        }
        optional_2::<VariantI8U8, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U8>::construct_from_v_ref(
            ret,
            VectorElementOfImplCorpusTypeVariantAllocatorI8U8::index(
                &raw mut (*this).seeds,
                uniform_bit_gen_ref_u32(
                    &raw mut prng,
                    0,
                    VectorElementOfImplCorpusTypeVariantAllocatorI8U8::size(&raw const (*this).seeds),
                ),
            ),
        );
    }

    #[inline]
    pub unsafe fn derived(this: *mut Self) -> *mut OneOfImplU8 { this as *mut OneOfImplU8 }

    #[inline]
    pub unsafe fn report_bad_seed_and_exit(seed: *const VectorWasmType, status: *const Status) {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, basic_string<i8>);
            f_print_f::<524292, basic_string<i8>>(
                *stderr.p(),
                &FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".as_ptr()),
                {
                    Status::to_string(t.p(), status, status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        autodetect_type_printer_4().print_user_value_u8(
            seed,
            FormatRawSink::new::<basic_ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        f_print_f_io_file(*stderr.p(), &bind::FormatSpecTemplate::new(c"}\n".as_ptr()));
        exit(1)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainBaseU16VectorElementOfImplOneOfImpl {
    pub seeds: VectorElementOfImplCorpusTypeVariantAllocatorI8U16,
    pub seed_provider: function<*mut VectorU16VectorAllocator>,
}

impl DomainBaseU16VectorElementOfImplOneOfImpl {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            seeds: VectorElementOfImplCorpusTypeVariantAllocatorI8U16::new_move(&raw mut (*p1).seeds),
            seed_provider: <function<*mut VectorU16VectorAllocator>>::new_move(&raw mut (*p1).seed_provider),
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        VectorElementOfImplCorpusTypeVariantAllocatorI8U16::construct_copy_element_of_impl_corpus_type(
            &raw mut (*this).seeds,
            &raw const (*p1).seeds,
        );
        (*this).seed_provider = <function<*mut VectorU16VectorAllocator>>::new_copy(&raw const (*p1).seed_provider);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <function<*mut VectorU16VectorAllocator>>::destroy(&raw mut (*this).seed_provider);
        VectorElementOfImplCorpusTypeVariantAllocatorI8U16::destroy_element_of_impl_corpus_type_variant(
            &raw mut (*this).seeds,
        );
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self {
            seeds: VectorElementOfImplCorpusTypeVariantAllocatorI8U16::new(),
            seed_provider: <function<*mut VectorU16VectorAllocator>>::new(),
        };
        // Check that the interface of `Derived` matches the requirements for a
        // domain implementation. We check these inside the constructor of
        // `DomainBase`, where `Derived` is already fully defined. If we try to
        // check them at class scope we would see an incomplete `Derived` class and
        // the checks would not work.
        // Check that `Derived` type-checks against the type-erased `Domain<T>`
        // interface by forcing the `DomainModel` template specialization.
        let domain: *mut OneOfImplU16 = std::ptr::null_mut::<OneOfImplU16>();
        if !domain.is_null() {
            {
                rt::temp!(t, DomainModel<OneOfImplU16, VectorU16Allocator>);
                DomainModel::<OneOfImplU16, VectorU16Allocator>::construct(t.p(), domain);
                t.live();
            }
        }
        this
    }

    #[inline]
    pub unsafe fn get_random_value(ret: *mut VectorU16Allocator, this: *mut Self, prng: BitGenRef) {
        {
            rt::temp!(t, VariantI8U16);
            OneOfImplU16::get_value(ret, Self::derived(this), {
                Self::get_random_corpus_value(t.p(), Self::derived(this) as *mut Self, prng);
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<VariantI8U16>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<OneOfImplU16>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<OneOfImplU16>::status(
                &raw mut status_value,
                ctx as *const TraversalContext<OneOfImplU16>,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                <StatusOr<VariantI8U16>>::construct_from_status_status(ret, &raw const status_value);
                return;
            }
        }
        {
            rt::temp!(t, VariantI8U16);
            OneOfImplU16::init(t.p(), Self::derived(this), prng);
            <StatusOr<VariantI8U16>>::construct_from_u_3::<*mut VariantI8U16, VariantI8U16>(ret, t.live());
        }
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(
        this: *mut Self,
        p1: *const VariantI8U16,
        p2: *const TablesOfRecentCompares,
    ) {
    }

    #[inline]
    pub unsafe fn count_number_of_fields(this: *mut Self, p1: *const VariantI8U16) -> usize { 0 }

    #[inline]
    pub unsafe fn mutate_selected_field(
        this: *mut Self,
        p1: *mut VariantI8U16,
        p2: BitGenRef,
        p3: *const MutationMetadata,
        p4: bool,
        p5: usize,
    ) -> usize {
        0
    }

    #[inline]
    pub unsafe fn with_seeds(this: *mut Self, seeds: *const VectorU16VectorAllocator) -> *mut OneOfImplU16 {
        VectorElementOfImplCorpusTypeVariantAllocatorI8U16::reserve_2(
            &raw mut (*this).seeds,
            VectorElementOfImplCorpusTypeVariantAllocatorI8U16::size(&raw const (*this).seeds)
                .wrapping_add(VectorU16VectorAllocator::size(seeds)),
        );
        for seed in
            rt::each(VectorU16VectorAllocator::begin_const(seeds).__i, VectorU16VectorAllocator::end_const(seeds).__i)
        {
            let mut corpus_value =
                rt::room!(optional_2<VariantI8U16, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U16>);
            OneOfImplU16::from_value(&raw mut corpus_value, Self::derived(this), seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !OptionalStorageBaseElementOfImplCorpusTypeVariantI8U16::has_value_2(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            OneOfImplU16::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                optional_2::<VariantI8U16, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U16>::deref_mut(
                    &raw mut corpus_value,
                ),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit(seed, &raw const valid);
            }
            VectorElementOfImplCorpusTypeVariantAllocatorI8U16::push_back_move_move_3(
                &raw mut (*this).seeds,
                optional_2::<VariantI8U16, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U16>::deref_mut_6(
                    &raw mut corpus_value,
                ),
            );
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(ret: *mut VariantI8U16, this: *mut Self, mut prng: BitGenRef) {
        OneOfImplU16::init(ret, Self::derived(this), prng);
        let _corpus_val = rt::guard(ret);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(&raw mut prng, 0, max_mutations);
        while i > 0 {
            OneOfImplU16::mutate(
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

    #[inline]
    pub unsafe fn maybe_get_random_seed(
        ret: *mut optional_2<VariantI8U16, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U16>,
        this: *mut Self,
        mut prng: BitGenRef,
    ) {
        if !eq::<function<*mut VectorU16VectorAllocator>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, VectorU16VectorAllocator);
                invoke_fn::<VectorU16VectorAllocator>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds(this, t.live());
            }
            <function<*mut VectorU16VectorAllocator>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if VectorElementOfImplCorpusTypeVariantAllocatorI8U16::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            *ret = optional_2::<VariantI8U16, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U16>::from_nullopt_t(
                NULLOPT,
            );
            return;
        }
        optional_2::<VariantI8U16, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U16>::construct_from_v_ref(
            ret,
            VectorElementOfImplCorpusTypeVariantAllocatorI8U16::index(
                &raw mut (*this).seeds,
                uniform_bit_gen_ref_u32(
                    &raw mut prng,
                    0,
                    VectorElementOfImplCorpusTypeVariantAllocatorI8U16::size(&raw const (*this).seeds),
                ),
            ),
        );
    }

    #[inline]
    pub unsafe fn derived(this: *mut Self) -> *mut OneOfImplU16 { this as *mut OneOfImplU16 }

    #[inline]
    pub unsafe fn report_bad_seed_and_exit(seed: *const VectorU16Allocator, status: *const Status) {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, basic_string<i8>);
            f_print_f::<524292, basic_string<i8>>(
                *stderr.p(),
                &FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".as_ptr()),
                {
                    Status::to_string(t.p(), status, status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        UnknownPrinter::print_user_value::<VectorU16Allocator>(
            &mut autodetect_type_printer_2(),
            seed,
            FormatRawSink::new::<basic_ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        f_print_f_io_file(*stderr.p(), &bind::FormatSpecTemplate::new(c"}\n".as_ptr()));
        exit(1)
    }
}

pub type DomainBaseU32ElementOfImplOneOfImpl = DomainBase<OneOfImplU32, u32, VariantU32ElementOfImplCorpusType>;

pub type DomainBaseFuzzExtMulPairwiseTreeElementOfImplOneOfImpl = DomainBase<
    OneOfImplFuzzExtMulPairwiseTree,
    FuzzExtMulPairwiseTree,
    VariantElementOfImplCorpusTypeElementOfImplCorpusType,
>;

pub type DomainBaseI8InRangeImplOneOfImpl = DomainBase<OneOfImplI8, i8, VariantElementOfImplCorpusTypeI8>;

pub type DomainBaseConstructorOfClosureMapImplOneOfImpl =
    DomainBase<OneOfImplConstructorOfClosure, ValType, VariantElementOfImplCorpusTypeTupleTuple>;

pub type DomainBaseArbitraryFloat32Closure = DomainBase<ReversibleMapImplArbitraryFloat32Closure, Float32, tuple<u32>>;

pub type DomainBaseArbitrarySimdClosure = DomainBase<ReversibleMapImplArbitrarySimdClosure, Simd128, TupleI32Array>;

pub type DomainBaseStringSequenceContainerOfImplI8ArbitraryImpl = DomainBase<
    SequenceContainerOfImplI8ArbitraryImpl,
    basic_string<i8>,
    basic_string<i8>,
    VectorStringAllocator,
    VectorStringAllocator,
>;

pub type DomainBaseStringSequenceContainerOfImplI8InRangeImpl = DomainBase<
    SequenceContainerOfImplI8InRangeImpl,
    basic_string<i8>,
    basic_string<i8>,
    VectorStringAllocator,
    VectorStringAllocator,
>;

pub type DomainBaseValueVectorSequenceContainerOfImpl =
    DomainBase<SequenceContainerOfImplValue, VectorValueAllocator, ListCopyableAny>;

pub type DomainBaseI32VectorSequenceContainerOfImpl = DomainBase<
    SequenceContainerOfImplI32,
    VectorI32Allocator,
    VectorI32Allocator,
    VectorI32VectorAllocator,
    VectorI32VectorAllocator,
>;

pub type DomainBaseU8VectorSequenceContainerOfImplU8 = DomainBase<
    SequenceContainerOfImplU8,
    VectorWasmType,
    VectorWasmType,
    VectorU8VectorAllocator,
    VectorU8VectorAllocator,
>;

pub type DomainBaseU8VectorSequenceContainerOfImplI8TupleList =
    DomainBase<SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl, VectorWasmType, ListI8TupleAllocator>;

pub type DomainBaseU8VectorSequenceContainerOfImplI8VariantTupleList = DomainBase<
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
    VectorWasmType,
    ListI8VariantTupleAllocator,
>;

pub type DomainBaseU16VectorSequenceContainerOfImplU16 = DomainBase<
    SequenceContainerOfImplU16,
    VectorU16Allocator,
    VectorU16Allocator,
    VectorU16VectorAllocator,
    VectorU16VectorAllocator,
>;

pub type DomainBaseU16VectorSequenceContainerOfImplI8TupleList =
    DomainBase<SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl, VectorU16Allocator, ListI8TupleAllocator>;

pub type DomainBaseU16VectorSequenceContainerOfImplI8VariantTupleList = DomainBase<
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
    VectorU16Allocator,
    ListI8VariantTupleAllocator,
>;

pub type DomainBaseDriverActionSpecVectorSequenceContainerOfImpl = DomainBase<
    SequenceContainerOfImplDriverActionSpec,
    VectorDriverActionSpecAllocator,
    ListElementOfImplCorpusTypeTupleAllocatorU8,
>;

pub type DomainBaseEdgeSpecVectorSequenceContainerOfImpl =
    DomainBase<SequenceContainerOfImplEdgeSpec, VectorEdgeSpecAllocator, ListU8TupleAllocator>;

pub type DomainBaseSourceModuleSpecVectorSequenceContainerOfImpl =
    DomainBase<SequenceContainerOfImplSourceModuleSpec, VectorSourceModuleSpecAllocator, ListU8TupleListTupleAllocator>;

pub type DomainBaseStmtSpecVectorSequenceContainerOfImpl = DomainBase<
    SequenceContainerOfImplStmtSpec,
    VectorStmtSpecAllocator,
    ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
>;

pub type DomainBaseSyntheticModuleKindVectorSequenceContainerOfImpl = DomainBase<
    SequenceContainerOfImplSyntheticModuleKind,
    VectorSyntheticModuleKindAllocator,
    ListElementOfImplCorpusTypeAllocator,
>;

pub type DomainBaseFuzzBinopOpVectorSequenceContainerOfImpl =
    DomainBase<SequenceContainerOfImplFuzzBinopOp, VectorFuzzBinopOpAllocator, ListCopyableAny>;

pub type DomainBaseFieldTypeVectorSequenceContainerOfImpl = DomainBase<
    SequenceContainerOfImplFieldType,
    VectorFieldTypeAllocator,
    ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
>;

pub type DomainBaseModuleVectorSequenceContainerOfImpl =
    DomainBase<SequenceContainerOfImplModule, VectorModuleAllocator, ListCopyableAny>;

pub type DomainBaseRecursionGroupVectorSequenceContainerOfImpl =
    DomainBase<SequenceContainerOfImplRecursionGroup, VectorRecursionGroupAllocator, ListTuple>;

pub type DomainBaseSubType =
    DomainBase<SequenceContainerOfImplConstructorOfClosureSubType, VectorSubTypeAllocator, ListVariant>;

pub type DomainBaseValType = DomainBase<
    SequenceContainerOfImplConstructorOfClosureValType,
    VectorValTypeAllocator,
    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
>;

pub type DomainBaseGenericKindVariantVariantOfImpl =
    DomainBase<VariantOfImplGenericKind, VariantU32GenericKind, VariantU32ElementOfImplCorpusType>;

pub type DomainBaseFunctionTypeVariantVariantOfImpl =
    DomainBase<VariantOfImplFunctionType, VariantStructType, VariantTupleVariantTupleVariantTupleListTuple>;

pub type DomainBaseNumTypeVariantVariantOfImpl =
    DomainBase<VariantOfImplNumType, VariantRefType, VariantElementOfImplCorpusTypeVariantTuple>;

pub type DomainBasePatternNode = DomainBase<InGrammarImpl, basic_string<i8>, ASTNode>;

impl DomainBaseI32SetAssociativeContainerOfImpl {
    pub const HAS_CUSTOM_CORPUS_TYPE: bool = true;
}

pub const HAS_CUSTOM_CORPUS_TYPE: bool = false;

impl<Derived: Copy, ValueType: Copy, CorpusType: Copy, T: Copy>
    DomainBase<Derived, ValueType, CorpusType, T, vector<ValueType, allocator<ValueType>>>
{
    #[inline]
    pub unsafe fn get_random_value<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        ret: *mut ValueType,
        this: *mut Self,
        prng: BitGenRef,
    ) where
        CorpusType: rt::Destroy,
        Derived: domain_core::GetValue<ValueType, CorpusType, ()>
            + domain_core::Init<CorpusType, U, V>
            + Mutate<CorpusType, W, W, X, Y>,
    {
        {
            rt::temp!(t, CorpusType);
            <Derived as domain_core::GetValue<ValueType, CorpusType, ()>>::get_value(ret, Self::derived(this), {
                Self::get_random_corpus_value_2::<U, V, W, W, X, Y>(t.p(), Self::derived(this) as *mut Self, prng);
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn get_random_corpus_value_2<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        ret: *mut CorpusType,
        this: *mut Self,
        mut prng: BitGenRef,
    ) where
        CorpusType: rt::Destroy,
        Derived: domain_core::Init<CorpusType, U, V> + Mutate<CorpusType, W, X, Y, Z>,
    {
        <Derived as domain_core::Init<CorpusType, U, V>>::init(ret, Self::derived(this), prng);
        let _corpus_val = rt::guard(ret);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(&raw mut prng, 0, max_mutations);
        while i > 0 {
            <Derived as Mutate<CorpusType, W, X, Y, Z>>::mutate(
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

    #[inline]
    pub unsafe fn report_bad_seed_and_exit(seed: *const ValueType, status: *const Status)
    where
        AutodetectAggregatePrinter: PrintUserValue<ValueType>,
    {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, basic_string<i8>);
            f_print_f::<524292, basic_string<i8>>(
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
            FormatRawSink::new::<basic_ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        f_print_f_io_file(*stderr.p(), &bind::FormatSpecTemplate::new(c"}\n".as_ptr()));
        exit(1)
    }
}

impl DomainBaseI32ArrayAggregateOfImpl {
    #[inline]
    pub unsafe fn get_random_value_i32(this: *mut Self, prng: BitGenRef) -> array<i32, 4> {
        AggregateOfImplI32ArbitraryImplI32::get_value_i32_array(
            Self::derived(this),
            Self::get_random_corpus_value::<i32, i32>(Self::derived(this) as *mut Self, prng),
        )
    }
}

impl<Derived: Copy, ValueType: Copy, CorpusType: Copy, T: Copy>
    DomainBase<Derived, ValueType, CorpusType, vector<CorpusType, allocator<CorpusType>>, T>
{
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref(this: *mut Self, prng: BitGenRef) -> ValueType
    where
        Derived: GetValue_2<CorpusType, ValueType> + Init<CorpusType> + Mutate<CorpusType, (), (), (), ()>,
    {
        <Derived as GetValue_2<CorpusType, ValueType>>::get_value(
            Self::derived(this),
            Self::get_random_corpus_value::<(), ()>(Self::derived(this) as *mut Self, prng),
        )
    }

    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref_3(this: *mut Self, prng: BitGenRef) -> ValueType
    where
        Derived: aggregate_of_impl::GetValue<CorpusType, ValueType, ()>
            + Init<CorpusType>
            + Mutate<CorpusType, (), (), (), ()>,
    {
        <Derived as aggregate_of_impl::GetValue<CorpusType, ValueType, ()>>::get_value(
            Self::derived(this),
            &Self::get_random_corpus_value::<(), ()>(Self::derived(this) as *mut Self, prng),
        )
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx<U: Copy>(
        ret: *mut StatusOr<CorpusType>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut U,
    ) where
        Derived: Init<CorpusType>,
    {
        fuzztest_return_if_not_ok!(ctx, ret);
        <StatusOr<CorpusType>>::construct_from_u_2(ret, <Derived as Init<CorpusType>>::init(Self::derived(this), prng));
    }

    #[inline]
    pub unsafe fn get_random_corpus_value<U: Copy, V: Copy>(this: *mut Self, mut prng: BitGenRef) -> CorpusType
    where
        Derived: Init<CorpusType> + Mutate<CorpusType, U, U, U, V>,
    {
        let mut corpus_val = <Derived as Init<CorpusType>>::init(Self::derived(this), prng);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(&raw mut prng, 0, max_mutations);
        while i > 0 {
            <Derived as Mutate<CorpusType, U, U, U, V>>::mutate(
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

    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref<U: Copy>(this: *mut Self, mut prng: BitGenRef) -> U
    where
        T: rt::Destroy,
        Self: WithSeeds_3<T, Derived>,
        __policy_func<unsafe fn(*mut T, *const __policy_storage)>: Assign,
        U: New<nullopt_t, false, (), (), (), false> + New_7<CorpusType, *mut CorpusType>,
    {
        if !eq::<function<*mut T>>(&raw const (*this).seed_provider, std::ptr::null_mut::<rt::c_void>()) {
            {
                rt::temp!(t, T);
                invoke_fn::<T>(t.p(), &raw mut (*this).seed_provider);
                <Self as WithSeeds_3<T, Derived>>::with_seeds(this, t.live());
            }
            <function<*mut T>>::assign_mutrtcvoid(&raw mut (*this).seed_provider, std::ptr::null_mut::<rt::c_void>());
        }
        if vector::<CorpusType, allocator<CorpusType>>::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return <U as New<nullopt_t, false, (), (), (), false>>::new(NULLOPT);
        }
        <U as New_7<CorpusType, *mut CorpusType>>::new(*vector::<CorpusType, allocator<CorpusType>>::index(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(
                &raw mut prng,
                0,
                vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds),
            ),
        ))
    }
}

impl<Derived: Copy, ValueType: Copy, CorpusType: Copy> DomainBase<Derived, ValueType, CorpusType> {
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        prng: BitGenRef,
    ) -> ValueType
    where
        CorpusType: rt::Destroy,
        Derived: aggregate_of_impl::GetValue<CorpusType, ValueType, ()>
            + domain_core::Init<CorpusType, T, U>
            + Mutate<CorpusType, V, W, X, Y>,
    {
        rt::temp!(t, CorpusType);
        <Derived as aggregate_of_impl::GetValue<CorpusType, ValueType, ()>>::get_value(Self::derived(this), {
            Self::get_random_corpus_value_2::<T, U, V, W, X, Y>(t.p(), Self::derived(this) as *mut Self, prng);
            t.live()
        })
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx_5(
        ret: *mut StatusOr<CorpusType>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<Derived>,
    ) where
        Derived: Init<CorpusType>,
    {
        fuzztest_return_if_not_ok!(ctx, ret);
        <StatusOr<CorpusType>>::construct_from_u_move(
            ret,
            &mut <Derived as Init<CorpusType>>::init(Self::derived(this), prng),
        );
    }

    #[inline]
    pub unsafe fn with_seeds_vector<T: Copy, U: Copy>(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<CorpusType>: rt::Destroy,
        optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>: rt::Destroy,
        CorpusType: New<*mut CorpusType, false, (), (), (), false> + modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
        Derived: FromValue<
                CorpusType,
                __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>,
                ValueType,
                T,
                U,
                (),
                (),
                (),
            > + ValidateCorpusValue<CorpusType, (), (), (), (), ()>,
        Self: ReportBadSeedAndExit<ValueType>,
    {
        vector::<CorpusType, allocator<CorpusType>>::reserve_5(
            &raw mut (*this).seeds,
            vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds).wrapping_add(vector::<
                ValueType,
                allocator<ValueType>,
            >::size(
                seeds
            )),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin_const(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end_const(seeds).__i,
        ) {
            let mut corpus_value = rt::room::<
                optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>,
            >();
            <Derived as FromValue<
                CorpusType,
                __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>,
                ValueType,
                T,
                U,
                (),
                (),
                (),
            >>::from_value(&raw mut corpus_value, Self::derived(this), seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !__optional_storage_base::<CorpusType, __optional_destruct_base<CorpusType>>::has_value_2(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            <Derived as ValidateCorpusValue<CorpusType, (), (), (), (), ()>>::validate_corpus_value(&raw mut valid, Self::derived(this), optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::deref_mut(&raw mut corpus_value));
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<CorpusType, allocator<CorpusType>>::push_back_move_move_6(&raw mut (*this).seeds, optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::deref_mut_6(&raw mut corpus_value));
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn with_seeds_vector_2<T: Copy, U: Copy>(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<CorpusType>: rt::Destroy,
        optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>: rt::Destroy,
        CorpusType: New<*mut CorpusType, false, (), (), (), false> + modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
        Derived: FromValue_4<CorpusType, ValueType> + ValidateCorpusValue<CorpusType, T, U, (), (), ()>,
        AutodetectAggregatePrinter: PrintUserValue<ValueType>,
    {
        vector::<CorpusType, allocator<CorpusType>>::reserve_5(
            &raw mut (*this).seeds,
            vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds).wrapping_add(vector::<
                ValueType,
                allocator<ValueType>,
            >::size(
                seeds
            )),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin_const(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end_const(seeds).__i,
        ) {
            let mut corpus_value = rt::room::<
                optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>,
            >();
            <Derived as FromValue_4<CorpusType, ValueType>>::from_value(
                &raw mut corpus_value,
                Self::derived(this),
                seed,
            );
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !__optional_storage_base::<CorpusType, __optional_destruct_base<CorpusType>>::has_value_2(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            <Derived as ValidateCorpusValue<CorpusType, T, U, (), (), ()>>::validate_corpus_value(&raw mut valid, Self::derived(this), optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::deref_mut_2(&raw mut corpus_value));
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<CorpusType, allocator<CorpusType>>::push_back_move_move_6(&raw mut (*this).seeds, optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::deref_mut_8(&raw mut corpus_value));
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn with_seeds<T: Copy>(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<CorpusType>: rt::Destroy,
        optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>: rt::Destroy,
        CorpusType: ConstructCopy<*mut CorpusType, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
        Derived: FromValue<
                CorpusType,
                __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>,
                ValueType,
                (),
                (),
                (),
                (),
                (),
            > + ValidateCorpusValue<CorpusType, T, (), (), (), ()>,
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
            vector::<ValueType, allocator<ValueType>>::begin_const(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end_const(seeds).__i,
        ) {
            let mut corpus_value = rt::room::<
                optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>,
            >();
            <Derived as FromValue<
                CorpusType,
                __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>,
                ValueType,
                (),
                (),
                (),
                (),
                (),
            >>::from_value(&raw mut corpus_value, Self::derived(this), seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !__optional_storage_base::<CorpusType, __optional_destruct_base<CorpusType>>::has_value_2(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            <Derived as ValidateCorpusValue<CorpusType, T, (), (), (), ()>>::validate_corpus_value(&raw mut valid, Self::derived(this), optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::deref_mut(&raw mut corpus_value));
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<CorpusType, allocator<CorpusType>>::push_back_move_move_3(&raw mut (*this).seeds, optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::deref_mut_6(&raw mut corpus_value));
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn with_seeds_vector_6<T: Copy>(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<CorpusType>: rt::Destroy,
        optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>: rt::Destroy,
        CorpusType: ConstructCopy<*mut CorpusType, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
        Derived: FromValue<
                CorpusType,
                __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>,
                ValueType,
                T,
                (),
                (),
                (),
                (),
            > + ValidateCorpusValue<CorpusType, (), (), (), (), ()>,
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
            vector::<ValueType, allocator<ValueType>>::begin_const(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end_const(seeds).__i,
        ) {
            let mut corpus_value = rt::room::<
                optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>,
            >();
            <Derived as FromValue<
                CorpusType,
                __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>,
                ValueType,
                T,
                (),
                (),
                (),
                (),
            >>::from_value(&raw mut corpus_value, Self::derived(this), seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !__optional_storage_base::<CorpusType, __optional_destruct_base<CorpusType>>::has_value_2(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            <Derived as ValidateCorpusValue<CorpusType, (), (), (), (), ()>>::validate_corpus_value(&raw mut valid, Self::derived(this), optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::deref_mut_2(&raw mut corpus_value));
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<CorpusType, allocator<CorpusType>>::push_back_move_move_3(&raw mut (*this).seeds, optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::deref_mut_8(&raw mut corpus_value));
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn with_seeds_vector_7(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<CorpusType>: rt::Destroy,
        optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>: rt::Destroy,
        CorpusType: ConstructCopy<*mut CorpusType, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
        Derived: FromValue_6<CorpusType, ValueType> + ValidateCorpusValue<CorpusType, (), (), (), (), ()>,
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
            vector::<ValueType, allocator<ValueType>>::begin_const(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end_const(seeds).__i,
        ) {
            rt::object!(optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>, corpus_value = <Derived as FromValue_6<CorpusType, ValueType>>::from_value(Self::derived(this), seed));
            if !__optional_storage_base::<CorpusType, __optional_destruct_base<CorpusType>>::has_value_2(
                corpus_value as *const __optional_storage_base<CorpusType, __optional_destruct_base<CorpusType>>,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            <Derived as ValidateCorpusValue<CorpusType, (), (), (), (), ()>>::validate_corpus_value(&raw mut valid, Self::derived(this), optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::deref_mut_2(corpus_value));
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<CorpusType, allocator<CorpusType>>::push_back_move_move_3(&raw mut (*this).seeds, optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::deref_mut_8(corpus_value));
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn with_seeds_vector_9(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<CorpusType>: rt::Destroy,
        Derived: FromValue_2<
                ValueType,
                optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>,
                (),
                (),
            > + ValidateCorpusValue<CorpusType, (), (), (), (), ()>,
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
            vector::<ValueType, allocator<ValueType>>::begin_const(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end_const(seeds).__i,
        ) {
            let mut corpus_value = <Derived as FromValue_2<
                ValueType,
                optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>,
                (),
                (),
            >>::from_value(Self::derived(this), seed);
            if !__optional_storage_base::<CorpusType, OptionalDestructBaseTrue<CorpusType>>::has_value_3(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            <Derived as ValidateCorpusValue<CorpusType, (), (), (), (), ()>>::validate_corpus_value(&raw mut valid, Self::derived(this), optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::deref_mut_4(&raw mut corpus_value));
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<CorpusType, allocator<CorpusType>>::push_back_move_move_2(&raw mut (*this).seeds, optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::deref_mut_9(&raw mut corpus_value));
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn with_seeds_vector_10<T: Copy, U: Copy>(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<CorpusType>: rt::Destroy,
        Derived: FromValue_2<
                ValueType,
                optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>,
                T,
                U,
            > + ValidateCorpusValue<CorpusType, (), (), (), (), ()>,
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
            vector::<ValueType, allocator<ValueType>>::begin_const(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end_const(seeds).__i,
        ) {
            let mut corpus_value = <Derived as FromValue_2<
                ValueType,
                optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>,
                T,
                U,
            >>::from_value(Self::derived(this), seed);
            if !__optional_storage_base::<CorpusType, OptionalDestructBaseTrue<CorpusType>>::has_value_3(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            <Derived as ValidateCorpusValue<CorpusType, (), (), (), (), ()>>::validate_corpus_value(&raw mut valid, Self::derived(this), optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::deref_mut_5(&raw mut corpus_value));
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<CorpusType, allocator<CorpusType>>::push_back_move_move_2(&raw mut (*this).seeds, optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::deref_mut_10(&raw mut corpus_value));
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn with_seeds_vector_11<T: Copy, U: Copy>(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<CorpusType>: rt::Destroy,
        Derived: FromValue_2<
                ValueType,
                optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>,
                T,
                U,
            > + ValidateCorpusValue<CorpusType, (), (), (), (), ()>,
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
            vector::<ValueType, allocator<ValueType>>::begin_const(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end_const(seeds).__i,
        ) {
            let mut corpus_value = <Derived as FromValue_2<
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
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            <Derived as ValidateCorpusValue<CorpusType, (), (), (), (), ()>>::validate_corpus_value(&raw mut valid, Self::derived(this), optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::deref_mut_3(&raw mut corpus_value));
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<CorpusType, allocator<CorpusType>>::push_back_move_move(&raw mut (*this).seeds, *optional_2::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::deref_mut_7(&raw mut corpus_value));
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn with_seeds_vector_14<T: Copy, U: Copy>(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<CorpusType>: rt::Destroy,
        optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>: rt::Destroy,
        CorpusType: ConstructCopy<*mut CorpusType, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + modules_fuzztest::Destroy<(), (), (), 0, 0, 0>
            + Size
            + Begin<U>
            + End_2<U>,
        ContainerOfImplBase<Derived, ValueType, T, CorpusType>: container_of_impl::FromValue<CorpusType, ValueType>,
        T: ValidateCorpusValue<U, (), (), (), (), ()>,
    {
        vector::<CorpusType, allocator<CorpusType>>::reserve_8(
            &raw mut (*this).seeds,
            vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds).wrapping_add(vector::<
                ValueType,
                allocator<ValueType>,
            >::size(
                seeds
            )),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin_const(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end_const(seeds).__i,
        ) {
            let mut corpus_value = rt::room::<
                optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>,
            >();
            <ContainerOfImplBase<Derived, ValueType, T, CorpusType> as container_of_impl::FromValue<
                CorpusType,
                ValueType,
            >>::from_value(
                &raw mut corpus_value,
                Self::derived(this) as *const ContainerOfImplBase<Derived, ValueType, T, CorpusType>,
                seed,
            );
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !__optional_storage_base::<CorpusType, __optional_destruct_base<CorpusType>>::has_value_2(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    Self::report_bad_seed_and_exit_5(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            <ContainerOfImplBase<Derived, ValueType, T, CorpusType>>::validate_corpus_value::<U>(&raw mut valid, Self::derived(this) as *const ContainerOfImplBase<Derived, ValueType, T, CorpusType>, optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::deref_mut(&raw mut corpus_value));
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit_5(seed, &raw const valid);
            }
            vector::<CorpusType, allocator<CorpusType>>::push_back_move_list_move(&raw mut (*this).seeds, optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::deref_mut_6(&raw mut corpus_value));
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_2<T: Copy, U: Copy>(
        ret: *mut optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>,
        this: *mut Self,
        mut prng: BitGenRef,
    ) where
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        Self: WithSeeds_2<ValueType, Derived, T, U>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
        CorpusType: New<*const CorpusType, false, (), (), (), false>,
    {
        if !eq::<function<*mut vector<ValueType, allocator<ValueType>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<ValueType, allocator<ValueType>>);
                invoke_fn::<vector<ValueType, allocator<ValueType>>>(t.p(), &raw mut (*this).seed_provider);
                <Self as WithSeeds_2<ValueType, Derived, T, U>>::with_seeds(this, t.live());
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
        *ret = optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::from_v_ref(vector::<CorpusType, allocator<CorpusType>>::index(&raw mut (*this).seeds, uniform_bit_gen_ref_u32(&raw mut prng, 0, vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds))));
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_3<T: Copy, U: Copy>(
        ret: *mut optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>,
        this: *mut Self,
        mut prng: BitGenRef,
    ) where
        __split_buffer<CorpusType>: rt::Destroy,
        optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>: rt::Destroy,
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        CorpusType: New<*mut CorpusType, false, (), (), (), false>
            + modules_fuzztest::Destroy<(), (), (), 0, 0, 0>
            + New<*const CorpusType, false, (), (), (), false>,
        Derived: FromValue_4<CorpusType, ValueType> + ValidateCorpusValue<CorpusType, T, U, (), (), ()>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
        AutodetectAggregatePrinter: PrintUserValue<ValueType>,
    {
        if !eq::<function<*mut vector<ValueType, allocator<ValueType>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<ValueType, allocator<ValueType>>);
                invoke_fn::<vector<ValueType, allocator<ValueType>>>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_vector_2::<T, U>(this, t.live());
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
        *ret = optional_2::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::from_v_ref(vector::<CorpusType, allocator<CorpusType>>::index(&raw mut (*this).seeds, uniform_bit_gen_ref_u32(&raw mut prng, 0, vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds))));
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_5(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>
    where
        __split_buffer<CorpusType>: rt::Destroy,
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        Derived: FromValue_2<
                ValueType,
                optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>,
                (),
                (),
            > + ValidateCorpusValue<CorpusType, (), (), (), (), ()>,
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
                Self::with_seeds_vector_9(this, t.live());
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
        optional_2::from_v_3(vector::<CorpusType, allocator<CorpusType>>::index(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(
                &raw mut prng,
                0,
                vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds),
            ),
        ))
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_6<T: Copy, U: Copy>(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>
    where
        __split_buffer<CorpusType>: rt::Destroy,
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        Derived: FromValue_2<
                ValueType,
                optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>,
                T,
                U,
            > + ValidateCorpusValue<CorpusType, (), (), (), (), ()>,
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
        optional_2::from_v_3(vector::<CorpusType, allocator<CorpusType>>::index(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(
                &raw mut prng,
                0,
                vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds),
            ),
        ))
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_7<T: Copy, U: Copy>(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>
    where
        __split_buffer<CorpusType>: rt::Destroy,
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        Derived: FromValue_2<
                ValueType,
                optional_2<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>,
                T,
                U,
            > + ValidateCorpusValue<CorpusType, (), (), (), (), ()>,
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
                Self::with_seeds_vector_11::<T, U>(this, t.live());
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
        optional_2::from_v_ref_2(*vector::<CorpusType, allocator<CorpusType>>::index(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(
                &raw mut prng,
                0,
                vector::<CorpusType, allocator<CorpusType>>::size(&raw const (*this).seeds),
            ),
        ))
    }

    #[inline]
    pub unsafe fn report_bad_seed_and_exit_2(seed: *const ValueType, status: *const Status)
    where
        FormatArgImpl: arg::Init<ValueType>,
    {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, basic_string<i8>);
            f_print_f::<524292, basic_string<i8>>(
                *stderr.p(),
                &FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".as_ptr()),
                {
                    Status::to_string(t.p(), status, status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        CustomPrinter::print_user_value::<ValueType>(
            &mut autodetect_type_printer_5(),
            seed,
            FormatRawSink::new::<basic_ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        f_print_f_io_file(*stderr.p(), &bind::FormatSpecTemplate::new(c"}\n".as_ptr()));
        exit(1)
    }
}

impl DomainBaseStmtSpecAggregateOfImpl {
    #[inline]
    pub unsafe fn get_random_value_stmt_spec(this: *mut Self, prng: BitGenRef) -> StmtSpec {
        AggregateOfImplWrapperKind::get_value(
            Self::derived(this),
            &Self::get_random_corpus_value::<ElementOfImplCorpusType, u8>(Self::derived(this) as *mut Self, prng),
        )
    }
}

impl<Derived: Copy, ValueType: Copy, T: Copy> DomainBase<Derived, ValueType, ValueType, T, T> {
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref_4(this: *mut Self, prng: BitGenRef) -> ValueType
    where
        Derived: arbitrary_impl::GetRandomCorpusValue<ValueType>,
    {
        Self::get_value(
            Self::derived(this) as *const Self,
            <Derived as arbitrary_impl::GetRandomCorpusValue<ValueType>>::get_random_corpus_value(
                Self::derived(this),
                prng,
            ),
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

    #[inline]
    pub unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> optional<ValueType>
    where
        IRObject: ToCorpus<ValueType>,
    {
        <IRObject as ToCorpus<ValueType>>::to_corpus(obj)
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: ValueType)
    where
        IRObject: serialization::New<ValueType>,
    {
        IRObject::from_corpus::<ValueType>(ret, v);
    }
}

impl<ValueType: Copy>
    DomainBase<
        ArbitraryImpl<ValueType>,
        ValueType,
        ValueType,
        vector<ValueType, allocator<ValueType>>,
        vector<ValueType, allocator<ValueType>>,
    >
{
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref_5(this: *mut Self, prng: BitGenRef) -> ValueType
    where
        __split_buffer<ValueType>: rt::Destroy,
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        Self: ReportBadSeedAndExit<ValueType>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
        optional<ValueType>: New<nullopt_t, false, (), (), (), false>,
        ArbitraryImpl<ValueType>: ChooseFromAll_2<ValueType>,
    {
        Self::get_value(
            Self::derived(this) as *const Self,
            ArbitraryImpl::<ValueType>::get_random_corpus_value_2(Self::derived(this), prng),
        )
    }
}

impl<Derived: Copy, ValueType: Copy>
    DomainBase<
        Derived,
        ValueType,
        ValueType,
        vector<ValueType, allocator<ValueType>>,
        vector<ValueType, allocator<ValueType>>,
    >
{
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref_6(this: *mut Self, prng: BitGenRef) -> ValueType
    where
        Derived: Init<ValueType> + Mutate<ValueType, (), (), (), ()>,
    {
        Self::get_value(
            Self::derived(this) as *const Self,
            Self::get_random_corpus_value::<(), ()>(Self::derived(this) as *mut Self, prng),
        )
    }

    #[inline]
    pub unsafe fn with_seeds_vector_12(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<ValueType>: rt::Destroy,
        Self: ReportBadSeedAndExit<ValueType>,
        Derived: ValidateCorpusValue<ValueType, (), (), (), (), ()>,
    {
        vector::<ValueType, allocator<ValueType>>::reserve_3(
            &raw mut (*this).seeds,
            vector::<ValueType, allocator<ValueType>>::size(&raw const (*this).seeds).wrapping_add(vector::<
                ValueType,
                allocator<ValueType>,
            >::size(
                seeds
            )),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin_const(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end_const(seeds).__i,
        ) {
            let mut corpus_value = Self::from_value(Self::derived(this) as *const Self, *seed);
            if !corpus_value.base.base.base.base.base.has_value() {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            <Derived as ValidateCorpusValue<ValueType, (), (), (), (), ()>>::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                optional::<ValueType>::deref_mut(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<ValueType, allocator<ValueType>>::push_back_move_move_4(
                &raw mut (*this).seeds,
                *optional::<ValueType>::deref_mut_3(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn with_seeds_vector_13(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<ValueType>: rt::Destroy,
        Self: ReportBadSeedAndExit<ValueType>,
        Derived: ValidateCorpusValue<ValueType, (), (), (), (), ()>,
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
            vector::<ValueType, allocator<ValueType>>::begin_const(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end_const(seeds).__i,
        ) {
            let mut corpus_value = Self::from_value(Self::derived(this) as *const Self, *seed);
            if !corpus_value.base.base.base.base.base.has_value() {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            <Derived as ValidateCorpusValue<ValueType, (), (), (), (), ()>>::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                optional::<ValueType>::deref_mut(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<ValueType, allocator<ValueType>>::push_back_move_move(
                &raw mut (*this).seeds,
                *optional::<ValueType>::deref_mut_3(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_8(this: *mut Self, mut prng: BitGenRef) -> optional<ValueType>
    where
        __split_buffer<ValueType>: rt::Destroy,
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        Self: ReportBadSeedAndExit<ValueType>,
        Derived: ValidateCorpusValue<ValueType, (), (), (), (), ()>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
        optional<ValueType>: New<nullopt_t, false, (), (), (), false>,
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
        if vector::<ValueType, allocator<ValueType>>::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return <optional<ValueType> as New<nullopt_t, false, (), (), (), false>>::new(NULLOPT);
        }
        optional::from_v_ref(*vector::<ValueType, allocator<ValueType>>::index(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(
                &raw mut prng,
                0,
                vector::<ValueType, allocator<ValueType>>::size(&raw const (*this).seeds),
            ),
        ))
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_9(this: *mut Self, mut prng: BitGenRef) -> optional<ValueType>
    where
        __split_buffer<ValueType>: rt::Destroy,
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        Self: ReportBadSeedAndExit<ValueType>,
        Derived: ValidateCorpusValue<ValueType, (), (), (), (), ()>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
        optional<ValueType>: New<nullopt_t, false, (), (), (), false>,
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
        if vector::<ValueType, allocator<ValueType>>::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return <optional<ValueType> as New<nullopt_t, false, (), (), (), false>>::new(NULLOPT);
        }
        optional::from_v_ref(*vector::<ValueType, allocator<ValueType>>::index(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(
                &raw mut prng,
                0,
                vector::<ValueType, allocator<ValueType>>::size(&raw const (*this).seeds),
            ),
        ))
    }
}

impl<ValueType: Copy> DomainBase<ElementOfImpl<ValueType>, ValueType, ElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref_8(ret: *mut ValueType, this: *mut Self, prng: BitGenRef)
    where
        ElementOfImpl<ValueType>: element_of_impl::GetValue<ValueType> + Init<ElementOfImplCorpusType>,
    {
        <ElementOfImpl<ValueType> as element_of_impl::GetValue<ValueType>>::get_value(
            ret,
            Self::derived(this),
            Self::get_random_corpus_value::<(), ()>(Self::derived(this) as *mut Self, prng),
        );
    }

    #[inline]
    pub unsafe fn with_seeds_vector_16(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut ElementOfImpl<ValueType>
    where
        Self: ReportBadSeedAndExit<ValueType>,
    {
        VectorElementOfImplCorpusTypeAllocator::reserve(
            &raw mut (*this).seeds,
            VectorElementOfImplCorpusTypeAllocator::size(&raw const (*this).seeds).wrapping_add(vector::<
                ValueType,
                allocator<ValueType>,
            >::size(
                seeds
            )),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin_const(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end_const(seeds).__i,
        ) {
            let mut corpus_value = <ElementOfImpl<ValueType>>::from_value_2(Self::derived(this), seed);
            if !corpus_value.base.base.base.base.base.has_value() {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            VectorElementOfImplCorpusTypeAllocator::push_back_move_move(
                &raw mut (*this).seeds,
                *optional::<usize>::deref_mut_3(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_10(this: *mut Self, mut prng: BitGenRef) -> optional<usize>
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
                Self::with_seeds_vector_16(this, t.live());
            }
            <function<*mut vector<ValueType, allocator<ValueType>>>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if VectorElementOfImplCorpusTypeAllocator::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        optional::from_v_ref(*VectorElementOfImplCorpusTypeAllocator::index(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(
                &raw mut prng,
                0,
                VectorElementOfImplCorpusTypeAllocator::size(&raw const (*this).seeds),
            ),
        ))
    }
}

impl<T: Copy, U: Copy> DomainBase<MapImpl<ArbitraryJsonPrimitiveClosure<T>, U, Value, T>, Value, tuple<T>> {
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref_9<V: Copy>(ret: *mut Value, this: *mut Self, prng: BitGenRef)
    where
        ArbitraryJsonPrimitiveClosure<T>: Call<T>,
        MapImpl<ArbitraryJsonPrimitiveClosure<T>, U, Value, T>: Init<tuple<T>>,
        MapImplMutateClosure<ArbitraryJsonPrimitiveClosure<T>, U, Value, T>: ApplyIndex_4,
    {
        <MapImpl<ArbitraryJsonPrimitiveClosure<T>, U, Value, T>>::get_value_tuple::<V>(
            ret,
            Self::derived(this),
            &Self::get_random_corpus_value::<(), ()>(Self::derived(this) as *mut Self, prng),
        );
    }
}

impl<T: Copy, U: Copy, V: Copy> DomainBase<MapImpl<T, U, Value, V>, Value, tuple<V>> {
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref_10<
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        const N: bool,
    >(
        ret: *mut Value,
        this: *mut Self,
        prng: BitGenRef,
    ) where
        optional_2<tuple<V>, __optional_move_base<tuple<V>, __optional_destruct_base<tuple<V>>>>: rt::Destroy,
        tuple<V>: rt::Destroy,
        MapImpl<T, U, Value, V>: domain_core::GetValue<Value, tuple<V>, W>,
        Self: WithSeeds<Value, MapImpl<T, U, Value, V>, W, ()>,
        V: ConstructCopy<*const V, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        MapImplInitClosure<T, U>: Call_2<tuple<V>, *mut U, U>,
        ContainerOfImplBase<X, Y, Z, V, T2, T2_2>: container_of_impl::Mutate<V, T2_3, N, 0>,
    {
        {
            rt::temp!(t, tuple<V>);
            <MapImpl<T, U, Value, V> as domain_core::GetValue<Value, tuple<V>, W>>::get_value(
                ret,
                Self::derived(this),
                {
                    Self::get_random_corpus_value_4::<W, X, Y, Z, T2, T2_2, T2_3, N>(
                        t.p(),
                        Self::derived(this) as *mut Self,
                        prng,
                    );
                    t.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn get_random_corpus_value_4<
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        const N: bool,
    >(
        ret: *mut tuple<V>,
        this: *mut Self,
        mut prng: BitGenRef,
    ) where
        optional_2<tuple<V>, __optional_move_base<tuple<V>, __optional_destruct_base<tuple<V>>>>: rt::Destroy,
        tuple<V>: rt::Destroy,
        Self: WithSeeds<Value, MapImpl<T, U, Value, V>, W, ()>,
        V: ConstructCopy<*const V, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        MapImplInitClosure<T, U>: Call_2<tuple<V>, *mut U, U>,
        ContainerOfImplBase<X, Y, Z, V, T2, T2_2>: container_of_impl::Mutate<V, T2_3, N, 0>,
    {
        <MapImpl<T, U, Value, V>>::init::<W>(ret, Self::derived(this), prng);
        let _corpus_val = rt::guard(ret);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(&raw mut prng, 0, max_mutations);
        while i > 0 {
            <MapImpl<T, U, Value, V>>::mutate_2::<X, Y, Z, T2, T2_2, T2_3, N>(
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
}

impl<T: Copy, U: Copy, ValueType: Copy, V: Copy> DomainBase<MapImpl<T, U, ValueType, V>, ValueType, tuple<V>> {
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref_11<W: Copy>(this: *mut Self, prng: BitGenRef) -> ValueType
    where
        T: regexp_fuzzer::Call_2<W, ValueType>,
        U: aggregate_of_impl::GetValue<V, W, ()>,
        MapImpl<T, U, ValueType, V>: Init<tuple<V>>,
        MapImplMutateClosure<T, U, ValueType, V>: ApplyIndex_4,
    {
        <MapImpl<T, U, ValueType, V>>::get_value_tuple_2::<W>(
            Self::derived(this),
            &Self::get_random_corpus_value::<(), ()>(Self::derived(this) as *mut Self, prng),
        )
    }
}

impl DomainBaseArbitrarySimdClosure {
    #[inline]
    pub unsafe fn get_random_value_arbitrary_simd_closure(this: *mut Self, prng: BitGenRef) -> Simd128 {
        ReversibleMapImplArbitrarySimdClosure::get_value(
            Self::derived(this),
            &Self::get_random_corpus_value::<(), ()>(Self::derived(this) as *mut Self, prng),
        )
    }

    #[inline]
    pub unsafe fn with_seeds_arbitrary_simd_closure(
        this: *mut Self,
        seeds: *const VectorSimd128Allocator,
    ) -> *mut ReversibleMapImplArbitrarySimdClosure {
        VectorI32ArrayTupleAllocator::reserve(
            &raw mut (*this).seeds,
            VectorI32ArrayTupleAllocator::size(&raw const (*this).seeds)
                .wrapping_add(VectorSimd128Allocator::size(seeds)),
        );
        for seed in
            rt::each(VectorSimd128Allocator::begin_const(seeds).__i, VectorSimd128Allocator::end_const(seeds).__i)
        {
            let mut corpus_value = ReversibleMapImplArbitrarySimdClosure::from_value(Self::derived(this), *seed);
            if !OptionalStorageBaseI32ArrayTuple::has_value_3(&raw const corpus_value.base.base.base.base.base) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    Self::report_bad_seed_and_exit_2(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            ReversibleMapImplArbitrarySimdClosure::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                optional_2::<TupleI32Array, OptionalMoveBaseI32ArrayTuple>::deref_mut_4(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit_2(seed, &raw const valid);
            }
            VectorI32ArrayTupleAllocator::push_back_move_move(
                &raw mut (*this).seeds,
                *optional_2::<TupleI32Array, OptionalMoveBaseI32ArrayTuple>::deref_mut_9(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_arbitrary_simd_closure(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> optional_2<TupleI32Array, OptionalMoveBaseI32ArrayTuple> {
        if !eq::<function<*mut VectorSimd128Allocator>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, VectorSimd128Allocator);
                invoke_fn::<VectorSimd128Allocator>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_arbitrary_simd_closure(this, t.live());
            }
            <function<*mut VectorSimd128Allocator>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if VectorI32ArrayTupleAllocator::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return optional_2::<TupleI32Array, OptionalMoveBaseI32ArrayTuple>::from_nullopt_t(NULLOPT);
        }
        optional_2::from_v_ref_2(*VectorI32ArrayTupleAllocator::index(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(&raw mut prng, 0, VectorI32ArrayTupleAllocator::size(&raw const (*this).seeds)),
        ))
    }
}

impl<Derived: Copy, ValueType: Copy, CorpusType: Copy, T: Copy> DomainBase<Derived, ValueType, CorpusType, T> {
    #[inline]
    pub unsafe fn init_with_traversal_ctx_3<U: Copy, V: Copy>(
        ret: *mut U,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<Derived>,
    ) where
        CorpusType: rt::Destroy,
        U: statusor::Construct + Construct_2<*mut CorpusType, CorpusType>,
        Derived: domain_core::Init<CorpusType, V, ()>,
    {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<Derived>::status(&raw mut status_value, ctx as *const TraversalContext<Derived>);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                <U as statusor::Construct>::construct(ret, &raw const status_value);
                return;
            }
        }
        {
            rt::temp!(t, CorpusType);
            <Derived as domain_core::Init<CorpusType, V, ()>>::init(t.p(), Self::derived(this), prng);
            <U as Construct_2<*mut CorpusType, CorpusType>>::construct(ret, t.live());
        }
    }
}

impl<Derived: Copy, CorpusType: Copy> DomainBase<Derived, basic_string<i8>, CorpusType> {
    #[inline]
    pub unsafe fn init_with_traversal_ctx_4(
        ret: *mut StatusOr<CorpusType>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<Derived>,
    ) where
        CorpusType: rt::Destroy + New<*mut CorpusType, false, (), (), (), false>,
        Derived: domain_core::Init<CorpusType, (), ()>,
    {
        fuzztest_return_if_not_ok!(ctx, ret);
        {
            rt::temp!(t, CorpusType);
            <Derived as domain_core::Init<CorpusType, (), ()>>::init(t.p(), Self::derived(this), prng);
            <StatusOr<CorpusType>>::construct_from_u(ret, t.live());
        }
    }
}

impl DomainBaseFlagBitFlagCombinationOfImpl {
    #[inline]
    pub unsafe fn parse_corpus_flag(this: *const Self, obj: *const IRObject) -> optional<i32> {
        IRObject::to_corpus_flag(obj)
    }

    #[inline]
    pub unsafe fn with_seeds_flag_bit_flag_combination_of_impl(
        this: *mut Self,
        seeds: *const VectorI32Allocator,
    ) -> *mut BitFlagCombinationOfImpl {
        VectorI32Allocator::reserve(
            &raw mut (*this).seeds,
            VectorI32Allocator::size(&raw const (*this).seeds).wrapping_add(VectorI32Allocator::size(seeds)),
        );
        for seed in rt::each(VectorI32Allocator::begin_const(seeds).__i, VectorI32Allocator::end_const(seeds).__i) {
            let mut corpus_value = Self::from_value(Self::derived(this) as *const Self, *seed);
            if !corpus_value.base.base.base.base.base.has_value() {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    Self::report_bad_seed_and_exit_flag(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            BitFlagCombinationOfImpl::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                *optional::<i32>::deref_mut(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit_flag(seed, &raw const valid);
            }
            VectorI32Allocator::push_back_move_move(
                &raw mut (*this).seeds,
                *optional::<i32>::deref_mut_3(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_flag_bit_flag_combination_of_impl(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> optional<i32> {
        if !eq::<function<*mut VectorI32Allocator>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, VectorI32Allocator);
                invoke_fn::<VectorI32Allocator>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_flag_bit_flag_combination_of_impl(this, t.live());
            }
            <function<*mut VectorI32Allocator>>::assign_mutrtcvoid_fn(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if VectorI32Allocator::empty(&raw const (*this).seeds) || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        optional::from_v_ref(*VectorI32Allocator::index(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(&raw mut prng, 0, VectorI32Allocator::size(&raw const (*this).seeds)),
        ))
    }
}

impl<Derived: Copy, T: Copy, const N: usize>
    DomainBase<
        Derived,
        array<T, N>,
        array<T, N>,
        vector<array<T, N>, allocator<array<T, N>>>,
        vector<array<T, N>, allocator<array<T, N>>>,
    >
{
    #[inline]
    pub unsafe fn with_seeds_array_vector(
        this: *mut Self,
        seeds: *const vector<array<T, N>, allocator<array<T, N>>>,
    ) -> *mut Derived
    where
        __split_buffer<array<T, N>>: rt::Destroy,
        Derived: FromValue_3<T, N> + ValidateCorpusValue<array<T, N>, (), (), (), (), ()>,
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
            vector::<array<T, N>, allocator<array<T, N>>>::begin_const(seeds).__i,
            vector::<array<T, N>, allocator<array<T, N>>>::end_const(seeds).__i,
        ) {
            let mut corpus_value = <Derived as FromValue_3<T, N>>::from_value(Self::derived(this), *seed);
            if !__optional_storage_base::<array<T, N>, OptionalDestructBaseTrue<array<T, N>>>::has_value_3(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            <Derived as ValidateCorpusValue<array<T, N>, (), (), (), (), ()>>::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                optional::<array<T, N>>::deref_mut_2(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<array<T, N>, allocator<array<T, N>>>::push_back_move_move(
                &raw mut (*this).seeds,
                *optional::<array<T, N>>::deref_mut_4(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }
}

impl<Derived: Copy, ValueType: Copy, T: Copy>
    DomainBase<
        Derived,
        ValueType,
        tuple<T>,
        vector<tuple<T>, allocator<tuple<T>>>,
        vector<ValueType, allocator<ValueType>>,
    >
{
    #[inline]
    pub unsafe fn with_seeds_vector_4(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<tuple<T>>: rt::Destroy,
        Derived: FromValue_5<ValueType, T> + ValidateCorpusValue<tuple<T>, (), (), (), (), ()>,
        Self: ReportBadSeedAndExit<ValueType>,
    {
        vector::<tuple<T>, allocator<tuple<T>>>::reserve(
            &raw mut (*this).seeds,
            vector::<tuple<T>, allocator<tuple<T>>>::size(&raw const (*this).seeds).wrapping_add(vector::<
                ValueType,
                allocator<ValueType>,
            >::size(
                seeds
            )),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin_const(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end_const(seeds).__i,
        ) {
            let mut corpus_value = <Derived as FromValue_5<ValueType, T>>::from_value(Self::derived(this), *seed);
            if !corpus_value.base.base.base.base.base.has_value() {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            <Derived as ValidateCorpusValue<tuple<T>, (), (), (), (), ()>>::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                optional_2::<tuple<T>, OptionalMoveBaseTrue<tuple<T>, __optional_copy_base<tuple<T>>>>::deref_mut_3(
                    &raw mut corpus_value,
                ),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<tuple<T>, allocator<tuple<T>>>::push_back_move_move(
                &raw mut (*this).seeds,
                *optional_2::<tuple<T>, OptionalMoveBaseTrue<tuple<T>, __optional_copy_base<tuple<T>>>>::deref_mut_7(
                    &raw mut corpus_value,
                ),
            );
        }
        Self::derived(this)
    }
}

impl DomainBaseRecursionGroupAggregateOfImpl {
    #[inline]
    pub unsafe fn with_seeds_recursion_group_aggregate_of_impl(
        this: *mut Self,
        seeds: *const VectorRecursionGroupAllocator,
    ) -> *mut AggregateOfImplSubType {
        VectorList::reserve_list(
            &raw mut (*this).seeds,
            VectorList::size(&raw const (*this).seeds).wrapping_add(VectorRecursionGroupAllocator::size(seeds)),
        );
        for seed in rt::each(
            VectorRecursionGroupAllocator::begin_const(seeds).__i,
            VectorRecursionGroupAllocator::end_const(seeds).__i,
        ) {
            let mut corpus_value = rt::room!(OptionalTupleListTupleVariantTupleListTuple);
            AggregateOfImplSubType::from_value::<(), ()>(&raw mut corpus_value, Self::derived(this), seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !OptionalStorageBaseTupleListTupleVariantTupleListTuple::has_value_2(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            AggregateOfImplSubType::validate_corpus_value_recursion_group(
                &raw mut valid,
                Self::derived(this),
                OptionalTupleListTupleVariantTupleListTuple::deref_mut(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit(seed, &raw const valid);
            }
            VectorList::push_back_move_tuple_list_tuple_variant_tuple_list_tuple(
                &raw mut (*this).seeds,
                OptionalTupleListTupleVariantTupleListTuple::deref_mut_6(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }
}

impl DomainBaseBoolArbitraryImpl {
    #[inline]
    pub unsafe fn with_seeds_bool_arbitrary_impl(
        this: *mut Self,
        seeds: *const VectorBoolAllocator,
    ) -> *mut ArbitraryImplBool {
        VectorBoolAllocator::reserve(
            &raw mut (*this).seeds,
            VectorBoolAllocator::size(&raw const (*this).seeds).wrapping_add(VectorBoolAllocator::size(seeds)),
        );
        let mut begin = VectorBoolAllocator::begin_const(seeds);
        let end = VectorBoolAllocator::end_const(seeds);
        while !bit_reference::eq::<VectorBoolAllocator>(begin, end) {
            {
                let seed = begin.deref();
                let mut corpus_value = Self::from_value(Self::derived(this) as *const Self, seed);
                if !corpus_value.base.base.base.base.base.has_value() {
                    {
                        rt::temp!(t, Status);
                        invalid_argument_error(
                            t.p(),
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                                __size: 56,
                                _of: std::marker::PhantomData,
                            },
                            SourceLocation::current(
                                rt::zeroed!(PrivateTag),
                                190,
                                c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                            ),
                        );
                        Self::report_bad_seed_and_exit_3(&raw const seed, t.live());
                    }
                }
                let mut valid = rt::room!(Status);
                ArbitraryImplBool::validate_corpus_value(
                    &raw mut valid,
                    Self::derived(this),
                    optional::<bool>::deref_mut(&raw mut corpus_value),
                );
                let _valid = rt::guard(&raw mut valid);
                if !Status::ok(&raw const valid) {
                    Self::report_bad_seed_and_exit_3(&raw const seed, &raw const valid);
                }
                VectorBoolAllocator::push_back(
                    &raw mut (*this).seeds,
                    optional::<bool>::deref_mut_3(&raw mut corpus_value),
                );
            }
            <__bit_iterator<VectorBoolAllocator, true>>::inc(&raw mut begin);
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_bool(this: *mut Self, mut prng: BitGenRef) -> optional<bool> {
        if !eq::<function<*mut VectorBoolAllocator>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, VectorBoolAllocator);
                invoke_fn::<VectorBoolAllocator>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_bool_arbitrary_impl(this, t.live());
            }
            <function<*mut VectorBoolAllocator>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if VectorBoolAllocator::empty(&raw const (*this).seeds) || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return optional::<bool>::from_nullopt_t_bool(NULLOPT);
        }
        optional::<bool>::from_v_bool_vector___bit_reference(VectorBoolAllocator::index(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(&raw mut prng, 0, VectorBoolAllocator::size(&raw const (*this).seeds)),
        ))
    }
}

impl DomainBaseBoolElementOfImpl {
    #[inline]
    pub unsafe fn with_seeds_bool_element_of_impl(
        this: *mut Self,
        seeds: *const VectorBoolAllocator,
    ) -> *mut ElementOfImpl<bool, VectorBoolAllocator> {
        VectorElementOfImplCorpusTypeAllocator::reserve(
            &raw mut (*this).seeds,
            VectorElementOfImplCorpusTypeAllocator::size(&raw const (*this).seeds)
                .wrapping_add(VectorBoolAllocator::size(seeds)),
        );
        let mut begin = VectorBoolAllocator::begin_const(seeds);
        let end = VectorBoolAllocator::end_const(seeds);
        while !bit_reference::eq::<VectorBoolAllocator>(begin, end) {
            {
                let seed = begin.deref();
                let mut corpus_value =
                    ElementOfImpl::<bool, VectorBoolAllocator>::from_value_bool(Self::derived(this), seed);
                if !corpus_value.base.base.base.base.base.has_value() {
                    {
                        rt::temp!(t, Status);
                        invalid_argument_error(
                            t.p(),
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                                __size: 56,
                                _of: std::marker::PhantomData,
                            },
                            SourceLocation::current(
                                rt::zeroed!(PrivateTag),
                                190,
                                c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                            ),
                        );
                        Self::report_bad_seed_and_exit_3(&raw const seed, t.live());
                    }
                }
                let mut valid = rt::room!(Status);
                ElementOfImpl::<bool, VectorBoolAllocator>::validate_corpus_value(
                    &raw mut valid,
                    Self::derived(this),
                    *optional::<usize>::deref_mut(&raw mut corpus_value),
                );
                let _valid = rt::guard(&raw mut valid);
                if !Status::ok(&raw const valid) {
                    Self::report_bad_seed_and_exit_3(&raw const seed, &raw const valid);
                }
                VectorElementOfImplCorpusTypeAllocator::push_back_move_move(
                    &raw mut (*this).seeds,
                    *optional::<usize>::deref_mut_3(&raw mut corpus_value),
                );
            }
            <__bit_iterator<VectorBoolAllocator, true>>::inc(&raw mut begin);
        }
        Self::derived(this)
    }
}

impl<Derived: Copy, ValueType: Copy> DomainBase<Derived, ValueType, ElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn with_seeds_vector_17(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        Derived: element_of_impl::FromValue<ValueType>
            + bit_flag_combination_of_impl::ValidateCorpusValue<ElementOfImplCorpusType>,
        Self: ReportBadSeedAndExit<ValueType>,
    {
        VectorElementOfImplCorpusTypeAllocator::reserve(
            &raw mut (*this).seeds,
            VectorElementOfImplCorpusTypeAllocator::size(&raw const (*this).seeds).wrapping_add(vector::<
                ValueType,
                allocator<ValueType>,
            >::size(
                seeds
            )),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin_const(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end_const(seeds).__i,
        ) {
            let mut corpus_value =
                <Derived as element_of_impl::FromValue<ValueType>>::from_value(Self::derived(this), *seed);
            if !corpus_value.base.base.base.base.base.has_value() {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            <Derived as bit_flag_combination_of_impl::ValidateCorpusValue<ElementOfImplCorpusType>>::validate_corpus_value(&raw mut valid, Self::derived(this), *optional::<usize>::deref_mut(&raw mut corpus_value));
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            VectorElementOfImplCorpusTypeAllocator::push_back_move_move(
                &raw mut (*this).seeds,
                *optional::<usize>::deref_mut_3(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }
}

impl DomainBaseInRegexpImpl {
    #[inline]
    pub unsafe fn with_seeds_in_regexp_impl(this: *mut Self, seeds: *const VectorStringAllocator) -> *mut InRegexpImpl {
        VectorRegexpDFAEdgeVectorAllocator::reserve(
            &raw mut (*this).seeds,
            VectorRegexpDFAEdgeVectorAllocator::size(&raw const (*this).seeds)
                .wrapping_add(VectorStringAllocator::size(seeds)),
        );
        for seed in rt::each(VectorStringAllocator::begin_const(seeds).__i, VectorStringAllocator::end_const(seeds).__i)
        {
            rt::object!(optional_2<VectorRegexpDFAEdgeAllocator, OptionalMoveBaseRegexpDFAEdgeVector>, corpus_value = InRegexpImpl::from_value(Self::derived(this), seed));
            if !OptionalStorageBaseRegexpDFAEdgeVector::has_value_2(&raw const (*corpus_value).base.base.base.base.base)
            {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    Self::report_bad_seed_and_exit_string(seed, t.live());
                }
            }
            rt::object!(
                Status,
                valid = InRegexpImpl::validate_corpus_value(
                    Self::derived(this),
                    optional_2::<VectorRegexpDFAEdgeAllocator, OptionalMoveBaseRegexpDFAEdgeVector>::deref_mut(
                        corpus_value
                    )
                )
            );
            if !Status::ok(valid) {
                Self::report_bad_seed_and_exit_string(seed, valid);
            }
            VectorRegexpDFAEdgeVectorAllocator::push_back_move(
                &raw mut (*this).seeds,
                optional_2::<VectorRegexpDFAEdgeAllocator, OptionalMoveBaseRegexpDFAEdgeVector>::deref_mut_6(
                    corpus_value,
                ),
            );
        }
        Self::derived(this)
    }
}

impl<T: Copy, U: Copy, ValueType: Copy, V: Copy>
    DomainBase<
        MapImpl<T, U, ValueType, V, vector<ValueType, allocator<ValueType>>>,
        ValueType,
        tuple<V>,
        vector<tuple<V>, allocator<tuple<V>>>,
        vector<ValueType, allocator<ValueType>>,
    >
{
    #[inline]
    pub unsafe fn with_seeds_vector_18(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut MapImpl<T, U, ValueType, V, vector<ValueType, allocator<ValueType>>>
    where
        __split_buffer<tuple<V>>: rt::Destroy,
        Self: ReportBadSeedAndExit<ValueType>,
        MapImplValidateCorpusValueClosure<T, U, ValueType, V, vector<ValueType, allocator<ValueType>>>: ApplyIndex_3,
    {
        vector::<tuple<V>, allocator<tuple<V>>>::reserve_3(
            &raw mut (*this).seeds,
            vector::<tuple<V>, allocator<tuple<V>>>::size(&raw const (*this).seeds).wrapping_add(vector::<
                ValueType,
                allocator<ValueType>,
            >::size(
                seeds
            )),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin_const(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end_const(seeds).__i,
        ) {
            let mut corpus_value = MapImpl::<T, U, ValueType, V, vector<ValueType, allocator<ValueType>>>::from_value(
                Self::derived(this),
                seed,
            );
            if !corpus_value.base.base.base.base.base.has_value() {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            MapImpl::<T, U, ValueType, V, vector<ValueType, allocator<ValueType>>>::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                optional_2::<tuple<V>, OptionalMoveBaseTrue<tuple<V>, __optional_copy_base<tuple<V>>>>::deref_mut_3(
                    &raw mut corpus_value,
                ),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<tuple<V>, allocator<tuple<V>>>::push_back_move_move_4(
                &raw mut (*this).seeds,
                *optional_2::<tuple<V>, OptionalMoveBaseTrue<tuple<V>, __optional_copy_base<tuple<V>>>>::deref_mut_7(
                    &raw mut corpus_value,
                ),
            );
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_11(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> optional_2<tuple<V>, OptionalMoveBaseTrue<tuple<V>, __optional_copy_base<tuple<V>>>>
    where
        __split_buffer<tuple<V>>: rt::Destroy,
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        Self: ReportBadSeedAndExit<ValueType>,
        MapImplValidateCorpusValueClosure<T, U, ValueType, V, vector<ValueType, allocator<ValueType>>>: ApplyIndex_3,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
    {
        if !eq::<function<*mut vector<ValueType, allocator<ValueType>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<ValueType, allocator<ValueType>>);
                invoke_fn::<vector<ValueType, allocator<ValueType>>>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_vector_18(this, t.live());
            }
            <function<*mut vector<ValueType, allocator<ValueType>>>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if vector::<tuple<V>, allocator<tuple<V>>>::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return optional_2::<tuple<V>, OptionalMoveBaseTrue<tuple<V>, __optional_copy_base<tuple<V>>>>::from_nullopt_t(NULLOPT);
        }
        optional_2::from_v_ref_2(*vector::<tuple<V>, allocator<tuple<V>>>::index(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(
                &raw mut prng,
                0,
                vector::<tuple<V>, allocator<tuple<V>>>::size(&raw const (*this).seeds),
            ),
        ))
    }
}

impl DomainBaseArbitraryBinopStructureClosure {
    #[inline]
    pub unsafe fn with_seeds_arbitrary_binop_structure_closure(
        this: *mut Self,
        seeds: *const VectorBoolAllocator,
    ) -> *mut MapImplI32 {
        VectorI32TupleAllocator::reserve(
            &raw mut (*this).seeds,
            VectorI32TupleAllocator::size(&raw const (*this).seeds).wrapping_add(VectorBoolAllocator::size(seeds)),
        );
        let mut begin = VectorBoolAllocator::begin_const(seeds);
        let end = VectorBoolAllocator::end_const(seeds);
        while !bit_reference::eq::<VectorBoolAllocator>(begin, end) {
            {
                let seed = begin.deref();
                let mut corpus_value = MapImplI32::from_value(Self::derived(this), &raw const seed);
                if !corpus_value.base.base.base.base.base.has_value() {
                    {
                        rt::temp!(t, Status);
                        invalid_argument_error(
                            t.p(),
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                                __size: 56,
                                _of: std::marker::PhantomData,
                            },
                            SourceLocation::current(
                                rt::zeroed!(PrivateTag),
                                190,
                                c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                            ),
                        );
                        Self::report_bad_seed_and_exit_3(&raw const seed, t.live());
                    }
                }
                let mut valid = rt::room!(Status);
                MapImplI32::validate_corpus_value(
                    &raw mut valid,
                    Self::derived(this),
                    OptionalI32Tuple::deref_mut_3(&raw mut corpus_value),
                );
                let _valid = rt::guard(&raw mut valid);
                if !Status::ok(&raw const valid) {
                    Self::report_bad_seed_and_exit_3(&raw const seed, &raw const valid);
                }
                VectorI32TupleAllocator::push_back_move_move(
                    &raw mut (*this).seeds,
                    *OptionalI32Tuple::deref_mut_7(&raw mut corpus_value),
                );
            }
            <__bit_iterator<VectorBoolAllocator, true>>::inc(&raw mut begin);
        }
        Self::derived(this)
    }
}

impl DomainBaseRecursionGroupAggregateOfImplOneOfImpl {
    #[inline]
    pub unsafe fn with_seeds_recursion_group_aggregate_of_impl_one_of_impl(
        this: *mut Self,
        seeds: *const VectorRecursionGroupAllocator,
    ) -> *mut OneOfImplRecursionGroup {
        VectorTupleVariantTupleListTupleVariantAllocatorList::reserve(
            &raw mut (*this).seeds,
            VectorTupleVariantTupleListTupleVariantAllocatorList::size(&raw const (*this).seeds)
                .wrapping_add(VectorRecursionGroupAllocator::size(seeds)),
        );
        for seed in rt::each(
            VectorRecursionGroupAllocator::begin_const(seeds).__i,
            VectorRecursionGroupAllocator::end_const(seeds).__i,
        ) {
            let mut corpus_value =
                rt::room!(optional_2<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>);
            OneOfImplRecursionGroup::from_value(&raw mut corpus_value, Self::derived(this), seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !OptionalStorageBaseList::has_value(&raw const corpus_value.base.base.base.base.base) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            OneOfImplRecursionGroup::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                optional_2::<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>::deref_mut_list(
                    &raw mut corpus_value,
                ),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit(seed, &raw const valid);
            }
            VectorTupleVariantTupleListTupleVariantAllocatorList::push_back(
                &raw mut (*this).seeds,
                optional_2::<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>::deref_mut_list_2(
                    &raw mut corpus_value,
                ),
            );
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_recursion_group(
        ret: *mut optional_2<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>,
        this: *mut Self,
        mut prng: BitGenRef,
    ) {
        if !eq::<function<*mut VectorRecursionGroupAllocator>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, VectorRecursionGroupAllocator);
                invoke_fn::<VectorRecursionGroupAllocator>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_recursion_group_aggregate_of_impl_one_of_impl(this, t.live());
            }
            <function<*mut VectorRecursionGroupAllocator>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if VectorTupleVariantTupleListTupleVariantAllocatorList::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            *ret =
                optional_2::<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>::from_nullopt_t(NULLOPT);
            return;
        }
        optional_2::<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>::construct_from_v_tuple(
            ret,
            VectorTupleVariantTupleListTupleVariantAllocatorList::index(
                &raw mut (*this).seeds,
                uniform_bit_gen_ref_u32(
                    &raw mut prng,
                    0,
                    VectorTupleVariantTupleListTupleVariantAllocatorList::size(&raw const (*this).seeds),
                ),
            ),
        );
    }
}

impl DomainBaseFlagBitFlagCombinationOfImplOneOfImpl {
    #[inline]
    pub unsafe fn with_seeds_flag_bit_flag_combination_of_impl_one_of_impl(
        this: *mut Self,
        seeds: *const VectorI32Allocator,
    ) -> *mut OneOfImplFlag {
        VectorFlagVariantAllocator::reserve(
            &raw mut (*this).seeds,
            VectorFlagVariantAllocator::size(&raw const (*this).seeds).wrapping_add(VectorI32Allocator::size(seeds)),
        );
        for seed in rt::each(VectorI32Allocator::begin_const(seeds).__i, VectorI32Allocator::end_const(seeds).__i) {
            let mut corpus_value = OneOfImplFlag::from_value(Self::derived(this), seed);
            if !corpus_value.base.base.base.base.base.has_value() {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    Self::report_bad_seed_and_exit_flag(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            OneOfImplFlag::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                optional::<VariantFlag>::deref_mut(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit_flag(seed, &raw const valid);
            }
            VectorFlagVariantAllocator::push_back_move_move(
                &raw mut (*this).seeds,
                *optional::<VariantFlag>::deref_mut_3(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_flag_bit_flag_combination_of_impl_one_of_impl(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> optional<VariantFlag> {
        if !eq::<function<*mut VectorI32Allocator>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, VectorI32Allocator);
                invoke_fn::<VectorI32Allocator>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_flag_bit_flag_combination_of_impl_one_of_impl(this, t.live());
            }
            <function<*mut VectorI32Allocator>>::assign_mutrtcvoid_fn(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if VectorFlagVariantAllocator::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::from_v_ref(*VectorFlagVariantAllocator::index(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(&raw mut prng, 0, VectorFlagVariantAllocator::size(&raw const (*this).seeds)),
        ))
    }
}

impl<Derived: Copy, ValueType: Copy, T: Copy, U: Copy, V: Copy> DomainBase<Derived, ValueType, variant_2<T, U, V>> {
    #[inline]
    pub unsafe fn with_seeds_vector_19(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut Derived
    where
        __split_buffer<variant_2<T, U, V>>: rt::Destroy,
        Derived:
            one_of_impl::FromValue<ValueType, T, U, V> + ValidateCorpusValue<variant_2<T, U, V>, (), (), (), (), ()>,
        Self: ReportBadSeedAndExit<ValueType>,
    {
        vector::<variant_2<T, U, V>, allocator<variant_2<T, U, V>>>::reserve(
            &raw mut (*this).seeds,
            vector::<variant_2<T, U, V>, allocator<variant_2<T, U, V>>>::size(&raw const (*this).seeds)
                .wrapping_add(vector::<ValueType, allocator<ValueType>>::size(seeds)),
        );
        for seed in rt::each(
            vector::<ValueType, allocator<ValueType>>::begin_const(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end_const(seeds).__i,
        ) {
            let mut corpus_value =
                <Derived as one_of_impl::FromValue<ValueType, T, U, V>>::from_value(Self::derived(this), seed);
            if !__optional_storage_base::<variant_2<T, U, V>, OptionalDestructBaseTrue<variant_2<T, U, V>>>::has_value_3(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            <Derived as ValidateCorpusValue<variant_2<T, U, V>, (), (), (), (), ()>>::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                optional::<variant_2<T, U, V>>::deref_mut_2(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<variant_2<T, U, V>, allocator<variant_2<T, U, V>>>::push_back_move_move(
                &raw mut (*this).seeds,
                *optional::<variant_2<T, U, V>>::deref_mut_4(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }
}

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
    #[inline]
    pub unsafe fn with_seeds_vector_20<U: Copy>(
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
        ValueType: ConstructCopy<*const ValueType, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + Size
            + small_vector::Begin<*const ValueType, __wrap_iter<*const U>>
            + End<*const ValueType, __wrap_iter<*const U>>,
        Self: ReportBadSeedAndExit<ValueType>,
        T: ValidateCorpusValue<U, (), (), (), (), ()>,
        vector<ValueType, allocator<ValueType>>: PushBack<ValueType>,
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
            vector::<ValueType, allocator<ValueType>>::begin_const(seeds).__i,
            vector::<ValueType, allocator<ValueType>>::end_const(seeds).__i,
        ) {
            let mut corpus_value = rt::room::<
                optional_2<ValueType, __optional_move_base<ValueType, __optional_destruct_base<ValueType>>>,
            >();
            ContainerOfImplBase::<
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
            >::from_value_2(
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
            if !__optional_storage_base::<ValueType, __optional_destruct_base<ValueType>>::has_value_2(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Seed could not be converted to the internal corpus value".as_ptr(),
                            __size: 56,
                            _of: std::marker::PhantomData,
                        },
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
            ContainerOfImplBase::<SequenceContainerOfImpl<ValueType, T, ValueType, ContainerDictionary<ValueType>, optional_2<DictionaryEntry<ValueType>, __optional_move_base<DictionaryEntry<ValueType>, __optional_destruct_base<DictionaryEntry<ValueType>>>>>, ValueType, T, ValueType, ContainerDictionary<ValueType>, optional_2<DictionaryEntry<ValueType>, __optional_move_base<DictionaryEntry<ValueType>, __optional_destruct_base<DictionaryEntry<ValueType>>>>>::validate_corpus_value_2::<U>(&raw mut valid, Self::derived(this) as *const ContainerOfImplBase<SequenceContainerOfImpl<ValueType, T, ValueType, ContainerDictionary<ValueType>, optional_2<DictionaryEntry<ValueType>, __optional_move_base<DictionaryEntry<ValueType>, __optional_destruct_base<DictionaryEntry<ValueType>>>>>, ValueType, T, ValueType, ContainerDictionary<ValueType>, optional_2<DictionaryEntry<ValueType>, __optional_move_base<DictionaryEntry<ValueType>, __optional_destruct_base<DictionaryEntry<ValueType>>>>>, optional_2::<ValueType, __optional_move_base<ValueType, __optional_destruct_base<ValueType>>>::deref_mut(&raw mut corpus_value));
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, &raw const valid);
            }
            <vector<ValueType, allocator<ValueType>> as PushBack<ValueType>>::push_back(&raw mut (*this).seeds, optional_2::<ValueType, __optional_move_base<ValueType, __optional_destruct_base<ValueType>>>::deref_mut_6(&raw mut corpus_value));
        }
        Self::derived(this)
    }
}

impl<ValueType: Copy, T: Copy, U: Copy>
    DomainBase<AssociativeContainerOfImpl<ValueType, T, U>, ValueType, list<U, allocator<U>>>
{
    #[inline]
    pub unsafe fn get_random_corpus_value_3<const N: bool>(
        ret: *mut list<U, allocator<U>>,
        this: *mut Self,
        mut prng: BitGenRef,
    ) where
        optional_2<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >: rt::Destroy,
        list<U, allocator<U>>: rt::Destroy
            + ConstructCopy<*const list<U, allocator<U>>, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + Erase<U>,
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        AssociativeContainerOfImpl<ValueType, T, U>: Grow<U> + MutateElement_2<U>,
        Self: WithSeeds<ValueType, AssociativeContainerOfImpl<ValueType, T, U>, (), ()>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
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
            <ContainerOfImplBase<AssociativeContainerOfImpl<ValueType, T, U>, ValueType, T, list<U, allocator<U>>>>::mutate_list_ref::<N>(Self::derived(this) as *mut ContainerOfImplBase<AssociativeContainerOfImpl<ValueType, T, U>, ValueType, T, list<U, allocator<U>>>, ret, prng, &MutationMetadata { cmp_tables: std::ptr::null::<TablesOfRecentCompares>() }, /* only_shrink= */ false);
            i -= 1;
        }
        core::mem::forget(_corpus_val);
    }
}

impl<ValueType: Copy, T: Copy, CorpusType: Copy, U: Copy, V: Copy>
    DomainBase<
        SequenceContainerOfImpl<ValueType, T, CorpusType, U, V>,
        ValueType,
        CorpusType,
        vector<CorpusType, allocator<CorpusType>>,
        vector<ValueType, allocator<ValueType>>,
    >
{
    #[inline]
    pub unsafe fn get_random_corpus_value_5<W: Copy, const N: bool, const M: usize>(
        ret: *mut CorpusType,
        this: *mut Self,
        mut prng: BitGenRef,
    ) where
        CorpusType: rt::Destroy,
        SequenceContainerOfImplBase<ValueType, T, CorpusType, U, V>: container_of_impl::Init<CorpusType>,
        ContainerOfImplBase<SequenceContainerOfImpl<ValueType, T, CorpusType, U, V>, ValueType, T, CorpusType, U, V>:
            container_of_impl::Mutate<CorpusType, W, N, M>,
    {
        <SequenceContainerOfImplBase<ValueType, T, CorpusType, U, V> as container_of_impl::Init<CorpusType>>::init(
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
            > as container_of_impl::Mutate<CorpusType, W, N, M>>::mutate(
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

impl DomainBaseWasmOpcodeTupleAggregateOfImplSimd128 {
    #[inline]
    pub unsafe fn maybe_get_random_seed_wasm_opcode_tuple_aggregate_of_impl(
        ret: *mut optional_2<
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyTuple,
        >,
        this: *mut Self,
        mut prng: BitGenRef,
    ) {
        if !eq::<function<*mut VectorWasmOpcodeU8>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, VectorWasmOpcodeU8);
                invoke_fn::<VectorWasmOpcodeU8>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_vector_7(this, t.live());
            }
            <function<*mut VectorWasmOpcodeU8>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if VectorElementOfImplCorpusTypeTupleAllocatorCopyableAnyTuple::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            optional_2::<
                TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyTuple,
            >::construct_from_nullopt_t(ret, NULLOPT);
            return;
        }
        optional_2::<
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            OptionalMoveBaseElementOfImplCorpusTypeTupleCopyableAnyTuple,
        >::construct_from_v_ref(
            ret,
            VectorElementOfImplCorpusTypeTupleAllocatorCopyableAnyTuple::index(
                &raw mut (*this).seeds,
                uniform_bit_gen_ref_u32(
                    &raw mut prng,
                    0,
                    VectorElementOfImplCorpusTypeTupleAllocatorCopyableAnyTuple::size(&raw const (*this).seeds),
                ),
            ),
        );
    }
}

pub const PROBABILITY_TO_RETURN_SEED: f64 = 0.5;

impl DomainBaseF64 {
    #[inline]
    pub unsafe fn report_bad_seed_and_exit_f64(seed: *const f64, status: *const Status) {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, basic_string<i8>);
            f_print_f::<524292, basic_string<i8>>(
                *stderr.p(),
                &FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".as_ptr()),
                {
                    Status::to_string(t.p(), status, status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        FloatingPrinter::print_user_value_f64(
            &autodetect_type_printer_f64(),
            *seed,
            FormatRawSink::new::<basic_ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        f_print_f_io_file(*stderr.p(), &bind::FormatSpecTemplate::new(c"}\n".as_ptr()));
        exit(1)
    }
}

impl<Derived: Copy, CorpusType: Copy>
    DomainBase<Derived, VectorWasmType, CorpusType, vector<CorpusType, allocator<CorpusType>>, VectorU8VectorAllocator>
{
    #[inline]
    pub unsafe fn report_bad_seed_and_exit_u8(seed: *const VectorWasmType, status: *const Status) {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, basic_string<i8>);
            f_print_f::<524292, basic_string<i8>>(
                *stderr.p(),
                &FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".as_ptr()),
                {
                    Status::to_string(t.p(), status, status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        autodetect_type_printer_4().print_user_value_u8(
            seed,
            FormatRawSink::new::<basic_ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        f_print_f_io_file(*stderr.p(), &bind::FormatSpecTemplate::new(c"}\n".as_ptr()));
        exit(1)
    }
}

impl<Derived: Copy, CorpusType: Copy>
    DomainBase<Derived, basic_string<i8>, CorpusType, vector<CorpusType, allocator<CorpusType>>, VectorStringAllocator>
{
    #[inline]
    pub unsafe fn report_bad_seed_and_exit_string(seed: *const basic_string<i8>, status: *const Status) {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, basic_string<i8>);
            f_print_f::<524292, basic_string<i8>>(
                *stderr.p(),
                &FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".as_ptr()),
                {
                    Status::to_string(t.p(), status, status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        autodetect_type_printer_4().print_user_value_string(
            seed,
            FormatRawSink::new::<basic_ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        f_print_f_io_file(*stderr.p(), &bind::FormatSpecTemplate::new(c"}\n".as_ptr()));
        exit(1)
    }
}

impl InitWithTraversalCtx<StatusOrBool, InitTraversalContext<ArbitraryImplBool>, ()> for DomainBaseBoolArbitraryImpl {
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOrBool,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<ArbitraryImplBool>,
    ) {
        DomainBaseBoolArbitraryImpl::init_with_traversal_ctx_2(ret, this, prng, ctx)
    }
}

impl<T: Copy> InitWithTraversalCtx<StatusOrI8, InitTraversalContext<T>, ()>
    for DomainBase<T, i8, i8, VectorI8Allocator, VectorI8Allocator>
where
    T: Init<i8>,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOrI8,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<T>,
    ) {
        DomainBase::<T, i8, i8, VectorI8Allocator, VectorI8Allocator>::init_with_traversal_ctx_2(ret, this, prng, ctx)
    }
}

impl<T: Copy> InitWithTraversalCtx<StatusOrU8, InitTraversalContext<T>, ()>
    for DomainBase<T, u8, u8, VectorWasmType, VectorWasmType>
where
    T: Init<u8>,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOrU8,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<T>,
    ) {
        DomainBase::<T, u8, u8, VectorWasmType, VectorWasmType>::init_with_traversal_ctx_2(ret, this, prng, ctx)
    }
}

impl InitWithTraversalCtx<StatusOrBoolTuple, InitTraversalContext<MapImplBool>, ()>
    for DomainBaseArbitraryJsonPrimitiveClosureBool
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOrBoolTuple,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<MapImplBool>,
    ) {
        DomainBaseArbitraryJsonPrimitiveClosureBool::init_with_traversal_ctx_2(ret, this, prng, ctx)
    }
}

impl<T: Copy>
    InitWithTraversalCtx<
        StatusOrI8Tuple,
        InitTraversalContext<MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>>,
        (),
    >
    for DomainBase<
        MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
        T,
        tuple<i8>,
        VectorI8TupleAllocator,
        vector<T, allocator<T>>,
    >
where
    vector<T, allocator<T>>: rt::Destroy,
    Self: ReportBadSeedAndExit<T>,
    MapImplValidateCorpusValueClosure<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>:
        ApplyIndex_3,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOrI8Tuple,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<
            MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
        >,
    ) {
        DomainBase::<
            MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
            T,
            tuple<i8>,
            VectorI8TupleAllocator,
            vector<T, allocator<T>>,
        >::init_with_traversal_ctx_2(ret, this, prng, ctx)
    }
}

impl InitWithTraversalCtx<StatusOr<f64>, InitTraversalContext<ArbitraryImplF64>, ()> for DomainBaseF64 {
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<f64>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<ArbitraryImplF64>,
    ) {
        DomainBaseF64::init_with_traversal_ctx::<InitTraversalContext<ArbitraryImplF64>>(ret, this, prng, ctx)
    }
}

impl<T: Copy> InitWithTraversalCtx<StatusOr<i32>, InitTraversalContext<T>, ()>
    for DomainBase<T, i32, i32, VectorI32Allocator, VectorI32Allocator>
where
    T: Init<i32>,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<i32>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<T>,
    ) {
        DomainBase::<T, i32, i32, VectorI32Allocator, VectorI32Allocator>::init_with_traversal_ctx::<
            InitTraversalContext<T>,
        >(ret, this, prng, ctx)
    }
}

impl<T: Copy> InitWithTraversalCtx<StatusOr<u32>, InitTraversalContext<T>, ()>
    for DomainBase<T, u32, u32, VectorU32Allocator, VectorU32Allocator>
where
    T: Init<u32>,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<u32>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<T>,
    ) {
        DomainBase::<T, u32, u32, VectorU32Allocator, VectorU32Allocator>::init_with_traversal_ctx::<
            InitTraversalContext<T>,
        >(ret, this, prng, ctx)
    }
}

impl InitWithTraversalCtx<StatusOr<u16>, InitTraversalContext<ArbitraryImpl<u16>>, ()> for DomainBaseU16ArbitraryImpl {
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<u16>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<ArbitraryImpl<u16>>,
    ) {
        DomainBaseU16ArbitraryImpl::init_with_traversal_ctx::<InitTraversalContext<ArbitraryImpl<u16>>>(
            ret, this, prng, ctx,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> InitWithTraversalCtx<StatusOr<usize>, T, ()>
    for DomainBase<U, V, ElementOfImplCorpusType, VectorElementOfImplCorpusTypeAllocator, W>
where
    U: Init<ElementOfImplCorpusType>,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(ret: *mut StatusOr<usize>, this: *mut Self, prng: BitGenRef, ctx: *mut T) {
        DomainBase::<U, V, ElementOfImplCorpusType, VectorElementOfImplCorpusTypeAllocator, W>::init_with_traversal_ctx::<
            T,
        >(ret, this, prng, ctx)
    }
}

impl InitWithTraversalCtx<StatusOr<tuple<f64>>, InitTraversalContext<MapImplF64>, ()>
    for DomainBaseArbitraryJsonPrimitiveClosureF64
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<tuple<f64>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<MapImplF64>,
    ) {
        DomainBaseArbitraryJsonPrimitiveClosureF64::init_with_traversal_ctx::<InitTraversalContext<MapImplF64>>(
            ret, this, prng, ctx,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    InitWithTraversalCtx<
        StatusOr<tuple<variant_2<T, U, V>>>,
        InitTraversalContext<
            MapImpl<W, OneOfImpl<X, Y, T, variant_2<T, U, V>>, Z, variant_2<T, U, V>, vector<Z, allocator<Z>>>,
        >,
        (),
    >
    for DomainBase<
        MapImpl<W, OneOfImpl<X, Y, T, variant_2<T, U, V>>, Z, variant_2<T, U, V>, vector<Z, allocator<Z>>>,
        Z,
        tuple<variant_2<T, U, V>>,
        vector<tuple<variant_2<T, U, V>>, allocator<tuple<variant_2<T, U, V>>>>,
        vector<Z, allocator<Z>>,
    >
where
    MapImpl<W, OneOfImpl<X, Y, T, variant_2<T, U, V>>, Z, variant_2<T, U, V>, vector<Z, allocator<Z>>>:
        Init<tuple<variant_2<T, U, V>>>,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<tuple<variant_2<T, U, V>>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<
            MapImpl<W, OneOfImpl<X, Y, T, variant_2<T, U, V>>, Z, variant_2<T, U, V>, vector<Z, allocator<Z>>>,
        >,
    ) {
        DomainBase::<
            MapImpl<W, OneOfImpl<X, Y, T, variant_2<T, U, V>>, Z, variant_2<T, U, V>, vector<Z, allocator<Z>>>,
            Z,
            tuple<variant_2<T, U, V>>,
            vector<tuple<variant_2<T, U, V>>, allocator<tuple<variant_2<T, U, V>>>>,
            vector<Z, allocator<Z>>,
        >::init_with_traversal_ctx::<
            InitTraversalContext<
                MapImpl<W, OneOfImpl<X, Y, T, variant_2<T, U, V>>, Z, variant_2<T, U, V>, vector<Z, allocator<Z>>>,
            >,
        >(ret, this, prng, ctx)
    }
}

impl InitWithTraversalCtx<StatusOr<tuple<i32>>, InitTraversalContext<MapImplI32>, ()>
    for DomainBaseArbitraryBinopStructureClosure
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<tuple<i32>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<MapImplI32>,
    ) {
        DomainBaseArbitraryBinopStructureClosure::init_with_traversal_ctx::<InitTraversalContext<MapImplI32>>(
            ret, this, prng, ctx,
        )
    }
}

impl InitWithTraversalCtx<StatusOrElementOfImplCorpusTypeTupleTuple, InitTraversalContext<MapImplNumType>, ()>
    for DomainBaseConstructorOfClosureMapImplElementOfImplCorpusTypeTupleTuple
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOrElementOfImplCorpusTypeTupleTuple,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<MapImplNumType>,
    ) {
        DomainBaseConstructorOfClosureMapImplElementOfImplCorpusTypeTupleTuple::init_with_traversal_ctx::<
            InitTraversalContext<MapImplNumType>,
        >(ret, this, prng, ctx)
    }
}

impl InitWithTraversalCtx<StatusOr<TupleI32I32Tuple>, InitTraversalContext<MapImplArbitraryBinopStructureClosure>, ()>
    for DomainBaseConstructorOfClosureMapImplI32
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<TupleI32I32Tuple>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<MapImplArbitraryBinopStructureClosure>,
    ) {
        DomainBaseConstructorOfClosureMapImplI32::init_with_traversal_ctx::<
            InitTraversalContext<MapImplArbitraryBinopStructureClosure>,
        >(ret, this, prng, ctx)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    InitWithTraversalCtx<StatusOr<variant_2<T, U, V>>, InitTraversalContext<W>, ()>
    for DomainBase<W, X, variant_2<T, U, V>>
where
    W: Init<variant_2<T, U, V>>,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<variant_2<T, U, V>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<W>,
    ) {
        <DomainBase<W, X, variant_2<T, U, V>>>::init_with_traversal_ctx::<InitTraversalContext<W>>(ret, this, prng, ctx)
    }
}

impl InitWithTraversalCtx<StatusOr<tuple<u32>>, InitTraversalContext<ReversibleMapImplArbitraryFloat32Closure>, ()>
    for DomainBaseArbitraryFloat32Closure
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<tuple<u32>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<ReversibleMapImplArbitraryFloat32Closure>,
    ) {
        DomainBaseArbitraryFloat32Closure::init_with_traversal_ctx::<
            InitTraversalContext<ReversibleMapImplArbitraryFloat32Closure>,
        >(ret, this, prng, ctx)
    }
}

impl InitWithTraversalCtx<StatusOr<TupleI32Array>, InitTraversalContext<ReversibleMapImplArbitrarySimdClosure>, ()>
    for DomainBaseArbitrarySimdClosure
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<TupleI32Array>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<ReversibleMapImplArbitrarySimdClosure>,
    ) {
        DomainBaseArbitrarySimdClosure::init_with_traversal_ctx::<
            InitTraversalContext<ReversibleMapImplArbitrarySimdClosure>,
        >(ret, this, prng, ctx)
    }
}

impl<T: Copy, U: Copy, V: Copy>
    InitWithTraversalCtx<StatusOr<list<T, allocator<T>>>, InitTraversalContext<AssociativeContainerOfImpl<U, V, T>>, ()>
    for DomainBase<AssociativeContainerOfImpl<U, V, T>, U, list<T, allocator<T>>>
where
    list<T, allocator<T>>:
        rt::Destroy + ConstructCopy<*const list<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    optional_2<
        list<T, allocator<T>>,
        __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
    >: rt::Destroy,
    vector<U, allocator<U>>: rt::Destroy,
    AssociativeContainerOfImpl<U, V, T>: Grow<T>,
    Self: WithSeeds<U, AssociativeContainerOfImpl<U, V, T>, (), ()>,
    __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: Assign,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<list<T, allocator<T>>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<AssociativeContainerOfImpl<U, V, T>>,
    ) {
        <DomainBase<AssociativeContainerOfImpl<U, V, T>, U, list<T, allocator<T>>>>::init_with_traversal_ctx_3::<
            StatusOr<list<T, allocator<T>>>,
            (),
        >(ret, this, prng, ctx)
    }
}

impl InitWithTraversalCtx<StatusOrString, InitTraversalContext<MapImplStringBasicString>, ()>
    for DomainBaseArbitraryJsonPrimitiveClosureString
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOrString,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<MapImplStringBasicString>,
    ) {
        DomainBaseArbitraryJsonPrimitiveClosureString::init_with_traversal_ctx_3::<StatusOrString, ()>(
            ret, this, prng, ctx,
        )
    }
}

impl InitWithTraversalCtx<StatusOr<TupleBoolElementOfImplCorpusType>, InitTraversalContext<MapImplU32>, ()>
    for DomainBaseConstructorOfClosureMapImplTuple
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<TupleBoolElementOfImplCorpusType>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<MapImplU32>,
    ) {
        DomainBaseConstructorOfClosureMapImplTuple::init_with_traversal_ctx_3::<
            StatusOr<TupleBoolElementOfImplCorpusType>,
            (),
        >(ret, this, prng, ctx)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    InitWithTraversalCtx<
        StatusOr<tuple<list<T, allocator<T>>>>,
        InitTraversalContext<MapImpl<Option<unsafe fn(*mut Value, *const U)>, V, Value, list<T, allocator<T>>>>,
        W,
    >
    for DomainBase<
        MapImpl<Option<unsafe fn(*mut Value, *const U)>, V, Value, list<T, allocator<T>>>,
        Value,
        tuple<list<T, allocator<T>>>,
    >
where
    tuple<list<T, allocator<T>>>: rt::Destroy,
    optional_2<
        tuple<list<T, allocator<T>>>,
        __optional_move_base<tuple<list<T, allocator<T>>>, __optional_destruct_base<tuple<list<T, allocator<T>>>>>,
    >: rt::Destroy,
    __split_buffer<tuple<list<T, allocator<T>>>>: rt::Destroy,
    list<T, allocator<T>>: ConstructCopy<*const list<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    MapImplInitClosure<Option<unsafe fn(*mut Value, *const U)>, V>: Call_2<tuple<list<T, allocator<T>>>, *mut V, V>,
    ContainerOfImplBase<V, U, W, list<T, allocator<T>>>: container_of_impl::ValidateCorpusValue<list<T, allocator<T>>>,
    __list_imp<T, allocator<T>>: DeleteNode<T>,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<tuple<list<T, allocator<T>>>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<
            MapImpl<Option<unsafe fn(*mut Value, *const U)>, V, Value, list<T, allocator<T>>>,
        >,
    ) {
        <DomainBase<
            MapImpl<Option<unsafe fn(*mut Value, *const U)>, V, Value, list<T, allocator<T>>>,
            Value,
            tuple<list<T, allocator<T>>>,
        >>::init_with_traversal_ctx_3::<StatusOr<tuple<list<T, allocator<T>>>>, W>(ret, this, prng, ctx)
    }
}

impl InitWithTraversalCtx<StatusOr<VariantCopyableAny>, InitTraversalContext<OneOfImplValue>, ()>
    for DomainBaseValueDomainOneOfImplValue
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<VariantCopyableAny>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<OneOfImplValue>,
    ) {
        DomainBaseValueDomainOneOfImplValue::init_with_traversal_ctx_3::<StatusOr<VariantCopyableAny>, ()>(
            ret, this, prng, ctx,
        )
    }
}

impl InitWithTraversalCtx<StatusOr<VariantCopyableAnyListTuple>, InitTraversalContext<OneOfImplFn>, ()>
    for DomainBaseValueDomainOneOfImplFn
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<VariantCopyableAnyListTuple>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<OneOfImplFn>,
    ) {
        DomainBaseValueDomainOneOfImplFn::init_with_traversal_ctx_3::<StatusOr<VariantCopyableAnyListTuple>, ()>(
            ret, this, prng, ctx,
        )
    }
}

impl InitWithTraversalCtx<StatusOrList, InitTraversalContext<OneOfImplRecursionGroup>, ()>
    for DomainBaseRecursionGroupAggregateOfImplOneOfImpl
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOrList,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<OneOfImplRecursionGroup>,
    ) {
        DomainBaseRecursionGroupAggregateOfImplOneOfImpl::init_with_traversal_ctx_3::<StatusOrList, ()>(
            ret, this, prng, ctx,
        )
    }
}

impl
    InitWithTraversalCtx<
        StatusOr<VariantTupleVariantTupleVariantTupleListTuple>,
        InitTraversalContext<VariantOfImplFunctionType>,
        (),
    > for DomainBaseFunctionTypeVariantVariantOfImpl
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<VariantTupleVariantTupleVariantTupleListTuple>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<VariantOfImplFunctionType>,
    ) {
        DomainBaseFunctionTypeVariantVariantOfImpl::init_with_traversal_ctx_3::<
            StatusOr<VariantTupleVariantTupleVariantTupleListTuple>,
            (),
        >(ret, this, prng, ctx)
    }
}

impl InitWithTraversalCtx<StatusOr<ASTNode>, InitTraversalContext<InGrammarImpl>, ()> for DomainBasePatternNode {
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<ASTNode>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<InGrammarImpl>,
    ) {
        DomainBasePatternNode::init_with_traversal_ctx_3::<StatusOr<ASTNode>, ()>(ret, this, prng, ctx)
    }
}

impl InitWithTraversalCtx<StatusOr<VectorRegexpDFAEdgeAllocator>, InitTraversalContext<InRegexpImpl>, ()>
    for DomainBaseInRegexpImpl
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<VectorRegexpDFAEdgeAllocator>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<InRegexpImpl>,
    ) {
        DomainBaseInRegexpImpl::init_with_traversal_ctx_4(ret, this, prng, ctx)
    }
}

impl InitWithTraversalCtx<StatusOr<tuple<CopyableAny>>, InitTraversalContext<MapImplValue>, ()>
    for DomainBaseFnCopyableAnyTuple
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<tuple<CopyableAny>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<MapImplValue>,
    ) {
        DomainBaseFnCopyableAnyTuple::init_with_traversal_ctx_4(ret, this, prng, ctx)
    }
}

impl InitWithTraversalCtx<StatusOr<TupleElementOfImplCorpusTypeU8U8>, InitTraversalContext<MapImplU8>, ()>
    for DomainBaseExtMulPairwiseTreeClosure
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<TupleElementOfImplCorpusTypeU8U8>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<MapImplU8>,
    ) {
        DomainBaseExtMulPairwiseTreeClosure::init_with_traversal_ctx_5(ret, this, prng, ctx)
    }
}

impl
    InitWithTraversalCtx<
        StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant>,
        InitTraversalContext<MapImplNullability>,
        (),
    > for DomainBaseConstructorOfClosureMapImplElementOfImplCorpusTypeVariantTuple
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<MapImplNullability>,
    ) {
        DomainBaseConstructorOfClosureMapImplElementOfImplCorpusTypeVariantTuple::init_with_traversal_ctx_5(
            ret, this, prng, ctx,
        )
    }
}

impl
    InitWithTraversalCtx<
        StatusOr<tuple<VariantElementOfImplCorpusTypeVariantTuple>>,
        InitTraversalContext<MapImplNumTypeVariant>,
        (),
    > for DomainBaseConstructorOfClosureMapImplElementOfImplCorpusTypeTupleVariantTuple
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<tuple<VariantElementOfImplCorpusTypeVariantTuple>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<MapImplNumTypeVariant>,
    ) {
        DomainBaseConstructorOfClosureMapImplElementOfImplCorpusTypeTupleVariantTuple::init_with_traversal_ctx_5(
            ret, this, prng, ctx,
        )
    }
}

impl
    InitWithTraversalCtx<
        StatusOr<VariantElementOfImplCorpusTypeElementOfImplCorpusType>,
        InitTraversalContext<OneOfImplFuzzExtMulPairwiseTree>,
        (),
    > for DomainBaseFuzzExtMulPairwiseTreeElementOfImplOneOfImpl
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<VariantElementOfImplCorpusTypeElementOfImplCorpusType>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<OneOfImplFuzzExtMulPairwiseTree>,
    ) {
        DomainBaseFuzzExtMulPairwiseTreeElementOfImplOneOfImpl::init_with_traversal_ctx_5(ret, this, prng, ctx)
    }
}

impl
    InitWithTraversalCtx<
        StatusOr<VariantElementOfImplCorpusTypeTupleTuple>,
        InitTraversalContext<OneOfImplConstructorOfClosure>,
        (),
    > for DomainBaseConstructorOfClosureMapImplOneOfImpl
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<VariantElementOfImplCorpusTypeTupleTuple>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<OneOfImplConstructorOfClosure>,
    ) {
        DomainBaseConstructorOfClosureMapImplOneOfImpl::init_with_traversal_ctx_5(ret, this, prng, ctx)
    }
}

impl
    InitWithTraversalCtx<
        StatusOr<VariantElementOfImplCorpusTypeVariantTuple>,
        InitTraversalContext<VariantOfImplNumType>,
        (),
    > for DomainBaseNumTypeVariantVariantOfImpl
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<VariantElementOfImplCorpusTypeVariantTuple>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<VariantOfImplNumType>,
    ) {
        DomainBaseNumTypeVariantVariantOfImpl::init_with_traversal_ctx_5(ret, this, prng, ctx)
    }
}

pub trait ParseCorpus<ValueType>: Sized {
    unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> optional<ValueType>;
}

impl ParseCorpus<bool> for DomainBaseBoolArbitraryImpl {
    #[inline(always)]
    unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> optional<bool> {
        DomainBaseBoolArbitraryImpl::parse_corpus(this, obj)
    }
}

impl<T: Copy> ParseCorpus<T> for DomainBase<ArbitraryImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>
where
    IRObject: ToCorpus<T>,
{
    #[inline(always)]
    unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> optional<T> {
        DomainBase::<ArbitraryImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::parse_corpus(this, obj)
    }
}

impl ParseCorpus<f64> for DomainBaseF64 {
    #[inline(always)]
    unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> optional<f64> {
        DomainBaseF64::parse_corpus(this, obj)
    }
}

impl<T: Copy> ParseCorpus<T> for DomainBase<InRangeImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>
where
    IRObject: ToCorpus<T>,
{
    #[inline(always)]
    unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> optional<T> {
        DomainBase::<InRangeImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::parse_corpus(this, obj)
    }
}

impl ParseCorpus<Flag> for DomainBaseFlagBitFlagCombinationOfImpl {
    #[inline(always)]
    unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> optional<i32> {
        DomainBaseFlagBitFlagCombinationOfImpl::parse_corpus_flag(this, obj)
    }
}

pub trait WithSeeds_3<T, Derived>: Sized {
    unsafe fn with_seeds(this: *mut Self, seeds: *const T) -> *mut Derived;
}

pub trait WithSeeds_2<ValueType, Derived, T, U>: Sized {
    unsafe fn with_seeds(this: *mut Self, seeds: *const vector<ValueType, allocator<ValueType>>) -> *mut Derived;
}

pub trait WithSeeds<ValueType, Derived, T, U>: Sized {
    unsafe fn with_seeds(this: *mut Self, seeds: *const vector<ValueType, allocator<ValueType>>) -> *mut Derived;
}

impl<T: Copy, const N: usize, Derived: Copy> WithSeeds_3<vector<array<T, N>, allocator<array<T, N>>>, Derived>
    for DomainBase<
        Derived,
        array<T, N>,
        array<T, N>,
        vector<array<T, N>, allocator<array<T, N>>>,
        vector<array<T, N>, allocator<array<T, N>>>,
    >
where
    __split_buffer<array<T, N>>: rt::Destroy,
    Derived: FromValue_3<T, N> + ValidateCorpusValue<array<T, N>, (), (), (), (), ()>,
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
        >::with_seeds_array_vector(this, seeds)
    }
}

impl WithSeeds_2<array<Simd128, 2>, AggregateOfImplSimd128DomainSimd128, (), ()>
    for DomainBaseSimd128ArrayAggregateOfImpl2
{
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const VectorSimd128ArrayAllocator2,
    ) -> *mut AggregateOfImplSimd128DomainSimd128 {
        DomainBaseSimd128ArrayAggregateOfImpl2::with_seeds_vector::<(), ()>(this, seeds)
    }
}

impl WithSeeds_2<array<Simd128, 3>, AggregateOfImplSimd128Domain, (), ()>
    for DomainBaseSimd128ArrayAggregateOfImplSimd128
{
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const VectorSimd128ArrayAllocator3,
    ) -> *mut AggregateOfImplSimd128Domain {
        DomainBaseSimd128ArrayAggregateOfImplSimd128::with_seeds_vector::<Simd128, ()>(this, seeds)
    }
}

impl<T: Copy, U: Copy, V: Copy> WithSeeds_2<T, U, (), ()> for DomainBase<U, T, tuple<V>>
where
    __split_buffer<tuple<V>>: rt::Destroy,
    optional_2<tuple<V>, __optional_move_base<tuple<V>, __optional_destruct_base<tuple<V>>>>: rt::Destroy,
    V: modules_fuzztest::Destroy<(), (), (), 0, 0, 0> + New<*mut V, false, (), (), (), false>,
    U: FromValue<tuple<V>, __optional_move_base<tuple<V>, __optional_destruct_base<tuple<V>>>, T, (), (), (), (), ()>
        + ValidateCorpusValue<tuple<V>, (), (), (), (), ()>,
    Self: ReportBadSeedAndExit<T>,
{
    #[inline(always)]
    unsafe fn with_seeds(this: *mut Self, seeds: *const vector<T, allocator<T>>) -> *mut U {
        <DomainBase<U, T, tuple<V>>>::with_seeds_vector::<(), ()>(this, seeds)
    }
}

impl<T: Copy, U: Copy, V: Copy> WithSeeds_2<T, FilterImpl<T>, U, V> for DomainBase<FilterImpl<T>, T, CopyableAny>
where
    Self: ReportBadSeedAndExit<T>,
    FilterImpl<T>: ValidateCorpusValue<CopyableAny, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn with_seeds(this: *mut Self, seeds: *const vector<T, allocator<T>>) -> *mut FilterImpl<T> {
        <DomainBase<FilterImpl<T>, T, CopyableAny>>::with_seeds_vector::<U, V>(this, seeds)
    }
}

impl WithSeeds<PairStringBasicStringConstValue, AggregateOfImplStringArbitraryImplStringPair, (), ()>
    for DomainBaseStringPairAggregateOfImpl
{
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const VectorStringPairAllocatorValue,
    ) -> *mut AggregateOfImplStringArbitraryImplStringPair {
        DomainBaseStringPairAggregateOfImpl::with_seeds::<()>(this, seeds)
    }
}

impl WithSeeds<tuple<VectorModuleAllocator>, AggregateOfImplModule, (), ()>
    for DomainBaseModuleVectorTupleAggregateOfImpl
{
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const VectorModuleVectorTupleAllocator,
    ) -> *mut AggregateOfImplModule {
        DomainBaseModuleVectorTupleAggregateOfImpl::with_seeds::<()>(this, seeds)
    }
}

impl WithSeeds<Module, AggregateOfImplRecursionGroup, (), ()> for DomainBaseModuleAggregateOfImpl {
    #[inline(always)]
    unsafe fn with_seeds(this: *mut Self, seeds: *const VectorModuleAllocator) -> *mut AggregateOfImplRecursionGroup {
        DomainBaseModuleAggregateOfImpl::with_seeds::<()>(this, seeds)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    WithSeeds<Value, MapImpl<Option<unsafe fn(*mut Value, *const T)>, U, Value, list<V, allocator<V>>>, W, ()>
    for DomainBase<
        MapImpl<Option<unsafe fn(*mut Value, *const T)>, U, Value, list<V, allocator<V>>>,
        Value,
        tuple<list<V, allocator<V>>>,
    >
where
    __split_buffer<tuple<list<V, allocator<V>>>>: rt::Destroy,
    optional_2<
        tuple<list<V, allocator<V>>>,
        __optional_move_base<tuple<list<V, allocator<V>>>, __optional_destruct_base<tuple<list<V, allocator<V>>>>>,
    >: rt::Destroy,
    ContainerOfImplBase<U, T, W, list<V, allocator<V>>>: container_of_impl::ValidateCorpusValue<list<V, allocator<V>>>,
    __list_imp<V, allocator<V>>: DeleteNode<V>,
{
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const VectorValueAllocator,
    ) -> *mut MapImpl<Option<unsafe fn(*mut Value, *const T)>, U, Value, list<V, allocator<V>>> {
        <DomainBase<
            MapImpl<Option<unsafe fn(*mut Value, *const T)>, U, Value, list<V, allocator<V>>>,
            Value,
            tuple<list<V, allocator<V>>>,
        >>::with_seeds::<W>(this, seeds)
    }
}

impl WithSeeds<Value, OneOfImplValue, (), ()> for DomainBaseValueDomainOneOfImplValue {
    #[inline(always)]
    unsafe fn with_seeds(this: *mut Self, seeds: *const VectorValueAllocator) -> *mut OneOfImplValue {
        DomainBaseValueDomainOneOfImplValue::with_seeds::<()>(this, seeds)
    }
}

impl WithSeeds<Value, OneOfImplFn, (), ()> for DomainBaseValueDomainOneOfImplFn {
    #[inline(always)]
    unsafe fn with_seeds(this: *mut Self, seeds: *const VectorValueAllocator) -> *mut OneOfImplFn {
        DomainBaseValueDomainOneOfImplFn::with_seeds::<()>(this, seeds)
    }
}

impl WithSeeds<basic_string<i8>, InGrammarImpl, (), ()> for DomainBasePatternNode {
    #[inline(always)]
    unsafe fn with_seeds(this: *mut Self, seeds: *const VectorStringAllocator) -> *mut InGrammarImpl {
        DomainBasePatternNode::with_seeds::<()>(this, seeds)
    }
}

impl WithSeeds<TupleI32U8U8, AggregateOfImplI32ArbitraryImplBool, (), ()> for DomainBaseI32TupleAggregateOfImplI32 {
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const VectorI32TupleAllocatorI32Tuple,
    ) -> *mut AggregateOfImplI32ArbitraryImplBool {
        DomainBaseI32TupleAggregateOfImplI32::with_seeds_vector_3(this, seeds)
    }
}

impl WithSeeds<TupleI32U8U8Allocator, AggregateOfImplI32ArbitraryImpl, (), ()> for DomainBaseI32TupleAggregateOfImplU8 {
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const VectorI32TupleAllocatorU8,
    ) -> *mut AggregateOfImplI32ArbitraryImpl {
        DomainBaseI32TupleAggregateOfImplU8::with_seeds_vector_3(this, seeds)
    }
}

impl WithSeeds<TupleStringBasicStringString, AggregateOfImplStringSequenceContainerOfImpl, (), ()>
    for DomainBaseStringTupleAggregateOfImplString
{
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const VectorStringTupleAllocatorString,
    ) -> *mut AggregateOfImplStringSequenceContainerOfImpl {
        DomainBaseStringTupleAggregateOfImplString::with_seeds_vector_3(this, seeds)
    }
}

impl<T: Copy, U: Copy> WithSeeds<T, U, (), ()>
    for DomainBase<U, T, tuple<basic_string<i8>>, VectorStringTupleAllocatorI8Allocator, vector<T, allocator<T>>>
where
    U: FromValue<tuple<basic_string<i8>>, OptionalMoveBaseStringTupleI8, T, (), (), (), (), ()>
        + ValidateCorpusValue<tuple<basic_string<i8>>, (), (), (), (), ()>,
    Self: ReportBadSeedAndExit<T>,
{
    #[inline(always)]
    unsafe fn with_seeds(this: *mut Self, seeds: *const vector<T, allocator<T>>) -> *mut U {
        DomainBase::<U, T, tuple<basic_string<i8>>, VectorStringTupleAllocatorI8Allocator, vector<T, allocator<T>>>::with_seeds_vector_3(this, seeds)
    }
}

impl WithSeeds<tuple_2<VectorI32Allocator, i32>, AggregateOfImplI32VectorSequenceContainerOfImpl, (), ()>
    for DomainBaseI32VectorTupleAggregateOfImpl
{
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const VectorI32VectorTupleAllocator,
    ) -> *mut AggregateOfImplI32VectorSequenceContainerOfImpl {
        DomainBaseI32VectorTupleAggregateOfImpl::with_seeds_vector_3(this, seeds)
    }
}

impl<ValueType: Copy, Derived: Copy, T: Copy> WithSeeds_3<vector<ValueType, allocator<ValueType>>, Derived>
    for DomainBase<
        Derived,
        ValueType,
        tuple<T>,
        vector<tuple<T>, allocator<tuple<T>>>,
        vector<ValueType, allocator<ValueType>>,
    >
where
    __split_buffer<tuple<T>>: rt::Destroy,
    Derived: FromValue_5<ValueType, T> + ValidateCorpusValue<tuple<T>, (), (), (), (), ()>,
    Self: ReportBadSeedAndExit<ValueType>,
{
    #[inline(always)]
    unsafe fn with_seeds(this: *mut Self, seeds: *const vector<ValueType, allocator<ValueType>>) -> *mut Derived {
        DomainBase::<
            Derived,
            ValueType,
            tuple<T>,
            vector<tuple<T>, allocator<tuple<T>>>,
            vector<ValueType, allocator<ValueType>>,
        >::with_seeds_vector_4(this, seeds)
    }
}

impl<ValueType: Copy, const N: i32, T: Copy, U: Copy, V: Copy, W: Copy>
    WithSeeds<ValueType, AggregateOfImpl<ValueType, N, T, T, list<U, allocator<U>>>, V, W>
    for DomainBase<
        AggregateOfImpl<ValueType, N, T, T, list<U, allocator<U>>>,
        ValueType,
        tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>,
    >
where
    __split_buffer<tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>>: rt::Destroy,
    optional_2<
        tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>,
        __optional_move_base<
            tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>,
            __optional_destruct_base<tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>>,
        >,
    >: rt::Destroy,
    tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>: rt::Destroy
        + ConstructCopy<
            *mut tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>,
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
            0,
        >,
    optional_2<
        list<U, allocator<U>>,
        __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
    >: rt::Destroy,
    AggregateOfImpl<ValueType, N, T, T, list<U, allocator<U>>>:
        ValidateCorpusValue<tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>, (), (), (), (), ()>,
    *const ValueType: BindAggregate<tuple_2<*const V, *const V>>,
    ContainerOfImplBase<T, V, W, list<U, allocator<U>>>: container_of_impl::FromValue<list<U, allocator<U>>, V>,
    AutodetectAggregatePrinter: PrintUserValue<ValueType>,
{
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const vector<ValueType, allocator<ValueType>>,
    ) -> *mut AggregateOfImpl<ValueType, N, T, T, list<U, allocator<U>>> {
        <DomainBase<
            AggregateOfImpl<ValueType, N, T, T, list<U, allocator<U>>>,
            ValueType,
            tuple_2<list<U, allocator<U>>, list<U, allocator<U>>>,
        >>::with_seeds_vector_5::<V, W>(this, seeds)
    }
}

impl<T: Copy>
    WithSeeds<
        tuple_3<basic_string<i8>, FlagsPropertyHandlerFlags, vector<T, allocator<T>>>,
        AggregateOfImpl_4<
            tuple_3<basic_string<i8>, FlagsPropertyHandlerFlags, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<FlagsPropertyHandlerFlags>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >,
        (),
        (),
    >
    for DomainBase<
        AggregateOfImpl_4<
            tuple_3<basic_string<i8>, FlagsPropertyHandlerFlags, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<FlagsPropertyHandlerFlags>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >,
        tuple_3<basic_string<i8>, FlagsPropertyHandlerFlags, vector<T, allocator<T>>>,
        TupleCopyableAnyASTNode_2,
    >
where
    AggregateOfImpl_4<
        tuple_3<basic_string<i8>, FlagsPropertyHandlerFlags, vector<T, allocator<T>>>,
        { RequireCustomCorpusType::No as i32 },
        InGrammarImpl,
        Domain<FlagsPropertyHandlerFlags>,
        Domain<vector<T, allocator<T>>>,
        ASTNode,
    >: ValidateCorpusValue<TupleCopyableAnyASTNode_2, (), (), (), (), ()>,
    AutodetectAggregatePrinter:
        PrintUserValue<tuple_3<basic_string<i8>, FlagsPropertyHandlerFlags, vector<T, allocator<T>>>>,
{
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const vector<
            tuple_3<basic_string<i8>, FlagsPropertyHandlerFlags, vector<T, allocator<T>>>,
            allocator<tuple_3<basic_string<i8>, FlagsPropertyHandlerFlags, vector<T, allocator<T>>>>,
        >,
    ) -> *mut AggregateOfImpl_4<
        tuple_3<basic_string<i8>, FlagsPropertyHandlerFlags, vector<T, allocator<T>>>,
        { RequireCustomCorpusType::No as i32 },
        InGrammarImpl,
        Domain<FlagsPropertyHandlerFlags>,
        Domain<vector<T, allocator<T>>>,
        ASTNode,
    > {
        <DomainBase<
            AggregateOfImpl_4<
                tuple_3<basic_string<i8>, FlagsPropertyHandlerFlags, vector<T, allocator<T>>>,
                { RequireCustomCorpusType::No as i32 },
                InGrammarImpl,
                Domain<FlagsPropertyHandlerFlags>,
                Domain<vector<T, allocator<T>>>,
                ASTNode,
            >,
            tuple_3<basic_string<i8>, FlagsPropertyHandlerFlags, vector<T, allocator<T>>>,
            TupleCopyableAnyASTNode_2,
        >>::with_seeds_vector_6::<basic_string<i8>>(this, seeds)
    }
}

impl WithSeeds<SourceModuleSpec, AggregateOfImplEdgeSpec, (), ()> for DomainBaseSourceModuleSpecAggregateOfImpl {
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const VectorSourceModuleSpecAllocator,
    ) -> *mut AggregateOfImplEdgeSpec {
        DomainBaseSourceModuleSpecAggregateOfImpl::with_seeds_vector_6::<()>(this, seeds)
    }
}

impl WithSeeds<tuple<ModuleGraphSpec>, AggregateOfImplModuleGraphSpec, (), ()>
    for DomainBaseModuleGraphSpecTupleAggregateOfImpl
{
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const VectorModuleGraphSpecTupleAllocator,
    ) -> *mut AggregateOfImplModuleGraphSpec {
        DomainBaseModuleGraphSpecTupleAggregateOfImpl::with_seeds_module_graph_spec_tuple_aggregate_of_impl(this, seeds)
    }
}

impl WithSeeds_2<TupleFloat32_2, AggregateOfImplWasmOpcode, (), ()>
    for DomainBaseWasmOpcodeTupleAggregateOfImplWasmOpcode
{
    #[inline(always)]
    unsafe fn with_seeds(this: *mut Self, seeds: *const VectorWasmOpcodeFloat32) -> *mut AggregateOfImplWasmOpcode {
        DomainBaseWasmOpcodeTupleAggregateOfImplWasmOpcode::with_seeds_wasm_opcode(this, seeds)
    }
}

impl WithSeeds_2<tuple_2<WasmOpcode, Float32>, AggregateOfImplWasmOpcodeWasmOpcode, (), ()>
    for DomainBaseWasmOpcodeTupleAggregateOfImplFloat32
{
    #[inline(always)]
    unsafe fn with_seeds(this: *mut Self, seeds: *const VectorWasmOpcode) -> *mut AggregateOfImplWasmOpcodeWasmOpcode {
        DomainBaseWasmOpcodeTupleAggregateOfImplFloat32::with_seeds_wasm_opcode(this, seeds)
    }
}

impl WithSeeds_2<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, AggregateOfImplWasmOpcodeFuzzBinopOp, (), ()>
    for DomainBaseWasmOpcodeTupleAggregateOfImplFuzzBinopOp
{
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const VectorWasmOpcodeFuzzBinopOp,
    ) -> *mut AggregateOfImplWasmOpcodeFuzzBinopOp {
        DomainBaseWasmOpcodeTupleAggregateOfImplFuzzBinopOp::with_seeds_wasm_opcode(this, seeds)
    }
}

impl WithSeeds<TupleWasmOpcodeSimd128Simd128, AggregateOfImplWasmOpcodeSimd128, (), ()>
    for DomainBaseWasmOpcodeTupleAggregateOfImplSimd128
{
    #[inline(always)]
    unsafe fn with_seeds(this: *mut Self, seeds: *const VectorWasmOpcodeU8) -> *mut AggregateOfImplWasmOpcodeSimd128 {
        DomainBaseWasmOpcodeTupleAggregateOfImplSimd128::with_seeds_vector_7(this, seeds)
    }
}

impl WithSeeds<VariantStructType, VariantOfImplFunctionType, (), ()> for DomainBaseFunctionTypeVariantVariantOfImpl {
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const VectorFunctionTypeVariantAllocator,
    ) -> *mut VariantOfImplFunctionType {
        DomainBaseFunctionTypeVariantVariantOfImpl::with_seeds_vector_7(this, seeds)
    }
}

impl WithSeeds<ModuleGraphSpec, AggregateOfImplSourceModuleSpec, (), ()> for DomainBaseModuleGraphSpecAggregateOfImpl {
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const VectorModuleGraphSpecAllocator,
    ) -> *mut AggregateOfImplSourceModuleSpec {
        DomainBaseModuleGraphSpecAggregateOfImpl::with_seeds_module_graph_spec_aggregate_of_impl(this, seeds)
    }
}

impl WithSeeds<RecursionGroup, AggregateOfImplSubType, (), ()> for DomainBaseRecursionGroupAggregateOfImpl {
    #[inline(always)]
    unsafe fn with_seeds(this: *mut Self, seeds: *const VectorRecursionGroupAllocator) -> *mut AggregateOfImplSubType {
        DomainBaseRecursionGroupAggregateOfImpl::with_seeds_recursion_group_aggregate_of_impl(this, seeds)
    }
}

impl WithSeeds<StructType, AggregateOfImplFieldTypeVectorSequenceContainerOfImpl, (), ()> for DomainBaseStructType {
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const VectorStructType,
    ) -> *mut AggregateOfImplFieldTypeVectorSequenceContainerOfImpl {
        DomainBaseStructType::with_seeds_struct_type(this, seeds)
    }
}

impl
    WithSeeds<
        MapValueString,
        AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
        (),
        (),
    > for DomainBaseStringMapAssociativeContainerOfImpl
{
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const VectorStringMapAllocator,
    ) -> *mut AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair> {
        DomainBaseStringMapAssociativeContainerOfImpl::with_seeds_vector_14::<
            AggregateOfImplStringArbitraryImplStringPair,
            TupleCopyableAnyStringBasicString,
        >(this, seeds)
    }
}

impl<T: Copy>
    WithSeeds<
        vector<T, allocator<T>>,
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>,
        (),
        (),
    >
    for DomainBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>,
        vector<T, allocator<T>>,
        ListCopyableAny,
    >
where
    Domain<T>: FromValue<CopyableAny, OptionalMoveBaseCopyableAny, T, (), (), (), (), ()>
        + ValidateCorpusValue<CopyableAny, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
    ) -> *mut SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny> {
        <DomainBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>,
            vector<T, allocator<T>>,
            ListCopyableAny,
        >>::with_seeds_vector_14::<Domain<T>, CopyableAny>(this, seeds)
    }
}

impl WithSeeds<VectorSourceModuleSpecAllocator, SequenceContainerOfImplSourceModuleSpec, (), ()>
    for DomainBaseSourceModuleSpecVectorSequenceContainerOfImpl
{
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const VectorSourceModuleSpecVectorAllocator,
    ) -> *mut SequenceContainerOfImplSourceModuleSpec {
        DomainBaseSourceModuleSpecVectorSequenceContainerOfImpl::with_seeds_vector_14::<
            AggregateOfImplEdgeSpec,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
        >(this, seeds)
    }
}

impl WithSeeds<VectorRecursionGroupAllocator, SequenceContainerOfImplRecursionGroup, (), ()>
    for DomainBaseRecursionGroupVectorSequenceContainerOfImpl
{
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const VectorRecursionGroupVectorAllocator,
    ) -> *mut SequenceContainerOfImplRecursionGroup {
        DomainBaseRecursionGroupVectorSequenceContainerOfImpl::with_seeds_vector_14::<
            OneOfImplRecursionGroup,
            VariantTupleListTupleVariantTupleListTuple,
        >(this, seeds)
    }
}

impl WithSeeds<VectorSubTypeAllocator, SequenceContainerOfImplConstructorOfClosureSubType, (), ()>
    for DomainBaseSubType
{
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const VectorSubTypeVectorAllocator,
    ) -> *mut SequenceContainerOfImplConstructorOfClosureSubType {
        DomainBaseSubType::with_seeds_vector_14::<MapImplU32, TupleBoolElementOfImplCorpusType>(this, seeds)
    }
}

impl WithSeeds<SetI32Allocator, AssociativeContainerOfImplI32, (), ()> for DomainBaseI32SetAssociativeContainerOfImpl {
    #[inline(always)]
    unsafe fn with_seeds(this: *mut Self, seeds: *const VectorI32SetAllocator) -> *mut AssociativeContainerOfImplI32 {
        DomainBaseI32SetAssociativeContainerOfImpl::with_seeds_vector_15::<InRangeImpl<i32>>(this, seeds)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    WithSeeds<
        vector<T, allocator<T>>,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, vector<T, allocator<T>>>,
            list<tuple<W>, allocator<tuple<W>>>,
        >,
        (),
        (),
    >
    for DomainBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, vector<T, allocator<T>>>,
            list<tuple<W>, allocator<tuple<W>>>,
        >,
        vector<T, allocator<T>>,
        list<tuple<W>, allocator<tuple<W>>>,
    >
where
    __split_buffer<list<tuple<W>, allocator<tuple<W>>>>: rt::Destroy,
    optional_2<
        list<tuple<W>, allocator<tuple<W>>>,
        __optional_move_base<
            list<tuple<W>, allocator<tuple<W>>>,
            __optional_destruct_base<list<tuple<W>, allocator<tuple<W>>>>,
        >,
    >: rt::Destroy,
    ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, vector<T, allocator<T>>>,
            list<tuple<W>, allocator<tuple<W>>>,
        >,
        vector<T, allocator<T>>,
        MapImpl<U, V, T, W, vector<T, allocator<T>>>,
        list<tuple<W>, allocator<tuple<W>>>,
    >: container_of_impl::FromValue<list<tuple<W>, allocator<tuple<W>>>, vector<T, allocator<T>>>,
    Self: ReportBadSeedAndExit<vector<T, allocator<T>>>,
    MapImpl<U, V, T, W, vector<T, allocator<T>>>: ValidateCorpusValue<tuple<W>, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
    ) -> *mut SequenceContainerOfImpl<
        vector<T, allocator<T>>,
        MapImpl<U, V, T, W, vector<T, allocator<T>>>,
        list<tuple<W>, allocator<tuple<W>>>,
    > {
        <DomainBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<U, V, T, W, vector<T, allocator<T>>>,
                list<tuple<W>, allocator<tuple<W>>>,
            >,
            vector<T, allocator<T>>,
            list<tuple<W>, allocator<tuple<W>>>,
        >>::with_seeds_vector_15::<MapImpl<U, V, T, W, vector<T, allocator<T>>>>(this, seeds)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    WithSeeds<
        vector<T, allocator<T>>,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list<tuple_2<W, X>, allocator<tuple_2<W, X>>>,
        >,
        (),
        (),
    >
    for DomainBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list<tuple_2<W, X>, allocator<tuple_2<W, X>>>,
        >,
        vector<T, allocator<T>>,
        list<tuple_2<W, X>, allocator<tuple_2<W, X>>>,
    >
where
    __split_buffer<list<tuple_2<W, X>, allocator<tuple_2<W, X>>>>: rt::Destroy,
    optional_2<
        list<tuple_2<W, X>, allocator<tuple_2<W, X>>>,
        __optional_move_base<
            list<tuple_2<W, X>, allocator<tuple_2<W, X>>>,
            __optional_destruct_base<list<tuple_2<W, X>, allocator<tuple_2<W, X>>>>,
        >,
    >: rt::Destroy,
    ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list<tuple_2<W, X>, allocator<tuple_2<W, X>>>,
        >,
        vector<T, allocator<T>>,
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
        list<tuple_2<W, X>, allocator<tuple_2<W, X>>>,
    >: container_of_impl::FromValue<list<tuple_2<W, X>, allocator<tuple_2<W, X>>>, vector<T, allocator<T>>>,
    Self: ReportBadSeedAndExit<vector<T, allocator<T>>>,
    AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>:
        ValidateCorpusValue<tuple_2<W, X>, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
    ) -> *mut SequenceContainerOfImpl<
        vector<T, allocator<T>>,
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
        list<tuple_2<W, X>, allocator<tuple_2<W, X>>>,
    > {
        <DomainBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                list<tuple_2<W, X>, allocator<tuple_2<W, X>>>,
            >,
            vector<T, allocator<T>>,
            list<tuple_2<W, X>, allocator<tuple_2<W, X>>>,
        >>::with_seeds_vector_15::<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>>(
            this, seeds
        )
    }
}

impl WithSeeds<VectorStmtSpecAllocator, SequenceContainerOfImplStmtSpec, (), ()>
    for DomainBaseStmtSpecVectorSequenceContainerOfImpl
{
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const VectorStmtSpecVectorAllocator,
    ) -> *mut SequenceContainerOfImplStmtSpec {
        DomainBaseStmtSpecVectorSequenceContainerOfImpl::with_seeds_vector_15::<AggregateOfImplWrapperKind>(this, seeds)
    }
}

impl WithSeeds<VectorSyntheticModuleKindAllocator, SequenceContainerOfImplSyntheticModuleKind, (), ()>
    for DomainBaseSyntheticModuleKindVectorSequenceContainerOfImpl
{
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const VectorSyntheticModuleKindVectorAllocator,
    ) -> *mut SequenceContainerOfImplSyntheticModuleKind {
        DomainBaseSyntheticModuleKindVectorSequenceContainerOfImpl::with_seeds_vector_15::<
            ElementOfImpl<SyntheticModuleKind>,
        >(this, seeds)
    }
}

impl WithSeeds_3<VectorBoolAllocator, ElementOfImpl<bool, VectorBoolAllocator>> for DomainBaseBoolElementOfImpl {
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const VectorBoolAllocator,
    ) -> *mut ElementOfImpl<bool, VectorBoolAllocator> {
        DomainBaseBoolElementOfImpl::with_seeds_bool_element_of_impl(this, seeds)
    }
}

impl<ValueType: Copy, Derived: Copy> WithSeeds_3<vector<ValueType, allocator<ValueType>>, Derived>
    for DomainBase<Derived, ValueType, ElementOfImplCorpusType>
where
    Derived: element_of_impl::FromValue<ValueType>
        + bit_flag_combination_of_impl::ValidateCorpusValue<ElementOfImplCorpusType>,
    Self: ReportBadSeedAndExit<ValueType>,
{
    #[inline(always)]
    unsafe fn with_seeds(this: *mut Self, seeds: *const vector<ValueType, allocator<ValueType>>) -> *mut Derived {
        <DomainBase<Derived, ValueType, ElementOfImplCorpusType>>::with_seeds_vector_17(this, seeds)
    }
}

impl WithSeeds<basic_string<i8>, InRegexpImpl, (), ()> for DomainBaseInRegexpImpl {
    #[inline(always)]
    unsafe fn with_seeds(this: *mut Self, seeds: *const VectorStringAllocator) -> *mut InRegexpImpl {
        DomainBaseInRegexpImpl::with_seeds_in_regexp_impl(this, seeds)
    }
}

impl WithSeeds_3<VectorBoolAllocator, MapImplI32> for DomainBaseArbitraryBinopStructureClosure {
    #[inline(always)]
    unsafe fn with_seeds(this: *mut Self, seeds: *const VectorBoolAllocator) -> *mut MapImplI32 {
        DomainBaseArbitraryBinopStructureClosure::with_seeds_arbitrary_binop_structure_closure(this, seeds)
    }
}

impl WithSeeds<SubType, MapImplU32, (), ()> for DomainBaseConstructorOfClosureMapImplTuple {
    #[inline(always)]
    unsafe fn with_seeds(this: *mut Self, seeds: *const VectorSubTypeAllocator) -> *mut MapImplU32 {
        DomainBaseConstructorOfClosureMapImplTuple::with_seeds_constructor_of_closure(this, seeds)
    }
}

impl<ValueType: Copy, Derived: Copy, T: Copy, U: Copy, V: Copy>
    WithSeeds_3<vector<ValueType, allocator<ValueType>>, Derived> for DomainBase<Derived, ValueType, variant_2<T, U, V>>
where
    __split_buffer<variant_2<T, U, V>>: rt::Destroy,
    Derived: one_of_impl::FromValue<ValueType, T, U, V> + ValidateCorpusValue<variant_2<T, U, V>, (), (), (), (), ()>,
    Self: ReportBadSeedAndExit<ValueType>,
{
    #[inline(always)]
    unsafe fn with_seeds(this: *mut Self, seeds: *const vector<ValueType, allocator<ValueType>>) -> *mut Derived {
        <DomainBase<Derived, ValueType, variant_2<T, U, V>>>::with_seeds_vector_19(this, seeds)
    }
}

impl<T: Copy>
    WithSeeds<
        basic_string<i8>,
        SequenceContainerOfImpl<
            basic_string<i8>,
            T,
            basic_string<i8>,
            ContainerDictionary<basic_string<i8>>,
            OptionalStringDictionaryEntry,
        >,
        (),
        (),
    >
    for DomainBase<
        SequenceContainerOfImpl<
            basic_string<i8>,
            T,
            basic_string<i8>,
            ContainerDictionary<basic_string<i8>>,
            OptionalStringDictionaryEntry,
        >,
        basic_string<i8>,
        basic_string<i8>,
        VectorStringAllocator,
        VectorStringAllocator,
    >
where
    T: ValidateCorpusValue<i8, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const VectorStringAllocator,
    ) -> *mut SequenceContainerOfImpl<
        basic_string<i8>,
        T,
        basic_string<i8>,
        ContainerDictionary<basic_string<i8>>,
        OptionalStringDictionaryEntry,
    > {
        DomainBase::<
            SequenceContainerOfImpl<
                basic_string<i8>,
                T,
                basic_string<i8>,
                ContainerDictionary<basic_string<i8>>,
                OptionalStringDictionaryEntry,
            >,
            basic_string<i8>,
            basic_string<i8>,
            VectorStringAllocator,
            VectorStringAllocator,
        >::with_seeds_vector_20::<i8>(this, seeds)
    }
}

impl<T: Copy, U: Copy>
    WithSeeds<
        vector<T, allocator<T>>,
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
        (),
        (),
    >
    for DomainBase<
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
        vector<T, allocator<T>>,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
    >
where
    __split_buffer<vector<T, allocator<T>>>: rt::Destroy,
    optional_2<
        vector<T, allocator<T>>,
        __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
    >: rt::Destroy,
    vector<T, allocator<T>>:
        ConstructCopy<*const vector<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    Self: ReportBadSeedAndExit<vector<T, allocator<T>>>,
    U: ValidateCorpusValue<T, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn with_seeds(
        this: *mut Self,
        seeds: *const vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
    ) -> *mut SequenceContainerOfImpl<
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
    > {
        DomainBase::<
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
            vector<T, allocator<T>>,
            vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
            vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
        >::with_seeds_vector_20::<T>(this, seeds)
    }
}

pub trait GetRandomCorpusValue<CorpusType, T, const N: bool, const M: usize>: Sized {
    unsafe fn get_random_corpus_value(ret: *mut CorpusType, this: *mut Self, prng: BitGenRef);
}

impl<U: Copy, ValueType: Copy, T: Copy, const N: bool> GetRandomCorpusValue<list<U, allocator<U>>, (), N, 0>
    for DomainBase<AssociativeContainerOfImpl<ValueType, T, U>, ValueType, list<U, allocator<U>>>
where
    optional_2<
        list<U, allocator<U>>,
        __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
    >: rt::Destroy,
    list<U, allocator<U>>: rt::Destroy
        + ConstructCopy<*const list<U, allocator<U>>, 0, (), (), (), (), (), (), (), (), (), (), 0>
        + Erase<U>,
    vector<ValueType, allocator<ValueType>>: rt::Destroy,
    AssociativeContainerOfImpl<ValueType, T, U>: Grow<U> + MutateElement_2<U>,
    Self: WithSeeds<ValueType, AssociativeContainerOfImpl<ValueType, T, U>, (), ()>,
    __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
{
    #[inline(always)]
    unsafe fn get_random_corpus_value(ret: *mut list<U, allocator<U>>, this: *mut Self, prng: BitGenRef) {
        <DomainBase<AssociativeContainerOfImpl<ValueType, T, U>, ValueType, list<U, allocator<U>>>>::get_random_corpus_value_3::<N>(ret, this, prng)
    }
}

impl<CorpusType: Copy, ValueType: Copy, T: Copy, U: Copy, V: Copy, W: Copy, const N: bool, const M: usize>
    GetRandomCorpusValue<CorpusType, W, N, M>
    for DomainBase<
        SequenceContainerOfImpl<ValueType, T, CorpusType, U, V>,
        ValueType,
        CorpusType,
        vector<CorpusType, allocator<CorpusType>>,
        vector<ValueType, allocator<ValueType>>,
    >
where
    CorpusType: rt::Destroy,
    SequenceContainerOfImplBase<ValueType, T, CorpusType, U, V>: container_of_impl::Init<CorpusType>,
    ContainerOfImplBase<SequenceContainerOfImpl<ValueType, T, CorpusType, U, V>, ValueType, T, CorpusType, U, V>:
        container_of_impl::Mutate<CorpusType, W, N, M>,
{
    #[inline(always)]
    unsafe fn get_random_corpus_value(ret: *mut CorpusType, this: *mut Self, prng: BitGenRef) {
        DomainBase::<
            SequenceContainerOfImpl<ValueType, T, CorpusType, U, V>,
            ValueType,
            CorpusType,
            vector<CorpusType, allocator<CorpusType>>,
            vector<ValueType, allocator<ValueType>>,
        >::get_random_corpus_value_5::<W, N, M>(ret, this, prng)
    }
}

pub trait MaybeGetRandomSeed<CorpusType>: Sized {
    unsafe fn maybe_get_random_seed(
        ret: *mut optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>,
        this: *mut Self,
        prng: BitGenRef,
    );
}

impl MaybeGetRandomSeed<TupleCopyableAnyCopyableAnyCopyableAny_2>
    for DomainBaseSimd128ArrayAggregateOfImplSimd128Domain
{
    #[inline(always)]
    unsafe fn maybe_get_random_seed(
        ret: *mut optional_2<
            TupleCopyableAnyCopyableAnyCopyableAny_2,
            OptionalMoveBaseCopyableAnyTupleCopyableAnyCopyableAny,
        >,
        this: *mut Self,
        prng: BitGenRef,
    ) {
        DomainBaseSimd128ArrayAggregateOfImplSimd128Domain::maybe_get_random_seed_bit_gen_ref_3::<
            Domain<Simd128>,
            CopyableAny,
        >(ret, this, prng)
    }
}

impl MaybeGetRandomSeed<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>
    for DomainBaseWasmOpcodeTupleAggregateOfImplWasmOpcodeElementOfImpl
{
    #[inline(always)]
    unsafe fn maybe_get_random_seed(
        ret: *mut optional_2<
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
            OptionalMoveBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
        >,
        this: *mut Self,
        prng: BitGenRef,
    ) {
        DomainBaseWasmOpcodeTupleAggregateOfImplWasmOpcodeElementOfImpl::maybe_get_random_seed_bit_gen_ref_3::<(), ()>(
            ret, this, prng,
        )
    }
}

impl MaybeGetRandomSeed<TupleCopyableAnyCopyableAnyTupleCopyableAny> for DomainBaseSimd128ArrayTupleAggregateOfImpl {
    #[inline(always)]
    unsafe fn maybe_get_random_seed(
        ret: *mut optional_2<TupleCopyableAnyCopyableAnyTupleCopyableAny, OptionalMoveBaseCopyableAnyTupleTupleI32>,
        this: *mut Self,
        prng: BitGenRef,
    ) {
        DomainBaseSimd128ArrayTupleAggregateOfImpl::maybe_get_random_seed_simd128(ret, this, prng)
    }
}

impl MaybeGetRandomSeed<TupleCopyableAnyTupleCopyableAny> for DomainBaseWasmOpcodeTupleAggregateOfImplBool {
    #[inline(always)]
    unsafe fn maybe_get_random_seed(
        ret: *mut optional_2<TupleCopyableAnyTupleCopyableAny, OptionalMoveBaseElementOfImplCorpusTypeTupleBool>,
        this: *mut Self,
        prng: BitGenRef,
    ) {
        DomainBaseWasmOpcodeTupleAggregateOfImplBool::maybe_get_random_seed_wasm_opcode_tuple_aggregate_of_impl(
            ret, this, prng,
        )
    }
}

pub trait ReportBadSeedAndExit<ValueType>: Sized {
    unsafe fn report_bad_seed_and_exit(seed: *const ValueType, status: *const Status);
}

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

impl ReportBadSeedAndExit<PairStringBasicStringConstValue> for DomainBaseStringPairAggregateOfImpl {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const PairStringBasicStringConstValue, status: *const Status) {
        DomainBaseStringPairAggregateOfImpl::report_bad_seed_and_exit(seed, status)
    }
}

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
        AggregateOfImpl_3<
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
            AggregateOfImpl_3<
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

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>
    ReportBadSeedAndExit<tuple_3<T, U, V>>
    for DomainBase<
        AggregateOfImpl_4<tuple_3<T, U, V>, { RequireCustomCorpusType::No as i32 }, W, X, Y, Z, T2, T2_2>,
        tuple_3<T, U, V>,
        tuple_3<Z, T2, T2_2>,
        vector<tuple_3<Z, T2, T2_2>, allocator<tuple_3<Z, T2, T2_2>>>,
        vector<tuple_3<T, U, V>, allocator<tuple_3<T, U, V>>>,
    >
where
    AutodetectAggregatePrinter: PrintUserValue<tuple_3<T, U, V>>,
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const tuple_3<T, U, V>, status: *const Status) {
        DomainBase::<
            AggregateOfImpl_4<tuple_3<T, U, V>, { RequireCustomCorpusType::No as i32 }, W, X, Y, Z, T2, T2_2>,
            tuple_3<T, U, V>,
            tuple_3<Z, T2, T2_2>,
            vector<tuple_3<Z, T2, T2_2>, allocator<tuple_3<Z, T2, T2_2>>>,
            vector<tuple_3<T, U, V>, allocator<tuple_3<T, U, V>>>,
        >::report_bad_seed_and_exit(seed, status)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReportBadSeedAndExit<tuple<T>>
    for DomainBase<
        AggregateOfImpl_2<tuple<T>, { RequireCustomCorpusType::No as i32 }, U, V>,
        tuple<T>,
        tuple<V>,
        vector<tuple<V>, allocator<tuple<V>>>,
        vector<tuple<T>, allocator<tuple<T>>>,
    >
where
    AutodetectAggregatePrinter: PrintUserValue<tuple<T>>,
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const tuple<T>, status: *const Status) {
        DomainBase::<
            AggregateOfImpl_2<tuple<T>, { RequireCustomCorpusType::No as i32 }, U, V>,
            tuple<T>,
            tuple<V>,
            vector<tuple<V>, allocator<tuple<V>>>,
            vector<tuple<T>, allocator<tuple<T>>>,
        >::report_bad_seed_and_exit(seed, status)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> ReportBadSeedAndExit<tuple_2<T, U>>
    for DomainBase<
        AggregateOfImpl<tuple_2<T, U>, { RequireCustomCorpusType::No as i32 }, V, W, X, Y>,
        tuple_2<T, U>,
        tuple_2<X, Y>,
        vector<tuple_2<X, Y>, allocator<tuple_2<X, Y>>>,
        vector<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
    >
where
    AutodetectAggregatePrinter: PrintUserValue<tuple_2<T, U>>,
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const tuple_2<T, U>, status: *const Status) {
        DomainBase::<
            AggregateOfImpl<tuple_2<T, U>, { RequireCustomCorpusType::No as i32 }, V, W, X, Y>,
            tuple_2<T, U>,
            tuple_2<X, Y>,
            vector<tuple_2<X, Y>, allocator<tuple_2<X, Y>>>,
            vector<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
        >::report_bad_seed_and_exit(seed, status)
    }
}

impl ReportBadSeedAndExit<TupleWasmOpcodeSimd128Simd128> for DomainBaseWasmOpcodeTupleAggregateOfImplSimd128 {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const TupleWasmOpcodeSimd128Simd128, status: *const Status) {
        DomainBaseWasmOpcodeTupleAggregateOfImplSimd128::report_bad_seed_and_exit(seed, status)
    }
}

impl ReportBadSeedAndExit<TupleWasmOpcodeWasmOpcodeSimd128>
    for DomainBaseWasmOpcodeTupleAggregateOfImplWasmOpcodeElementOfImpl
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const TupleWasmOpcodeWasmOpcodeSimd128, status: *const Status) {
        DomainBaseWasmOpcodeTupleAggregateOfImplWasmOpcodeElementOfImpl::report_bad_seed_and_exit(seed, status)
    }
}

impl ReportBadSeedAndExit<ArrayType> for DomainBaseArrayType {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const ArrayType, status: *const Status) {
        DomainBaseArrayType::report_bad_seed_and_exit(seed, status)
    }
}

impl ReportBadSeedAndExit<FieldType> for DomainBaseFieldTypeAggregateOfImpl {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const FieldType, status: *const Status) {
        DomainBaseFieldTypeAggregateOfImpl::report_bad_seed_and_exit(seed, status)
    }
}

impl ReportBadSeedAndExit<FunctionType> for DomainBaseFunctionTypeAggregateOfImpl {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const FunctionType, status: *const Status) {
        DomainBaseFunctionTypeAggregateOfImpl::report_bad_seed_and_exit(seed, status)
    }
}

impl ReportBadSeedAndExit<Module> for DomainBaseModuleAggregateOfImpl {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const Module, status: *const Status) {
        DomainBaseModuleAggregateOfImpl::report_bad_seed_and_exit(seed, status)
    }
}

impl ReportBadSeedAndExit<NumType> for DomainBaseNumTypeAggregateOfImpl {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const NumType, status: *const Status) {
        DomainBaseNumTypeAggregateOfImpl::report_bad_seed_and_exit(seed, status)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReportBadSeedAndExit<RecursionGroup> for DomainBase<T, RecursionGroup, U, V> {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const RecursionGroup, status: *const Status) {
        <DomainBase<T, RecursionGroup, U, V>>::report_bad_seed_and_exit(seed, status)
    }
}

impl ReportBadSeedAndExit<StructType> for DomainBaseStructType {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const StructType, status: *const Status) {
        DomainBaseStructType::report_bad_seed_and_exit(seed, status)
    }
}

impl<T: Copy, U: Copy> ReportBadSeedAndExit<FuzzExtMulPairwiseTree> for DomainBase<T, FuzzExtMulPairwiseTree, U> {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const FuzzExtMulPairwiseTree, status: *const Status) {
        <DomainBase<T, FuzzExtMulPairwiseTree, U>>::report_bad_seed_and_exit(seed, status)
    }
}

impl ReportBadSeedAndExit<ValueType> for DomainBaseValueType {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const ValueType, status: *const Status) {
        DomainBaseValueType::report_bad_seed_and_exit(seed, status)
    }
}

impl ReportBadSeedAndExit<FuzzBinopOp> for DomainBaseConstructorOfClosureMapImplI32 {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const FuzzBinopOp, status: *const Status) {
        DomainBaseConstructorOfClosureMapImplI32::report_bad_seed_and_exit(seed, status)
    }
}

impl ReportBadSeedAndExit<DriverActionSpec> for DomainBaseDriverActionSpecAggregateOfImpl {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const DriverActionSpec, status: *const Status) {
        DomainBaseDriverActionSpecAggregateOfImpl::report_bad_seed_and_exit_2(seed, status)
    }
}

impl ReportBadSeedAndExit<EdgeSpec> for DomainBaseEdgeSpecAggregateOfImpl {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const EdgeSpec, status: *const Status) {
        DomainBaseEdgeSpecAggregateOfImpl::report_bad_seed_and_exit_2(seed, status)
    }
}

impl ReportBadSeedAndExit<ModuleGraphSpec> for DomainBaseModuleGraphSpecAggregateOfImpl {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const ModuleGraphSpec, status: *const Status) {
        DomainBaseModuleGraphSpecAggregateOfImpl::report_bad_seed_and_exit_2(seed, status)
    }
}

impl ReportBadSeedAndExit<SourceModuleSpec> for DomainBaseSourceModuleSpecAggregateOfImpl {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const SourceModuleSpec, status: *const Status) {
        DomainBaseSourceModuleSpecAggregateOfImpl::report_bad_seed_and_exit_2(seed, status)
    }
}

impl ReportBadSeedAndExit<StmtSpec> for DomainBaseStmtSpecAggregateOfImpl {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const StmtSpec, status: *const Status) {
        DomainBaseStmtSpecAggregateOfImpl::report_bad_seed_and_exit_2(seed, status)
    }
}

impl ReportBadSeedAndExit<ThenExportSpec> for DomainBaseThenExportSpec {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const ThenExportSpec, status: *const Status) {
        DomainBaseThenExportSpec::report_bad_seed_and_exit_2(seed, status)
    }
}

impl ReportBadSeedAndExit<Float32> for DomainBaseArbitraryFloat32Closure {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const Float32, status: *const Status) {
        DomainBaseArbitraryFloat32Closure::report_bad_seed_and_exit_2(seed, status)
    }
}

impl ReportBadSeedAndExit<Simd128> for DomainBaseArbitrarySimdClosure {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const Simd128, status: *const Status) {
        DomainBaseArbitrarySimdClosure::report_bad_seed_and_exit_2(seed, status)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReportBadSeedAndExit<bool> for DomainBase<T, bool, U, V, VectorBoolAllocator> {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const bool, status: *const Status) {
        DomainBase::<T, bool, U, V, VectorBoolAllocator>::report_bad_seed_and_exit_3(seed, status)
    }
}

impl<T: Copy, U: Copy> ReportBadSeedAndExit<i8> for DomainBase<T, i8, U, vector<U, allocator<U>>, VectorI8Allocator> {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const i8, status: *const Status) {
        DomainBase::<T, i8, U, vector<U, allocator<U>>, VectorI8Allocator>::report_bad_seed_and_exit_3(seed, status)
    }
}

impl ReportBadSeedAndExit<f64> for DomainBaseF64 {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const f64, status: *const Status) {
        DomainBaseF64::report_bad_seed_and_exit_f64(seed, status)
    }
}

impl<T: Copy, U: Copy> ReportBadSeedAndExit<i32>
    for DomainBase<T, i32, U, vector<U, allocator<U>>, VectorI32Allocator>
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const i32, status: *const Status) {
        DomainBase::<T, i32, U, vector<U, allocator<U>>, VectorI32Allocator>::report_bad_seed_and_exit_4(seed, status)
    }
}

impl<T: Copy, U: Copy> ReportBadSeedAndExit<u8> for DomainBase<T, u8, U, vector<U, allocator<U>>, VectorWasmType> {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const u8, status: *const Status) {
        DomainBase::<T, u8, U, vector<U, allocator<U>>, VectorWasmType>::report_bad_seed_and_exit_4(seed, status)
    }
}

impl<T: Copy> ReportBadSeedAndExit<u32> for DomainBase<T, u32, u32, VectorU32Allocator, VectorU32Allocator> {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const u32, status: *const Status) {
        DomainBase::<T, u32, u32, VectorU32Allocator, VectorU32Allocator>::report_bad_seed_and_exit_4(seed, status)
    }
}

impl<T: Copy, U: Copy> ReportBadSeedAndExit<u16>
    for DomainBase<T, u16, U, vector<U, allocator<U>>, VectorU16Allocator>
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const u16, status: *const Status) {
        DomainBase::<T, u16, U, vector<U, allocator<U>>, VectorU16Allocator>::report_bad_seed_and_exit_4(seed, status)
    }
}

impl ReportBadSeedAndExit<u32> for DomainBaseU32ElementOfImpl {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const u32, status: *const Status) {
        DomainBaseU32ElementOfImpl::report_bad_seed_and_exit_4(seed, status)
    }
}

impl ReportBadSeedAndExit<DefaultExportKind> for DomainBaseDefaultExportKind {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const DefaultExportKind, status: *const Status) {
        DomainBaseDefaultExportKind::report_bad_seed_and_exit_4(seed, status)
    }
}

impl ReportBadSeedAndExit<DriverActionKind> for DomainBaseDriverActionKind {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const DriverActionKind, status: *const Status) {
        DomainBaseDriverActionKind::report_bad_seed_and_exit_4(seed, status)
    }
}

impl ReportBadSeedAndExit<EdgeKind> for DomainBaseEdgeKind {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const EdgeKind, status: *const Status) {
        DomainBaseEdgeKind::report_bad_seed_and_exit_4(seed, status)
    }
}

impl ReportBadSeedAndExit<OpKind> for DomainBaseOpKind {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const OpKind, status: *const Status) {
        DomainBaseOpKind::report_bad_seed_and_exit_4(seed, status)
    }
}

impl ReportBadSeedAndExit<SyntheticModuleKind> for DomainBaseSyntheticModuleKindElementOfImpl {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const SyntheticModuleKind, status: *const Status) {
        DomainBaseSyntheticModuleKindElementOfImpl::report_bad_seed_and_exit_4(seed, status)
    }
}

impl ReportBadSeedAndExit<ThenSettleKind> for DomainBaseThenSettleKind {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const ThenSettleKind, status: *const Status) {
        DomainBaseThenSettleKind::report_bad_seed_and_exit_4(seed, status)
    }
}

impl ReportBadSeedAndExit<WrapperKind> for DomainBaseWrapperKind {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const WrapperKind, status: *const Status) {
        DomainBaseWrapperKind::report_bad_seed_and_exit_4(seed, status)
    }
}

impl ReportBadSeedAndExit<Nullability> for DomainBaseNullability {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const Nullability, status: *const Status) {
        DomainBaseNullability::report_bad_seed_and_exit_4(seed, status)
    }
}

impl ReportBadSeedAndExit<u32> for DomainBaseU32ElementOfImplOneOfImpl {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const u32, status: *const Status) {
        DomainBaseU32ElementOfImplOneOfImpl::report_bad_seed_and_exit_4(seed, status)
    }
}

impl ReportBadSeedAndExit<MapValueString> for DomainBaseStringMapAssociativeContainerOfImpl {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const MapValueString, status: *const Status) {
        DomainBaseStringMapAssociativeContainerOfImpl::report_bad_seed_and_exit_5(seed, status)
    }
}

impl ReportBadSeedAndExit<SetI32Allocator> for DomainBaseI32SetAssociativeContainerOfImpl {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const SetI32Allocator, status: *const Status) {
        DomainBaseI32SetAssociativeContainerOfImpl::report_bad_seed_and_exit_5(seed, status)
    }
}

impl<T: Copy, U: Copy> ReportBadSeedAndExit<Value> for DomainBase<T, Value, U> {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const Value, status: *const Status) {
        <DomainBase<T, Value, U>>::report_bad_seed_and_exit_5(seed, status)
    }
}

impl<T: Copy, U: Copy> ReportBadSeedAndExit<VectorU16Allocator>
    for DomainBase<T, VectorU16Allocator, U, vector<U, allocator<U>>, VectorU16VectorAllocator>
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const VectorU16Allocator, status: *const Status) {
        DomainBase::<T, VectorU16Allocator, U, vector<U, allocator<U>>, VectorU16VectorAllocator>::report_bad_seed_and_exit_5(seed, status)
    }
}

impl ReportBadSeedAndExit<StrongAlias<SharedFlagTag, bool>> for DomainBaseSharedFlag {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const StrongAlias<SharedFlagTag, bool>, status: *const Status) {
        DomainBaseSharedFlag::report_bad_seed_and_exit_5(seed, status)
    }
}

impl<T: Copy, U: Copy> ReportBadSeedAndExit<VectorFuzzBinopOpAllocator>
    for DomainBase<T, VectorFuzzBinopOpAllocator, U>
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const VectorFuzzBinopOpAllocator, status: *const Status) {
        <DomainBase<T, VectorFuzzBinopOpAllocator, U>>::report_bad_seed_and_exit_5(seed, status)
    }
}

impl<T: Copy, U: Copy> ReportBadSeedAndExit<FlagsPropertyHandlerFlags> for DomainBase<T, FlagsPropertyHandlerFlags, U> {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const FlagsPropertyHandlerFlags, status: *const Status) {
        <DomainBase<T, FlagsPropertyHandlerFlags, U>>::report_bad_seed_and_exit_5(seed, status)
    }
}

impl<T: Copy, U: Copy> ReportBadSeedAndExit<ValType> for DomainBase<T, ValType, U> {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const ValType, status: *const Status) {
        <DomainBase<T, ValType, U>>::report_bad_seed_and_exit_5(seed, status)
    }
}

impl ReportBadSeedAndExit<RefType> for DomainBaseConstructorOfClosureMapImplElementOfImplCorpusTypeVariantTuple {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const RefType, status: *const Status) {
        DomainBaseConstructorOfClosureMapImplElementOfImplCorpusTypeVariantTuple::report_bad_seed_and_exit_5(
            seed, status,
        )
    }
}

impl ReportBadSeedAndExit<SubType> for DomainBaseConstructorOfClosureMapImplTuple {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const SubType, status: *const Status) {
        DomainBaseConstructorOfClosureMapImplTuple::report_bad_seed_and_exit_5(seed, status)
    }
}

impl ReportBadSeedAndExit<VectorValueAllocator> for DomainBaseValueVectorSequenceContainerOfImpl {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const VectorValueAllocator, status: *const Status) {
        DomainBaseValueVectorSequenceContainerOfImpl::report_bad_seed_and_exit_5(seed, status)
    }
}

impl ReportBadSeedAndExit<VectorI32Allocator> for DomainBaseI32VectorSequenceContainerOfImpl {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const VectorI32Allocator, status: *const Status) {
        DomainBaseI32VectorSequenceContainerOfImpl::report_bad_seed_and_exit_5(seed, status)
    }
}

impl ReportBadSeedAndExit<VectorDriverActionSpecAllocator> for DomainBaseDriverActionSpecVectorSequenceContainerOfImpl {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const VectorDriverActionSpecAllocator, status: *const Status) {
        DomainBaseDriverActionSpecVectorSequenceContainerOfImpl::report_bad_seed_and_exit_5(seed, status)
    }
}

impl ReportBadSeedAndExit<VectorEdgeSpecAllocator> for DomainBaseEdgeSpecVectorSequenceContainerOfImpl {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const VectorEdgeSpecAllocator, status: *const Status) {
        DomainBaseEdgeSpecVectorSequenceContainerOfImpl::report_bad_seed_and_exit_5(seed, status)
    }
}

impl ReportBadSeedAndExit<VectorSourceModuleSpecAllocator> for DomainBaseSourceModuleSpecVectorSequenceContainerOfImpl {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const VectorSourceModuleSpecAllocator, status: *const Status) {
        DomainBaseSourceModuleSpecVectorSequenceContainerOfImpl::report_bad_seed_and_exit_5(seed, status)
    }
}

impl ReportBadSeedAndExit<VectorStmtSpecAllocator> for DomainBaseStmtSpecVectorSequenceContainerOfImpl {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const VectorStmtSpecAllocator, status: *const Status) {
        DomainBaseStmtSpecVectorSequenceContainerOfImpl::report_bad_seed_and_exit_5(seed, status)
    }
}

impl ReportBadSeedAndExit<VectorSyntheticModuleKindAllocator>
    for DomainBaseSyntheticModuleKindVectorSequenceContainerOfImpl
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const VectorSyntheticModuleKindAllocator, status: *const Status) {
        DomainBaseSyntheticModuleKindVectorSequenceContainerOfImpl::report_bad_seed_and_exit_5(seed, status)
    }
}

impl ReportBadSeedAndExit<VectorFieldTypeAllocator> for DomainBaseFieldTypeVectorSequenceContainerOfImpl {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const VectorFieldTypeAllocator, status: *const Status) {
        DomainBaseFieldTypeVectorSequenceContainerOfImpl::report_bad_seed_and_exit_5(seed, status)
    }
}

impl ReportBadSeedAndExit<VectorModuleAllocator> for DomainBaseModuleVectorSequenceContainerOfImpl {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const VectorModuleAllocator, status: *const Status) {
        DomainBaseModuleVectorSequenceContainerOfImpl::report_bad_seed_and_exit_5(seed, status)
    }
}

impl ReportBadSeedAndExit<VectorRecursionGroupAllocator> for DomainBaseRecursionGroupVectorSequenceContainerOfImpl {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const VectorRecursionGroupAllocator, status: *const Status) {
        DomainBaseRecursionGroupVectorSequenceContainerOfImpl::report_bad_seed_and_exit_5(seed, status)
    }
}

impl ReportBadSeedAndExit<VectorSubTypeAllocator> for DomainBaseSubType {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const VectorSubTypeAllocator, status: *const Status) {
        DomainBaseSubType::report_bad_seed_and_exit_5(seed, status)
    }
}

impl ReportBadSeedAndExit<VectorValTypeAllocator> for DomainBaseValType {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const VectorValTypeAllocator, status: *const Status) {
        DomainBaseValType::report_bad_seed_and_exit_5(seed, status)
    }
}

impl ReportBadSeedAndExit<VariantU32GenericKind> for DomainBaseGenericKindVariantVariantOfImpl {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const VariantU32GenericKind, status: *const Status) {
        DomainBaseGenericKindVariantVariantOfImpl::report_bad_seed_and_exit_5(seed, status)
    }
}

impl ReportBadSeedAndExit<VariantStructType> for DomainBaseFunctionTypeVariantVariantOfImpl {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const VariantStructType, status: *const Status) {
        DomainBaseFunctionTypeVariantVariantOfImpl::report_bad_seed_and_exit_5(seed, status)
    }
}

impl ReportBadSeedAndExit<VariantRefType> for DomainBaseNumTypeVariantVariantOfImpl {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const VariantRefType, status: *const Status) {
        DomainBaseNumTypeVariantVariantOfImpl::report_bad_seed_and_exit_5(seed, status)
    }
}

impl<Derived: Copy, CorpusType: Copy> ReportBadSeedAndExit<VectorWasmType>
    for DomainBase<
        Derived,
        VectorWasmType,
        CorpusType,
        vector<CorpusType, allocator<CorpusType>>,
        VectorU8VectorAllocator,
    >
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const VectorWasmType, status: *const Status) {
        DomainBase::<
            Derived,
            VectorWasmType,
            CorpusType,
            vector<CorpusType, allocator<CorpusType>>,
            VectorU8VectorAllocator,
        >::report_bad_seed_and_exit_u8(seed, status)
    }
}

impl ReportBadSeedAndExit<GenericKind> for DomainBaseGenericKindElementOfImpl {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const GenericKind, status: *const Status) {
        DomainBaseGenericKindElementOfImpl::report_bad_seed_and_exit_generic_kind(seed, status)
    }
}

impl ReportBadSeedAndExit<WasmOpcode> for DomainBaseWasmOpcodeElementOfImpl {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const WasmOpcode, status: *const Status) {
        DomainBaseWasmOpcodeElementOfImpl::report_bad_seed_and_exit_wasm_opcode(seed, status)
    }
}

impl<Derived: Copy, CorpusType: Copy> ReportBadSeedAndExit<basic_string<i8>>
    for DomainBase<
        Derived,
        basic_string<i8>,
        CorpusType,
        vector<CorpusType, allocator<CorpusType>>,
        VectorStringAllocator,
    >
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: *const basic_string<i8>, status: *const Status) {
        DomainBase::<
            Derived,
            basic_string<i8>,
            CorpusType,
            vector<CorpusType, allocator<CorpusType>>,
            VectorStringAllocator,
        >::report_bad_seed_and_exit_string(seed, status)
    }
}
