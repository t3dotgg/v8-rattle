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

use std::marker::PhantomData;
use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, ModuleGraphSpec, OpKind,
    SourceModuleSpec, StmtSpec, SyntheticModuleKind, ThenExportSpec, ThenSettleKind, WrapperKind,
};
use crate::imports::{cerr, exit, stderr};
use crate::include::v8_maybe;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::{bit_reference, functional};
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::{bernoulli, uniform_bit_gen_ref, uniform_bit_gen_ref_u32};
use crate::lib::absl::strings::internal::str_format::arg;
use crate::lib::absl::strings::internal::str_format::arg::FormatArgImpl;
use crate::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate;
use crate::lib::absl::strings::str_format::{FormatRawSink, fprintf_with_arg};
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::array::array;
use crate::lib::functional::{Assign, Destroy, NewCopy, NewMove, __policy_func, __policy_storage, eq, function, invoke_fn};
use crate::lib::iterator::__wrap_iter;
use crate::lib::json::value::Value;
use crate::lib::list::{CreateNode, DeleteNode, ListElementOfImplCorpusType, __list_imp, list};
use crate::lib::map::MapValueString;
use crate::lib::memory::{ConstructAtChunkSourceChunk, DestroyAt, allocator};
use crate::lib::optional::{
    NULLOPT, OptionalASTNode, OptionalBool, OptionalCopyableAny, OptionalDestructBaseTrue,
    OptionalElementOfImplCorpusTypeList, OptionalElementOfImplCorpusTypeTuple,
    OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple, OptionalElementOfImplCorpusTypeTupleCopyableAny_3,
    OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType, OptionalElementOfImplCorpusTypeTupleU8,
    OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType, OptionalElementOfImplCorpusTypeTupleU8U8,
    OptionalElementOfImplCorpusTypeVariantTuple, OptionalElementOfImplCorpusTypeVariantVariant,
    OptionalElementOfImplCorpusTypeVariant_3, OptionalElementOfImplCorpusTypeVariant_4, OptionalF64Tuple, OptionalFlag,
    OptionalFlagTuple, OptionalI32Array, OptionalI32Tuple, OptionalI32TupleBool, OptionalI32TupleI32,
    OptionalI32TupleU8, OptionalI8Tuple, OptionalI8Tuple_2, OptionalList, OptionalMoveBaseCopyableAnyVariant,
    OptionalMoveBaseElementOfImplCorpusTypeTuple,
    OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType, OptionalMoveBaseStringDictionaryEntry,
    OptionalMoveBaseTrue, OptionalRegexpDFAEdge, OptionalStorageBaseCopyableAnyVariant,
    OptionalStorageBaseElementOfImplCorpusTypeList,
    OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAnyElementOfImplCorpusType,
    OptionalStorageBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType,
    OptionalStorageBaseElementOfImplCorpusTypeTupleU8, OptionalStorageBaseElementOfImplCorpusTypeTupleU8U8,
    OptionalStorageBaseElementOfImplCorpusTypeVariant,
    OptionalStorageBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    OptionalStorageBaseElementOfImplCorpusTypeVariantI32, OptionalStorageBaseElementOfImplCorpusTypeVariantU32,
    OptionalStorageBaseElementOfImplCorpusTypeVariantVariant_2, OptionalStorageBaseI32Array,
    OptionalStorageBaseI32TupleArray, OptionalStorageBaseI8Variant, OptionalStorageBaseRegexpDFAEdge,
    OptionalStorageBaseU8Array, OptionalStringBasicString, OptionalStringTupleI8, OptionalTupleVariantList_2,
    OptionalU32Tuple, OptionalU8Tuple, OptionalU8TupleList_2, OptionalU8TupleTuple, __optional_copy_base,
    __optional_destruct_base, __optional_move_assign_base, __optional_move_base, __optional_storage_base, optional,
    optional_2, optional_3,
};
use crate::lib::ostream::ostream;
use crate::lib::set::SetI32AllocatorI32;
use crate::lib::split_buffer::__split_buffer;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    Destroy_2, Destroy_3, NewCopyUsize, TupleArray, TupleCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleElementOfImplCorpusTypeVariantList, TupleFlagVariant,
    TupleI32I32U8, TupleI32I32U8Allocator, TupleI8Variant, TupleImplUsize_2, TupleInRangeImpl, TupleList,
    TupleListList, TupleOneOfImpl, TupleSimd128ArraySimd128, TupleStringBasicStringFlagsU16,
    TupleStringBasicStringFlagsU8, TupleTuple, TupleU8ListTupleU8, TupleU8ListU8, TupleWasmOpcodeBoolSimd128,
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128,
    __tuple_impl_3, tuple, tuple_1, tuple_13, tuple_1_2, tuple_1_3, tuple_1_4, tuple_2, tuple_4,
};
use crate::lib::type_traits::{
    CallWith2Inner, CallWith2InnerDriverActionKind, CallWith3Inner, CallWithInner, CallWithInnerI32, CallWithInnerU32,
};
use crate::lib::utility::pair;
use crate::lib::variant::{
    CopyAssignmentArrayType, CopyAssignmentElementOfImplCorpusType, CopyAssignmentElementOfImplCorpusTypeTuple,
    CopyConstructorElementOfImplCorpusType, CopyConstructorStringTuple, DestroyClosure, GenericConstructClosure,
    TraitsElementOfImplCorpusType, TraitsString, UnionElementOfImplCorpusTypeI32, UnionElementOfImplCorpusTypeU32,
    UnionFlag, UnionGenericKind, UnionI8, VariantCopyableAny, VariantElementOfImplCorpusType, VariantI8TupleU16,
    VariantI8TupleU8, VariantNumType, VariantVariant, VisitAlt, VisitAltAt, VisitAltAtCopyableAny, VisitationBase,
    __base, __copy_assignment, __copy_constructor, __copy_constructor_2, __dtor, __move_constructor, __traits,
    __traits_2, variant, variant_2, variant_3,
};
use crate::lib::vector::{
    VectorConstructTransaction, VectorFlagVariant, VectorFunctionType, VectorGenericKind, VectorI32Array,
    VectorI32Vector, VectorRecursionGroup, VectorSourceModuleSpec, VectorStmtSpec, VectorSubType,
    VectorSyntheticModuleKind, VectorU16Vector, VectorU8Array16, VectorU8Vector, vector,
};
use crate::src::base::flags::Flags;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::turboshaft::fast_hash;
use crate::src::copies::lib::tuple::TupleBool;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::regexp::regexp_flags::Flag;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{GenericKind, Nullability, ValueType};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate0;
use crate::test_::unittests::copies::lib::absl::strings::str_format::fprintf_io_file;
use crate::test_::unittests::copies::lib::tuple::{
    TupleCopyableAny, TupleCopyableAnyCopyableAny, TupleElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeTuple, TupleElementOfImplCorpusTypeU8, TupleElementOfImplCorpusTypeVariant,
    TupleElementOfImplCorpusTypeVariantVariant, TupleF64, TupleI32Set, TupleI32VectorI32, TupleI8, TupleModule,
    TupleModuleGraphSpec, TupleStringBasicStringCopyableAny, TupleStringBasicStringI8, TupleStringBasicStringString,
    TupleU8ElementOfImplCorpusType, TupleU8Tuple, TupleVariant, TupleWasmOpcode,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::type_support;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplU8InRangeImplSourceModuleSpec, AggregateOfImplU8InRangeImplU8,
    AggregateOfImplWasmOpcodeElementOfImplSimd128, AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    DomainModelGenericKindElementOfImpl, DomainModelWasmOpcodeElementOfImpl,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImplGenericKind, ElementOfImplWasmOpcode,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplConstructorOfClosure, OneOfImplFlag, OneOfImplI32, OneOfImplI8, OneOfImplRecursionGroup, OneOfImplU32,
};
use crate::test_::unittests::json::json_unittest::ArbitraryJsonPrimitiveClosure;
use crate::test_::unittests::regexp::regexp_fuzzer::ArbitraryBytesClosure;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, Module, NumType, RecursionGroup, RefType, StructType, SubType, ValType,
};
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::{StatusOrData, StatusOrData_2};
use crate::third_party::abseil_cpp::absl::status::status::{Status, invalid_argument_error, status_to_string_mode};
use crate::third_party::abseil_cpp::absl::status::statusor::{
    ConstructInPlaceT, ConstructInPlaceTDuration, StatusOr, StatusOrElementOfImplCorpusTypeVariantI32,
    StatusOrElementOfImplCorpusTypeVariantU32, StatusOrFlag, StatusOrI8,
};
use crate::third_party::fuzztest::src::common::fuzztest_status_macros::fuzztest_return_if_not_ok;
use crate::third_party::fuzztest::src::fuzztest::domain_core::{ConstructorOfClosure, IndirectDomain, OwningDomain};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{
    aggregate_of_impl, container_of_impl, domain_type_erasure, one_of_impl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl, AggregateOfImpl1, AggregateOfImpl3, AggregateOfImpl4, AggregateOfImplConstructorOfClosure,
    AggregateOfImplDriverActionKind, AggregateOfImplDriverActionSpec, AggregateOfImplFieldType, AggregateOfImplFloat32,
    AggregateOfImplFn, AggregateOfImplFromValueClosure, AggregateOfImplGetValueClosure, AggregateOfImplI32,
    AggregateOfImplI32ArbitraryImpl, AggregateOfImplI32InRangeImplSimd128, AggregateOfImplI32InRangeImplWasmOpcode,
    AggregateOfImplI32Set, AggregateOfImplI32Vector, AggregateOfImplInitClosure_2, AggregateOfImplInitClosure_4,
    AggregateOfImplModule, AggregateOfImplModuleGraphSpec, AggregateOfImplMutateClosure, AggregateOfImplOpKind,
    AggregateOfImplRecursionGroup, AggregateOfImplSimd128, AggregateOfImplSimd128DomainFuzzBinopOp,
    AggregateOfImplSimd128DomainSimd128, AggregateOfImplSimd128DomainSimd128Domain,
    AggregateOfImplStringStringBasicString, AggregateOfImplStringStringSequenceContainerOfImpl,
    AggregateOfImplStringValue, AggregateOfImplSubType, AggregateOfImplU16, AggregateOfImplU8,
    AggregateOfImplU8ArbitraryImpl, AggregateOfImplU8Domain, AggregateOfImplU8SequenceContainerOfImplBool,
    AggregateOfImplU8SequenceContainerOfImplI32, AggregateOfImplValType, AggregateOfImplValidateCorpusValueClosure,
    AggregateOfImplWasmOpcode, AggregateOfImplYes, AggregateOfImpl_2, BindAggregate, Deref, Get, InitWithTraversalCtx,
    InitWithTraversalCtxString, MaybeGetRandomSeed, MutateElementOfImplCorpusType, RequireCustomCorpusType, ToBool,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplF64, ChooseFromAll,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, ContainerOfImplBase, ContainerOfImplBaseSyntheticModuleKind, Grow,
    MutateElementWithVal, SequenceContainerOfImpl, SequenceContainerOfImplArbitraryBytesClosureU16,
    SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl, SequenceContainerOfImplArbitraryBytesClosureU8,
    SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl, SequenceContainerOfImplBase,
    SequenceContainerOfImplConstructorOfClosureSubType, SequenceContainerOfImplConstructorOfClosureValType,
    SequenceContainerOfImplDriverActionSpec, SequenceContainerOfImplEdgeSpec, SequenceContainerOfImplFieldType,
    SequenceContainerOfImplFuzzBinopOp, SequenceContainerOfImplI32, SequenceContainerOfImplI8ArbitraryImpl,
    SequenceContainerOfImplI8InRangeImpl, SequenceContainerOfImplModule, SequenceContainerOfImplRecursionGroup,
    SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplStmtSpec,
    SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplU16, SequenceContainerOfImplU8,
    SequenceContainerOfImplValue, ValidateCorpusValueCopyableAnyCopyableAny,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    DomainModel, GetRandomCorpusValue_3, GetRandomCorpusValue_4, GetRandomValue, GetRandomValue_2, TypedDomainConcept,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType, Find,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::{FilterImpl, RunFilter};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_regexp_impl::InRegexpImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl, MapImplBool, MapImplBoolArbitraryImpl, MapImplConstructorOfClosure, MapImplF64, MapImplFlag,
    MapImplGetValueClosure, MapImplI32, MapImplI32InRangeImpl, MapImplI8, MapImplI8InRangeImpl, MapImplI8InRangeImpl_2,
    MapImplI8_2, MapImplInitClosure, MapImplInitClosure_2, MapImplMutateClosure, MapImplNumType, MapImplNumTypeVariant,
    MapImplSharedFlag, MapImplStringBasicString, MapImplStringMap, MapImplValue, MapImplValueVector, MapImplWasmOpcode,
    ReversibleMapImpl, ReversibleMapImplArbitraryFloat32Closure, ReversibleMapImplArbitrarySimdClosure,
    ReversibleMapImplGetValueClosure, ReversibleMapImplInitClosure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    Call_2, Call_3, OneOfImpl, OneOfImplExtMulPairwiseTreeClosure, OneOfImplFromValueClosure, OneOfImplGetValueClosure,
    OneOfImplInitClosure, OneOfImplMapImpl, OneOfImplMutateClosure, OneOfImplMutateClosure_2, OneOfImplU16,
    OneOfImplU8, OneOfImplValidateCorpusValueClosure, OneOfImplValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFAEdge;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers::ParseCorpus;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::{
    InitTraversalContext, InitTraversalContextGenericKind, InitTraversalContextValue, InitTraversalContextWasmOpcode,
    TraversalContextValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImplFunctionType, VariantOfImplGenericKind, VariantOfImplNumType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    Call, CallWith2Values, CallWith2Values_2, CallWith2Values_4, CallWith2Values_5, CallWith2Values_6,
    CallWith2Values_8, CallWith3Values, CallWith3Values_2, CallWith3Values_5, CallWith3Values_6, CallWithUsize,
    CallWithUsize_2, CallWithUsize_3, CallWithUsize_4, Call_11, Call_14, Call_18, Call_4, Call_7, SwitchClosure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::printer::PrintMode;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry, TablesOfRecentCompares,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AutodetectAggregatePrinter, IntegralPrinter, StringPrinter, autodetect_type_printer, autodetect_type_printer_2,
    autodetect_type_printer_3, autodetect_type_printer_4, autodetect_type_printer_5,
};
use rt::{Place as _, Ptr, Text as _};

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
    pub _of: PhantomData<(Derived, ValueType, CorpusType)>,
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
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self
    where
        VectorConstructTransaction<CorpusType, allocator<CorpusType>, vector<CorpusType, allocator<CorpusType>>>:
            rt::Destroy,
        Ptr<CorpusType>: ConstructAtChunkSourceChunk<Ptr<CorpusType>, Ptr<CorpusType>, 0, 0, false>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: NewCopy,
    {
        Self {
            seeds: vector::<CorpusType, allocator<CorpusType>>::new_copy_vector(other.seeds.p()),
            seed_provider: <function<*mut vector<ValueType, allocator<ValueType>>>>::new_copy(other.seed_provider.p()),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Destroy,
        Ptr<CorpusType>: DestroyAt<()>,
    {
        self.seed_provider.destroy();
        self.seeds.destroy_2();
    }

    #[inline]
    pub unsafe fn new_2() -> Self
    where
        DomainModel<Derived, ValueType>: rt::Destroy + New<Derived>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>:
            functional::New,
    {
        let this = Self {
            seeds: vector::new(),
            seed_provider: <function<*mut vector<ValueType, allocator<ValueType>>>>::new(),
            _of: PhantomData,
        };
        // Check that the interface of `Derived` matches the requirements for a
        // domain implementation. We check these inside the constructor of
        // `DomainBase`, where `Derived` is already fully defined. If we try to
        // check them at class scope we would see an incomplete `Derived` class and
        // the checks would not work.
        // Check that `Derived` type-checks against the type-erased `Domain<T>`
        // interface by forcing the `DomainModel` template specialization.
        let domain: Ptr<Derived> = Ptr::null();
        if !domain.is_null() {
            Ptr::to(&mut rt::scoped(<DomainModel<Derived, ValueType> as New<Derived>>::new(domain)).0);
        }
        this
    }

    /// Returns a random user value from the domain. In general, doesn't provide
    /// guarantees on the distribution of the returned values. Provides the same
    /// stability/reproducibility guarantees as `prng`.
    #[inline]
    pub unsafe fn get_random_value<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        const N: bool,
        const M: usize,
    >(
        &self,
        ret: Ptr<ValueType>,
        prng: BitGenRef,
    ) where
        CorpusType: rt::Destroy,
        ContainerOfImplBase<Derived, ValueType, T, CorpusType, U, V>: GetValue<ValueType, CorpusType>,
        Self: GetRandomCorpusValue_2<CorpusType, W, X, Y, N, M>,
    {
        rt::temp!(t, CorpusType);
        <ContainerOfImplBase<Derived, ValueType, T, CorpusType, U, V> as GetValue<ValueType, CorpusType>>::get_value(
            &self.derived().cast::<ContainerOfImplBase<Derived, ValueType, T, CorpusType, U, V>>(),
            ret,
            {
                <Self as GetRandomCorpusValue_2<CorpusType, W, X, Y, N, M>>::get_random_corpus_value(
                    &self.derived().cast::<Self>(),
                    t.p(),
                    prng,
                );
                t.live()
            },
        );
    }

    /// `Derived::Init()` can use this to sample seeds for this domain.
    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_5(&self, mut prng: BitGenRef) -> optional_3<CorpusType>
    where
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        Self: WithSeedsI32<ValueType, Derived>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
        Derived: HasProbabilityToReturnSeed_10<ValueType, CorpusType>,
    {
        if !eq(self.seed_provider.p(), Ptr::null()) {
            {
                rt::object!(vector<ValueType, allocator<ValueType>>, t = invoke_fn::<vector<ValueType, allocator<ValueType>>>(self.seed_provider.p()));
                <Self as WithSeedsI32<ValueType, Derived>>::with_seeds(self, t);
            }
            self.seed_provider.assign_ptrrtcvoid(Ptr::null());
        }
        if self.seeds.empty()
            || !bernoulli(prng.p(), <Derived as HasProbabilityToReturnSeed_10<ValueType, CorpusType>>::value())
        {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        optional_3::from_value_2(*self.seeds.index_mut(uniform_bit_gen_ref_u32(prng.p(), 0, self.seeds.size())))
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_4(
        &self,
        ret: Ptr<optional<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>>,
        mut prng: BitGenRef,
    ) where
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        Self: WithSeeds<ValueType, Derived>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
        Derived: HasProbabilityToReturnSeed_4<ValueType, CorpusType>,
        CorpusType: NewWithZone<Ptr<CorpusType>, false, (), (), (), false>,
    {
        if !eq(self.seed_provider.p(), Ptr::null()) {
            {
                rt::object!(vector<ValueType, allocator<ValueType>>, t = invoke_fn::<vector<ValueType, allocator<ValueType>>>(self.seed_provider.p()));
                <Self as WithSeeds<ValueType, Derived>>::with_seeds(self, t);
            }
            self.seed_provider.assign_ptrrtcvoid(Ptr::null());
        }
        if self.seeds.empty()
            || !bernoulli(prng.p(), <Derived as HasProbabilityToReturnSeed_4<ValueType, CorpusType>>::value())
        {
            *ret.m() = optional::from_nullopt_t(NULLOPT);
            return;
        }
        *ret.m() = optional::<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>::from_value_2(self.seeds.index_mut(uniform_bit_gen_ref_u32(prng.p(), 0, self.seeds.size())));
    }

    #[inline]
    pub unsafe fn report_bad_seed_and_exit(seed: Ptr<ValueType>, status: Ptr<Status>)
    where
        AutodetectAggregatePrinter: PrintUserValue<ValueType>,
    {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".p())),
                {
                    status.to_string(t.p(), status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        <AutodetectAggregatePrinter as PrintUserValue<ValueType>>::print_user_value(
            &Ptr::to(&mut autodetect_type_printer_4()),
            seed,
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c"}\n".p())));
        exit(1)
    }

    #[inline]
    pub unsafe fn report_bad_seed_and_exit_4(seed: Ptr<ValueType>, status: Ptr<Status>)
    where
        IntegralPrinter: PrintUserValueI32<ValueType>,
    {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".p())),
                {
                    status.to_string(t.p(), status_to_string_mode::DEFAULT);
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
        fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c"}\n".p())));
        exit(1)
    }

    #[inline]
    pub unsafe fn report_bad_seed_and_exit_2(seed: Ptr<ValueType>, status: Ptr<Status>) {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".p())),
                {
                    status.to_string(t.p(), status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        Ptr::to(&mut autodetect_type_printer_2()).print_user_value(
            seed,
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c"}\n".p())));
        exit(1)
    }

    #[inline]
    pub unsafe fn report_bad_seed_and_exit_6(seed: Ptr<ValueType>, status: Ptr<Status>)
    where
        StringPrinter: PrintUserValueString<ValueType>,
    {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".p())),
                {
                    status.to_string(t.p(), status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        <StringPrinter as PrintUserValueString<ValueType>>::print_user_value(
            &autodetect_type_printer_5(),
            seed,
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c"}\n".p())));
        exit(1)
    }
}

impl<Derived: Copy, ValueType: Copy, CorpusType: Copy, T: Copy, U: Copy>
    DomainBase<Derived, ValueType, CorpusType, T, U>
{
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self
    where
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
        __policy_func<unsafe fn(*mut U, *const __policy_storage)>: NewMove,
    {
        Self {
            seeds: <T as NewWithZone<Ptr<T>, false, (), (), (), false>>::new(other.seeds.p()),
            seed_provider: <function<*mut U>>::new_move(other.seed_provider.p()),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new() -> Self
    where
        DomainModel<Derived, ValueType>: rt::Destroy + Construct<Derived>,
        T: v8_maybe::New,
        __policy_func<unsafe fn(*mut U, *const __policy_storage)>: functional::New,
    {
        let this =
            Self { seeds: <T as v8_maybe::New>::new(), seed_provider: <function<*mut U>>::new(), _of: PhantomData };
        // Check that the interface of `Derived` matches the requirements for a
        // domain implementation. We check these inside the constructor of
        // `DomainBase`, where `Derived` is already fully defined. If we try to
        // check them at class scope we would see an incomplete `Derived` class and
        // the checks would not work.
        // Check that `Derived` type-checks against the type-erased `Domain<T>`
        // interface by forcing the `DomainModel` template specialization.
        let domain: Ptr<Derived> = Ptr::null();
        if !domain.is_null() {
            rt::object!(DomainModel<Derived, ValueType>, t = <DomainModel<Derived, ValueType> as Construct<Derived>>::construct(domain));
        }
        this
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(&self, p1: Ptr<CorpusType>, p2: Ptr<TablesOfRecentCompares>) {}

    #[inline]
    pub unsafe fn count_number_of_fields(&self, p1: Ptr<CorpusType>) -> usize { 0 }

    #[inline]
    pub unsafe fn mutate_selected_field(
        &self,
        p1: Ptr<CorpusType>,
        p2: BitGenRef,
        p3: Ptr<MutationMetadata>,
        p4: bool,
        p5: usize,
    ) -> usize {
        0
    }

    #[inline]
    pub unsafe fn derived(&self) -> Ptr<Derived> { self.p().cast() }

    #[inline]
    pub unsafe fn report_bad_seed_and_exit_5(seed: Ptr<ValueType>, status: Ptr<Status>)
    where
        IntegralPrinter: PrintUserValueI8<ValueType>,
    {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".p())),
                {
                    status.to_string(t.p(), status_to_string_mode::DEFAULT);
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
        fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c"}\n".p())));
        exit(1)
    }
}

pub type DomainBaseI32Array =
    DomainBase<AggregateOfImplI32ArbitraryImpl, array<i32, 4>, array<i32, 4>, VectorI32Array, VectorI32Array>;

impl<Derived: Copy, ValueType: Copy, CorpusType: Copy, T: Copy>
    DomainBase<Derived, ValueType, CorpusType, vector<CorpusType, allocator<CorpusType>>, T>
{
    #[inline]
    pub unsafe fn new_copy_domain_base(other: Ptr<Self>) -> Self
    where
        VectorConstructTransaction<CorpusType, allocator<CorpusType>, vector<CorpusType, allocator<CorpusType>>>:
            rt::Destroy,
        __policy_func<unsafe fn(*mut T, *const __policy_storage)>: NewCopy,
    {
        Self {
            seeds: vector::new_copy(other.seeds.p()),
            seed_provider: <function<*mut T>>::new_copy(other.seed_provider.p()),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy_2(&self)
    where
        __policy_func<unsafe fn(*mut T, *const __policy_storage)>: Destroy,
    {
        self.seed_provider.destroy();
        self.seeds.destroy();
    }

    #[inline]
    pub unsafe fn new_copy_domain_base_2(other: Ptr<Self>) -> Self
    where
        VectorConstructTransaction<CorpusType, allocator<CorpusType>, vector<CorpusType, allocator<CorpusType>>>:
            rt::Destroy,
        Ptr<CorpusType>: ConstructAtChunkSourceChunk<CorpusType, Ptr<CorpusType>, 0, 0, false>,
        __policy_func<unsafe fn(*mut T, *const __policy_storage)>: NewCopy,
    {
        Self {
            seeds: vector::<CorpusType, allocator<CorpusType>>::new_copy_vector_3(other.seeds.p()),
            seed_provider: <function<*mut T>>::new_copy(other.seed_provider.p()),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_2(
        &self,
        mut prng: BitGenRef,
    ) -> optional<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>
    where
        T: rt::Destroy,
        Self: WithSeedsValue<T, Derived>,
        __policy_func<unsafe fn(*mut T, *const __policy_storage)>: Assign,
        Derived: HasProbabilityToReturnSeed_2<ValueType, CorpusType>,
    {
        if !eq(self.seed_provider.p(), Ptr::null()) {
            {
                rt::object!(T, t = invoke_fn::<T>(self.seed_provider.p()));
                <Self as WithSeedsValue<T, Derived>>::with_seeds(self, t);
            }
            self.seed_provider.assign_ptrrtcvoid(Ptr::null());
        }
        if self.seeds.empty()
            || !bernoulli(prng.p(), <Derived as HasProbabilityToReturnSeed_2<ValueType, CorpusType>>::value())
        {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::from_value_4(*self.seeds.index_mut(uniform_bit_gen_ref_u32(prng.p(), 0, self.seeds.size())))
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_3(&self, mut prng: BitGenRef) -> optional_2<CorpusType>
    where
        T: rt::Destroy,
        Self: WithSeedsI8<T, Derived>,
        __policy_func<unsafe fn(*mut T, *const __policy_storage)>: Assign,
        Derived: HasProbabilityToReturnSeed_3<ValueType, CorpusType>,
        __optional_move_assign_base<CorpusType>: crate::lib::optional::New,
    {
        if !eq(self.seed_provider.p(), Ptr::null()) {
            {
                rt::object!(T, t = invoke_fn::<T>(self.seed_provider.p()));
                <Self as WithSeedsI8<T, Derived>>::with_seeds(self, t);
            }
            self.seed_provider.assign_ptrrtcvoid(Ptr::null());
        }
        if self.seeds.empty()
            || !bernoulli(prng.p(), <Derived as HasProbabilityToReturnSeed_3<ValueType, CorpusType>>::value())
        {
            return optional_2::<CorpusType>::from_nullopt_t(NULLOPT);
        }
        optional_2::from_value_2(*self.seeds.index_mut(uniform_bit_gen_ref_u32(prng.p(), 0, self.seeds.size())))
    }
}

pub type DomainBaseU8AggregateOfImpl =
    DomainBase<AggregateOfImplU8InRangeImplU8, array<u8, 16>, array<u8, 16>, VectorU8Array16, VectorU8Array16>;

pub type DomainBaseSimd128_2 = DomainBase<AggregateOfImplSimd128, array<Simd128, 2>, TupleCopyableAnyCopyableAny>;

pub type DomainBaseSimd128Simd128 =
    DomainBase<AggregateOfImplSimd128DomainSimd128, array<Simd128, 3>, tuple<CopyableAny, CopyableAny, CopyableAny>>;

pub type DomainBaseSimd128Simd128Domain = DomainBase<
    AggregateOfImplSimd128DomainSimd128Domain,
    array<Simd128, 4>,
    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
>;

pub type DomainBaseStringPair =
    DomainBase<AggregateOfImplStringValue, pair<string, Value>, TupleStringBasicStringCopyableAny>;

pub type DomainBaseI32TupleI32 = DomainBase<
    AggregateOfImplU8SequenceContainerOfImplBool,
    TupleI32I32U8Allocator,
    TupleI32I32U8Allocator,
    vector<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>,
    vector<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>,
>;

pub type DomainBaseI32TupleU8 = DomainBase<
    AggregateOfImplU8SequenceContainerOfImplI32,
    TupleI32I32U8,
    TupleI32I32U8,
    vector<TupleI32I32U8, allocator<TupleI32I32U8>>,
    vector<TupleI32I32U8, allocator<TupleI32I32U8>>,
>;

pub type DomainBaseI32Tuple = DomainBase<
    AggregateOfImplI32,
    tuple_1_2,
    tuple_1_2,
    vector<tuple_1_2, allocator<tuple_1_2>>,
    vector<tuple_1_2, allocator<tuple_1_2>>,
>;

pub type DomainBaseI32SetTuple =
    DomainBase<AggregateOfImplI32Set, TupleI32Set, TupleListList<list<i32, allocator<i32>>>>;

pub type DomainBaseStringTupleString = DomainBase<
    AggregateOfImplStringStringSequenceContainerOfImpl,
    TupleStringBasicStringString,
    TupleStringBasicStringString,
    vector<TupleStringBasicStringString, allocator<TupleStringBasicStringString>>,
    vector<TupleStringBasicStringString, allocator<TupleStringBasicStringString>>,
>;

pub type DomainBaseStringTupleU8 =
    DomainBase<AggregateOfImplU8Domain, TupleStringBasicStringFlagsU8, tuple<ASTNode, CopyableAny, CopyableAny>>;

pub type DomainBaseStringTupleU16 =
    DomainBase<AggregateOfImplU16, TupleStringBasicStringFlagsU16, tuple<ASTNode, CopyableAny, CopyableAny>>;

pub type DomainBaseStringTupleVoid = DomainBase<
    AggregateOfImplStringStringBasicString,
    TupleStringBasicStringI8,
    TupleStringBasicStringI8,
    vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>,
    vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>,
>;

pub type DomainBaseI32VectorTuple = DomainBase<
    AggregateOfImplI32Vector,
    TupleI32VectorI32,
    TupleI32VectorI32,
    vector<TupleI32VectorI32, allocator<TupleI32VectorI32>>,
    vector<TupleI32VectorI32, allocator<TupleI32VectorI32>>,
>;

pub type DomainBaseModuleTuple =
    DomainBase<AggregateOfImplModule, TupleModule, TupleList<list<CopyableAny, allocator<CopyableAny>>>>;

pub type DomainBaseWasmOpcodeFloat32 = DomainBase<
    AggregateOfImplFloat32,
    tuple<WasmOpcode, Float32, Float32>,
    tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
>;

pub type DomainBaseWasmOpcodeWasmOpcode = DomainBase<
    AggregateOfImplSimd128DomainFuzzBinopOp,
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
>;

pub type DomainBaseStmtSpecAggregateOfImpl = DomainBase<
    AggregateOfImplOpKind,
    StmtSpec,
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
>;

pub type DomainBaseThenExportSpec = DomainBase<
    AggregateOfImplU8ArbitraryImpl,
    ThenExportSpec,
    tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
>;

pub type DomainBaseFunctionTypeAggregateOfImpl = DomainBase<
    AggregateOfImplValType,
    FunctionType,
    TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
>;

pub type DomainBaseModule =
    DomainBase<AggregateOfImplRecursionGroup, Module, TupleList<list<VariantVariant, allocator<VariantVariant>>>>;

pub type DomainBaseStructType = DomainBase<
    AggregateOfImplFieldType,
    StructType,
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
>;

pub type DomainBaseBoolArbitraryImpl = DomainBase<ArbitraryImplBool, bool, bool, VectorBool, VectorBool>;

impl DomainBaseBoolArbitraryImpl {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.seeds.construct_copy(other.seeds.p());
        self.m().seed_provider = function::new_copy(other.seed_provider.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.seed_provider.destroy();
        self.seeds.destroy();
    }

    #[inline]
    pub unsafe fn get_random_value(&self, prng: BitGenRef) -> bool {
        self.derived().get_value(self.derived().get_random_corpus_value(prng))
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<bool, StatusOrData_2<bool>>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<ArbitraryImplBool>>,
    ) {
        {
            rt::object!(Status, mut status_value = ctx.status());
            if !status_value.ok() {
                ret.construct_from_status(status_value.p());
                return;
            }
        }
        ret.construct_from_value_3(self.derived().init(prng));
    }

    /// Stores `seeds` to be occasionally sampled from during value initialization.
    /// When called multiple times, appends to the previously added seeds.
    ///
    /// Note: Beware of the weird corner case when calling `.WithSeeds({0})`. This
    /// will result in an ambiguous call, since `{0}` can be interpreted as
    /// `std::function`. Use `.WithSeeds(std::vector{0})` instead.
    #[inline]
    pub unsafe fn with_seeds(&self, seeds: Ptr<VectorBool>) -> Ptr<ArbitraryImplBool> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        let begin = seeds.begin();
        let end = seeds.end();
        while !bit_reference::eq(begin, end) {
            {
                let seed = begin.deref();
                let corpus_value = self.derived().from_value(seed);
                if !corpus_value.has_value() {
                    rt::object!(
                        Status,
                        t = invalid_argument_error(
                            string_view::of(c"Seed could not be converted to the internal corpus value"),
                            SourceLocation::current(
                                rt::zeroed!(PrivateTag),
                                190,
                                c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                            )
                        )
                    );
                    Self::report_bad_seed_and_exit_5(seed.p(), t);
                }
                rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut()));
                if !valid.ok() {
                    Self::report_bad_seed_and_exit_5(seed.p(), valid.p());
                }
                self.seeds.push_back(corpus_value.deref_move());
            }
            begin.inc();
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed(&self, mut prng: BitGenRef) -> optional_2<bool> {
        if !eq(self.seed_provider.p(), Ptr::null()) {
            {
                rt::object!(VectorBool, t = invoke_fn::<VectorBool>(self.seed_provider.p()));
                self.with_seeds(t);
            }
            self.seed_provider.assign_ptrrtcvoid(Ptr::null());
        }
        if self.seeds.empty() || !bernoulli(prng.p(), PROBABILITY_TO_RETURN_SEED) {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        optional_2::<bool>::from_value_bool_vector(self.seeds.index_mut(uniform_bit_gen_ref_u32(
            prng.p(),
            0,
            self.seeds.size(),
        )))
    }
}

pub type DomainBaseI8ArbitraryImpl =
    DomainBase<ArbitraryImpl<i8>, i8, i8, vector<i8, allocator<i8>>, vector<i8, allocator<i8>>>;

pub type DomainBaseF64 =
    DomainBase<ArbitraryImplF64, f64, f64, vector<f64, allocator<f64>>, vector<f64, allocator<f64>>>;

pub type DomainBaseI32ArbitraryImpl =
    DomainBase<ArbitraryImpl<i32>, i32, i32, vector<i32, allocator<i32>>, vector<i32, allocator<i32>>>;

pub type DomainBaseU8ArbitraryImpl =
    DomainBase<ArbitraryImpl<u8>, u8, u8, vector<u8, allocator<u8>>, vector<u8, allocator<u8>>>;

pub type DomainBaseU32ArbitraryImpl =
    DomainBase<ArbitraryImpl<u32>, u32, u32, vector<u32, allocator<u32>>, vector<u32, allocator<u32>>>;

pub type DomainBaseU16ArbitraryImpl =
    DomainBase<ArbitraryImpl<u16>, u16, u16, vector<u16, allocator<u16>>, vector<u16, allocator<u16>>>;

pub type DomainBaseStringMap = DomainBase<
    AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>,
    MapValueString,
    list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
>;

pub type DomainBaseI32SetAssociativeContainerOfImpl = DomainBase<
    AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>,
    SetI32AllocatorI32,
    list<i32, allocator<i32>>,
>;

pub type DomainBaseFlag =
    DomainBase<BitFlagCombinationOfImpl, Flag, Flag, vector<i32, allocator<i32>>, vector<i32, allocator<i32>>>;

impl<Derived: Copy, CorpusType: Copy>
    DomainBase<Derived, Flag, CorpusType, vector<CorpusType, allocator<CorpusType>>, vector<i32, allocator<i32>>>
{
    #[inline]
    pub unsafe fn new_copy_domain_base_3(other: Ptr<Self>) -> Self
    where
        VectorConstructTransaction<CorpusType, allocator<CorpusType>, vector<CorpusType, allocator<CorpusType>>>:
            rt::Destroy,
    {
        Self {
            seeds: vector::new_copy(other.seeds.p()),
            seed_provider: <function<*mut vector<i32, allocator<i32>>>>::new_copy_fn(other.seed_provider.p()),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_move_domain_base_move(other: Ptr<Self>) -> Self {
        Self {
            seeds: vector::new_move(other.seeds.p()),
            seed_provider: <function<*mut vector<i32, allocator<i32>>>>::new_move_fn(other.seed_provider.p()),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy_3(&self) {
        self.seed_provider.destroy_fn();
        self.seeds.destroy();
    }

    #[inline]
    pub unsafe fn report_bad_seed_and_exit_flag(seed: Ptr<Flag>, status: Ptr<Status>) {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".p())),
                {
                    status.to_string(t.p(), status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        autodetect_type_printer().print_user_value_flag(
            *seed,
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c"}\n".p())));
        exit(1)
    }
}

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

impl DomainBase<ElementOfImplGenericKind, GenericKind, ElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn new_move_generic_kind(other: Ptr<Self>) -> Self {
        Self {
            seeds: vector::new_move(other.seeds.p()),
            seed_provider: <function<*mut vector<u32, allocator<u32>>>>::new_move_fn(other.seed_provider.p()),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_copy_generic_kind(other: Ptr<Self>) -> Self {
        Self {
            seeds: vector::new_copy(other.seeds.p()),
            seed_provider: <function<*mut vector<u32, allocator<u32>>>>::new_copy_fn(other.seed_provider.p()),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy_generic_kind(&self) {
        self.seed_provider.destroy_fn();
        self.seeds.destroy();
    }

    #[inline]
    pub unsafe fn new_generic_kind() -> Self {
        let this = Self {
            seeds: vector::new(),
            seed_provider: <function<*mut vector<u32, allocator<u32>>>>::new_fn(),
            _of: PhantomData,
        };
        // Check that the interface of `Derived` matches the requirements for a
        // domain implementation. We check these inside the constructor of
        // `DomainBase`, where `Derived` is already fully defined. If we try to
        // check them at class scope we would see an incomplete `Derived` class and
        // the checks would not work.
        // Check that `Derived` type-checks against the type-erased `Domain<T>`
        // interface by forcing the `DomainModel` template specialization.
        let domain: Ptr<ElementOfImplGenericKind> = Ptr::null();
        if !domain.is_null() {
            Ptr::to(&mut rt::scoped(DomainModelGenericKindElementOfImpl::new(domain)).0);
        }
        this
    }

    #[inline]
    pub unsafe fn get_random_value_generic_kind_element_of_impl(&self, prng: BitGenRef) -> GenericKind {
        self.derived().get_value(self.derived().get_random_corpus_value(prng))
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<usize>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContextGenericKind>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        ret.construct_from_value_3(self.derived().init(prng));
    }

    #[inline]
    pub unsafe fn with_seeds(&self, seeds: Ptr<vector<u32, allocator<u32>>>) -> Ptr<ElementOfImplGenericKind> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value(*seed);
            if !corpus_value.has_value() {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit_generic_kind(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(*corpus_value.deref_mut()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit_generic_kind(seed, valid.p());
            }
            self.seeds.push_back_move(*corpus_value.deref_move());
        }
        self.derived()
    }

    /// Default implementation of GetRandomCorpusValue() without guarantees on the
    /// distribution of the returned values. If possible, the derived domain should
    /// override this with a better implementation.
    #[inline]
    pub unsafe fn get_random_corpus_value(&self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut corpus_val = self.derived().init(prng);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                corpus_val.p(),
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        corpus_val
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_generic_kind(&self, mut prng: BitGenRef) -> optional_2<usize> {
        if !eq(self.seed_provider.p(), Ptr::null()) {
            {
                rt::object!(vector<u32, allocator<u32>>, t = invoke_fn::<vector<u32, allocator<u32>>>(self.seed_provider.p()));
                self.with_seeds(t);
            }
            self.seed_provider.assign_ptrrtcvoid_fn(Ptr::null());
        }
        if self.seeds.empty() || !bernoulli(prng.p(), PROBABILITY_TO_RETURN_SEED) {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        optional_2::from_value_2(*self.seeds.index_mut(uniform_bit_gen_ref_u32(prng.p(), 0, self.seeds.size())))
    }

    #[inline]
    pub unsafe fn report_bad_seed_and_exit_generic_kind(seed: Ptr<GenericKind>, status: Ptr<Status>) {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".p())),
                {
                    status.to_string(t.p(), status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        autodetect_type_printer().print_user_value_generic_kind(
            *seed,
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c"}\n".p())));
        exit(1)
    }
}

impl DomainBase<ElementOfImplWasmOpcode, WasmOpcode, ElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn new_move_wasm_opcode(other: Ptr<Self>) -> Self {
        Self {
            seeds: vector::new_move(other.seeds.p()),
            seed_provider: <function<*mut vector<u32, allocator<u32>>>>::new_move_fn_2(other.seed_provider.p()),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_copy_wasm_opcode(other: Ptr<Self>) -> Self {
        Self {
            seeds: vector::new_copy(other.seeds.p()),
            seed_provider: <function<*mut vector<u32, allocator<u32>>>>::new_copy_fn_2(other.seed_provider.p()),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy_wasm_opcode(&self) {
        self.seed_provider.destroy_fn_2();
        self.seeds.destroy();
    }

    #[inline]
    pub unsafe fn new_wasm_opcode() -> Self {
        let this = Self {
            seeds: vector::new(),
            seed_provider: <function<*mut vector<u32, allocator<u32>>>>::new_fn_2(),
            _of: PhantomData,
        };
        // Check that the interface of `Derived` matches the requirements for a
        // domain implementation. We check these inside the constructor of
        // `DomainBase`, where `Derived` is already fully defined. If we try to
        // check them at class scope we would see an incomplete `Derived` class and
        // the checks would not work.
        // Check that `Derived` type-checks against the type-erased `Domain<T>`
        // interface by forcing the `DomainModel` template specialization.
        let domain: Ptr<ElementOfImplWasmOpcode> = Ptr::null();
        if !domain.is_null() {
            Ptr::to(&mut rt::scoped(DomainModelWasmOpcodeElementOfImpl::new(domain)).0);
        }
        this
    }

    #[inline]
    pub unsafe fn get_random_value_wasm_opcode_element_of_impl(&self, prng: BitGenRef) -> WasmOpcode {
        self.derived().get_value(self.derived().get_random_corpus_value(prng))
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<usize>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContextWasmOpcode>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        ret.construct_from_value_3(self.derived().init(prng));
    }

    #[inline]
    pub unsafe fn with_seeds(&self, seeds: Ptr<vector<u32, allocator<u32>>>) -> Ptr<ElementOfImplWasmOpcode> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value(*seed);
            if !corpus_value.has_value() {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit_wasm_opcode(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(*corpus_value.deref_mut()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit_wasm_opcode(seed, valid.p());
            }
            self.seeds.push_back_move(*corpus_value.deref_move());
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(&self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut corpus_val = self.derived().init(prng);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                corpus_val.p(),
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        corpus_val
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_wasm_opcode_element_of_impl(&self, mut prng: BitGenRef) -> optional_2<usize> {
        if !eq(self.seed_provider.p(), Ptr::null()) {
            {
                rt::object!(vector<u32, allocator<u32>>, t = invoke_fn::<vector<u32, allocator<u32>>>(self.seed_provider.p()));
                self.with_seeds(t);
            }
            self.seed_provider.assign_ptrrtcvoid_fn_2(Ptr::null());
        }
        if self.seeds.empty() || !bernoulli(prng.p(), PROBABILITY_TO_RETURN_SEED) {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        optional_2::from_value_2(*self.seeds.index_mut(uniform_bit_gen_ref_u32(prng.p(), 0, self.seeds.size())))
    }

    #[inline]
    pub unsafe fn report_bad_seed_and_exit_wasm_opcode(seed: Ptr<WasmOpcode>, status: Ptr<Status>) {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".p())),
                {
                    status.to_string(t.p(), status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        autodetect_type_printer().print_user_value_wasm_opcode(
            *seed,
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c"}\n".p())));
        exit(1)
    }
}

pub type DomainBaseFuzzBinopOpFilterImpl = DomainBase<
    FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
    vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
    CopyableAny,
>;

pub type DomainBaseI8InRangeImpl =
    DomainBase<InRangeImpl<i8>, i8, i8, vector<i8, allocator<i8>>, vector<i8, allocator<i8>>>;

pub type DomainBaseI32InRangeImpl =
    DomainBase<InRangeImpl<i32>, i32, i32, vector<i32, allocator<i32>>, vector<i32, allocator<i32>>>;

pub type DomainBaseU8InRangeImpl =
    DomainBase<InRangeImpl<u8>, u8, u8, vector<u8, allocator<u8>>, vector<u8, allocator<u8>>>;

pub type DomainBaseU32InRangeImpl =
    DomainBase<InRangeImpl<u32>, u32, u32, vector<u32, allocator<u32>>, vector<u32, allocator<u32>>>;

pub type DomainBaseInRegexpImpl = DomainBase<InRegexpImpl, string, vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>;

pub type DomainBaseArbitraryBytesClosureTuple =
    DomainBase<MapImplI8, u8, TupleI8, vector<TupleI8, allocator<TupleI8>>, vector<u8, allocator<u8>>>;

pub type DomainBaseArbitraryBytesClosureVariant = DomainBase<
    MapImplI8InRangeImpl,
    u8,
    TupleI8Variant,
    vector<TupleI8Variant, allocator<TupleI8Variant>>,
    vector<u8, allocator<u8>>,
>;

pub type DomainBaseArbitraryBinopStructureClosure =
    DomainBase<MapImplI32, bool, tuple_1_2, vector<tuple_1_2, allocator<tuple_1_2>>, VectorBool>;

pub type DomainBaseExtMulPairwiseTreeClosure =
    DomainBase<MapImplWasmOpcode, FuzzExtMulPairwiseTree, tuple_13<ElementOfImplCorpusType, u8, bool>>;

pub type DomainBaseConstructorOfClosure = DomainBase<MapImplI32InRangeImpl, FuzzBinopOp, tuple<i32, i32, tuple_1_2>>;

pub type DomainBaseFnString = DomainBase<
    MapImplStringMap,
    Value,
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
>;

pub type DomainBaseFnCopyableAny =
    DomainBase<MapImplValueVector, Value, TupleList<list<CopyableAny, allocator<CopyableAny>>>>;

pub type DomainBaseValueDomain = DomainBase<
    OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>,
    Value,
    variant<TraitsString, CopyConstructorStringTuple>,
>;

pub type DomainBaseFlagOneOfImpl = DomainBase<OneOfImplFlag, Flag, variant_3<__traits_2<Flag, Flag>, UnionFlag>>;

pub type DomainBaseI32ElementOfImpl =
    DomainBase<OneOfImplI32, i32, variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>;

pub type DomainBaseU8OneOfImpl = DomainBase<OneOfImplU8, vector<u8, allocator<u8>>, VariantI8TupleU8>;

pub type DomainBaseU16OneOfImpl = DomainBase<OneOfImplU16, vector<u16, allocator<u16>>, VariantI8TupleU16>;

pub type DomainBaseU32ElementOfImpl =
    DomainBase<OneOfImplU32, u32, variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>;

pub type DomainBaseFuzzExtMulPairwiseTree = DomainBase<
    OneOfImplExtMulPairwiseTreeClosure,
    FuzzExtMulPairwiseTree,
    variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
>;

pub type DomainBaseI8OneOfImpl =
    DomainBase<OneOfImplI8, i8, variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

pub type DomainBaseConstructorOfClosureOneOfImpl =
    DomainBase<OneOfImplConstructorOfClosure, ValType, variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>;

pub type DomainBaseArbitrarySimdClosure =
    DomainBase<ReversibleMapImplArbitrarySimdClosure, Simd128, TupleArray<array<i32, 4>>>;

pub type DomainBaseStringSequenceContainerOfImplArbitraryImpl = DomainBase<
    SequenceContainerOfImplI8ArbitraryImpl,
    string,
    string,
    vector<string, allocator<string>>,
    vector<string, allocator<string>>,
>;

pub type DomainBaseStringSequenceContainerOfImplInRangeImpl = DomainBase<
    SequenceContainerOfImplI8InRangeImpl,
    string,
    string,
    vector<string, allocator<string>>,
    vector<string, allocator<string>>,
>;

pub type DomainBaseValueVector = DomainBase<
    SequenceContainerOfImplValue,
    vector<Value, allocator<Value>>,
    list<CopyableAny, allocator<CopyableAny>>,
>;

pub type DomainBaseI32VectorSequenceContainerOfImpl = DomainBase<
    SequenceContainerOfImplI32,
    vector<i32, allocator<i32>>,
    vector<i32, allocator<i32>>,
    VectorI32Vector,
    VectorI32Vector,
>;

pub type DomainBaseU8SequenceContainerOfImplU8 = DomainBase<
    SequenceContainerOfImplU8,
    vector<u8, allocator<u8>>,
    vector<u8, allocator<u8>>,
    VectorU8Vector,
    VectorU8Vector,
>;

pub type DomainBaseU8SequenceContainerOfImplI8Tuple = DomainBase<
    SequenceContainerOfImplArbitraryBytesClosureU8,
    vector<u8, allocator<u8>>,
    list<TupleI8, allocator<TupleI8>>,
>;

pub type DomainBaseU8SequenceContainerOfImplI8Variant = DomainBase<
    SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl,
    vector<u8, allocator<u8>>,
    list<TupleI8Variant, allocator<TupleI8Variant>>,
>;

pub type DomainBaseU16SequenceContainerOfImplU16 = DomainBase<
    SequenceContainerOfImplU16,
    vector<u16, allocator<u16>>,
    vector<u16, allocator<u16>>,
    VectorU16Vector,
    VectorU16Vector,
>;

pub type DomainBaseU16SequenceContainerOfImplI8Tuple = DomainBase<
    SequenceContainerOfImplArbitraryBytesClosureU16,
    vector<u16, allocator<u16>>,
    list<TupleI8, allocator<TupleI8>>,
>;

pub type DomainBaseU16SequenceContainerOfImplI8Variant = DomainBase<
    SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl,
    vector<u16, allocator<u16>>,
    list<TupleI8Variant, allocator<TupleI8Variant>>,
>;

pub type DomainBaseDriverActionSpec = DomainBase<
    SequenceContainerOfImplDriverActionSpec,
    vector<DriverActionSpec, allocator<DriverActionSpec>>,
    list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
>;

pub type DomainBaseEdgeSpec = DomainBase<
    SequenceContainerOfImplEdgeSpec,
    vector<EdgeSpec, allocator<EdgeSpec>>,
    list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
>;

pub type DomainBaseSourceModuleSpec = DomainBase<
    SequenceContainerOfImplSourceModuleSpec,
    vector<SourceModuleSpec, allocator<SourceModuleSpec>>,
    list<TupleU8ListU8, allocator<TupleU8ListU8>>,
>;

pub type DomainBaseStmtSpecVector =
    DomainBase<SequenceContainerOfImplStmtSpec, vector<StmtSpec, allocator<StmtSpec>>, ListElementOfImplCorpusType>;

pub type DomainBaseSyntheticModuleKind = DomainBase<
    SequenceContainerOfImplSyntheticModuleKind,
    vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
    list<ElementOfImplCorpusType, allocator<usize>>,
>;

impl DomainBaseSyntheticModuleKind {
    #[inline]
    pub unsafe fn destroy_synthetic_module_kind(&self) {
        self.seed_provider.destroy();
        self.seeds.destroy_element_of_impl_corpus_type();
    }

    #[inline]
    pub unsafe fn with_seeds_synthetic_module_kind(
        &self,
        seeds: Ptr<VectorSyntheticModuleKind>,
    ) -> Ptr<SequenceContainerOfImplSyntheticModuleKind> {
        self.seeds.reserve_element_of_impl_corpus_type(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            rt::object!(OptionalElementOfImplCorpusTypeList, mut corpus_value => ContainerOfImplBaseSyntheticModuleKind::from_value(&*self.derived(), corpus_value.p(), seed));
            if !OptionalStorageBaseElementOfImplCorpusTypeList::has_value(&corpus_value.base) {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit_2(seed, t);
            }
            rt::object!(Status, mut valid => ContainerOfImplBaseSyntheticModuleKind::validate_corpus_value(&*self.derived(), valid.p(), corpus_value.deref_mut()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit_2(seed, valid.p());
            }
            self.seeds.push_back_element_of_impl_corpus_type(corpus_value.deref_move());
        }
        self.derived()
    }
}

pub type DomainBaseFuzzBinopOpSequenceContainerOfImpl = DomainBase<
    SequenceContainerOfImplFuzzBinopOp,
    vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
    list<CopyableAny, allocator<CopyableAny>>,
>;

pub type DomainBaseFieldType = DomainBase<
    SequenceContainerOfImplFieldType,
    vector<FieldType, allocator<FieldType>>,
    list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
>;

pub type DomainBaseModuleSequenceContainerOfImpl = DomainBase<
    SequenceContainerOfImplModule,
    vector<Module, allocator<Module>>,
    list<CopyableAny, allocator<CopyableAny>>,
>;

pub type DomainBaseRecursionGroup = DomainBase<
    SequenceContainerOfImplRecursionGroup,
    vector<RecursionGroup, allocator<RecursionGroup>>,
    list<VariantVariant, allocator<VariantVariant>>,
>;

pub type DomainBaseSubType = DomainBase<
    SequenceContainerOfImplConstructorOfClosureSubType,
    vector<SubType, allocator<SubType>>,
    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
>;

pub type DomainBaseValType = DomainBase<
    SequenceContainerOfImplConstructorOfClosureValType,
    vector<ValType, allocator<ValType>>,
    list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
>;

pub type DomainBaseGenericKind = DomainBase<
    VariantOfImplGenericKind,
    variant_3<__traits_2<GenericKind, u32>, UnionGenericKind>,
    variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

pub type DomainBaseFunctionTypeVariant =
    DomainBase<VariantOfImplFunctionType, variant_2<8, CopyAssignmentArrayType>, VariantElementOfImplCorpusType>;

pub type DomainBaseNumType =
    DomainBase<VariantOfImplNumType, VariantNumType, variant_2<8, CopyAssignmentElementOfImplCorpusType>>;

impl DomainBaseI32SetAssociativeContainerOfImpl {
    pub const HAS_CUSTOM_CORPUS_TYPE: bool = true;
}

pub const HAS_CUSTOM_CORPUS_TYPE: bool = false;

impl DomainBaseFlag {
    #[inline]
    pub unsafe fn new_flag() -> Self {
        let this = Self {
            seeds: vector::new(),
            seed_provider: <function<*mut vector<i32, allocator<i32>>>>::new_fn(),
            _of: PhantomData,
        };
        // Check that the interface of `Derived` matches the requirements for a
        // domain implementation. We check these inside the constructor of
        // `DomainBase`, where `Derived` is already fully defined. If we try to
        // check them at class scope we would see an incomplete `Derived` class and
        // the checks would not work.
        // Check that `Derived` type-checks against the type-erased `Domain<T>`
        // interface by forcing the `DomainModel` template specialization.
        let domain: Ptr<BitFlagCombinationOfImpl> = Ptr::null();
        if !domain.is_null() {
            Ptr::to(&mut rt::scoped(DomainModel::<BitFlagCombinationOfImpl, Flag>::from_copy(domain)).0);
        }
        this
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<i32>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<BitFlagCombinationOfImpl>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        ret.construct_from_value_3(self.derived().init(prng));
    }

    #[inline]
    pub unsafe fn parse_corpus_flag(&self, obj: Ptr<IRObject>) -> optional_2<i32> { obj.to_corpus_flag() }

    #[inline]
    pub unsafe fn with_seeds(&self, seeds: Ptr<vector<i32, allocator<i32>>>) -> Ptr<BitFlagCombinationOfImpl> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value(*seed);
            if !corpus_value.has_value() {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit_flag(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(*corpus_value.deref_mut()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit_flag(seed, valid.p());
            }
            self.seeds.push_back_move(*corpus_value.deref_move());
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(&self, mut prng: BitGenRef) -> Flag {
        let mut corpus_val = self.derived().init(prng);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                corpus_val.p(),
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        corpus_val
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_flag(&self, mut prng: BitGenRef) -> optional_2<i32> {
        if !eq(self.seed_provider.p(), Ptr::null()) {
            {
                rt::object!(vector<i32, allocator<i32>>, t = invoke_fn::<vector<i32, allocator<i32>>>(self.seed_provider.p()));
                self.with_seeds(t);
            }
            self.seed_provider.assign_ptrrtcvoid_fn(Ptr::null());
        }
        if self.seeds.empty() || !bernoulli(prng.p(), PROBABILITY_TO_RETURN_SEED) {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        optional_2::from_value_2(*self.seeds.index_mut(uniform_bit_gen_ref_u32(prng.p(), 0, self.seeds.size())))
    }
}

impl DomainBaseFlagOneOfImpl {
    #[inline]
    pub unsafe fn new_flag_one_of_impl() -> Self {
        let this = Self {
            seeds: VectorFlagVariant::new(),
            seed_provider: <function<*mut vector<i32, allocator<i32>>>>::new_fn(),
            _of: PhantomData,
        };
        // Check that the interface of `Derived` matches the requirements for a
        // domain implementation. We check these inside the constructor of
        // `DomainBase`, where `Derived` is already fully defined. If we try to
        // check them at class scope we would see an incomplete `Derived` class and
        // the checks would not work.
        // Check that `Derived` type-checks against the type-erased `Domain<T>`
        // interface by forcing the `DomainModel` template specialization.
        let domain: Ptr<OneOfImplFlag> = Ptr::null();
        if !domain.is_null() {
            rt::object!(t = DomainModel::<OneOfImplFlag, Flag>::construct_from_copy(domain));
        }
        this
    }

    #[inline]
    pub unsafe fn get_random_value_flag(&self, prng: BitGenRef) -> Flag {
        self.derived().get_value(Ptr::to(&mut self.derived().get_random_corpus_value(prng)))
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOrFlag>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<OneOfImplFlag>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        ret.construct_from_value_3(self.derived().init(prng));
    }

    #[inline]
    pub unsafe fn with_seeds(&self, seeds: Ptr<vector<i32, allocator<i32>>>) -> Ptr<OneOfImplFlag> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value(seed);
            if !corpus_value.base.base.base.base.base.has_value() {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit_flag(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut_2()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit_flag(seed, valid.p());
            }
            self.seeds.push_back_move(*corpus_value.deref_move_2());
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(&self, mut prng: BitGenRef) -> variant_3<__traits_2<Flag, Flag>, UnionFlag> {
        let mut corpus_val = self.derived().init(prng);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                corpus_val.p(),
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        corpus_val
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_flag_one_of_impl(&self, mut prng: BitGenRef) -> OptionalFlag {
        if !eq(self.seed_provider.p(), Ptr::null()) {
            {
                rt::object!(vector<i32, allocator<i32>>, t = invoke_fn::<vector<i32, allocator<i32>>>(self.seed_provider.p()));
                self.with_seeds(t);
            }
            self.seed_provider.assign_ptrrtcvoid_fn(Ptr::null());
        }
        if self.seeds.empty() || !bernoulli(prng.p(), PROBABILITY_TO_RETURN_SEED) {
            return OptionalFlag::from_nullopt_t(NULLOPT);
        }
        OptionalFlag::from_value_2(*self.seeds.index_mut(uniform_bit_gen_ref_u32(prng.p(), 0, self.seeds.size())))
    }
}

impl DomainBase<IndirectDomain, Value, CopyableAny> {
    #[inline]
    pub unsafe fn get_random_value_value_indirect_domain(&self, ret: Ptr<Value>, prng: BitGenRef) {
        rt::temp!(t, CopyableAny);
        self.derived().get_value(ret, {
            self.derived().get_random_corpus_value(t.p(), prng);
            t.live()
        });
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(&self, ret: Ptr<CopyableAny>, mut prng: BitGenRef) {
        self.derived().init(ret, prng);
        let _corpus_val = rt::guard(ret);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                ret,
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        core::mem::forget(_corpus_val);
    }
}

impl DomainBase<OwningDomain, Value, CopyableAny> {
    #[inline]
    pub unsafe fn get_random_value_value_owning_domain(&self, ret: Ptr<Value>, prng: BitGenRef) {
        rt::temp!(t, CopyableAny);
        self.derived().get_value(ret, {
            self.derived().get_random_corpus_value(t.p(), prng);
            t.live()
        });
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(&self, ret: Ptr<CopyableAny>, mut prng: BitGenRef) {
        self.derived().init(ret, prng);
        let _corpus_val = rt::guard(ret);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                ret,
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        core::mem::forget(_corpus_val);
    }
}

impl DomainBaseI32Array {
    #[inline]
    pub unsafe fn get_random_value_i32_array(&self, prng: BitGenRef) -> array<i32, 4> {
        self.derived().get_value_i32_array(Self::get_random_corpus_value_bit_gen_ref::<i32>(&*self.derived(), prng))
    }

    #[inline]
    pub unsafe fn with_seeds(&self, seeds: Ptr<VectorI32Array>) -> Ptr<AggregateOfImplI32ArbitraryImpl> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value_i32_array(*seed);
            if !OptionalStorageBaseI32Array::has_value_2(&corpus_value.base) {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back_move(*corpus_value.deref_move());
        }
        self.derived()
    }
}

impl DomainBaseU8AggregateOfImpl {
    #[inline]
    pub unsafe fn get_random_value_u8(&self, prng: BitGenRef) -> array<u8, 16> {
        self.derived().get_value(self.derived().get_random_corpus_value(prng))
    }

    #[inline]
    pub unsafe fn with_seeds(&self, seeds: Ptr<VectorU8Array16>) -> Ptr<AggregateOfImplU8InRangeImplU8> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value(*seed);
            if !OptionalStorageBaseU8Array::has_value_2(&corpus_value.base) {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back_move(*corpus_value.deref_move());
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(&self, mut prng: BitGenRef) -> array<u8, 16> {
        let mut corpus_val = self.derived().init(prng);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                corpus_val.p(),
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        corpus_val
    }
}

impl<ValueType: Copy, T: Copy, U: Copy, CorpusType: Copy, V: Copy>
    DomainBase<
        AggregateOfImpl<ValueType, { RequireCustomCorpusType::No as i32 }, T, Domain<U>, CorpusType, V>,
        ValueType,
        CorpusType,
    >
{
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref_3<W: Copy>(&self, prng: BitGenRef) -> ValueType
    where
        CorpusType: rt::Destroy + NewWithZone<Ptr<CorpusType>, false, (), (), (), false>,
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        optional<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>: rt::Destroy,
        __split_buffer<CorpusType>: rt::Destroy,
        AggregateOfImplGetValueClosure<
            AggregateOfImpl<ValueType, { RequireCustomCorpusType::No as i32 }, T, Domain<U>, CorpusType, V>,
            CorpusType,
        >: CallWithUsize_2<ValueType>,
        Ptr<CorpusType>: ConstructAtChunkSourceChunk<Ptr<CorpusType>, CorpusType, 0, 0, false>
            + DestroyAt<()>
            + BindAggregate<tuple_2<Ptr<W>, Ptr<CopyableAny>>>,
        AggregateOfImpl<ValueType, { RequireCustomCorpusType::No as i32 }, T, Domain<U>, CorpusType, V>:
            container_of_impl::ValidateCorpusValueCopyableAny<CorpusType>
                + HasProbabilityToReturnSeed_4<ValueType, CorpusType>,
        AggregateOfImplFromValueClosure<
            ValueType,
            AggregateOfImpl<ValueType, { RequireCustomCorpusType::No as i32 }, T, Domain<U>, CorpusType, V>,
        >: CallWithUsize_4<CorpusType, (), ()>,
        AutodetectAggregatePrinter: PrintUserValue<ValueType>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
        AggregateOfImplInitClosure_2<ValueType, { RequireCustomCorpusType::No as i32 }, T, Domain<U>>:
            CallWith2Inner<CorpusType, T, Domain<U>>,
        Ptr<V>: Get<T, 0, T, Domain<U>> + Get<Domain<U>, 1, T, Domain<U>>,
        SwitchClosure<
            2,
            AggregateOfImplMutateClosure<
                AggregateOfImpl<ValueType, { RequireCustomCorpusType::No as i32 }, T, Domain<U>, CorpusType, V>,
                tuple_2<Ptr<W>, Ptr<CopyableAny>>,
            >,
        >: CallWithUsize<
            unsafe fn(
                *mut AggregateOfImplMutateClosure<
                    AggregateOfImpl<ValueType, { RequireCustomCorpusType::No as i32 }, T, Domain<U>, CorpusType, V>,
                    tuple_2<Ptr<W>, Ptr<CopyableAny>>,
                >,
            ),
        >,
    {
        rt::temp!(t, CorpusType);
        self.derived().get_value_2({
            self.derived().get_random_corpus_value::<W, CopyableAny>(t.p(), prng);
            t.live()
        })
    }
}

impl<ValueType: Copy, T: Copy, U: Copy, V: Copy>
    DomainBase<
        AggregateOfImpl3<
            ValueType,
            { RequireCustomCorpusType::No as i32 },
            T,
            Domain<U>,
            Domain<U>,
            V,
            CopyableAny,
            CopyableAny,
        >,
        ValueType,
        tuple<V, CopyableAny, CopyableAny>,
    >
{
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref_2(&self, prng: BitGenRef) -> ValueType
    where
        tuple<V, CopyableAny, CopyableAny>: rt::Destroy,
        AggregateOfImplGetValueClosure<
            AggregateOfImpl3<
                ValueType,
                { RequireCustomCorpusType::No as i32 },
                T,
                Domain<U>,
                Domain<U>,
                V,
                CopyableAny,
                CopyableAny,
            >,
            tuple<V, CopyableAny, CopyableAny>,
        >: CallWith2Values_6<ValueType>,
        AggregateOfImpl3<
            ValueType,
            { RequireCustomCorpusType::No as i32 },
            T,
            Domain<U>,
            Domain<U>,
            V,
            CopyableAny,
            CopyableAny,
        >: Init_3<V, CopyableAny, CopyableAny>,
        SwitchClosure<
            3,
            AggregateOfImplMutateClosure<
                AggregateOfImpl3<
                    ValueType,
                    { RequireCustomCorpusType::No as i32 },
                    T,
                    Domain<U>,
                    Domain<U>,
                    V,
                    CopyableAny,
                    CopyableAny,
                >,
                tuple<Ptr<V>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
            >,
        >: CallWith2Values<
            unsafe fn(
                *mut AggregateOfImplMutateClosure<
                    AggregateOfImpl3<
                        ValueType,
                        { RequireCustomCorpusType::No as i32 },
                        T,
                        Domain<U>,
                        Domain<U>,
                        V,
                        CopyableAny,
                        CopyableAny,
                    >,
                    tuple<Ptr<V>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
                >,
            ),
        >,
    {
        rt::temp!(t, tuple<V, CopyableAny, CopyableAny>);
        self.derived().get_value({
            self.derived().get_random_corpus_value(t.p(), prng);
            t.live()
        })
    }

    #[inline]
    pub unsafe fn with_seeds_vector(
        &self,
        seeds: Ptr<vector<ValueType, allocator<ValueType>>>,
    ) -> Ptr<
        AggregateOfImpl3<
            ValueType,
            { RequireCustomCorpusType::No as i32 },
            T,
            Domain<U>,
            Domain<U>,
            V,
            CopyableAny,
            CopyableAny,
        >,
    >
    where
        __split_buffer<tuple<V, CopyableAny, CopyableAny>>: rt::Destroy,
        optional<
            tuple<V, CopyableAny, CopyableAny>,
            __optional_move_base<
                tuple<V, CopyableAny, CopyableAny>,
                __optional_destruct_base<tuple<V, CopyableAny, CopyableAny>>,
            >,
        >: rt::Destroy,
        Ptr<tuple<V, CopyableAny, CopyableAny>>: ConstructAtChunkSourceChunk<
                Ptr<tuple<V, CopyableAny, CopyableAny>>,
                tuple<V, CopyableAny, CopyableAny>,
                0,
                0,
                false,
            >,
        __tuple_impl_3<V, CopyableAny, CopyableAny>: Destroy_2,
        AggregateOfImplFromValueClosure<
            ValueType,
            AggregateOfImpl3<
                ValueType,
                { RequireCustomCorpusType::No as i32 },
                T,
                Domain<U>,
                Domain<U>,
                V,
                CopyableAny,
                CopyableAny,
            >,
        >: CallWith2Values_4<V, CopyableAny, CopyableAny>,
        AggregateOfImplValidateCorpusValueClosure<
            AggregateOfImpl3<
                ValueType,
                { RequireCustomCorpusType::No as i32 },
                T,
                Domain<U>,
                Domain<U>,
                V,
                CopyableAny,
                CopyableAny,
            >,
            tuple<V, CopyableAny, CopyableAny>,
        >: CallWith2Values_2,
        AutodetectAggregatePrinter: PrintUserValue<ValueType>,
    {
        self.seeds.reserve_2(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            rt::object!(optional<tuple<V, CopyableAny, CopyableAny>, __optional_move_base<tuple<V, CopyableAny, CopyableAny>, __optional_destruct_base<tuple<V, CopyableAny, CopyableAny>>>>, mut corpus_value = self.derived().from_value(seed));
            if !corpus_value.base.has_value() {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back_move_2(corpus_value.deref_move());
        }
        self.derived()
    }
}

impl<ValueType: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    DomainBase<
        AggregateOfImpl4<ValueType, { RequireCustomCorpusType::No as i32 }, T, U, V, W, tuple_4<X, Y, Z, T2>>,
        ValueType,
        tuple_4<X, Y, Z, T2>,
    >
{
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref<const N: usize, const M: usize>(&self, prng: BitGenRef) -> ValueType
    where
        tuple_4<X, Y, Z, T2>: rt::Destroy,
        AggregateOfImplGetValueClosure<
            AggregateOfImpl4<ValueType, { RequireCustomCorpusType::No as i32 }, T, U, V, W, tuple_4<X, Y, Z, T2>>,
            tuple_4<X, Y, Z, T2>,
        >: CallWith3Values_6<ValueType>,
        AggregateOfImpl4<ValueType, { RequireCustomCorpusType::No as i32 }, T, U, V, W, tuple_4<X, Y, Z, T2>>:
            Init_6<X, Y, Z, T2, N, M>,
        SwitchClosure<
            4,
            AggregateOfImplMutateClosure<
                AggregateOfImpl4<ValueType, { RequireCustomCorpusType::No as i32 }, T, U, V, W, tuple_4<X, Y, Z, T2>>,
                tuple_4<Ptr<X>, Ptr<Y>, Ptr<Z>, Ptr<T2>>,
            >,
        >: CallWith3Values<
            unsafe fn(
                *mut AggregateOfImplMutateClosure<
                    AggregateOfImpl4<
                        ValueType,
                        { RequireCustomCorpusType::No as i32 },
                        T,
                        U,
                        V,
                        W,
                        tuple_4<X, Y, Z, T2>,
                    >,
                    tuple_4<Ptr<X>, Ptr<Y>, Ptr<Z>, Ptr<T2>>,
                >,
            ),
        >,
    {
        rt::temp!(t, tuple_4<X, Y, Z, T2>);
        self.derived().get_value({
            self.derived().get_random_corpus_value::<N, M>(t.p(), prng);
            t.live()
        })
    }

    #[inline]
    pub unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<ValueType, allocator<ValueType>>>,
    ) -> Ptr<AggregateOfImpl4<ValueType, { RequireCustomCorpusType::No as i32 }, T, U, V, W, tuple_4<X, Y, Z, T2>>>
    where
        __split_buffer<tuple_4<X, Y, Z, T2>>: rt::Destroy,
        optional<
            tuple_4<X, Y, Z, T2>,
            __optional_move_base<tuple_4<X, Y, Z, T2>, __optional_destruct_base<tuple_4<X, Y, Z, T2>>>,
        >: rt::Destroy,
        Ptr<tuple_4<X, Y, Z, T2>>:
            ConstructAtChunkSourceChunk<Ptr<tuple_4<X, Y, Z, T2>>, tuple_4<X, Y, Z, T2>, 0, 0, false>,
        TupleImplUsize_2<X, Y, Z, T2>: Destroy_3,
        AggregateOfImplFromValueClosure<
            ValueType,
            AggregateOfImpl4<ValueType, { RequireCustomCorpusType::No as i32 }, T, U, V, W, tuple_4<X, Y, Z, T2>>,
        >: CallWith3Values_5<X, Y, Z, T2>,
        AggregateOfImplValidateCorpusValueClosure<
            AggregateOfImpl4<ValueType, { RequireCustomCorpusType::No as i32 }, T, U, V, W, tuple_4<X, Y, Z, T2>>,
            tuple_4<X, Y, Z, T2>,
        >: CallWith3Values_2,
        AutodetectAggregatePrinter: PrintUserValue<ValueType>,
    {
        self.seeds.reserve_2(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            rt::object!(optional<tuple_4<X, Y, Z, T2>, __optional_move_base<tuple_4<X, Y, Z, T2>, __optional_destruct_base<tuple_4<X, Y, Z, T2>>>>, mut corpus_value = self.derived().from_value(seed));
            if !corpus_value.base.has_value() {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut_2()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back_move_2(corpus_value.deref_move_2());
        }
        self.derived()
    }
}

impl<ValueType: Copy, const N: i32, T: Copy, U: Copy, CorpusType: Copy, V: Copy>
    DomainBase<
        AggregateOfImpl<ValueType, N, T, U, CorpusType, V>,
        ValueType,
        CorpusType,
        vector<CorpusType, allocator<CorpusType>>,
        vector<ValueType, allocator<ValueType>>,
    >
{
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref<W: Copy, X: Copy>(&self, ret: Ptr<ValueType>, prng: BitGenRef)
    where
        CorpusType: rt::Destroy,
        AggregateOfImpl<ValueType, N, T, U, CorpusType, V>: GetValueString<ValueType, CorpusType> + Init_5<CorpusType>,
        Ptr<CorpusType>: BindAggregate<tuple_2<Ptr<W>, Ptr<X>>>,
        SwitchClosure<
            2,
            AggregateOfImplMutateClosure<AggregateOfImpl<ValueType, N, T, U, CorpusType, V>, tuple_2<Ptr<W>, Ptr<X>>>,
        >: CallWithUsize<
            unsafe fn(
                *mut AggregateOfImplMutateClosure<
                    AggregateOfImpl<ValueType, N, T, U, CorpusType, V>,
                    tuple_2<Ptr<W>, Ptr<X>>,
                >,
            ),
        >,
    {
        rt::temp!(t, CorpusType);
        <AggregateOfImpl<ValueType, N, T, U, CorpusType, V> as GetValueString<ValueType, CorpusType>>::get_value(
            &self.derived(),
            ret,
            {
                self.derived().get_random_corpus_value::<W, X>(t.p(), prng);
                t.live()
            },
        );
    }

    #[inline]
    pub unsafe fn get_random_corpus_value<W: Copy, X: Copy>(&self, ret: Ptr<CorpusType>, mut prng: BitGenRef)
    where
        CorpusType: rt::Destroy,
        AggregateOfImpl<ValueType, N, T, U, CorpusType, V>: Init_5<CorpusType>,
        Ptr<CorpusType>: BindAggregate<tuple_2<Ptr<W>, Ptr<X>>>,
        SwitchClosure<
            2,
            AggregateOfImplMutateClosure<AggregateOfImpl<ValueType, N, T, U, CorpusType, V>, tuple_2<Ptr<W>, Ptr<X>>>,
        >: CallWithUsize<
            unsafe fn(
                *mut AggregateOfImplMutateClosure<
                    AggregateOfImpl<ValueType, N, T, U, CorpusType, V>,
                    tuple_2<Ptr<W>, Ptr<X>>,
                >,
            ),
        >,
    {
        <AggregateOfImpl<ValueType, N, T, U, CorpusType, V> as Init_5<CorpusType>>::init(&self.derived(), ret, prng);
        let _corpus_val = rt::guard(ret);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate::<W, X>(
                ret,
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        core::mem::forget(_corpus_val);
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>
    DomainBase<
        AggregateOfImpl4<
            tuple_4<T, T, U, V>,
            { RequireCustomCorpusType::No as i32 },
            W,
            W,
            X,
            Y,
            tuple_4<Z, Z, T2, T2_2>,
        >,
        tuple_4<T, T, U, V>,
        tuple_4<Z, Z, T2, T2_2>,
        vector<tuple_4<Z, Z, T2, T2_2>, allocator<tuple_4<Z, Z, T2, T2_2>>>,
        vector<tuple_4<T, T, U, V>, allocator<tuple_4<T, T, U, V>>>,
    >
{
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref_2(&self, ret: Ptr<tuple_4<T, T, U, V>>, prng: BitGenRef)
    where
        tuple_4<Z, Z, T2, T2_2>: rt::Destroy,
        AggregateOfImpl4<
            tuple_4<T, T, U, V>,
            { RequireCustomCorpusType::No as i32 },
            W,
            W,
            X,
            Y,
            tuple_4<Z, Z, T2, T2_2>,
        >: GetValueI32<T, U, V, Z, T2, T2_2> + Init_6<Z, Z, T2, T2_2, 0, 0>,
        SwitchClosure<
            4,
            AggregateOfImplMutateClosure<
                AggregateOfImpl4<
                    tuple_4<T, T, U, V>,
                    { RequireCustomCorpusType::No as i32 },
                    W,
                    W,
                    X,
                    Y,
                    tuple_4<Z, Z, T2, T2_2>,
                >,
                tuple_4<Ptr<Z>, Ptr<Z>, Ptr<T2>, Ptr<T2_2>>,
            >,
        >: CallWith3Values<
            unsafe fn(
                *mut AggregateOfImplMutateClosure<
                    AggregateOfImpl4<
                        tuple_4<T, T, U, V>,
                        { RequireCustomCorpusType::No as i32 },
                        W,
                        W,
                        X,
                        Y,
                        tuple_4<Z, Z, T2, T2_2>,
                    >,
                    tuple_4<Ptr<Z>, Ptr<Z>, Ptr<T2>, Ptr<T2_2>>,
                >,
            ),
        >,
    {
        rt::temp!(t, tuple_4<Z, Z, T2, T2_2>);
        <AggregateOfImpl4<
            tuple_4<T, T, U, V>,
            { RequireCustomCorpusType::No as i32 },
            W,
            W,
            X,
            Y,
            tuple_4<Z, Z, T2, T2_2>,
        > as GetValueI32<T, U, V, Z, T2, T2_2>>::get_value(&self.derived(), ret, {
            self.derived().get_random_corpus_value::<0, 0>(t.p(), prng);
            t.live()
        });
    }
}

impl<ValueType: Copy, const N: i32, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    DomainBase<
        AggregateOfImpl3<ValueType, N, T, U, V, W, X, Y>,
        ValueType,
        tuple<W, X, Y>,
        vector<tuple<W, X, Y>, allocator<tuple<W, X, Y>>>,
        vector<ValueType, allocator<ValueType>>,
    >
{
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref(&self, ret: Ptr<ValueType>, prng: BitGenRef)
    where
        tuple<W, X, Y>: rt::Destroy,
        AggregateOfImpl3<ValueType, N, T, U, V, W, X, Y>: GetValueAstNode<ValueType, W, X, Y> + Init_3<W, X, Y>,
        SwitchClosure<
            3,
            AggregateOfImplMutateClosure<
                AggregateOfImpl3<ValueType, N, T, U, V, W, X, Y>,
                tuple<Ptr<W>, Ptr<X>, Ptr<Y>>,
            >,
        >: CallWith2Values<
            unsafe fn(
                *mut AggregateOfImplMutateClosure<
                    AggregateOfImpl3<ValueType, N, T, U, V, W, X, Y>,
                    tuple<Ptr<W>, Ptr<X>, Ptr<Y>>,
                >,
            ),
        >,
    {
        rt::temp!(t, tuple<W, X, Y>);
        <AggregateOfImpl3<ValueType, N, T, U, V, W, X, Y> as GetValueAstNode<ValueType, W, X, Y>>::get_value(
            &self.derived(),
            ret,
            {
                self.derived().get_random_corpus_value(t.p(), prng);
                t.live()
            },
        );
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(&self, ret: Ptr<tuple<W, X, Y>>, mut prng: BitGenRef)
    where
        tuple<W, X, Y>: rt::Destroy,
        AggregateOfImpl3<ValueType, N, T, U, V, W, X, Y>: Init_3<W, X, Y>,
        SwitchClosure<
            3,
            AggregateOfImplMutateClosure<
                AggregateOfImpl3<ValueType, N, T, U, V, W, X, Y>,
                tuple<Ptr<W>, Ptr<X>, Ptr<Y>>,
            >,
        >: CallWith2Values<
            unsafe fn(
                *mut AggregateOfImplMutateClosure<
                    AggregateOfImpl3<ValueType, N, T, U, V, W, X, Y>,
                    tuple<Ptr<W>, Ptr<X>, Ptr<Y>>,
                >,
            ),
        >,
    {
        <AggregateOfImpl3<ValueType, N, T, U, V, W, X, Y> as Init_3<W, X, Y>>::init(&self.derived(), ret, prng);
        let _corpus_val = rt::guard(ret);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                ret,
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        core::mem::forget(_corpus_val);
    }
}

impl DomainBaseI32Tuple {
    #[inline]
    pub unsafe fn get_random_value_i32_tuple(&self, prng: BitGenRef) -> tuple_1_2 {
        self.derived().get_value_i32(Self::get_random_corpus_value_bit_gen_ref::<i32>(&*self.derived(), prng))
    }

    #[inline]
    pub unsafe fn with_seeds(&self, seeds: Ptr<vector<tuple_1_2, allocator<tuple_1_2>>>) -> Ptr<AggregateOfImplI32> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value_i32(*seed);
            if !corpus_value.base.base.base.base.base.has_value() {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back_move(*corpus_value.deref_move_2());
        }
        self.derived()
    }
}

impl<ValueType: Copy, const N: i32, T: Copy, CorpusType: Copy, U: Copy>
    DomainBase<
        AggregateOfImpl1<ValueType, N, T, CorpusType, U>,
        ValueType,
        CorpusType,
        vector<CorpusType, allocator<CorpusType>>,
        vector<ValueType, allocator<ValueType>>,
    >
{
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref<V: Copy>(&self, ret: Ptr<ValueType>, prng: BitGenRef)
    where
        CorpusType: rt::Destroy,
        AggregateOfImpl1<ValueType, N, T, CorpusType, U>:
            GetValueCopyableAny<ValueType, CorpusType> + Init_7<CorpusType>,
        Ptr<CorpusType>: BindAggregate<tuple_1<Ptr<V>>>,
        SwitchClosure<
            1,
            AggregateOfImplMutateClosure<AggregateOfImpl1<ValueType, N, T, CorpusType, U>, tuple_1<Ptr<V>>>,
        >: Call<ValueType, N, T, CorpusType, U, V>,
    {
        rt::temp!(t, CorpusType);
        <AggregateOfImpl1<ValueType, N, T, CorpusType, U> as GetValueCopyableAny<ValueType, CorpusType>>::get_value(
            &self.derived(),
            ret,
            {
                self.derived().get_random_corpus_value::<V>(t.p(), prng);
                t.live()
            },
        );
    }

    #[inline]
    pub unsafe fn get_random_corpus_value_bit_gen_ref<V: Copy>(&self, mut prng: BitGenRef) -> CorpusType
    where
        Self: MaybeGetRandomSeed<CorpusType>,
        optional<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>:
            ToBool + Deref<CorpusType>,
        AggregateOfImplInitClosure_4<ValueType, N, T>: CallWithInnerI32<T, CorpusType>,
        Ptr<U>: fast_hash::Get<T, T>,
        Ptr<CorpusType>: BindAggregate<tuple_1<Ptr<V>>>,
        SwitchClosure<
            1,
            AggregateOfImplMutateClosure<AggregateOfImpl1<ValueType, N, T, CorpusType, U>, tuple_1<Ptr<V>>>,
        >: Call<ValueType, N, T, CorpusType, U, V>,
    {
        let mut corpus_val = self.derived().init(prng);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate::<V>(
                corpus_val.p(),
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        corpus_val
    }

    #[inline]
    pub unsafe fn get_random_corpus_value<V: Copy>(&self, ret: Ptr<CorpusType>, mut prng: BitGenRef)
    where
        CorpusType: rt::Destroy,
        AggregateOfImpl1<ValueType, N, T, CorpusType, U>: Init_7<CorpusType>,
        Ptr<CorpusType>: BindAggregate<tuple_1<Ptr<V>>>,
        SwitchClosure<
            1,
            AggregateOfImplMutateClosure<AggregateOfImpl1<ValueType, N, T, CorpusType, U>, tuple_1<Ptr<V>>>,
        >: Call<ValueType, N, T, CorpusType, U, V>,
    {
        <AggregateOfImpl1<ValueType, N, T, CorpusType, U> as Init_7<CorpusType>>::init(&self.derived(), ret, prng);
        let _corpus_val = rt::guard(ret);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate::<V>(
                ret,
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        core::mem::forget(_corpus_val);
    }
}

impl
    DomainBase<
        AggregateOfImplWasmOpcodeElementOfImplSimd128,
        TupleWasmOpcodeSimd128Simd128,
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
    >
{
    #[inline]
    pub unsafe fn get_random_value_wasm_opcode_tuple(&self, prng: BitGenRef) -> TupleWasmOpcodeSimd128Simd128 {
        rt::temp!(t, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2);
        self.derived().get_value({
            self.derived().get_random_corpus_value(t.p(), prng);
            t.live()
        })
    }

    #[inline]
    pub unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<TupleWasmOpcodeSimd128Simd128, allocator<TupleWasmOpcodeSimd128Simd128>>>,
    ) -> Ptr<AggregateOfImplWasmOpcodeElementOfImplSimd128> {
        self.seeds.reserve_2(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            rt::object!(
                OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple,
                corpus_value = self.derived().from_value(seed)
            );
            if !corpus_value
                .cast::<__optional_storage_base<
                    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
                    __optional_destruct_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
                >>()
                .has_value()
            {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value((*corpus_value).deref_mut_2()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back_move_2((*corpus_value).deref_move_2());
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(
        &self,
        ret: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
        mut prng: BitGenRef,
    ) {
        self.derived().init(ret, prng);
        let _corpus_val = rt::guard(ret);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                ret,
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        core::mem::forget(_corpus_val);
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_wasm_opcode_tuple(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple>,
        mut prng: BitGenRef,
    ) {
        if !eq(self.seed_provider.p(), Ptr::null()) {
            {
                rt::object!(vector<TupleWasmOpcodeSimd128Simd128, allocator<TupleWasmOpcodeSimd128Simd128>>, t = invoke_fn::<vector<TupleWasmOpcodeSimd128Simd128, allocator<TupleWasmOpcodeSimd128Simd128>>>(self.seed_provider.p()));
                self.with_seeds(t);
            }
            self.seed_provider.assign_ptrrtcvoid(Ptr::null());
        }
        if self.seeds.empty() || !bernoulli(prng.p(), PROBABILITY_TO_RETURN_SEED) {
            ret.construct_from_nullopt_t(NULLOPT);
            return;
        }
        ret.construct_from_value_ref(self.seeds.index_mut(uniform_bit_gen_ref_u32(prng.p(), 0, self.seeds.size())));
    }
}

impl
    DomainBase<
        AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
        TupleWasmOpcodeWasmOpcodeSimd128,
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    >
{
    #[inline]
    pub unsafe fn get_random_value_wasm_opcode_tuple(&self, prng: BitGenRef) -> TupleWasmOpcodeWasmOpcodeSimd128 {
        rt::temp!(t, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny);
        self.derived().get_value({
            self.derived().get_random_corpus_value(t.p(), prng);
            t.live()
        })
    }

    #[inline]
    pub unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<TupleWasmOpcodeWasmOpcodeSimd128, allocator<TupleWasmOpcodeWasmOpcodeSimd128>>>,
    ) -> Ptr<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode> {
        self.seeds.reserve_2(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            rt::object!(OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType, mut corpus_value = self.derived().from_value(seed));
            if !__optional_storage_base::<
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
                __optional_destruct_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
            >::has_value(&corpus_value.base)
            {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut_2()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back_move_2(corpus_value.deref_move_2());
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(
        &self,
        ret: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
        mut prng: BitGenRef,
    ) {
        self.derived().init(ret, prng);
        let _corpus_val = rt::guard(ret);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                ret,
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        core::mem::forget(_corpus_val);
    }
}

impl<ValueType: Copy, T: Copy, U: Copy, CorpusType: Copy, V: Copy>
    DomainBase<
        AggregateOfImpl<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, U, CorpusType, V>,
        ValueType,
        CorpusType,
    >
{
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref_2<W: Copy, X: Copy>(&self, prng: BitGenRef) -> ValueType
    where
        AggregateOfImplGetValueClosure<
            AggregateOfImpl<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, U, CorpusType, V>,
            CorpusType,
        >: CallWithUsize_2<ValueType>,
        Self: MaybeGetRandomSeed<CorpusType>,
        optional<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>:
            ToBool + Deref<CorpusType>,
        AggregateOfImplInitClosure_2<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, U>:
            CallWith2InnerDriverActionKind<T, U, CorpusType>,
        Ptr<V>: Get<T, 0, T, U> + Get<U, 1, T, U>,
        Ptr<CorpusType>: BindAggregate<tuple_2<Ptr<W>, Ptr<X>>>,
        SwitchClosure<
            2,
            AggregateOfImplMutateClosure<
                AggregateOfImpl<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, U, CorpusType, V>,
                tuple_2<Ptr<W>, Ptr<X>>,
            >,
        >: CallWithUsize<
            unsafe fn(
                *mut AggregateOfImplMutateClosure<
                    AggregateOfImpl<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, U, CorpusType, V>,
                    tuple_2<Ptr<W>, Ptr<X>>,
                >,
            ),
        >,
    {
        self.derived().get_value_2(Ptr::to(&mut self.derived().get_random_corpus_value_bit_gen_ref::<W, X>(prng)))
    }

    #[inline]
    pub unsafe fn with_seeds_vector_2(
        &self,
        seeds: Ptr<vector<ValueType, allocator<ValueType>>>,
    ) -> Ptr<AggregateOfImpl<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, U, CorpusType, V>>
    where
        __split_buffer<CorpusType>: rt::Destroy,
        FormatArgImpl: arg::Init<ValueType>,
        AggregateOfImpl<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, U, CorpusType, V>:
            container_of_impl::ValidateCorpusValueCopyableAny<CorpusType>,
        Ptr<CorpusType>: ConstructAtChunkSourceChunk<CorpusType, CorpusType, 0, 0, false>,
        AggregateOfImplFromValueClosure<
            ValueType,
            AggregateOfImpl<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, U, CorpusType, V>,
        >: CallWithUsize_3<CorpusType>,
    {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value_2(seed);
            if !corpus_value.base.has_value_2() {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit_3(seed, t);
            }
            rt::object!(Status, mut valid => <AggregateOfImpl<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, U, CorpusType, V> as container_of_impl::ValidateCorpusValueCopyableAny<CorpusType>>::validate_corpus_value(&self.derived(), valid.p(), corpus_value.deref_mut_2()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit_3(seed, valid.p());
            }
            self.seeds.push_back_move(*corpus_value.deref_move());
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn get_random_corpus_value_bit_gen_ref<W: Copy, X: Copy>(&self, mut prng: BitGenRef) -> CorpusType
    where
        Self: MaybeGetRandomSeed<CorpusType>,
        optional<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>:
            ToBool + Deref<CorpusType>,
        AggregateOfImplInitClosure_2<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, U>:
            CallWith2InnerDriverActionKind<T, U, CorpusType>,
        Ptr<V>: Get<T, 0, T, U> + Get<U, 1, T, U>,
        Ptr<CorpusType>: BindAggregate<tuple_2<Ptr<W>, Ptr<X>>>,
        SwitchClosure<
            2,
            AggregateOfImplMutateClosure<
                AggregateOfImpl<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, U, CorpusType, V>,
                tuple_2<Ptr<W>, Ptr<X>>,
            >,
        >: CallWithUsize<
            unsafe fn(
                *mut AggregateOfImplMutateClosure<
                    AggregateOfImpl<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, U, CorpusType, V>,
                    tuple_2<Ptr<W>, Ptr<X>>,
                >,
            ),
        >,
    {
        let mut corpus_val = self.derived().init_bit_gen_ref(prng);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate::<W, X>(
                corpus_val.p(),
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        corpus_val
    }
}

impl DomainBase<AggregateOfImplU8InRangeImplSourceModuleSpec, SourceModuleSpec, TupleU8ListU8> {
    #[inline]
    pub unsafe fn get_random_value_source_module_spec(&self, ret: Ptr<SourceModuleSpec>, prng: BitGenRef) {
        rt::temp!(t, TupleU8ListU8);
        self.derived().get_value(ret, {
            self.derived().get_random_corpus_value(t.p(), prng);
            t.live()
        });
    }

    #[inline]
    pub unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<SourceModuleSpec, allocator<SourceModuleSpec>>>,
    ) -> Ptr<AggregateOfImplU8InRangeImplSourceModuleSpec> {
        self.seeds.reserve_2(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            rt::object!(OptionalU8TupleList_2, mut corpus_value = self.derived().from_value(seed));
            if !__optional_storage_base::<TupleU8ListU8, __optional_destruct_base<TupleU8ListU8>>::has_value(
                &corpus_value.base,
            ) {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit_3(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut_2()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit_3(seed, valid.p());
            }
            self.seeds.push_back_move_2(corpus_value.deref_move_2());
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(&self, ret: Ptr<TupleU8ListU8>, mut prng: BitGenRef) {
        self.derived().init(ret, prng);
        let _corpus_val = rt::guard(ret);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                ret,
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        core::mem::forget(_corpus_val);
    }
}

impl DomainBaseStmtSpecAggregateOfImpl {
    #[inline]
    pub unsafe fn get_random_value_stmt_spec(&self, prng: BitGenRef) -> StmtSpec {
        self.derived().get_value(Ptr::to(&mut Self::get_random_corpus_value_bit_gen_ref::<ElementOfImplCorpusType>(
            &*self.derived(),
            prng,
        )))
    }

    #[inline]
    pub unsafe fn with_seeds_stmt_spec(
        &self,
        seeds: Ptr<vector<StmtSpec, allocator<StmtSpec>>>,
    ) -> Ptr<AggregateOfImplOpKind> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value_stmt_spec(seed);
            if !OptionalStorageBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType::has_value_2(&corpus_value.base)
            {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit_3(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut_2()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit_3(seed, valid.p());
            }
            self.seeds.push_back(corpus_value.deref_move());
        }
        self.derived()
    }
}

impl DomainBaseThenExportSpec {
    #[inline]
    pub unsafe fn get_random_value_then_export_spec(&self, prng: BitGenRef) -> ThenExportSpec {
        self.derived().get_value(Ptr::to(&mut Self::get_random_corpus_value_then_export_spec(&*self.derived(), prng)))
    }

    #[inline]
    pub unsafe fn with_seeds_then_export_spec(
        &self,
        seeds: Ptr<vector<ThenExportSpec, allocator<ThenExportSpec>>>,
    ) -> Ptr<AggregateOfImplU8ArbitraryImpl> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value_then_export_spec(seed);
            if !OptionalStorageBaseElementOfImplCorpusTypeTupleU8::has_value_2(&corpus_value.base) {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit_3(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut_2()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit_3(seed, valid.p());
            }
            self.seeds.push_back(corpus_value.deref_move());
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn get_random_corpus_value_then_export_spec(
        &self,
        mut prng: BitGenRef,
    ) -> tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8> {
        let mut corpus_val = self.derived().init_then_export_spec(prng);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                corpus_val.p(),
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        corpus_val
    }
}

impl<ValueType: Copy, T: Copy, CorpusType: Copy, U: Copy>
    DomainBase<
        AggregateOfImpl1<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, CorpusType, U>,
        ValueType,
        CorpusType,
    >
{
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref_2<V: Copy>(&self, prng: BitGenRef) -> ValueType
    where
        AggregateOfImplGetValueClosure<
            AggregateOfImpl1<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, CorpusType, U>,
            CorpusType,
        >: Call_14<ValueType>,
        Self: MaybeGetRandomSeed<CorpusType>,
        optional<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>:
            ToBool + Deref<CorpusType>,
        AggregateOfImplInitClosure_4<ValueType, { RequireCustomCorpusType::Yes as i32 }, T>:
            CallWithInnerI32<T, CorpusType>,
        Ptr<U>: fast_hash::Get<T, T>,
        Ptr<CorpusType>: BindAggregate<tuple_1<Ptr<V>>>,
        SwitchClosure<
            1,
            AggregateOfImplMutateClosure<
                AggregateOfImpl1<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, CorpusType, U>,
                tuple_1<Ptr<V>>,
            >,
        >: Call<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, CorpusType, U, V>,
    {
        self.derived().get_value(Ptr::to(&mut self.derived().get_random_corpus_value_bit_gen_ref::<V>(prng)))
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
    pub unsafe fn get_random_value_bit_gen_ref(&self, prng: BitGenRef) -> ValueType
    where
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        __split_buffer<ValueType>: rt::Destroy,
        Self: ReportBadSeedAndExit<ValueType>,
        Ptr<ValueType>: ConstructAtChunkSourceChunk<ValueType, ValueType, 0, 0, false>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
        ArbitraryImpl<ValueType>: HasProbabilityToReturnSeed_3<ValueType, ValueType> + ChooseFromAll<ValueType>,
        __optional_move_assign_base<ValueType>: crate::lib::optional::New,
    {
        self.derived().get_value(self.derived().get_random_corpus_value(prng))
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx<T: Copy>(
        &self,
        ret: Ptr<StatusOr<ValueType, T>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<ArbitraryImpl<ValueType>>>,
    ) where
        StatusOr<ValueType, T>: ConstructWithValue + ConstructInPlaceTDuration<ValueType, ValueType>,
        ArbitraryImpl<ValueType>: container_of_impl::Init<ValueType>,
    {
        {
            rt::object!(Status, mut status_value = ctx.status());
            if !status_value.ok() {
                <StatusOr<ValueType, T> as ConstructWithValue>::construct(&ret, status_value.p());
                return;
            }
        }
        ret.construct_from_value_3(<ArbitraryImpl<ValueType> as container_of_impl::Init<ValueType>>::init(
            &self.derived(),
            prng,
        ));
    }

    #[inline]
    pub unsafe fn with_seeds_vector(
        &self,
        seeds: Ptr<vector<ValueType, allocator<ValueType>>>,
    ) -> Ptr<ArbitraryImpl<ValueType>>
    where
        __split_buffer<ValueType>: rt::Destroy,
        Self: ReportBadSeedAndExit<ValueType>,
        Ptr<ValueType>: ConstructAtChunkSourceChunk<ValueType, ValueType, 0, 0, false>,
    {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value(*seed);
            if !corpus_value.has_value() {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut()));
            if !valid.ok() {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back_move(*corpus_value.deref_move());
        }
        self.derived()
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
    pub unsafe fn get_random_value_bit_gen_ref_4(&self, prng: BitGenRef) -> ValueType
    where
        Self: GetRandomCorpusValue<ValueType>,
    {
        self.derived().cast::<Self>().get_value(<Self as GetRandomCorpusValue<ValueType>>::get_random_corpus_value(
            &self.derived().cast::<Self>(),
            prng,
        ))
    }
}

impl<ValueType: Copy> DomainBase<ElementOfImpl<ValueType>, ValueType, ElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref_2(&self, ret: Ptr<ValueType>, prng: BitGenRef)
    where
        ElementOfImpl<ValueType>: GetValueElementOfImplCorpusType_2<ValueType> + Init,
    {
        <ElementOfImpl<ValueType> as GetValueElementOfImplCorpusType_2<ValueType>>::get_value(
            &self.derived(),
            ret,
            self.derived().get_random_corpus_value(prng),
        );
    }

    #[inline]
    pub unsafe fn with_seeds_vector(
        &self,
        seeds: Ptr<vector<ValueType, allocator<ValueType>>>,
    ) -> Ptr<ElementOfImpl<ValueType>>
    where
        Self: ReportBadSeedAndExit<ValueType>,
    {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value_2(seed);
            if !corpus_value.has_value() {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(*corpus_value.deref_mut()));
            if !valid.ok() {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back_move(*corpus_value.deref_move());
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<ValueType, allocator<ValueType>>>,
    ) -> Ptr<ElementOfImpl<ValueType>>
    where
        __wrap_iter<Ptr<ValueType>>: Find<ValueType, ()>,
        Self: ReportBadSeedAndExit<ValueType>,
    {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value(*seed);
            if !corpus_value.has_value() {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(*corpus_value.deref_mut()));
            if !valid.ok() {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back_move(*corpus_value.deref_move());
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_6(&self, mut prng: BitGenRef) -> optional_2<usize>
    where
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        Self: ReportBadSeedAndExit<ValueType>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
        ElementOfImpl<ValueType>: HasProbabilityToReturnSeed_5,
    {
        if !eq(self.seed_provider.p(), Ptr::null()) {
            {
                rt::object!(vector<ValueType, allocator<ValueType>>, t = invoke_fn::<vector<ValueType, allocator<ValueType>>>(self.seed_provider.p()));
                self.with_seeds_vector(t);
            }
            self.seed_provider.assign_ptrrtcvoid(Ptr::null());
        }
        if self.seeds.empty()
            || !bernoulli(prng.p(), <ElementOfImpl<ValueType> as HasProbabilityToReturnSeed_5>::value())
        {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        optional_2::from_value_2(*self.seeds.index_mut(uniform_bit_gen_ref_u32(prng.p(), 0, self.seeds.size())))
    }
}

impl<ValueType: Copy, T: Copy>
    DomainBase<ElementOfImpl<ValueType, T>, ValueType, ElementOfImplCorpusType, vector<usize, allocator<usize>>, T>
{
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref(&self, prng: BitGenRef) -> ValueType
    where
        ElementOfImpl<ValueType, T>: GetValueElementOfImplCorpusType<ValueType> + Init + MutateElementOfImplCorpusType,
    {
        <ElementOfImpl<ValueType, T> as GetValueElementOfImplCorpusType<ValueType>>::get_value(
            &self.derived(),
            self.derived().get_random_corpus_value(prng),
        )
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<usize>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<ElementOfImpl<ValueType, T>>>,
    ) where
        ElementOfImpl<ValueType, T>: Init,
    {
        fuzztest_return_if_not_ok!(ctx, ret);
        ret.construct_from_value_3(<ElementOfImpl<ValueType, T> as Init>::init(&self.derived(), prng));
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(&self, mut prng: BitGenRef) -> ElementOfImplCorpusType
    where
        ElementOfImpl<ValueType, T>: Init + MutateElementOfImplCorpusType,
    {
        let mut corpus_val = <ElementOfImpl<ValueType, T> as Init>::init(&self.derived(), prng);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            <ElementOfImpl<ValueType, T> as MutateElementOfImplCorpusType>::mutate(
                &self.derived(),
                corpus_val.p(),
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        corpus_val
    }
}

impl DomainBaseFuzzBinopOpFilterImpl {
    #[inline]
    pub unsafe fn get_random_value_fuzz_binop_op(
        &self,
        ret: Ptr<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
        prng: BitGenRef,
    ) {
        rt::temp!(t, CopyableAny);
        self.derived().get_value(ret, {
            self.derived().get_random_corpus_value::<unsafe fn(
                *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
                *mut TypedDomainConcept<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                BitGenRef,
            ), unsafe fn(
                *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
                *const TypedDomainConcept<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                *const CopyableAny,
            )>(t.p(), prng);
            t.live()
        });
    }
}

impl DomainBase<FilterImpl<Flags<i32, i32, i32>>, Flags<i32, i32, i32>, CopyableAny> {
    #[inline]
    pub unsafe fn get_random_value_flags(&self, prng: BitGenRef) -> Flags<i32, i32, i32> {
        rt::temp!(t, CopyableAny);
        self.derived().get_value({
            self.derived().get_random_corpus_value::<unsafe fn(*mut TypedDomainConcept<Flags<i32, i32, i32>>, BitGenRef) -> Flags<i32, i32, i32>, unsafe fn(*const TypedDomainConcept<Flags<i32, i32, i32>>, *const CopyableAny) -> Flags<i32, i32, i32>>(t.p(), prng);
            t.live()
        })
    }
}

impl<ValueType: Copy>
    DomainBase<
        InRangeImpl<ValueType>,
        ValueType,
        ValueType,
        vector<ValueType, allocator<ValueType>>,
        vector<ValueType, allocator<ValueType>>,
    >
{
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref(&self, prng: BitGenRef) -> ValueType
    where
        InRangeImpl<ValueType>: Init_2<ValueType>,
    {
        self.derived().get_value(self.derived().get_random_corpus_value(prng))
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx<T: Copy>(
        &self,
        ret: Ptr<StatusOr<ValueType, T>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<InRangeImpl<ValueType>>>,
    ) where
        StatusOr<ValueType, T>: ConstructWithValue + ConstructInPlaceTDuration<ValueType, ValueType>,
        InRangeImpl<ValueType>: Init_2<ValueType>,
    {
        {
            rt::object!(Status, mut status_value = ctx.status());
            if !status_value.ok() {
                <StatusOr<ValueType, T> as ConstructWithValue>::construct(&ret, status_value.p());
                return;
            }
        }
        ret.construct_from_value_3(<InRangeImpl<ValueType> as Init_2<ValueType>>::init(&self.derived(), prng));
    }

    #[inline]
    pub unsafe fn with_seeds_vector(
        &self,
        seeds: Ptr<vector<ValueType, allocator<ValueType>>>,
    ) -> Ptr<InRangeImpl<ValueType>>
    where
        __split_buffer<ValueType>: rt::Destroy,
        Self: ReportBadSeedAndExit<ValueType>,
        InRangeImpl<ValueType>: ValidateCorpusValueI8<ValueType>,
        Ptr<ValueType>: ConstructAtChunkSourceChunk<ValueType, ValueType, 0, 0, false>,
    {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value(*seed);
            if !corpus_value.has_value() {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid => <InRangeImpl<ValueType> as ValidateCorpusValueI8<ValueType>>::validate_corpus_value(&self.derived(), valid.p(), corpus_value.deref_mut()));
            if !valid.ok() {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back_move(*corpus_value.deref_move());
        }
        self.derived()
    }
}

impl DomainBaseInRegexpImpl {
    #[inline]
    pub unsafe fn get_random_value_in_regexp_impl(&self, ret: Ptr<string>, prng: BitGenRef) {
        rt::temp!(t, vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>);
        self.derived().get_value(ret, {
            self.derived().get_random_corpus_value(t.p(), prng);
            t.live()
        });
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<InRegexpImpl>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        rt::object!(vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, t = self.derived().init(prng));
        ret.construct_from_value(t);
    }

    #[inline]
    pub unsafe fn with_seeds(&self, seeds: Ptr<vector<string, allocator<string>>>) -> Ptr<InRegexpImpl> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            rt::object!(OptionalRegexpDFAEdge, corpus_value = self.derived().from_value(seed));
            if !OptionalStorageBaseRegexpDFAEdge::has_value(&corpus_value.base) {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit_6(seed, t);
            }
            rt::object!(Status, valid = self.derived().validate_corpus_value((*corpus_value).deref_mut()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit_6(seed, valid);
            }
            self.seeds.push_back((*corpus_value).deref_move());
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(
        &self,
        ret: Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>,
        mut prng: BitGenRef,
    ) {
        self.derived().init(ret, prng);
        let _corpus_val = rt::guard(ret);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                ret,
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        core::mem::forget(_corpus_val);
    }
}

impl<T: Copy, U: Copy, CorpusType: Copy, V: Copy>
    DomainBase<MapImpl<ArbitraryJsonPrimitiveClosure<T>, U, Value, CorpusType, V>, Value, CorpusType>
{
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref_2(&self, ret: Ptr<Value>, prng: BitGenRef)
    where
        MapImplGetValueClosure<MapImpl<ArbitraryJsonPrimitiveClosure<T>, U, Value, CorpusType, V>, CorpusType>:
            Call_7<Value, ()>,
        Self: MaybeGetRandomSeed<CorpusType>,
        optional<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>:
            ToBool + Deref<CorpusType>,
        MapImplInitClosure<ArbitraryJsonPrimitiveClosure<T>, U>: CallWithInner<U, CorpusType>,
        Ptr<V>: fast_hash::Get<U, U>,
        MapImpl<ArbitraryJsonPrimitiveClosure<T>, U, Value, CorpusType, V>: container_of_impl::Mutate<CorpusType>,
    {
        self.derived().get_value_2::<()>(ret, Ptr::to(&mut self.derived().get_random_corpus_value(prng)));
    }
}

impl<T: Copy, U: Copy, ValueType: Copy, CorpusType: Copy, V: Copy>
    DomainBase<MapImpl<T, U, ValueType, CorpusType, V>, ValueType, CorpusType>
{
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref<W: Copy>(&self, ret: Ptr<ValueType>, prng: BitGenRef)
    where
        CorpusType: rt::Destroy,
        MapImplGetValueClosure<MapImpl<T, U, ValueType, CorpusType, V>, CorpusType>: Call_7<ValueType, W>,
        MapImpl<T, U, ValueType, CorpusType, V>: Init_4<CorpusType> + container_of_impl::Mutate<CorpusType>,
    {
        rt::temp!(t, CorpusType);
        self.derived().get_value_2::<W>(ret, {
            self.derived().get_random_corpus_value_bit_gen_ref(t.p(), prng);
            t.live()
        });
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx_bit_gen_ref(
        &self,
        ret: Ptr<StatusOr<CorpusType>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<MapImpl<T, U, ValueType, CorpusType, V>>>,
    ) where
        CorpusType: rt::Destroy,
        MapImpl<T, U, ValueType, CorpusType, V>: Init_4<CorpusType>,
        StatusOr<CorpusType>: ConstructInPlaceT<CorpusType>,
    {
        fuzztest_return_if_not_ok!(ctx, ret);
        rt::object!(CorpusType, t => <MapImpl<T, U, ValueType, CorpusType, V> as Init_4<CorpusType>>::init(&self.derived(), t, prng));
        ret.construct_from_value_2(t);
    }

    #[inline]
    pub unsafe fn get_random_corpus_value_bit_gen_ref(&self, ret: Ptr<CorpusType>, mut prng: BitGenRef)
    where
        CorpusType: rt::Destroy,
        MapImpl<T, U, ValueType, CorpusType, V>: Init_4<CorpusType> + container_of_impl::Mutate<CorpusType>,
    {
        <MapImpl<T, U, ValueType, CorpusType, V> as Init_4<CorpusType>>::init(&self.derived(), ret, prng);
        let _corpus_val = rt::guard(ret);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            <MapImpl<T, U, ValueType, CorpusType, V> as container_of_impl::Mutate<CorpusType>>::mutate(
                &self.derived(),
                ret,
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        core::mem::forget(_corpus_val);
    }
}

impl<T: Copy, U: Copy, ValueType: Copy, CorpusType: Copy, V: Copy, W: Copy>
    DomainBase<
        MapImpl<T, U, ValueType, CorpusType, V, W>,
        ValueType,
        CorpusType,
        vector<CorpusType, allocator<CorpusType>>,
        W,
    >
{
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref_3(&self, prng: BitGenRef) -> ValueType
    where
        MapImplGetValueClosure<MapImpl<T, U, ValueType, CorpusType, V, W>, CorpusType>: Call_4<ValueType>,
        Self: MaybeGetRandomSeed<CorpusType>,
        optional<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>:
            ToBool + Deref<CorpusType>,
        MapImplInitClosure<T, U>: CallWithInner<U, CorpusType>,
        Ptr<V>: fast_hash::Get<U, U>,
        MapImpl<T, U, ValueType, CorpusType, V, W>: container_of_impl::Mutate<CorpusType>,
    {
        self.derived().get_value(Ptr::to(&mut self.derived().get_random_corpus_value(prng)))
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx<X: Copy>(
        &self,
        ret: Ptr<StatusOr<CorpusType, X>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<MapImpl<T, U, ValueType, CorpusType, V, W>>>,
    ) where
        StatusOr<CorpusType, X>: ConstructWithValue + ConstructInPlaceTDuration<CorpusType, CorpusType>,
        Self: MaybeGetRandomSeed<CorpusType>,
        optional<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>:
            ToBool + Deref<CorpusType>,
        MapImplInitClosure<T, U>: CallWithInner<U, CorpusType>,
        Ptr<V>: fast_hash::Get<U, U>,
    {
        {
            rt::object!(Status, mut status_value = ctx.status());
            if !status_value.ok() {
                <StatusOr<CorpusType, X> as ConstructWithValue>::construct(&ret, status_value.p());
                return;
            }
        }
        ret.construct_from_value_3(self.derived().init(prng));
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(&self, mut prng: BitGenRef) -> CorpusType
    where
        Self: MaybeGetRandomSeed<CorpusType>,
        optional<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>:
            ToBool + Deref<CorpusType>,
        MapImplInitClosure<T, U>: CallWithInner<U, CorpusType>,
        Ptr<V>: fast_hash::Get<U, U>,
        MapImpl<T, U, ValueType, CorpusType, V, W>: container_of_impl::Mutate<CorpusType>,
    {
        let mut corpus_val = self.derived().init(prng);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            <MapImpl<T, U, ValueType, CorpusType, V, W> as container_of_impl::Mutate<CorpusType>>::mutate(
                &self.derived(),
                corpus_val.p(),
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        corpus_val
    }
}

impl DomainBaseExtMulPairwiseTreeClosure {
    #[inline]
    pub unsafe fn get_random_value_ext_mul_pairwise_tree_closure(&self, prng: BitGenRef) -> FuzzExtMulPairwiseTree {
        self.derived().get_value(Ptr::to(&mut self.derived().get_random_corpus_value(prng)))
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<tuple_13<ElementOfImplCorpusType, u8, bool>>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<MapImplWasmOpcode>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        ret.construct_from_value_4(Ptr::to(&mut self.derived().init(prng)));
    }

    #[inline]
    pub unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<FuzzExtMulPairwiseTree, allocator<FuzzExtMulPairwiseTree>>>,
    ) -> Ptr<MapImplWasmOpcode> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value(seed);
            if !OptionalStorageBaseElementOfImplCorpusTypeTupleU8U8::has_value_2(&corpus_value.base) {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut_3()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back(corpus_value.deref_move_3());
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(&self, mut prng: BitGenRef) -> tuple_13<ElementOfImplCorpusType, u8, bool> {
        let mut corpus_val = self.derived().init(prng);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                corpus_val.p(),
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        corpus_val
    }
}

impl<T: Copy, U: Copy, V: Copy, ValueType: Copy, W: Copy, X: Copy, Y: Copy>
    DomainBase<MapImplConstructorOfClosure<T, U, V, ValueType, W, X, Y>, ValueType, tuple<W, X, Y>>
{
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref<const N: usize>(&self, prng: BitGenRef) -> ValueType
    where
        MapImplGetValueClosure<MapImplConstructorOfClosure<T, U, V, ValueType, W, X, Y>, tuple<W, X, Y>>:
            CallWith2Values_8<ValueType>,
        Self: MaybeGetRandomSeed<tuple<W, X, Y>>,
        optional<tuple<W, X, Y>, OptionalMoveBaseTrue<tuple<W, X, Y>, __optional_copy_base<tuple<W, X, Y>>>>:
            ToBool + Deref<tuple<W, X, Y>>,
        MapImplInitClosure_2<ConstructorOfClosure<ValueType, T, U, V>, T, U, V>: CallWith3Inner<T, U, V, W, X, Y>,
        MapImplMutateClosure<MapImplConstructorOfClosure<T, U, V, ValueType, W, X, Y>, tuple<W, X, Y>>:
            CallWith2Values_5,
    {
        self.derived().get_value(Ptr::to(&mut self.derived().get_random_corpus_value::<N>(prng)))
    }

    #[inline]
    pub unsafe fn get_random_corpus_value<const N: usize>(&self, mut prng: BitGenRef) -> tuple<W, X, Y>
    where
        Self: MaybeGetRandomSeed<tuple<W, X, Y>>,
        optional<tuple<W, X, Y>, OptionalMoveBaseTrue<tuple<W, X, Y>, __optional_copy_base<tuple<W, X, Y>>>>:
            ToBool + Deref<tuple<W, X, Y>>,
        MapImplInitClosure_2<ConstructorOfClosure<ValueType, T, U, V>, T, U, V>: CallWith3Inner<T, U, V, W, X, Y>,
        MapImplMutateClosure<MapImplConstructorOfClosure<T, U, V, ValueType, W, X, Y>, tuple<W, X, Y>>:
            CallWith2Values_5,
    {
        let mut corpus_val = self.derived().init::<N>(prng);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                corpus_val.p(),
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        corpus_val
    }
}

impl DomainBase<MapImplBoolArbitraryImpl, SubType, TupleElementOfImplCorpusTypeVariantList> {
    #[inline]
    pub unsafe fn get_random_value_constructor_of_closure(&self, ret: Ptr<SubType>, prng: BitGenRef) {
        rt::temp!(t, TupleElementOfImplCorpusTypeVariantList);
        self.derived().get_value_constructor_of_closure(ret, {
            Self::get_random_corpus_value_constructor_of_closure(&*self.derived(), t.p(), prng);
            t.live()
        });
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<TupleElementOfImplCorpusTypeVariantList>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<MapImplBoolArbitraryImpl>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        rt::object!(TupleElementOfImplCorpusTypeVariantList, t = self.derived().init_constructor_of_closure(prng));
        ret.construct_from_value_2(t);
    }

    #[inline]
    pub unsafe fn with_seeds(&self, seeds: Ptr<vector<SubType, allocator<SubType>>>) -> Ptr<MapImplBoolArbitraryImpl> {
        self.seeds.reserve_2(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            rt::object!(
                OptionalTupleVariantList_2,
                corpus_value = self.derived().from_value_constructor_of_closure(seed)
            );
            if !corpus_value
                .cast::<__optional_storage_base<
                    TupleElementOfImplCorpusTypeVariantList,
                    __optional_destruct_base<TupleElementOfImplCorpusTypeVariantList>,
                >>()
                .has_value()
            {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit_2(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value((*corpus_value).deref_mut_2()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit_2(seed, valid.p());
            }
            self.seeds.push_back_move_2((*corpus_value).deref_move_2());
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn get_random_corpus_value_constructor_of_closure(
        &self,
        ret: Ptr<TupleElementOfImplCorpusTypeVariantList>,
        mut prng: BitGenRef,
    ) {
        self.derived().init_constructor_of_closure(ret, prng);
        let _corpus_val = rt::guard(ret);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                ret,
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        core::mem::forget(_corpus_val);
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, ValueType: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>
    DomainBase<
        OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
        ValueType,
        variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
    >
{
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref(&self, ret: Ptr<ValueType>, prng: BitGenRef)
    where
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        __split_buffer<variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>>: rt::Destroy,
        optional<
            variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
            __optional_move_base<
                variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                __optional_destruct_base<
                    variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                >,
            >,
        >: rt::Destroy,
        variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>: rt::Destroy,
        SwitchClosure<
            4,
            OneOfImplGetValueClosure<
                OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
                variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
            >,
        >: CallWith3Values<
            unsafe fn(
                *mut ValueType,
                *mut OneOfImplGetValueClosure<
                    OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
                    variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                >,
            ),
        >,
        VisitationBase: VisitAlt<
                __traits<X, Y, Z, T2>,
                T2_2,
                DestroyClosure<__traits<X, Y, Z, T2>>,
                Ptr<__dtor<__traits<X, Y, Z, T2>, T2_2>>,
            > + VisitAltAt<
                __traits<X, Y, Z, T2>,
                __move_constructor<__traits<X, Y, Z, T2>, T2_2>,
                T2_2,
                __move_constructor<__traits<X, Y, Z, T2>, T2_2>,
                GenericConstructClosure<__traits<X, Y, Z, T2>, __move_constructor<__traits<X, Y, Z, T2>, T2_2>, T2_2>,
            > + VisitAltAtCopyableAny<
                __traits<X, Y, Z, T2>,
                T2_2,
                GenericConstructClosure<
                    __traits<X, Y, Z, T2>,
                    Ptr<__copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                    T2_2,
                >,
            >,
        __base<T2_2>: crate::lib::variant::Destroy,
        Self: ReportBadSeedAndExit<ValueType>,
        SwitchClosure<
            4,
            OneOfImplValidateCorpusValueClosure<
                OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
                variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
            >,
        >: CallWith3Values<
            unsafe fn(
                *mut Status,
                *mut OneOfImplValidateCorpusValueClosure<
                    OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
                    variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                >,
            ),
        >,
        OneOfImplFromValueClosure<
            OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
            ValueType,
            optional<
                variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                __optional_move_base<
                    variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                    __optional_destruct_base<
                        variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                    >,
                >,
            >,
        >: one_of_impl::Call + Call_2 + Call_3 + one_of_impl::Call_4,
        T2_2: crate::lib::variant::New,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
        OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>: HasProbabilityToReturnSeed<
                ValueType,
                variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
            >,
        SwitchClosure<4, OneOfImplInitClosure<OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>>>: CallWith3Values<
            unsafe fn(
                *mut variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                *mut OneOfImplInitClosure<OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>>,
            ),
        >,
        SwitchClosure<
            4,
            OneOfImplMutateClosure<
                OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
                variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
            >,
        >: CallWith3Values<
            unsafe fn(
                *mut OneOfImplMutateClosure<
                    OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
                    variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                >,
            ),
        >,
        SwitchClosure<
            4,
            OneOfImplMutateClosure_2<
                OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
                variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
            >,
        >: CallWith3Values<
            unsafe fn(
                *mut OneOfImplMutateClosure_2<
                    OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
                    variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                >,
            ),
        >,
    {
        rt::temp!(t, variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>);
        self.derived().get_value(ret, {
            self.derived().get_random_corpus_value(t.p(), prng);
            t.live()
        });
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>>>,
    ) where
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        __split_buffer<variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>>: rt::Destroy,
        optional<
            variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
            __optional_move_base<
                variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                __optional_destruct_base<
                    variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                >,
            >,
        >: rt::Destroy,
        variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>: rt::Destroy,
        VisitationBase: VisitAlt<
                __traits<X, Y, Z, T2>,
                T2_2,
                DestroyClosure<__traits<X, Y, Z, T2>>,
                Ptr<__dtor<__traits<X, Y, Z, T2>, T2_2>>,
            > + VisitAltAt<
                __traits<X, Y, Z, T2>,
                __move_constructor<__traits<X, Y, Z, T2>, T2_2>,
                T2_2,
                __move_constructor<__traits<X, Y, Z, T2>, T2_2>,
                GenericConstructClosure<__traits<X, Y, Z, T2>, __move_constructor<__traits<X, Y, Z, T2>, T2_2>, T2_2>,
            > + VisitAltAtCopyableAny<
                __traits<X, Y, Z, T2>,
                T2_2,
                GenericConstructClosure<
                    __traits<X, Y, Z, T2>,
                    Ptr<__copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                    T2_2,
                >,
            >,
        __base<T2_2>: crate::lib::variant::Destroy,
        Self: ReportBadSeedAndExit<ValueType>,
        SwitchClosure<
            4,
            OneOfImplValidateCorpusValueClosure<
                OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
                variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
            >,
        >: CallWith3Values<
            unsafe fn(
                *mut Status,
                *mut OneOfImplValidateCorpusValueClosure<
                    OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
                    variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                >,
            ),
        >,
        OneOfImplFromValueClosure<
            OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
            ValueType,
            optional<
                variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                __optional_move_base<
                    variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                    __optional_destruct_base<
                        variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                    >,
                >,
            >,
        >: one_of_impl::Call + Call_2 + Call_3 + one_of_impl::Call_4,
        T2_2: crate::lib::variant::New,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
        OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>: HasProbabilityToReturnSeed<
                ValueType,
                variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
            >,
        SwitchClosure<4, OneOfImplInitClosure<OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>>>: CallWith3Values<
            unsafe fn(
                *mut variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                *mut OneOfImplInitClosure<OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>>,
            ),
        >,
    {
        fuzztest_return_if_not_ok!(ctx, ret);
        rt::object!(
            variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
            t = self.derived().init(prng)
        );
        ret.construct_from_value_2(t);
    }

    #[inline]
    pub unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<ValueType, allocator<ValueType>>>,
    ) -> Ptr<OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>>
    where
        __split_buffer<variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>>: rt::Destroy,
        optional<
            variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
            __optional_move_base<
                variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                __optional_destruct_base<
                    variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                >,
            >,
        >: rt::Destroy,
        VisitationBase: VisitAlt<
                __traits<X, Y, Z, T2>,
                T2_2,
                DestroyClosure<__traits<X, Y, Z, T2>>,
                Ptr<__dtor<__traits<X, Y, Z, T2>, T2_2>>,
            > + VisitAltAt<
                __traits<X, Y, Z, T2>,
                __move_constructor<__traits<X, Y, Z, T2>, T2_2>,
                T2_2,
                __move_constructor<__traits<X, Y, Z, T2>, T2_2>,
                GenericConstructClosure<__traits<X, Y, Z, T2>, __move_constructor<__traits<X, Y, Z, T2>, T2_2>, T2_2>,
            >,
        __base<T2_2>: crate::lib::variant::Destroy,
        Self: ReportBadSeedAndExit<ValueType>,
        SwitchClosure<
            4,
            OneOfImplValidateCorpusValueClosure<
                OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
                variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
            >,
        >: CallWith3Values<
            unsafe fn(
                *mut Status,
                *mut OneOfImplValidateCorpusValueClosure<
                    OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
                    variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                >,
            ),
        >,
        OneOfImplFromValueClosure<
            OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
            ValueType,
            optional<
                variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                __optional_move_base<
                    variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                    __optional_destruct_base<
                        variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                    >,
                >,
            >,
        >: one_of_impl::Call + Call_2 + Call_3 + one_of_impl::Call_4,
        T2_2: crate::lib::variant::New,
    {
        self.seeds.reserve_2(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            rt::object!(optional<variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>, __optional_move_base<variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>, __optional_destruct_base<variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>>>>, mut corpus_value = self.derived().from_value(seed));
            if !corpus_value.base.has_value() {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut()));
            if !valid.ok() {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back_move_2(corpus_value.deref_move());
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(
        &self,
        ret: Ptr<variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>>,
        mut prng: BitGenRef,
    ) where
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        __split_buffer<variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>>: rt::Destroy,
        optional<
            variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
            __optional_move_base<
                variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                __optional_destruct_base<
                    variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                >,
            >,
        >: rt::Destroy,
        variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>: rt::Destroy,
        VisitationBase: VisitAlt<
                __traits<X, Y, Z, T2>,
                T2_2,
                DestroyClosure<__traits<X, Y, Z, T2>>,
                Ptr<__dtor<__traits<X, Y, Z, T2>, T2_2>>,
            > + VisitAltAt<
                __traits<X, Y, Z, T2>,
                __move_constructor<__traits<X, Y, Z, T2>, T2_2>,
                T2_2,
                __move_constructor<__traits<X, Y, Z, T2>, T2_2>,
                GenericConstructClosure<__traits<X, Y, Z, T2>, __move_constructor<__traits<X, Y, Z, T2>, T2_2>, T2_2>,
            > + VisitAltAtCopyableAny<
                __traits<X, Y, Z, T2>,
                T2_2,
                GenericConstructClosure<
                    __traits<X, Y, Z, T2>,
                    Ptr<__copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                    T2_2,
                >,
            >,
        __base<T2_2>: crate::lib::variant::Destroy,
        Self: ReportBadSeedAndExit<ValueType>,
        SwitchClosure<
            4,
            OneOfImplValidateCorpusValueClosure<
                OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
                variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
            >,
        >: CallWith3Values<
            unsafe fn(
                *mut Status,
                *mut OneOfImplValidateCorpusValueClosure<
                    OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
                    variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                >,
            ),
        >,
        OneOfImplFromValueClosure<
            OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
            ValueType,
            optional<
                variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                __optional_move_base<
                    variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                    __optional_destruct_base<
                        variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                    >,
                >,
            >,
        >: one_of_impl::Call + Call_2 + Call_3 + one_of_impl::Call_4,
        T2_2: crate::lib::variant::New,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
        OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>: HasProbabilityToReturnSeed<
                ValueType,
                variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
            >,
        SwitchClosure<4, OneOfImplInitClosure<OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>>>: CallWith3Values<
            unsafe fn(
                *mut variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                *mut OneOfImplInitClosure<OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>>,
            ),
        >,
        SwitchClosure<
            4,
            OneOfImplMutateClosure<
                OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
                variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
            >,
        >: CallWith3Values<
            unsafe fn(
                *mut OneOfImplMutateClosure<
                    OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
                    variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                >,
            ),
        >,
        SwitchClosure<
            4,
            OneOfImplMutateClosure_2<
                OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
                variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
            >,
        >: CallWith3Values<
            unsafe fn(
                *mut OneOfImplMutateClosure_2<
                    OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
                    variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                >,
            ),
        >,
    {
        self.derived().init(ret, prng);
        let _corpus_val = rt::guard(ret);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                ret,
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        core::mem::forget(_corpus_val);
    }
}

impl DomainBaseValueDomain {
    #[inline]
    pub unsafe fn get_random_value_value_domain(&self, ret: Ptr<Value>, prng: BitGenRef) {
        rt::temp!(t, variant<TraitsString, CopyConstructorStringTuple>);
        self.derived().get_value(ret, {
            self.derived().get_random_corpus_value(t.p(), prng);
            t.live()
        });
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<variant<TraitsString, CopyConstructorStringTuple>>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContextValue>,
    ) {
        {
            rt::object!(Status, mut status_value => TraversalContextValue::status(&*ctx, status_value.p()));
            if !status_value.ok() {
                ret.construct_from_status_const(status_value.p());
                return;
            }
        }
        rt::object!(variant<TraitsString, CopyConstructorStringTuple>, t = self.derived().init(prng));
        ret.construct_from_value_2(t);
    }

    #[inline]
    pub unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<Value, allocator<Value>>>,
    ) -> Ptr<OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>> {
        self.seeds.reserve_2(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            rt::object!(optional<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>, mut corpus_value = self.derived().from_value(seed));
            if !OptionalStorageBaseCopyableAnyVariant::has_value(&corpus_value.base) {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit_2(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit_2(seed, valid.p());
            }
            self.seeds.push_back_move_2(corpus_value.deref_move());
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(
        &self,
        ret: Ptr<variant<TraitsString, CopyConstructorStringTuple>>,
        mut prng: BitGenRef,
    ) {
        self.derived().init(ret, prng);
        let _corpus_val = rt::guard(ret);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                ret,
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        core::mem::forget(_corpus_val);
    }
}

impl DomainBase<OneOfImplRecursionGroup, RecursionGroup, VariantVariant> {
    #[inline]
    pub unsafe fn get_random_value_recursion_group(&self, ret: Ptr<RecursionGroup>, prng: BitGenRef) {
        rt::temp!(t, VariantVariant);
        self.derived().get_value(ret, {
            self.derived().get_random_corpus_value(t.p(), prng);
            t.live()
        });
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<VariantVariant>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<OneOfImplRecursionGroup>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        rt::object!(VariantVariant, t = self.derived().init(prng));
        ret.construct_from_value_2(t);
    }

    #[inline]
    pub unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<RecursionGroup, allocator<RecursionGroup>>>,
    ) -> Ptr<OneOfImplRecursionGroup> {
        self.seeds.reserve_2(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            rt::object!(OptionalList, mut corpus_value = self.derived().from_value(seed));
            if !__optional_storage_base::<VariantVariant, __optional_destruct_base<VariantVariant>>::has_value(
                &corpus_value.base,
            ) {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back_move_2(corpus_value.deref_move());
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(&self, ret: Ptr<VariantVariant>, mut prng: BitGenRef) {
        self.derived().init(ret, prng);
        let _corpus_val = rt::guard(ret);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                ret,
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        core::mem::forget(_corpus_val);
    }
}

impl DomainBaseI32ElementOfImpl {
    #[inline]
    pub unsafe fn get_random_value_i32_element_of_impl(&self, prng: BitGenRef) -> i32 {
        self.derived().get_value(Ptr::to(&mut self.derived().get_random_corpus_value(prng)))
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOrElementOfImplCorpusTypeVariantI32>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<OneOfImplI32>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        ret.construct_from_value_3(self.derived().init(prng));
    }

    #[inline]
    pub unsafe fn with_seeds(&self, seeds: Ptr<vector<i32, allocator<i32>>>) -> Ptr<OneOfImplI32> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value(seed);
            if !OptionalStorageBaseElementOfImplCorpusTypeVariantI32::has_value_2(&corpus_value.base) {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit_4(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit_4(seed, valid.p());
            }
            self.seeds.push_back_move(*corpus_value.deref_move());
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(
        &self,
        mut prng: BitGenRef,
    ) -> variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32> {
        let mut corpus_val = self.derived().init(prng);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                corpus_val.p(),
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        corpus_val
    }
}

impl DomainBaseU32ElementOfImpl {
    #[inline]
    pub unsafe fn get_random_value_u32(&self, prng: BitGenRef) -> u32 {
        self.derived().get_value(Ptr::to(&mut self.derived().get_random_corpus_value(prng)))
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOrElementOfImplCorpusTypeVariantU32>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<OneOfImplU32>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        ret.construct_from_value_3(self.derived().init(prng));
    }

    #[inline]
    pub unsafe fn with_seeds(&self, seeds: Ptr<vector<u32, allocator<u32>>>) -> Ptr<OneOfImplU32> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value(seed);
            if !OptionalStorageBaseElementOfImplCorpusTypeVariantU32::has_value_2(&corpus_value.base) {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit_4(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit_4(seed, valid.p());
            }
            self.seeds.push_back_move(*corpus_value.deref_move());
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(
        &self,
        mut prng: BitGenRef,
    ) -> variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32> {
        let mut corpus_val = self.derived().init(prng);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                corpus_val.p(),
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        corpus_val
    }
}

impl DomainBaseFuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn get_random_value_fuzz_ext_mul_pairwise_tree(&self, prng: BitGenRef) -> FuzzExtMulPairwiseTree {
        self.derived().get_value(Ptr::to(&mut Self::get_random_corpus_value(&*self.derived(), prng)))
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<OneOfImplExtMulPairwiseTreeClosure>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        ret.construct_from_value_4(Ptr::to(&mut self.derived().init(prng)));
    }

    #[inline]
    pub unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<FuzzExtMulPairwiseTree, allocator<FuzzExtMulPairwiseTree>>>,
    ) -> Ptr<OneOfImplExtMulPairwiseTreeClosure> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value(seed);
            if !OptionalStorageBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType::has_value_2(
                &corpus_value.base,
            ) {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut_3()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back(corpus_value.deref_move_3());
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(
        &self,
        mut prng: BitGenRef,
    ) -> variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType> {
        let mut corpus_val = self.derived().init(prng);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                corpus_val.p(),
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        corpus_val
    }
}

impl DomainBaseI8OneOfImpl {
    #[inline]
    pub unsafe fn get_random_value_i8(&self, prng: BitGenRef) -> i8 {
        self.derived().get_value(Ptr::to(&mut self.derived().get_random_corpus_value(prng)))
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOrI8>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<OneOfImplI8>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        ret.construct_from_value_3(self.derived().init(prng));
    }

    #[inline]
    pub unsafe fn with_seeds(&self, seeds: Ptr<vector<i8, allocator<i8>>>) -> Ptr<OneOfImplI8> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value(seed);
            if !OptionalStorageBaseI8Variant::has_value_2(&corpus_value.base) {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit_5(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit_5(seed, valid.p());
            }
            self.seeds.push_back_move(*corpus_value.deref_move());
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(
        &self,
        mut prng: BitGenRef,
    ) -> variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8> {
        let mut corpus_val = self.derived().init(prng);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                corpus_val.p(),
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        corpus_val
    }
}

impl DomainBaseConstructorOfClosureOneOfImpl {
    #[inline]
    pub unsafe fn get_random_value_constructor_of_closure_one_of_impl(&self, prng: BitGenRef) -> ValType {
        self.derived().get_value(Ptr::to(&mut self.derived().get_random_corpus_value(prng)))
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<OneOfImplConstructorOfClosure>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        ret.construct_from_value_4(Ptr::to(&mut self.derived().init(prng)));
    }

    #[inline]
    pub unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<ValType, allocator<ValType>>>,
    ) -> Ptr<OneOfImplConstructorOfClosure> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value(seed);
            if !OptionalStorageBaseElementOfImplCorpusTypeVariantVariant_2::has_value_2(&corpus_value.base) {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit_2(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut_3()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit_2(seed, valid.p());
            }
            self.seeds.push_back(corpus_value.deref_move_3());
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(
        &self,
        mut prng: BitGenRef,
    ) -> variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple> {
        let mut corpus_val = self.derived().init(prng);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                corpus_val.p(),
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        corpus_val
    }
}

impl<T: Copy, U: Copy, V: Copy, ValueType: Copy, CorpusType: Copy, W: Copy>
    DomainBase<ReversibleMapImpl<T, U, V, ValueType, CorpusType, W>, ValueType, CorpusType>
{
    #[inline]
    pub unsafe fn get_random_value_bit_gen_ref(&self, prng: BitGenRef) -> ValueType
    where
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        ReversibleMapImplGetValueClosure<T, U, V, ValueType, CorpusType, W>: Call_11<ValueType>,
        Self: WithSeedsValue<
                vector<ValueType, allocator<ValueType>>,
                ReversibleMapImpl<T, U, V, ValueType, CorpusType, W>,
            >,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
        ReversibleMapImpl<T, U, V, ValueType, CorpusType, W>:
            HasProbabilityToReturnSeed_2<ValueType, CorpusType> + Mutate<CorpusType>,
        optional<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>:
            ToBool + Deref<CorpusType>,
        ReversibleMapImplInitClosure<T, U, V>: CallWithInnerU32<V, CorpusType>,
        Ptr<W>: fast_hash::Get<V, V>,
    {
        self.derived().get_value(Ptr::to(&mut self.derived().get_random_corpus_value(prng)))
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<CorpusType>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<ReversibleMapImpl<T, U, V, ValueType, CorpusType, W>>>,
    ) where
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        Self: WithSeedsValue<
                vector<ValueType, allocator<ValueType>>,
                ReversibleMapImpl<T, U, V, ValueType, CorpusType, W>,
            >,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
        ReversibleMapImpl<T, U, V, ValueType, CorpusType, W>: HasProbabilityToReturnSeed_2<ValueType, CorpusType>,
        optional<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>:
            ToBool + Deref<CorpusType>,
        ReversibleMapImplInitClosure<T, U, V>: CallWithInnerU32<V, CorpusType>,
        Ptr<W>: fast_hash::Get<V, V>,
    {
        fuzztest_return_if_not_ok!(ctx, ret);
        ret.construct_from_value_3(self.derived().init(prng));
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(&self, mut prng: BitGenRef) -> CorpusType
    where
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        Self: WithSeedsValue<
                vector<ValueType, allocator<ValueType>>,
                ReversibleMapImpl<T, U, V, ValueType, CorpusType, W>,
            >,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
        ReversibleMapImpl<T, U, V, ValueType, CorpusType, W>:
            HasProbabilityToReturnSeed_2<ValueType, CorpusType> + Mutate<CorpusType>,
        optional<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>:
            ToBool + Deref<CorpusType>,
        ReversibleMapImplInitClosure<T, U, V>: CallWithInnerU32<V, CorpusType>,
        Ptr<W>: fast_hash::Get<V, V>,
    {
        let mut corpus_val = self.derived().init(prng);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            <ReversibleMapImpl<T, U, V, ValueType, CorpusType, W> as Mutate<CorpusType>>::mutate(
                &self.derived(),
                corpus_val.p(),
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        corpus_val
    }
}

impl DomainBaseGenericKind {
    #[inline]
    pub unsafe fn get_random_value_generic_kind_variant(
        &self,
        prng: BitGenRef,
    ) -> variant_3<__traits_2<GenericKind, u32>, UnionGenericKind> {
        self.derived().get_value(Ptr::to(&mut self.derived().get_random_corpus_value(prng)))
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOrElementOfImplCorpusTypeVariantU32>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<VariantOfImplGenericKind>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        ret.construct_from_value_3(self.derived().init(prng));
    }

    #[inline]
    pub unsafe fn with_seeds(&self, seeds: Ptr<VectorGenericKind>) -> Ptr<VariantOfImplGenericKind> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value(seed);
            if !OptionalStorageBaseElementOfImplCorpusTypeVariantU32::has_value_2(&corpus_value.base) {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit_2(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit_2(seed, valid.p());
            }
            self.seeds.push_back_move(*corpus_value.deref_move());
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(
        &self,
        mut prng: BitGenRef,
    ) -> variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32> {
        let mut corpus_val = self.derived().init(prng);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                corpus_val.p(),
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        corpus_val
    }
}

impl DomainBaseFunctionTypeVariant {
    #[inline]
    pub unsafe fn get_random_value_function_type(
        &self,
        ret: Ptr<variant_2<8, CopyAssignmentArrayType>>,
        prng: BitGenRef,
    ) {
        rt::temp!(t, VariantElementOfImplCorpusType);
        self.derived().get_value(ret, {
            self.derived().get_random_corpus_value(t.p(), prng);
            t.live()
        });
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<VariantElementOfImplCorpusType>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<VariantOfImplFunctionType>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        rt::object!(VariantElementOfImplCorpusType, t = self.derived().init(prng));
        ret.construct_from_value_2(t);
    }

    #[inline]
    pub unsafe fn with_seeds(&self, seeds: Ptr<VectorFunctionType>) -> Ptr<VariantOfImplFunctionType> {
        self.seeds.reserve_2(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            rt::object!(OptionalElementOfImplCorpusTypeVariantVariant, corpus_value = self.derived().from_value(seed));
            if !corpus_value
                .cast::<__optional_storage_base<
                    VariantElementOfImplCorpusType,
                    __optional_destruct_base<VariantElementOfImplCorpusType>,
                >>()
                .has_value()
            {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit_2(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value((*corpus_value).deref_mut_2()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit_2(seed, valid.p());
            }
            self.seeds.push_back_move_2((*corpus_value).deref_move_2());
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(&self, ret: Ptr<VariantElementOfImplCorpusType>, mut prng: BitGenRef) {
        self.derived().init(ret, prng);
        let _corpus_val = rt::guard(ret);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                ret,
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        core::mem::forget(_corpus_val);
    }
}

impl DomainBaseNumType {
    #[inline]
    pub unsafe fn get_random_value_num_type(&self, prng: BitGenRef) -> VariantNumType {
        self.derived().get_value(Ptr::to(&mut self.derived().get_random_corpus_value(prng)))
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<variant_2<8, CopyAssignmentElementOfImplCorpusType>>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<VariantOfImplNumType>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        ret.construct_from_value_4(Ptr::to(&mut self.derived().init(prng)));
    }

    #[inline]
    pub unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<VariantNumType, allocator<VariantNumType>>>,
    ) -> Ptr<VariantOfImplNumType> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value(seed);
            if !OptionalStorageBaseElementOfImplCorpusTypeVariant::has_value_2(&corpus_value.base) {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit_2(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut_2()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit_2(seed, valid.p());
            }
            self.seeds.push_back(corpus_value.deref_move());
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(
        &self,
        mut prng: BitGenRef,
    ) -> variant_2<8, CopyAssignmentElementOfImplCorpusType> {
        let mut corpus_val = self.derived().init(prng);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                corpus_val.p(),
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        corpus_val
    }
}

impl DomainBase<InGrammarImpl, string, ASTNode> {
    #[inline]
    pub unsafe fn get_random_value_pattern_node(&self, ret: Ptr<string>, prng: BitGenRef) {
        rt::temp!(t, ASTNode);
        self.derived().get_value(ret, {
            self.derived().get_random_corpus_value(t.p(), prng);
            t.live()
        });
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<ASTNode>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<InGrammarImpl>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        rt::object!(ASTNode, t = self.derived().init(prng));
        ret.construct_from_value_2(t);
    }

    #[inline]
    pub unsafe fn with_seeds(&self, seeds: Ptr<vector<string, allocator<string>>>) -> Ptr<InGrammarImpl> {
        self.seeds.reserve_2(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            rt::object!(OptionalASTNode, mut corpus_value = self.derived().from_value(seed));
            if !__optional_storage_base::<ASTNode, __optional_destruct_base<ASTNode>>::has_value(&corpus_value.base) {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit_6(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit_6(seed, valid.p());
            }
            self.seeds.push_back_move_2(corpus_value.deref_move());
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(&self, ret: Ptr<ASTNode>, mut prng: BitGenRef) {
        self.derived().init(ret, prng);
        let _corpus_val = rt::guard(ret);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                ret,
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        core::mem::forget(_corpus_val);
    }
}

impl DomainBaseF64 {
    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<f64>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<ArbitraryImplF64>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        ret.construct_from_value_3(self.derived().init(prng));
    }

    #[inline]
    pub unsafe fn with_seeds(&self, seeds: Ptr<vector<f64, allocator<f64>>>) -> Ptr<ArbitraryImplF64> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value(*seed);
            if !corpus_value.has_value() {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit_f64(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit_f64(seed, valid.p());
            }
            self.seeds.push_back_move(*corpus_value.deref_move());
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn get_random_corpus_value(&self, mut prng: BitGenRef) -> f64 {
        let mut corpus_val = self.derived().init(prng);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                corpus_val.p(),
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        corpus_val
    }

    #[inline]
    pub unsafe fn report_bad_seed_and_exit_f64(seed: Ptr<f64>, status: Ptr<Status>) {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".p())),
                {
                    status.to_string(t.p(), status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        type_support::autodetect_type_printer().print_user_value_f64(
            *seed,
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c"}\n".p())));
        exit(1)
    }
}

impl<ValueType: Copy, T: Copy, U: Copy>
    DomainBase<AssociativeContainerOfImpl<ValueType, T, U>, ValueType, list<U, allocator<U>>>
{
    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<list<U, allocator<U>>>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<AssociativeContainerOfImpl<ValueType, T, U>>>,
    ) where
        optional<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >: rt::Destroy,
        list<U, allocator<U>>: rt::Destroy,
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        __split_buffer<list<U, allocator<U>>>: rt::Destroy,
        __list_imp<U, allocator<U>>: CreateNode<U, U, Ptr<U>> + DeleteNode<U, ()>,
        AssociativeContainerOfImpl<ValueType, T, U>:
            Grow<U> + HasProbabilityToReturnSeed<ValueType, list<U, allocator<U>>>,
        ContainerOfImplBase<AssociativeContainerOfImpl<ValueType, T, U>, ValueType, T, list<U, allocator<U>>>:
            aggregate_of_impl::FromValue<U, ValueType> + aggregate_of_impl::ValidateCorpusValue<list<U, allocator<U>>>,
        Self: ReportBadSeedAndExit<ValueType>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
    {
        fuzztest_return_if_not_ok!(ctx, ret);
        rt::object!(list<U, allocator<U>>, t = self.derived().init(prng));
        ret.construct_from_value_2(t);
    }

    #[inline]
    pub unsafe fn get_random_corpus_value<const N: bool>(&self, ret: Ptr<list<U, allocator<U>>>, mut prng: BitGenRef)
    where
        optional<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >: rt::Destroy,
        list<U, allocator<U>>: rt::Destroy,
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        __split_buffer<list<U, allocator<U>>>: rt::Destroy,
        __list_imp<U, allocator<U>>: CreateNode<U, U, Ptr<U>> + DeleteNode<U, ()>,
        AssociativeContainerOfImpl<ValueType, T, U>:
            Grow<U> + HasProbabilityToReturnSeed<ValueType, list<U, allocator<U>>> + MutateElementWithVal<U>,
        ContainerOfImplBase<AssociativeContainerOfImpl<ValueType, T, U>, ValueType, T, list<U, allocator<U>>>:
            aggregate_of_impl::FromValue<U, ValueType> + aggregate_of_impl::ValidateCorpusValue<list<U, allocator<U>>>,
        Self: ReportBadSeedAndExit<ValueType>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
    {
        self.derived().init(ret, prng);
        let _corpus_val = rt::guard(ret);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate::<N>(
                ret,
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        core::mem::forget(_corpus_val);
    }
}

impl DomainBaseConstructorOfClosure {
    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<tuple<i32, i32, tuple_1_2>>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<MapImplI32InRangeImpl>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        ret.construct_from_value_3(self.derived().init::<272>(prng));
    }

    #[inline]
    pub unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
    ) -> Ptr<MapImplI32InRangeImpl> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value(seed);
            if !corpus_value.base.base.base.base.base.has_value() {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back_move(*corpus_value.deref_move_2());
        }
        self.derived()
    }
}

impl DomainBase<MapImplSharedFlag, RefType, crate::lib::tuple::TupleElementOfImplCorpusTypeVariant> {
    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<MapImplSharedFlag>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        ret.construct_from_value_4(Ptr::to(&mut self.derived().init::<352>(prng)));
    }

    #[inline]
    pub unsafe fn with_seeds(&self, seeds: Ptr<vector<RefType, allocator<RefType>>>) -> Ptr<MapImplSharedFlag> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value(seed);
            if !__optional_storage_base::<
                crate::lib::tuple::TupleElementOfImplCorpusTypeVariant,
                OptionalDestructBaseTrue<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>,
            >::has_value_2(&corpus_value.base)
            {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit_2(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut_2()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit_2(seed, valid.p());
            }
            self.seeds.push_back(corpus_value.deref_move());
        }
        self.derived()
    }
}

impl DomainBase<MapImplNumTypeVariant, ValType, TupleElementOfImplCorpusTypeVariant> {
    #[inline]
    pub unsafe fn init_with_traversal_ctx_constructor_of_closure(
        &self,
        ret: Ptr<StatusOr<TupleElementOfImplCorpusTypeVariant>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<MapImplNumTypeVariant>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        ret.construct_from_value_4(Ptr::to(&mut self.derived().init(prng)));
    }

    #[inline]
    pub unsafe fn with_seeds(&self, seeds: Ptr<vector<ValType, allocator<ValType>>>) -> Ptr<MapImplNumTypeVariant> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value(seed);
            if !__optional_storage_base::<
                TupleElementOfImplCorpusTypeVariant,
                OptionalDestructBaseTrue<TupleElementOfImplCorpusTypeVariant>,
            >::has_value_2(&corpus_value.base)
            {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit_2(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut_2()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit_2(seed, valid.p());
            }
            self.seeds.push_back(corpus_value.deref_move());
        }
        self.derived()
    }
}

impl<Derived: Copy, ValueType: Copy, T: Copy> DomainBase<Derived, ValueType, ValueType, T, T> {
    /// Default GetValue and FromValue functions for !has_custom_corpus_type
    /// domains.
    #[inline]
    pub unsafe fn get_value(&self, v: ValueType) -> ValueType { v }

    #[inline]
    pub unsafe fn from_value(&self, v: ValueType) -> optional_2<ValueType> { optional_2::from_value_2(v) }

    #[inline]
    pub unsafe fn parse_corpus(&self, obj: Ptr<IRObject>) -> optional_2<ValueType>
    where
        IRObject: ToCorpus<ValueType>,
    {
        <IRObject as ToCorpus<ValueType>>::to_corpus(&obj)
    }

    #[inline]
    pub unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: ValueType)
    where
        IRObject: serialization::New<ValueType>,
    {
        IRObject::from_corpus::<ValueType>(ret, v);
    }
}

impl<ValueType: Copy, const N: i32, T: Copy, U: Copy, CorpusType: Copy, V: Copy>
    DomainBase<AggregateOfImpl<ValueType, N, T, U, CorpusType, V>, ValueType, CorpusType>
{
    #[inline]
    pub unsafe fn with_seeds_vector<W: Copy, X: Copy>(
        &self,
        seeds: Ptr<vector<ValueType, allocator<ValueType>>>,
    ) -> Ptr<AggregateOfImpl<ValueType, N, T, U, CorpusType, V>>
    where
        __split_buffer<CorpusType>: rt::Destroy,
        optional<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>: rt::Destroy,
        Ptr<CorpusType>: ConstructAtChunkSourceChunk<Ptr<CorpusType>, CorpusType, 0, 0, false> + DestroyAt<()>,
        AggregateOfImpl<ValueType, N, T, U, CorpusType, V>:
            container_of_impl::ValidateCorpusValueCopyableAny<CorpusType>,
        AggregateOfImplFromValueClosure<ValueType, AggregateOfImpl<ValueType, N, T, U, CorpusType, V>>:
            CallWithUsize_4<CorpusType, W, X>,
        AutodetectAggregatePrinter: PrintUserValue<ValueType>,
    {
        self.seeds.reserve_2(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            rt::object!(optional<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>, mut corpus_value = self.derived().from_value::<W, X>(seed));
            if !corpus_value.base.has_value() {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid => <AggregateOfImpl<ValueType, N, T, U, CorpusType, V> as container_of_impl::ValidateCorpusValueCopyableAny<CorpusType>>::validate_corpus_value(&self.derived(), valid.p(), corpus_value.deref_mut()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back_move_2(corpus_value.deref_move());
        }
        self.derived()
    }
}

impl DomainBaseI32TupleI32 {
    #[inline]
    pub unsafe fn with_seeds_i32(
        &self,
        seeds: Ptr<vector<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>>,
    ) -> Ptr<AggregateOfImplU8SequenceContainerOfImplBool> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            rt::object!(OptionalI32TupleBool, mut corpus_value = self.derived().from_value_i32_tuple(seed));
            if !__optional_storage_base::<TupleI32I32U8Allocator, __optional_destruct_base<TupleI32I32U8Allocator>>::has_value(&corpus_value.base) {
                rt::object!(Status, t = invalid_argument_error(string_view::of(c"Seed could not be converted to the internal corpus value"), SourceLocation::current(rt::zeroed!(PrivateTag), 190, c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p())));
                Self::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back(corpus_value.deref_move());
        }
        self.derived()
    }
}

impl DomainBaseI32TupleU8 {
    #[inline]
    pub unsafe fn with_seeds_i32(
        &self,
        seeds: Ptr<vector<TupleI32I32U8, allocator<TupleI32I32U8>>>,
    ) -> Ptr<AggregateOfImplU8SequenceContainerOfImplI32> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            rt::object!(OptionalI32TupleU8, mut corpus_value = self.derived().from_value_i32(seed));
            if !__optional_storage_base::<TupleI32I32U8, __optional_destruct_base<TupleI32I32U8>>::has_value(
                &corpus_value.base,
            ) {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back(corpus_value.deref_move());
        }
        self.derived()
    }
}

impl<ValueType: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    DomainBase<
        AggregateOfImpl<
            ValueType,
            { RequireCustomCorpusType::No as i32 },
            SequenceContainerOfImpl<
                T,
                InRangeImpl<U>,
                T,
                ContainerDictionary<T>,
                optional<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            V,
            ValueType,
            W,
        >,
        ValueType,
        ValueType,
        vector<ValueType, allocator<ValueType>>,
        vector<ValueType, allocator<ValueType>>,
    >
{
    #[inline]
    pub unsafe fn with_seeds_tuple(
        &self,
        seeds: Ptr<vector<ValueType, allocator<ValueType>>>,
    ) -> Ptr<
        AggregateOfImpl<
            ValueType,
            { RequireCustomCorpusType::No as i32 },
            SequenceContainerOfImpl<
                T,
                InRangeImpl<U>,
                T,
                ContainerDictionary<T>,
                optional<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            V,
            ValueType,
            W,
        >,
    >
    where
        __split_buffer<ValueType>: rt::Destroy,
        optional<ValueType, __optional_move_base<ValueType, __optional_destruct_base<ValueType>>>: rt::Destroy,
        ValueType: NewWithZone<Ptr<ValueType>, false, (), (), (), false>,
        AggregateOfImpl<
            ValueType,
            { RequireCustomCorpusType::No as i32 },
            SequenceContainerOfImpl<
                T,
                InRangeImpl<U>,
                T,
                ContainerDictionary<T>,
                optional<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            V,
            ValueType,
            W,
        >: container_of_impl::ValidateCorpusValueCopyableAny<ValueType>,
        Ptr<ValueType>: ConstructAtChunkSourceChunk<Ptr<ValueType>, ValueType, 0, 0, false>,
        AutodetectAggregatePrinter: PrintUserValue<ValueType>,
    {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            rt::object!(optional<ValueType, __optional_move_base<ValueType, __optional_destruct_base<ValueType>>>, mut corpus_value = self.derived().from_value_tuple(seed));
            if !corpus_value.base.has_value() {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid => <AggregateOfImpl<ValueType, { RequireCustomCorpusType::No as i32 }, SequenceContainerOfImpl<T, InRangeImpl<U>, T, ContainerDictionary<T>, optional<DictionaryEntry<T>, __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>>>, V, ValueType, W> as container_of_impl::ValidateCorpusValueCopyableAny<ValueType>>::validate_corpus_value(&self.derived(), valid.p(), corpus_value.deref_mut()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back(corpus_value.deref_move());
        }
        self.derived()
    }
}

impl<ValueType: Copy, const N: i32, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    DomainBase<AggregateOfImpl3<ValueType, N, T, U, V, W, X, Y>, ValueType, tuple<W, X, Y>>
{
    #[inline]
    pub unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<ValueType, allocator<ValueType>>>,
    ) -> Ptr<AggregateOfImpl3<ValueType, N, T, U, V, W, X, Y>>
    where
        __split_buffer<tuple<W, X, Y>>: rt::Destroy,
        optional<tuple<W, X, Y>, __optional_move_base<tuple<W, X, Y>, __optional_destruct_base<tuple<W, X, Y>>>>:
            rt::Destroy,
        Ptr<tuple<W, X, Y>>: ConstructAtChunkSourceChunk<Ptr<tuple<W, X, Y>>, tuple<W, X, Y>, 0, 0, false>,
        __tuple_impl_3<W, X, Y>: Destroy_2,
        AggregateOfImplFromValueClosure<ValueType, AggregateOfImpl3<ValueType, N, T, U, V, W, X, Y>>:
            CallWith2Values_4<W, X, Y>,
        Self: ReportBadSeedAndExit<ValueType>,
        AggregateOfImplValidateCorpusValueClosure<AggregateOfImpl3<ValueType, N, T, U, V, W, X, Y>, tuple<W, X, Y>>:
            CallWith2Values_2,
    {
        self.seeds.reserve_2(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            rt::object!(optional<tuple<W, X, Y>, __optional_move_base<tuple<W, X, Y>, __optional_destruct_base<tuple<W, X, Y>>>>, mut corpus_value = self.derived().from_value(seed));
            if !corpus_value.base.has_value() {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut_2()));
            if !valid.ok() {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back_move_2(corpus_value.deref_move_2());
        }
        self.derived()
    }
}

impl DomainBaseStringTupleVoid {
    #[inline]
    pub unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>>,
    ) -> Ptr<AggregateOfImplStringStringBasicString> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            rt::object!(OptionalStringTupleI8, mut corpus_value = self.derived().from_value_string(seed));
            if !__optional_storage_base::<TupleStringBasicStringI8, __optional_destruct_base<TupleStringBasicStringI8>>::has_value(&corpus_value.base) {
                rt::object!(Status, t = invalid_argument_error(string_view::of(c"Seed could not be converted to the internal corpus value"), SourceLocation::current(rt::zeroed!(PrivateTag), 190, c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p())));
                Self::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back(corpus_value.deref_move());
        }
        self.derived()
    }
}

impl<ValueType: Copy, const N: i32, T: Copy, CorpusType: Copy, U: Copy>
    DomainBase<AggregateOfImpl1<ValueType, N, T, CorpusType, U>, ValueType, CorpusType>
{
    #[inline]
    pub unsafe fn with_seeds_vector(
        &self,
        seeds: Ptr<vector<ValueType, allocator<ValueType>>>,
    ) -> Ptr<AggregateOfImpl1<ValueType, N, T, CorpusType, U>>
    where
        __split_buffer<CorpusType>: rt::Destroy,
        optional<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>: rt::Destroy,
        Ptr<CorpusType>: ConstructAtChunkSourceChunk<Ptr<CorpusType>, CorpusType, 0, 0, false> + DestroyAt<()>,
        AggregateOfImplFromValueClosure<ValueType, AggregateOfImpl1<ValueType, N, T, CorpusType, U>>:
            Call_18<CorpusType>,
        AggregateOfImpl1<ValueType, N, T, CorpusType, U>: ValidateCorpusValue<CorpusType>,
        AutodetectAggregatePrinter: PrintUserValue<ValueType>,
    {
        self.seeds.reserve_2(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            rt::object!(optional<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>, mut corpus_value = self.derived().from_value(seed));
            if !corpus_value.base.has_value() {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid => <AggregateOfImpl1<ValueType, N, T, CorpusType, U> as ValidateCorpusValue<CorpusType>>::validate_corpus_value(&self.derived(), valid.p(), corpus_value.deref_mut()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back_move_2(corpus_value.deref_move());
        }
        self.derived()
    }
}

impl DomainBase<AggregateOfImplModuleGraphSpec, TupleModuleGraphSpec, TupleU8Tuple> {
    #[inline]
    pub unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<TupleModuleGraphSpec, allocator<TupleModuleGraphSpec>>>,
    ) -> Ptr<AggregateOfImplModuleGraphSpec> {
        self.seeds.reserve_2(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            rt::object!(OptionalU8TupleTuple, mut corpus_value = self.derived().from_value(seed));
            if !__optional_storage_base::<TupleU8Tuple, __optional_destruct_base<TupleU8Tuple>>::has_value(
                &corpus_value.base,
            ) {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut_2()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back_move_2(corpus_value.deref_move_2());
        }
        self.derived()
    }
}

impl DomainBaseWasmOpcodeWasmOpcode {
    #[inline]
    pub unsafe fn with_seeds_wasm_opcode(
        &self,
        seeds: Ptr<vector<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>>,
    ) -> Ptr<AggregateOfImplSimd128DomainFuzzBinopOp> {
        self.seeds.reserve_2(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            rt::object!(OptionalElementOfImplCorpusTypeTupleCopyableAny_3, mut corpus_value = self.derived().from_value(seed));
            if !OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAnyElementOfImplCorpusType::has_value(
                &corpus_value.base,
            ) {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back_move_2(corpus_value.deref_move());
        }
        self.derived()
    }
}

impl DomainBase<AggregateOfImplYes, ArrayType, TupleElementOfImplCorpusTypeTuple> {
    #[inline]
    pub unsafe fn with_seeds(&self, seeds: Ptr<vector<ArrayType, allocator<ArrayType>>>) -> Ptr<AggregateOfImplYes> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value_2(seed);
            if !__optional_storage_base::<
                TupleElementOfImplCorpusTypeTuple,
                OptionalDestructBaseTrue<TupleElementOfImplCorpusTypeTuple>,
            >::has_value_2(&corpus_value.base)
            {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut_3()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back(corpus_value.deref_move_3());
        }
        self.derived()
    }
}

impl DomainBase<AggregateOfImplConstructorOfClosure, FieldType, TupleElementOfImplCorpusTypeVariantVariant> {
    #[inline]
    pub unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<FieldType, allocator<FieldType>>>,
    ) -> Ptr<AggregateOfImplConstructorOfClosure> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value_2(seed);
            if !__optional_storage_base::<
                TupleElementOfImplCorpusTypeVariantVariant,
                OptionalDestructBaseTrue<TupleElementOfImplCorpusTypeVariantVariant>,
            >::has_value_2(&corpus_value.base)
            {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut_3()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back(corpus_value.deref_move_3());
        }
        self.derived()
    }
}

impl DomainBase<AggregateOfImpl_2, NumType, tuple_1_3> {
    #[inline]
    pub unsafe fn with_seeds(&self, seeds: Ptr<vector<NumType, allocator<NumType>>>) -> Ptr<AggregateOfImpl_2> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value_2(seed);
            if !corpus_value.base.base.base.base.base.has_value() {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back_move(*corpus_value.deref_move_2());
        }
        self.derived()
    }
}

impl<Derived: Copy, ValueType: Copy, T: Copy> DomainBase<Derived, ValueType, list<T, allocator<T>>> {
    #[inline]
    pub unsafe fn with_seeds<U: Copy>(&self, seeds: Ptr<vector<ValueType, allocator<ValueType>>>) -> Ptr<Derived>
    where
        __split_buffer<list<T, allocator<T>>>: rt::Destroy,
        optional<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >: rt::Destroy,
        __list_imp<T, allocator<T>>: DeleteNode<T, ()>,
        ContainerOfImplBase<Derived, ValueType, U, list<T, allocator<T>>>:
            aggregate_of_impl::FromValue<T, ValueType> + aggregate_of_impl::ValidateCorpusValue<list<T, allocator<T>>>,
        Self: ReportBadSeedAndExit<ValueType>,
    {
        self.seeds.reserve_2(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            rt::object!(optional<list<T, allocator<T>>, __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>>, mut corpus_value => <ContainerOfImplBase<Derived, ValueType, U, list<T, allocator<T>>> as aggregate_of_impl::FromValue<T, ValueType>>::from_value(&self.derived().cast::<ContainerOfImplBase<Derived, ValueType, U, list<T, allocator<T>>>>(), corpus_value.p(), seed));
            if !corpus_value.base.has_value() {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid => <ContainerOfImplBase<Derived, ValueType, U, list<T, allocator<T>>> as aggregate_of_impl::ValidateCorpusValue<list<T, allocator<T>>>>::validate_corpus_value(&self.derived().cast::<ContainerOfImplBase<Derived, ValueType, U, list<T, allocator<T>>>>(), valid.p(), corpus_value.deref_mut()));
            if !valid.ok() {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back_move_2(corpus_value.deref_move());
        }
        self.derived()
    }
}

impl DomainBaseBoolElementOfImpl {
    #[inline]
    pub unsafe fn with_seeds(&self, seeds: Ptr<VectorBool>) -> Ptr<ElementOfImpl<bool, VectorBool>> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        let begin = seeds.begin();
        let end = seeds.end();
        while !bit_reference::eq(begin, end) {
            {
                let seed = begin.deref();
                let corpus_value = self.derived().from_value(seed);
                if !corpus_value.has_value() {
                    rt::object!(
                        Status,
                        t = invalid_argument_error(
                            string_view::of(c"Seed could not be converted to the internal corpus value"),
                            SourceLocation::current(
                                rt::zeroed!(PrivateTag),
                                190,
                                c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                            )
                        )
                    );
                    Self::report_bad_seed_and_exit_5(seed.p(), t);
                }
                rt::object!(Status, mut valid = self.derived().validate_corpus_value(*corpus_value.deref_mut()));
                if !valid.ok() {
                    Self::report_bad_seed_and_exit_5(seed.p(), valid.p());
                }
                self.seeds.push_back_move(*corpus_value.deref_move());
            }
            begin.inc();
        }
        self.derived()
    }
}

impl<ValueType: Copy> DomainBase<FilterImpl<ValueType>, ValueType, CopyableAny> {
    #[inline]
    pub unsafe fn with_seeds<T: Copy, U: Copy>(
        &self,
        seeds: Ptr<vector<ValueType, allocator<ValueType>>>,
    ) -> Ptr<FilterImpl<ValueType>>
    where
        FilterImpl<ValueType>: ValidateCorpusValueCopyableAny,
    {
        self.seeds.reserve_2(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            rt::object!(OptionalCopyableAny, mut corpus_value = self.derived().from_value::<T, U>(seed));
            if !corpus_value.base.has_value() {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit_2(seed, t);
            }
            rt::object!(Status, mut valid => <FilterImpl<ValueType> as ValidateCorpusValueCopyableAny>::validate_corpus_value(&self.derived(), valid.p(), corpus_value.deref_mut()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit_2(seed, valid.p());
            }
            self.seeds.push_back_move_2(corpus_value.deref_move());
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn get_random_corpus_value<T: Copy, U: Copy>(&self, ret: Ptr<CopyableAny>, mut prng: BitGenRef)
    where
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        FilterImpl<ValueType>: ValidateCorpusValueCopyableAny + HasProbabilityToReturnSeed_9 + RunFilter,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
    {
        self.derived().init::<T, U>(ret, prng);
        let _corpus_val = rt::guard(ret);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate(
                ret,
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        core::mem::forget(_corpus_val);
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_6<T: Copy, U: Copy>(
        &self,
        ret: Ptr<OptionalCopyableAny>,
        mut prng: BitGenRef,
    ) where
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        FilterImpl<ValueType>: ValidateCorpusValueCopyableAny + HasProbabilityToReturnSeed_9,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
    {
        if !eq(self.seed_provider.p(), Ptr::null()) {
            {
                rt::object!(vector<ValueType, allocator<ValueType>>, t = invoke_fn::<vector<ValueType, allocator<ValueType>>>(self.seed_provider.p()));
                self.with_seeds::<T, U>(t);
            }
            self.seed_provider.assign_ptrrtcvoid(Ptr::null());
        }
        if self.seeds.empty() || !bernoulli(prng.p(), <FilterImpl<ValueType> as HasProbabilityToReturnSeed_9>::value())
        {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
            return;
        }
        *ret.m() = OptionalCopyableAny::from_value_copyable_any(self.seeds.index_mut(uniform_bit_gen_ref_u32(
            prng.p(),
            0,
            self.seeds.size(),
        )));
    }
}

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
    pub unsafe fn with_seeds_vector(
        &self,
        seeds: Ptr<vector<ValueType, allocator<ValueType>>>,
    ) -> Ptr<MapImpl<T, U, ValueType, CorpusType, V, vector<ValueType, allocator<ValueType>>>>
    where
        __split_buffer<CorpusType>: rt::Destroy,
        Self: ReportBadSeedAndExit<ValueType>,
        MapImpl<T, U, ValueType, CorpusType, V, vector<ValueType, allocator<ValueType>>>:
            container_of_impl::ValidateCorpusValue<CorpusType>,
        Ptr<CorpusType>: ConstructAtChunkSourceChunk<CorpusType, CorpusType, 0, 0, false>,
    {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value(seed);
            if !corpus_value.base.has_value() {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid => <MapImpl<T, U, ValueType, CorpusType, V, vector<ValueType, allocator<ValueType>>> as container_of_impl::ValidateCorpusValue<CorpusType>>::validate_corpus_value(&self.derived(), valid.p(), corpus_value.deref_mut()));
            if !valid.ok() {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back_move(*corpus_value.deref_move_2());
        }
        self.derived()
    }
}

impl DomainBase<MapImplStringBasicString, Value, TupleStringBasicStringI8> {
    #[inline]
    pub unsafe fn with_seeds(&self, seeds: Ptr<vector<Value, allocator<Value>>>) -> Ptr<MapImplStringBasicString> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            rt::object!(OptionalStringTupleI8, mut corpus_value = self.derived().from_value_2(seed));
            if !__optional_storage_base::<TupleStringBasicStringI8, __optional_destruct_base<TupleStringBasicStringI8>>::has_value(&corpus_value.base) {
                rt::object!(Status, t = invalid_argument_error(string_view::of(c"Seed could not be converted to the internal corpus value"), SourceLocation::current(rt::zeroed!(PrivateTag), 190, c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p())));
                Self::report_bad_seed_and_exit_2(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit_2(seed, valid.p());
            }
            self.seeds.push_back(corpus_value.deref_move());
        }
        self.derived()
    }
}

impl<ValueType: Copy>
    DomainBase<
        MapImpl<
            ArbitraryBytesClosure<ValueType>,
            OneOfImplI8,
            ValueType,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<ValueType, allocator<ValueType>>,
        >,
        ValueType,
        TupleI8Variant,
        vector<TupleI8Variant, allocator<TupleI8Variant>>,
        vector<ValueType, allocator<ValueType>>,
    >
{
    #[inline]
    pub unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<ValueType, allocator<ValueType>>>,
    ) -> Ptr<
        MapImpl<
            ArbitraryBytesClosure<ValueType>,
            OneOfImplI8,
            ValueType,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<ValueType, allocator<ValueType>>,
        >,
    >
    where
        IntegralPrinter: PrintUserValueI32<ValueType>,
        MapImpl<
            ArbitraryBytesClosure<ValueType>,
            OneOfImplI8,
            ValueType,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<ValueType, allocator<ValueType>>,
        >: container_of_impl::ValidateCorpusValue<TupleI8Variant>,
    {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value(seed);
            if !corpus_value.base.has_value_2() {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit_4(seed, t);
            }
            rt::object!(Status, mut valid => <MapImpl<ArbitraryBytesClosure<ValueType>, OneOfImplI8, ValueType, TupleI8Variant, TupleOneOfImpl<OneOfImplI8>, vector<ValueType, allocator<ValueType>>> as container_of_impl::ValidateCorpusValue<TupleI8Variant>>::validate_corpus_value(&self.derived(), valid.p(), corpus_value.deref_mut_2()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit_4(seed, valid.p());
            }
            self.seeds.push_back_move(*corpus_value.deref_move());
        }
        self.derived()
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_6(&self, mut prng: BitGenRef) -> OptionalI8Tuple_2
    where
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        IntegralPrinter: PrintUserValueI32<ValueType>,
        MapImpl<
            ArbitraryBytesClosure<ValueType>,
            OneOfImplI8,
            ValueType,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<ValueType, allocator<ValueType>>,
        >: container_of_impl::ValidateCorpusValue<TupleI8Variant> + HasProbabilityToReturnSeed_6,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
    {
        if !eq(self.seed_provider.p(), Ptr::null()) {
            {
                rt::object!(vector<ValueType, allocator<ValueType>>, t = invoke_fn::<vector<ValueType, allocator<ValueType>>>(self.seed_provider.p()));
                self.with_seeds(t);
            }
            self.seed_provider.assign_ptrrtcvoid(Ptr::null());
        }
        if self.seeds.empty()
            || !bernoulli(
                prng.p(),
                <MapImpl<
                    ArbitraryBytesClosure<ValueType>,
                    OneOfImplI8,
                    ValueType,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<ValueType, allocator<ValueType>>,
                > as HasProbabilityToReturnSeed_6>::value(),
            )
        {
            return OptionalI8Tuple_2::from_nullopt_t(NULLOPT);
        }
        OptionalI8Tuple_2::from_value_4(*self.seeds.index_mut(uniform_bit_gen_ref_u32(prng.p(), 0, self.seeds.size())))
    }
}

impl DomainBaseArbitraryBinopStructureClosure {
    #[inline]
    pub unsafe fn with_seeds(&self, seeds: Ptr<VectorBool>) -> Ptr<MapImplI32> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        let begin = seeds.begin();
        let end = seeds.end();
        while !bit_reference::eq(begin, end) {
            {
                let seed = begin.deref();
                let corpus_value = self.derived().from_value(seed.p());
                if !corpus_value.base.base.base.base.base.has_value() {
                    rt::object!(
                        Status,
                        t = invalid_argument_error(
                            string_view::of(c"Seed could not be converted to the internal corpus value"),
                            SourceLocation::current(
                                rt::zeroed!(PrivateTag),
                                190,
                                c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                            )
                        )
                    );
                    Self::report_bad_seed_and_exit_5(seed.p(), t);
                }
                rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut()));
                if !valid.ok() {
                    Self::report_bad_seed_and_exit_5(seed.p(), valid.p());
                }
                self.seeds.push_back_move(*corpus_value.deref_move_2());
            }
            begin.inc();
        }
        self.derived()
    }
}

impl<ValueType: Copy, T: Copy, U: Copy, CorpusType: Copy, V: Copy>
    DomainBase<MapImpl<Option<unsafe fn(*mut ValueType, *const T)>, U, ValueType, CorpusType, V>, ValueType, CorpusType>
{
    #[inline]
    pub unsafe fn with_seeds_vector_2(
        &self,
        seeds: Ptr<vector<ValueType, allocator<ValueType>>>,
    ) -> Ptr<MapImpl<Option<unsafe fn(*mut ValueType, *const T)>, U, ValueType, CorpusType, V>>
    where
        __split_buffer<CorpusType>: rt::Destroy,
        optional<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>: rt::Destroy,
        Ptr<CorpusType>: ConstructAtChunkSourceChunk<Ptr<CorpusType>, CorpusType, 0, 0, false> + DestroyAt<()>,
        Self: ReportBadSeedAndExit<ValueType>,
        MapImpl<Option<unsafe fn(*mut ValueType, *const T)>, U, ValueType, CorpusType, V>:
            container_of_impl::ValidateCorpusValue<CorpusType>,
    {
        self.seeds.reserve_2(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            rt::object!(optional<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>, mut corpus_value = self.derived().from_value_2(seed));
            if !corpus_value.base.has_value() {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid => <MapImpl<Option<unsafe fn(*mut ValueType, *const T)>, U, ValueType, CorpusType, V> as container_of_impl::ValidateCorpusValue<CorpusType>>::validate_corpus_value(&self.derived(), valid.p(), corpus_value.deref_mut()));
            if !valid.ok() {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back_move_2(corpus_value.deref_move());
        }
        self.derived()
    }
}

impl DomainBase<ReversibleMapImplArbitraryFloat32Closure, Float32, tuple_1_4> {
    #[inline]
    pub unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<Float32, allocator<Float32>>>,
    ) -> Ptr<ReversibleMapImplArbitraryFloat32Closure> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value(*seed);
            if !corpus_value.base.base.base.base.base.has_value() {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit_3(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit_3(seed, valid.p());
            }
            self.seeds.push_back_move(*corpus_value.deref_move_2());
        }
        self.derived()
    }
}

impl DomainBaseArbitrarySimdClosure {
    #[inline]
    pub unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<Simd128, allocator<Simd128>>>,
    ) -> Ptr<ReversibleMapImplArbitrarySimdClosure> {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            let corpus_value = self.derived().from_value(*seed);
            if !OptionalStorageBaseI32TupleArray::has_value_2(&corpus_value.base) {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                Self::report_bad_seed_and_exit_3(seed, t);
            }
            rt::object!(Status, mut valid = self.derived().validate_corpus_value(corpus_value.deref_mut_2()));
            if !valid.ok() {
                Self::report_bad_seed_and_exit_3(seed, valid.p());
            }
            self.seeds.push_back_move(*corpus_value.deref_move());
        }
        self.derived()
    }
}

impl<ValueType: Copy, T: Copy>
    DomainBase<
        SequenceContainerOfImpl<
            ValueType,
            T,
            ValueType,
            ContainerDictionary<ValueType>,
            optional<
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
    pub unsafe fn with_seeds_vector(
        &self,
        seeds: Ptr<vector<ValueType, allocator<ValueType>>>,
    ) -> Ptr<
        SequenceContainerOfImpl<
            ValueType,
            T,
            ValueType,
            ContainerDictionary<ValueType>,
            optional<
                DictionaryEntry<ValueType>,
                __optional_move_base<DictionaryEntry<ValueType>, __optional_destruct_base<DictionaryEntry<ValueType>>>,
            >,
        >,
    >
    where
        __split_buffer<ValueType>: rt::Destroy,
        optional<ValueType, __optional_move_base<ValueType, __optional_destruct_base<ValueType>>>: rt::Destroy,
        ContainerOfImplBase<
            SequenceContainerOfImpl<
                ValueType,
                T,
                ValueType,
                ContainerDictionary<ValueType>,
                optional<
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
            optional<
                DictionaryEntry<ValueType>,
                __optional_move_base<DictionaryEntry<ValueType>, __optional_destruct_base<DictionaryEntry<ValueType>>>,
            >,
        >: FromValue<ValueType> + aggregate_of_impl::ValidateCorpusValue<ValueType>,
        Self: ReportBadSeedAndExit<ValueType>,
        Ptr<ValueType>: ConstructAtChunkSourceChunk<Ptr<ValueType>, ValueType, 0, 0, false>,
    {
        self.seeds.reserve(self.seeds.size().wrapping_add(seeds.size()));
        for seed in rt::each(seeds.begin().__i, seeds.end().__i) {
            rt::object!(optional<ValueType, __optional_move_base<ValueType, __optional_destruct_base<ValueType>>>, mut corpus_value => <ContainerOfImplBase<SequenceContainerOfImpl<ValueType, T, ValueType, ContainerDictionary<ValueType>, optional<DictionaryEntry<ValueType>, __optional_move_base<DictionaryEntry<ValueType>, __optional_destruct_base<DictionaryEntry<ValueType>>>>>, ValueType, T, ValueType, ContainerDictionary<ValueType>, optional<DictionaryEntry<ValueType>, __optional_move_base<DictionaryEntry<ValueType>, __optional_destruct_base<DictionaryEntry<ValueType>>>>> as FromValue<ValueType>>::from_value(&self.derived(), corpus_value.p(), seed));
            if !corpus_value.base.has_value() {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".p()
                        )
                    )
                );
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, t);
            }
            rt::object!(Status, mut valid => <ContainerOfImplBase<SequenceContainerOfImpl<ValueType, T, ValueType, ContainerDictionary<ValueType>, optional<DictionaryEntry<ValueType>, __optional_move_base<DictionaryEntry<ValueType>, __optional_destruct_base<DictionaryEntry<ValueType>>>>>, ValueType, T, ValueType, ContainerDictionary<ValueType>, optional<DictionaryEntry<ValueType>, __optional_move_base<DictionaryEntry<ValueType>, __optional_destruct_base<DictionaryEntry<ValueType>>>>> as aggregate_of_impl::ValidateCorpusValue<ValueType>>::validate_corpus_value(&self.derived(), valid.p(), corpus_value.deref_mut()));
            if !valid.ok() {
                <Self as ReportBadSeedAndExit<ValueType>>::report_bad_seed_and_exit(seed, valid.p());
            }
            self.seeds.push_back(corpus_value.deref_move());
        }
        self.derived()
    }
}

impl<ValueType: Copy, const N: i32, T: Copy, U: Copy, V: Copy, CorpusType: Copy>
    DomainBase<
        AggregateOfImpl4<ValueType, N, T, U, U, ArbitraryImpl<V>, CorpusType>,
        ValueType,
        CorpusType,
        vector<CorpusType, allocator<CorpusType>>,
        vector<ValueType, allocator<ValueType>>,
    >
{
    #[inline]
    pub unsafe fn get_random_corpus_value_bit_gen_ref<W: Copy>(&self, mut prng: BitGenRef) -> CorpusType
    where
        AggregateOfImpl4<ValueType, N, T, U, U, ArbitraryImpl<V>, CorpusType>: Init_8<CorpusType>,
        Ptr<CorpusType>: BindAggregate<tuple_4<Ptr<W>, Ptr<W>, Ptr<W>, Ptr<V>>>,
        SwitchClosure<
            4,
            AggregateOfImplMutateClosure<
                AggregateOfImpl4<ValueType, N, T, U, U, ArbitraryImpl<V>, CorpusType>,
                tuple_4<Ptr<W>, Ptr<W>, Ptr<W>, Ptr<V>>,
            >,
        >: CallWith3Values<
            unsafe fn(
                *mut AggregateOfImplMutateClosure<
                    AggregateOfImpl4<ValueType, N, T, U, U, ArbitraryImpl<V>, CorpusType>,
                    tuple_4<Ptr<W>, Ptr<W>, Ptr<W>, Ptr<V>>,
                >,
            ),
        >,
    {
        let mut corpus_val = <AggregateOfImpl4<ValueType, N, T, U, U, ArbitraryImpl<V>, CorpusType> as Init_8<
            CorpusType,
        >>::init(&self.derived(), prng);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate::<W, W, W, V>(
                corpus_val.p(),
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        corpus_val
    }
}

impl<ValueType: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    DomainBase<
        AggregateOfImpl4<ValueType, { RequireCustomCorpusType::No as i32 }, T, U, V, W, tuple_4<X, Y, Z, T2>>,
        ValueType,
        tuple_4<X, Y, Z, T2>,
        vector<tuple_4<X, Y, Z, T2>, allocator<tuple_4<X, Y, Z, T2>>>,
        vector<ValueType, allocator<ValueType>>,
    >
{
    #[inline]
    pub unsafe fn get_random_corpus_value<const N: usize, const M: usize>(
        &self,
        ret: Ptr<tuple_4<X, Y, Z, T2>>,
        mut prng: BitGenRef,
    ) where
        tuple_4<X, Y, Z, T2>: rt::Destroy,
        AggregateOfImpl4<ValueType, { RequireCustomCorpusType::No as i32 }, T, U, V, W, tuple_4<X, Y, Z, T2>>:
            Init_6<X, Y, Z, T2, N, M>,
        SwitchClosure<
            4,
            AggregateOfImplMutateClosure<
                AggregateOfImpl4<ValueType, { RequireCustomCorpusType::No as i32 }, T, U, V, W, tuple_4<X, Y, Z, T2>>,
                tuple_4<Ptr<X>, Ptr<Y>, Ptr<Z>, Ptr<T2>>,
            >,
        >: CallWith3Values<
            unsafe fn(
                *mut AggregateOfImplMutateClosure<
                    AggregateOfImpl4<
                        ValueType,
                        { RequireCustomCorpusType::No as i32 },
                        T,
                        U,
                        V,
                        W,
                        tuple_4<X, Y, Z, T2>,
                    >,
                    tuple_4<Ptr<X>, Ptr<Y>, Ptr<Z>, Ptr<T2>>,
                >,
            ),
        >,
    {
        <AggregateOfImpl4<ValueType, { RequireCustomCorpusType::No as i32 }, T, U, V, W, tuple_4<X, Y, Z, T2>> as Init_6<X, Y, Z, T2, N, M>>::init(&self.derived(), ret, prng);
        let _corpus_val = rt::guard(ret);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            self.derived().mutate::<X, Y, Z, T2>(
                ret,
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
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
    pub unsafe fn get_random_corpus_value<W: Copy, X: Copy, Y: Copy, const N: bool, const M: usize>(
        &self,
        ret: Ptr<CorpusType>,
        mut prng: BitGenRef,
    ) where
        CorpusType: rt::Destroy,
        SequenceContainerOfImplBase<ValueType, T, CorpusType, U, V>: aggregate_of_impl::Init<CorpusType>,
        ContainerOfImplBase<SequenceContainerOfImpl<ValueType, T, CorpusType, U, V>, ValueType, T, CorpusType, U, V>:
            aggregate_of_impl::Mutate<CorpusType, W, X, Y, N, M>,
    {
        <SequenceContainerOfImplBase<ValueType, T, CorpusType, U, V> as aggregate_of_impl::Init<CorpusType>>::init(
            &self.derived(),
            ret,
            prng,
        );
        let _corpus_val = rt::guard(ret);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(prng.p(), 0, max_mutations);
        while i > 0 {
            <ContainerOfImplBase<
                SequenceContainerOfImpl<ValueType, T, CorpusType, U, V>,
                ValueType,
                T,
                CorpusType,
                U,
                V,
            > as aggregate_of_impl::Mutate<CorpusType, W, X, Y, N, M>>::mutate(
                &self.derived(),
                ret,
                prng,
                Ptr::to(&mut MutationMetadata { cmp_tables: Ptr::null() }),
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        core::mem::forget(_corpus_val);
    }
}

impl<ValueType: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    DomainBase<
        AggregateOfImpl3<ValueType, { RequireCustomCorpusType::No as i32 }, T, U, V, W, X, Y>,
        ValueType,
        tuple<W, X, Y>,
        vector<tuple<W, X, Y>, allocator<tuple<W, X, Y>>>,
        vector<ValueType, allocator<ValueType>>,
    >
{
    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_6(
        &self,
        ret: Ptr<
            optional<tuple<W, X, Y>, __optional_move_base<tuple<W, X, Y>, __optional_destruct_base<tuple<W, X, Y>>>>,
        >,
        mut prng: BitGenRef,
    ) where
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        Self: WithSeedsSimd128<ValueType, T, U, V, W, X, Y>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
        AggregateOfImpl3<ValueType, { RequireCustomCorpusType::No as i32 }, T, U, V, W, X, Y>:
            HasProbabilityToReturnSeed_11<tuple<W, X, Y>>,
        __tuple_impl_3<W, X, Y>: NewCopyUsize,
    {
        if !eq(self.seed_provider.p(), Ptr::null()) {
            {
                rt::object!(vector<ValueType, allocator<ValueType>>, t = invoke_fn::<vector<ValueType, allocator<ValueType>>>(self.seed_provider.p()));
                <Self as WithSeedsSimd128<ValueType, T, U, V, W, X, Y>>::with_seeds(self, t);
            }
            self.seed_provider.assign_ptrrtcvoid(Ptr::null());
        }
        if self.seeds.empty() || !bernoulli(prng.p(), <AggregateOfImpl3<ValueType, { RequireCustomCorpusType::No as i32 }, T, U, V, W, X, Y> as HasProbabilityToReturnSeed_11<tuple<W, X, Y>>>::value()) {
            *ret.m() = optional::from_nullopt_t(NULLOPT);
            return;
        }
        *ret.m() = optional::<
            tuple<W, X, Y>,
            __optional_move_base<tuple<W, X, Y>, __optional_destruct_base<tuple<W, X, Y>>>,
        >::from_value_3(self.seeds.index_mut(uniform_bit_gen_ref_u32(
            prng.p(),
            0,
            self.seeds.size(),
        )));
    }
}

impl<Derived: Copy, ValueType: Copy, CorpusType: Copy> DomainBase<Derived, ValueType, CorpusType> {
    #[inline]
    pub unsafe fn maybe_get_random_seed(
        &self,
        ret: Ptr<optional<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>>,
        mut prng: BitGenRef,
    ) where
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        Self: WithSeeds<ValueType, Derived>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
        Derived: HasProbabilityToReturnSeed<ValueType, CorpusType>,
        __optional_destruct_base<CorpusType>: crate::lib::optional::Construct<CorpusType, Ptr<CorpusType>>,
    {
        if !eq(self.seed_provider.p(), Ptr::null()) {
            {
                rt::object!(vector<ValueType, allocator<ValueType>>, t = invoke_fn::<vector<ValueType, allocator<ValueType>>>(self.seed_provider.p()));
                <Self as WithSeeds<ValueType, Derived>>::with_seeds(self, t);
            }
            self.seed_provider.assign_ptrrtcvoid(Ptr::null());
        }
        if self.seeds.empty()
            || !bernoulli(prng.p(), <Derived as HasProbabilityToReturnSeed<ValueType, CorpusType>>::value())
        {
            *ret.m() = optional::from_nullopt_t(NULLOPT);
            return;
        }
        ret.construct_from_value_ref(self.seeds.index_mut(uniform_bit_gen_ref_u32(prng.p(), 0, self.seeds.size())));
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref(
        &self,
        mut prng: BitGenRef,
    ) -> optional<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>
    where
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        Self: WithSeedsStmtSpec<ValueType, Derived>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
        Derived: HasProbabilityToReturnSeed_7<ValueType, CorpusType>,
    {
        if !eq(self.seed_provider.p(), Ptr::null()) {
            {
                rt::object!(vector<ValueType, allocator<ValueType>>, t = invoke_fn::<vector<ValueType, allocator<ValueType>>>(self.seed_provider.p()));
                <Self as WithSeedsStmtSpec<ValueType, Derived>>::with_seeds(self, t);
            }
            self.seed_provider.assign_ptrrtcvoid(Ptr::null());
        }
        if self.seeds.empty()
            || !bernoulli(prng.p(), <Derived as HasProbabilityToReturnSeed_7<ValueType, CorpusType>>::value())
        {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>::from_value_2(
            self.seeds.index_mut(uniform_bit_gen_ref_u32(prng.p(), 0, self.seeds.size())),
        )
    }

    #[inline]
    pub unsafe fn report_bad_seed_and_exit_3(seed: Ptr<ValueType>, status: Ptr<Status>)
    where
        FormatArgImpl: arg::Init<ValueType>,
    {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, string);
            fprintf_with_arg::<string, 524292>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".p())),
                {
                    status.to_string(t.p(), status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        Ptr::to(&mut autodetect_type_printer_3()).print_user_value(
            seed,
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c"}\n".p())));
        exit(1)
    }
}

impl<Derived: Copy, ValueType: Copy, T: Copy>
    DomainBase<
        Derived,
        ValueType,
        vector<T, allocator<T>>,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
        vector<ValueType, allocator<ValueType>>,
    >
{
    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_6(
        &self,
        ret: Ptr<
            optional<
                vector<T, allocator<T>>,
                __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
            >,
        >,
        mut prng: BitGenRef,
    ) where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        vector<ValueType, allocator<ValueType>>: rt::Destroy,
        Self: WithSeedsVector<ValueType, Derived>,
        __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
        Derived: HasProbabilityToReturnSeed_8<ValueType, vector<T, allocator<T>>>,
    {
        if !eq(self.seed_provider.p(), Ptr::null()) {
            {
                rt::object!(vector<ValueType, allocator<ValueType>>, t = invoke_fn::<vector<ValueType, allocator<ValueType>>>(self.seed_provider.p()));
                <Self as WithSeedsVector<ValueType, Derived>>::with_seeds(self, t);
            }
            self.seed_provider.assign_ptrrtcvoid(Ptr::null());
        }
        if self.seeds.empty()
            || !bernoulli(
                prng.p(),
                <Derived as HasProbabilityToReturnSeed_8<ValueType, vector<T, allocator<T>>>>::value(),
            )
        {
            *ret.m() = optional::from_nullopt_t(NULLOPT);
            return;
        }
        *ret.m() =
            optional::<
                vector<T, allocator<T>>,
                __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
            >::from_value_3(self.seeds.index_mut(uniform_bit_gen_ref_u32(prng.p(), 0, self.seeds.size())));
    }
}

impl<T: Copy>
    DomainBase<
        SequenceContainerOfImpl<
            string,
            T,
            string,
            ContainerDictionary<string>,
            optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >,
        string,
        string,
        vector<string, allocator<string>>,
        vector<string, allocator<string>>,
    >
{
    #[inline]
    pub unsafe fn maybe_get_random_seed_bit_gen_ref_6(&self, ret: Ptr<OptionalStringBasicString>, mut prng: BitGenRef)
    where
        ContainerOfImplBase<
            SequenceContainerOfImpl<
                string,
                T,
                string,
                ContainerDictionary<string>,
                optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
            >,
            string,
            T,
            string,
            ContainerDictionary<string>,
            optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >: aggregate_of_impl::ValidateCorpusValue<string>,
        SequenceContainerOfImpl<
            string,
            T,
            string,
            ContainerDictionary<string>,
            optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >: HasProbabilityToReturnSeed_12,
    {
        if !eq(self.seed_provider.p(), Ptr::null()) {
            {
                rt::object!(vector<string, allocator<string>>, t = invoke_fn::<vector<string, allocator<string>>>(self.seed_provider.p()));
                self.with_seeds_vector(t);
            }
            self.seed_provider.assign_ptrrtcvoid(Ptr::null());
        }
        if self.seeds.empty()
            || !bernoulli(
                prng.p(),
                <SequenceContainerOfImpl<
                    string,
                    T,
                    string,
                    ContainerDictionary<string>,
                    optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                > as HasProbabilityToReturnSeed_12>::value(),
            )
        {
            *ret.m() = OptionalStringBasicString::from_nullopt_t(NULLOPT);
            return;
        }
        *ret.m() = OptionalStringBasicString::from_value_3(self.seeds.index_mut(uniform_bit_gen_ref_u32(
            prng.p(),
            0,
            self.seeds.size(),
        )));
    }
}

pub const PROBABILITY_TO_RETURN_SEED: f64 = 0.5;

pub trait New<D>: Sized {
    unsafe fn new(domain: Ptr<D>) -> Self;
}

pub trait Construct<D>: Sized {
    unsafe fn construct(&self, domain: Ptr<D>);
}

pub trait GetValueString<T, U>: Sized {
    unsafe fn get_value(&self, ret: Ptr<T>, value: Ptr<U>);
}

pub trait GetValueI32<T, U, V, W, X, Y>: Sized {
    unsafe fn get_value(&self, ret: Ptr<tuple_4<T, T, U, V>>, value: Ptr<tuple_4<W, W, X, Y>>);
}

pub trait GetValueAstNode<T, U, V, W>: Sized {
    unsafe fn get_value(&self, ret: Ptr<T>, value: Ptr<tuple<U, V, W>>);
}

pub trait GetValueCopyableAny<T, U>: Sized {
    unsafe fn get_value(&self, ret: Ptr<T>, value: Ptr<U>);
}

pub trait GetValue<T, U>: Sized {
    unsafe fn get_value(&self, ret: Ptr<T>, value: Ptr<U>);
}

pub trait GetRandomCorpusValue<ValueType>: Sized {
    unsafe fn get_random_corpus_value(&self, prng: BitGenRef) -> ValueType;
}

pub trait GetRandomCorpusValue_2<CorpusType, T, U, V, const N: bool, const M: usize>: Sized {
    unsafe fn get_random_corpus_value(&self, ret: Ptr<CorpusType>, prng: BitGenRef);
}

pub trait GetValueElementOfImplCorpusType_2<T>: Sized {
    unsafe fn get_value(&self, ret: Ptr<T>, value: ElementOfImplCorpusType);
}

pub trait GetValueElementOfImplCorpusType<T>: Sized {
    unsafe fn get_value(&self, value: ElementOfImplCorpusType) -> T;
}

rt::forward!(DomainBase<IndirectDomain, Value, CopyableAny> as GetRandomValue_2<Value, false, (), (), (), 0>: get_random_value(&self, ret: Ptr<Value>, prng: BitGenRef) = Self::get_random_value_value_indirect_domain);
rt::forward!(DomainBase<OwningDomain, Value, CopyableAny> as GetRandomValue_2<Value, false, (), (), (), 0>: get_random_value(&self, ret: Ptr<Value>, prng: BitGenRef) = Self::get_random_value_value_owning_domain);
rt::forward!(DomainBaseI32Array as GetRandomValue<array<i32, 4>, 0, 0, (), ()>: get_random_value(&self, prng: BitGenRef) -> array<i32, 4> = Self::get_random_value_i32_array);
rt::forward!(DomainBaseU8AggregateOfImpl as GetRandomValue<array<u8, 16>, 0, 0, (), ()>: get_random_value(&self, prng: BitGenRef) -> array<u8, 16> = Self::get_random_value_u8);

impl<ValueType: Copy, T: Copy, U: Copy, CorpusType: Copy, V: Copy, W: Copy> GetRandomValue<ValueType, 0, 0, W, ()>
    for DomainBase<
        AggregateOfImpl<ValueType, { RequireCustomCorpusType::No as i32 }, T, Domain<U>, CorpusType, V>,
        ValueType,
        CorpusType,
    >
where
    CorpusType: rt::Destroy + NewWithZone<Ptr<CorpusType>, false, (), (), (), false>,
    vector<ValueType, allocator<ValueType>>: rt::Destroy,
    optional<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>: rt::Destroy,
    __split_buffer<CorpusType>: rt::Destroy,
    AggregateOfImplGetValueClosure<
        AggregateOfImpl<ValueType, { RequireCustomCorpusType::No as i32 }, T, Domain<U>, CorpusType, V>,
        CorpusType,
    >: CallWithUsize_2<ValueType>,
    Ptr<CorpusType>: ConstructAtChunkSourceChunk<Ptr<CorpusType>, CorpusType, 0, 0, false>
        + DestroyAt<()>
        + BindAggregate<tuple_2<Ptr<W>, Ptr<CopyableAny>>>,
    AggregateOfImpl<ValueType, { RequireCustomCorpusType::No as i32 }, T, Domain<U>, CorpusType, V>:
        container_of_impl::ValidateCorpusValueCopyableAny<CorpusType>
            + HasProbabilityToReturnSeed_4<ValueType, CorpusType>,
    AggregateOfImplFromValueClosure<
        ValueType,
        AggregateOfImpl<ValueType, { RequireCustomCorpusType::No as i32 }, T, Domain<U>, CorpusType, V>,
    >: CallWithUsize_4<CorpusType, (), ()>,
    AutodetectAggregatePrinter: PrintUserValue<ValueType>,
    __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
    AggregateOfImplInitClosure_2<ValueType, { RequireCustomCorpusType::No as i32 }, T, Domain<U>>:
        CallWith2Inner<CorpusType, T, Domain<U>>,
    Ptr<V>: Get<T, 0, T, Domain<U>> + Get<Domain<U>, 1, T, Domain<U>>,
    SwitchClosure<
        2,
        AggregateOfImplMutateClosure<
            AggregateOfImpl<ValueType, { RequireCustomCorpusType::No as i32 }, T, Domain<U>, CorpusType, V>,
            tuple_2<Ptr<W>, Ptr<CopyableAny>>,
        >,
    >: CallWithUsize<
        unsafe fn(
            *mut AggregateOfImplMutateClosure<
                AggregateOfImpl<ValueType, { RequireCustomCorpusType::No as i32 }, T, Domain<U>, CorpusType, V>,
                tuple_2<Ptr<W>, Ptr<CopyableAny>>,
            >,
        ),
    >,
{
    #[inline(always)]
    unsafe fn get_random_value(&self, prng: BitGenRef) -> ValueType {
        <DomainBase<
            AggregateOfImpl<ValueType, { RequireCustomCorpusType::No as i32 }, T, Domain<U>, CorpusType, V>,
            ValueType,
            CorpusType,
        >>::get_random_value_bit_gen_ref_3::<W>(self, prng)
    }
}

impl<ValueType: Copy, T: Copy, U: Copy, V: Copy> GetRandomValue<ValueType, 0, 0, (), ()>
    for DomainBase<
        AggregateOfImpl3<
            ValueType,
            { RequireCustomCorpusType::No as i32 },
            T,
            Domain<U>,
            Domain<U>,
            V,
            CopyableAny,
            CopyableAny,
        >,
        ValueType,
        tuple<V, CopyableAny, CopyableAny>,
    >
where
    tuple<V, CopyableAny, CopyableAny>: rt::Destroy,
    AggregateOfImplGetValueClosure<
        AggregateOfImpl3<
            ValueType,
            { RequireCustomCorpusType::No as i32 },
            T,
            Domain<U>,
            Domain<U>,
            V,
            CopyableAny,
            CopyableAny,
        >,
        tuple<V, CopyableAny, CopyableAny>,
    >: CallWith2Values_6<ValueType>,
    AggregateOfImpl3<
        ValueType,
        { RequireCustomCorpusType::No as i32 },
        T,
        Domain<U>,
        Domain<U>,
        V,
        CopyableAny,
        CopyableAny,
    >: Init_3<V, CopyableAny, CopyableAny>,
    SwitchClosure<
        3,
        AggregateOfImplMutateClosure<
            AggregateOfImpl3<
                ValueType,
                { RequireCustomCorpusType::No as i32 },
                T,
                Domain<U>,
                Domain<U>,
                V,
                CopyableAny,
                CopyableAny,
            >,
            tuple<Ptr<V>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
        >,
    >: CallWith2Values<
        unsafe fn(
            *mut AggregateOfImplMutateClosure<
                AggregateOfImpl3<
                    ValueType,
                    { RequireCustomCorpusType::No as i32 },
                    T,
                    Domain<U>,
                    Domain<U>,
                    V,
                    CopyableAny,
                    CopyableAny,
                >,
                tuple<Ptr<V>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
            >,
        ),
    >,
{
    #[inline(always)]
    unsafe fn get_random_value(&self, prng: BitGenRef) -> ValueType {
        <DomainBase<
            AggregateOfImpl3<
                ValueType,
                { RequireCustomCorpusType::No as i32 },
                T,
                Domain<U>,
                Domain<U>,
                V,
                CopyableAny,
                CopyableAny,
            >,
            ValueType,
            tuple<V, CopyableAny, CopyableAny>,
        >>::get_random_value_bit_gen_ref_2(self, prng)
    }
}

impl<
    ValueType: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    const N: usize,
    const M: usize,
> GetRandomValue<ValueType, N, M, (), ()>
    for DomainBase<
        AggregateOfImpl4<ValueType, { RequireCustomCorpusType::No as i32 }, T, U, V, W, tuple_4<X, Y, Z, T2>>,
        ValueType,
        tuple_4<X, Y, Z, T2>,
    >
where
    tuple_4<X, Y, Z, T2>: rt::Destroy,
    AggregateOfImplGetValueClosure<
        AggregateOfImpl4<ValueType, { RequireCustomCorpusType::No as i32 }, T, U, V, W, tuple_4<X, Y, Z, T2>>,
        tuple_4<X, Y, Z, T2>,
    >: CallWith3Values_6<ValueType>,
    AggregateOfImpl4<ValueType, { RequireCustomCorpusType::No as i32 }, T, U, V, W, tuple_4<X, Y, Z, T2>>:
        Init_6<X, Y, Z, T2, N, M>,
    SwitchClosure<
        4,
        AggregateOfImplMutateClosure<
            AggregateOfImpl4<ValueType, { RequireCustomCorpusType::No as i32 }, T, U, V, W, tuple_4<X, Y, Z, T2>>,
            tuple_4<Ptr<X>, Ptr<Y>, Ptr<Z>, Ptr<T2>>,
        >,
    >: CallWith3Values<
        unsafe fn(
            *mut AggregateOfImplMutateClosure<
                AggregateOfImpl4<ValueType, { RequireCustomCorpusType::No as i32 }, T, U, V, W, tuple_4<X, Y, Z, T2>>,
                tuple_4<Ptr<X>, Ptr<Y>, Ptr<Z>, Ptr<T2>>,
            >,
        ),
    >,
{
    #[inline(always)]
    unsafe fn get_random_value(&self, prng: BitGenRef) -> ValueType {
        <DomainBase<
            AggregateOfImpl4<ValueType, { RequireCustomCorpusType::No as i32 }, T, U, V, W, tuple_4<X, Y, Z, T2>>,
            ValueType,
            tuple_4<X, Y, Z, T2>,
        >>::get_random_value_bit_gen_ref::<N, M>(self, prng)
    }
}

impl<ValueType: Copy, const N: i32, T: Copy, U: Copy, CorpusType: Copy, V: Copy, W: Copy, X: Copy>
    GetRandomValue_2<ValueType, false, W, X, (), 0>
    for DomainBase<
        AggregateOfImpl<ValueType, N, T, U, CorpusType, V>,
        ValueType,
        CorpusType,
        vector<CorpusType, allocator<CorpusType>>,
        vector<ValueType, allocator<ValueType>>,
    >
where
    CorpusType: rt::Destroy,
    AggregateOfImpl<ValueType, N, T, U, CorpusType, V>: GetValueString<ValueType, CorpusType> + Init_5<CorpusType>,
    Ptr<CorpusType>: BindAggregate<tuple_2<Ptr<W>, Ptr<X>>>,
    SwitchClosure<
        2,
        AggregateOfImplMutateClosure<AggregateOfImpl<ValueType, N, T, U, CorpusType, V>, tuple_2<Ptr<W>, Ptr<X>>>,
    >: CallWithUsize<
        unsafe fn(
            *mut AggregateOfImplMutateClosure<
                AggregateOfImpl<ValueType, N, T, U, CorpusType, V>,
                tuple_2<Ptr<W>, Ptr<X>>,
            >,
        ),
    >,
{
    #[inline(always)]
    unsafe fn get_random_value(&self, ret: Ptr<ValueType>, prng: BitGenRef) {
        DomainBase::<
            AggregateOfImpl<ValueType, N, T, U, CorpusType, V>,
            ValueType,
            CorpusType,
            vector<CorpusType, allocator<CorpusType>>,
            vector<ValueType, allocator<ValueType>>,
        >::get_random_value_bit_gen_ref::<W, X>(self, ret, prng)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>
    GetRandomValue_2<tuple_4<T, T, U, V>, false, (), (), (), 0>
    for DomainBase<
        AggregateOfImpl4<
            tuple_4<T, T, U, V>,
            { RequireCustomCorpusType::No as i32 },
            W,
            W,
            X,
            Y,
            tuple_4<Z, Z, T2, T2_2>,
        >,
        tuple_4<T, T, U, V>,
        tuple_4<Z, Z, T2, T2_2>,
        vector<tuple_4<Z, Z, T2, T2_2>, allocator<tuple_4<Z, Z, T2, T2_2>>>,
        vector<tuple_4<T, T, U, V>, allocator<tuple_4<T, T, U, V>>>,
    >
where
    tuple_4<Z, Z, T2, T2_2>: rt::Destroy,
    AggregateOfImpl4<tuple_4<T, T, U, V>, { RequireCustomCorpusType::No as i32 }, W, W, X, Y, tuple_4<Z, Z, T2, T2_2>>:
        GetValueI32<T, U, V, Z, T2, T2_2> + Init_6<Z, Z, T2, T2_2, 0, 0>,
    SwitchClosure<
        4,
        AggregateOfImplMutateClosure<
            AggregateOfImpl4<
                tuple_4<T, T, U, V>,
                { RequireCustomCorpusType::No as i32 },
                W,
                W,
                X,
                Y,
                tuple_4<Z, Z, T2, T2_2>,
            >,
            tuple_4<Ptr<Z>, Ptr<Z>, Ptr<T2>, Ptr<T2_2>>,
        >,
    >: CallWith3Values<
        unsafe fn(
            *mut AggregateOfImplMutateClosure<
                AggregateOfImpl4<
                    tuple_4<T, T, U, V>,
                    { RequireCustomCorpusType::No as i32 },
                    W,
                    W,
                    X,
                    Y,
                    tuple_4<Z, Z, T2, T2_2>,
                >,
                tuple_4<Ptr<Z>, Ptr<Z>, Ptr<T2>, Ptr<T2_2>>,
            >,
        ),
    >,
{
    #[inline(always)]
    unsafe fn get_random_value(&self, ret: Ptr<tuple_4<T, T, U, V>>, prng: BitGenRef) {
        DomainBase::<
            AggregateOfImpl4<
                tuple_4<T, T, U, V>,
                { RequireCustomCorpusType::No as i32 },
                W,
                W,
                X,
                Y,
                tuple_4<Z, Z, T2, T2_2>,
            >,
            tuple_4<T, T, U, V>,
            tuple_4<Z, Z, T2, T2_2>,
            vector<tuple_4<Z, Z, T2, T2_2>, allocator<tuple_4<Z, Z, T2, T2_2>>>,
            vector<tuple_4<T, T, U, V>, allocator<tuple_4<T, T, U, V>>>,
        >::get_random_value_bit_gen_ref_2(self, ret, prng)
    }
}

impl<ValueType: Copy, const N: i32, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    GetRandomValue_2<ValueType, false, (), (), (), 0>
    for DomainBase<
        AggregateOfImpl3<ValueType, N, T, U, V, W, X, Y>,
        ValueType,
        tuple<W, X, Y>,
        vector<tuple<W, X, Y>, allocator<tuple<W, X, Y>>>,
        vector<ValueType, allocator<ValueType>>,
    >
where
    tuple<W, X, Y>: rt::Destroy,
    AggregateOfImpl3<ValueType, N, T, U, V, W, X, Y>: GetValueAstNode<ValueType, W, X, Y> + Init_3<W, X, Y>,
    SwitchClosure<
        3,
        AggregateOfImplMutateClosure<AggregateOfImpl3<ValueType, N, T, U, V, W, X, Y>, tuple<Ptr<W>, Ptr<X>, Ptr<Y>>>,
    >: CallWith2Values<
        unsafe fn(
            *mut AggregateOfImplMutateClosure<
                AggregateOfImpl3<ValueType, N, T, U, V, W, X, Y>,
                tuple<Ptr<W>, Ptr<X>, Ptr<Y>>,
            >,
        ),
    >,
{
    #[inline(always)]
    unsafe fn get_random_value(&self, ret: Ptr<ValueType>, prng: BitGenRef) {
        DomainBase::<
            AggregateOfImpl3<ValueType, N, T, U, V, W, X, Y>,
            ValueType,
            tuple<W, X, Y>,
            vector<tuple<W, X, Y>, allocator<tuple<W, X, Y>>>,
            vector<ValueType, allocator<ValueType>>,
        >::get_random_value_bit_gen_ref(self, ret, prng)
    }
}

rt::forward!(DomainBaseI32Tuple as GetRandomValue<tuple_1_2, 0, 0, (), ()>: get_random_value(&self, prng: BitGenRef) -> tuple_1_2 = Self::get_random_value_i32_tuple);

impl<ValueType: Copy, const N: i32, T: Copy, CorpusType: Copy, U: Copy, V: Copy>
    GetRandomValue_2<ValueType, false, V, (), (), 0>
    for DomainBase<
        AggregateOfImpl1<ValueType, N, T, CorpusType, U>,
        ValueType,
        CorpusType,
        vector<CorpusType, allocator<CorpusType>>,
        vector<ValueType, allocator<ValueType>>,
    >
where
    CorpusType: rt::Destroy,
    AggregateOfImpl1<ValueType, N, T, CorpusType, U>: GetValueCopyableAny<ValueType, CorpusType> + Init_7<CorpusType>,
    Ptr<CorpusType>: BindAggregate<tuple_1<Ptr<V>>>,
    SwitchClosure<1, AggregateOfImplMutateClosure<AggregateOfImpl1<ValueType, N, T, CorpusType, U>, tuple_1<Ptr<V>>>>:
        Call<ValueType, N, T, CorpusType, U, V>,
{
    #[inline(always)]
    unsafe fn get_random_value(&self, ret: Ptr<ValueType>, prng: BitGenRef) {
        DomainBase::<
            AggregateOfImpl1<ValueType, N, T, CorpusType, U>,
            ValueType,
            CorpusType,
            vector<CorpusType, allocator<CorpusType>>,
            vector<ValueType, allocator<ValueType>>,
        >::get_random_value_bit_gen_ref::<V>(self, ret, prng)
    }
}

rt::forward!(DomainBase<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeSimd128Simd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2> as GetRandomValue<TupleWasmOpcodeSimd128Simd128, 0, 0, (), ()>: get_random_value(&self, prng: BitGenRef) -> TupleWasmOpcodeSimd128Simd128 = Self::get_random_value_wasm_opcode_tuple);
rt::forward!(DomainBase<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeWasmOpcodeSimd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny> as GetRandomValue<TupleWasmOpcodeWasmOpcodeSimd128, 0, 0, (), ()>: get_random_value(&self, prng: BitGenRef) -> TupleWasmOpcodeWasmOpcodeSimd128 = Self::get_random_value_wasm_opcode_tuple);

impl<ValueType: Copy, T: Copy, U: Copy, CorpusType: Copy, V: Copy, W: Copy, X: Copy>
    GetRandomValue<ValueType, 0, 0, W, X>
    for DomainBase<
        AggregateOfImpl<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, U, CorpusType, V>,
        ValueType,
        CorpusType,
    >
where
    AggregateOfImplGetValueClosure<
        AggregateOfImpl<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, U, CorpusType, V>,
        CorpusType,
    >: CallWithUsize_2<ValueType>,
    Self: MaybeGetRandomSeed<CorpusType>,
    optional<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>:
        ToBool + Deref<CorpusType>,
    AggregateOfImplInitClosure_2<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, U>:
        CallWith2InnerDriverActionKind<T, U, CorpusType>,
    Ptr<V>: Get<T, 0, T, U> + Get<U, 1, T, U>,
    Ptr<CorpusType>: BindAggregate<tuple_2<Ptr<W>, Ptr<X>>>,
    SwitchClosure<
        2,
        AggregateOfImplMutateClosure<
            AggregateOfImpl<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, U, CorpusType, V>,
            tuple_2<Ptr<W>, Ptr<X>>,
        >,
    >: CallWithUsize<
        unsafe fn(
            *mut AggregateOfImplMutateClosure<
                AggregateOfImpl<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, U, CorpusType, V>,
                tuple_2<Ptr<W>, Ptr<X>>,
            >,
        ),
    >,
{
    #[inline(always)]
    unsafe fn get_random_value(&self, prng: BitGenRef) -> ValueType {
        <DomainBase<
            AggregateOfImpl<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, U, CorpusType, V>,
            ValueType,
            CorpusType,
        >>::get_random_value_bit_gen_ref_2::<W, X>(self, prng)
    }
}

rt::forward!(DomainBase<AggregateOfImplU8InRangeImplSourceModuleSpec, SourceModuleSpec, TupleU8ListU8> as GetRandomValue_2<SourceModuleSpec, false, (), (), (), 0>: get_random_value(&self, ret: Ptr<SourceModuleSpec>, prng: BitGenRef) = Self::get_random_value_source_module_spec);
rt::forward!(DomainBaseStmtSpecAggregateOfImpl as GetRandomValue<StmtSpec, 0, 0, (), ()>: get_random_value(&self, prng: BitGenRef) -> StmtSpec = Self::get_random_value_stmt_spec);
rt::forward!(DomainBaseThenExportSpec as GetRandomValue<ThenExportSpec, 0, 0, (), ()>: get_random_value(&self, prng: BitGenRef) -> ThenExportSpec = Self::get_random_value_then_export_spec);

impl<ValueType: Copy, T: Copy, CorpusType: Copy, U: Copy, V: Copy> GetRandomValue<ValueType, 0, 0, V, ()>
    for DomainBase<
        AggregateOfImpl1<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, CorpusType, U>,
        ValueType,
        CorpusType,
    >
where
    AggregateOfImplGetValueClosure<
        AggregateOfImpl1<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, CorpusType, U>,
        CorpusType,
    >: Call_14<ValueType>,
    Self: MaybeGetRandomSeed<CorpusType>,
    optional<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>:
        ToBool + Deref<CorpusType>,
    AggregateOfImplInitClosure_4<ValueType, { RequireCustomCorpusType::Yes as i32 }, T>:
        CallWithInnerI32<T, CorpusType>,
    Ptr<U>: fast_hash::Get<T, T>,
    Ptr<CorpusType>: BindAggregate<tuple_1<Ptr<V>>>,
    SwitchClosure<
        1,
        AggregateOfImplMutateClosure<
            AggregateOfImpl1<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, CorpusType, U>,
            tuple_1<Ptr<V>>,
        >,
    >: Call<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, CorpusType, U, V>,
{
    #[inline(always)]
    unsafe fn get_random_value(&self, prng: BitGenRef) -> ValueType {
        <DomainBase<
            AggregateOfImpl1<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, CorpusType, U>,
            ValueType,
            CorpusType,
        >>::get_random_value_bit_gen_ref_2::<V>(self, prng)
    }
}

rt::forward!(DomainBaseBoolArbitraryImpl as GetRandomValue<bool, 0, 0, (), ()>: get_random_value(&self, prng: BitGenRef) -> bool = Self::get_random_value);

impl<ValueType: Copy> GetRandomValue<ValueType, 0, 0, (), ()>
    for DomainBase<
        ArbitraryImpl<ValueType>,
        ValueType,
        ValueType,
        vector<ValueType, allocator<ValueType>>,
        vector<ValueType, allocator<ValueType>>,
    >
where
    vector<ValueType, allocator<ValueType>>: rt::Destroy,
    __split_buffer<ValueType>: rt::Destroy,
    Self: ReportBadSeedAndExit<ValueType>,
    Ptr<ValueType>: ConstructAtChunkSourceChunk<ValueType, ValueType, 0, 0, false>,
    __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
    ArbitraryImpl<ValueType>: HasProbabilityToReturnSeed_3<ValueType, ValueType> + ChooseFromAll<ValueType>,
    __optional_move_assign_base<ValueType>: crate::lib::optional::New,
{
    #[inline(always)]
    unsafe fn get_random_value(&self, prng: BitGenRef) -> ValueType {
        DomainBase::<
            ArbitraryImpl<ValueType>,
            ValueType,
            ValueType,
            vector<ValueType, allocator<ValueType>>,
            vector<ValueType, allocator<ValueType>>,
        >::get_random_value_bit_gen_ref(self, prng)
    }
}

impl<T: Copy, U: Copy, V: Copy, const N: bool> GetRandomValue_2<T, N, (), (), (), 0>
    for DomainBase<AssociativeContainerOfImpl<T, U, V>, T, list<V, allocator<V>>>
where
    list<V, allocator<V>>: rt::Destroy,
    optional<
        list<V, allocator<V>>,
        __optional_move_base<list<V, allocator<V>>, __optional_destruct_base<list<V, allocator<V>>>>,
    >: rt::Destroy,
    vector<T, allocator<T>>: rt::Destroy,
    __split_buffer<list<V, allocator<V>>>: rt::Destroy,
    ContainerOfImplBase<AssociativeContainerOfImpl<T, U, V>, T, U, list<V, allocator<V>>>:
        GetValue<T, list<V, allocator<V>>>
            + aggregate_of_impl::FromValue<V, T>
            + aggregate_of_impl::ValidateCorpusValue<list<V, allocator<V>>>,
    __list_imp<V, allocator<V>>: CreateNode<V, V, Ptr<V>> + DeleteNode<V, ()>,
    AssociativeContainerOfImpl<T, U, V>:
        Grow<V> + HasProbabilityToReturnSeed<T, list<V, allocator<V>>> + MutateElementWithVal<V>,
    Self: ReportBadSeedAndExit<T>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
{
    #[inline(always)]
    unsafe fn get_random_value(&self, ret: Ptr<T>, prng: BitGenRef) {
        <DomainBase<AssociativeContainerOfImpl<T, U, V>, T, list<V, allocator<V>>>>::get_random_value::<
            U,
            bool,
            optional_2<bool>,
            (),
            (),
            (),
            N,
            0,
        >(self, ret, prng)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, const N: bool, const M: usize>
    GetRandomValue_2<T, N, Y, Z, T2, M>
    for DomainBase<SequenceContainerOfImpl<T, U, V, W, X>, T, V, vector<V, allocator<V>>, vector<T, allocator<T>>>
where
    V: rt::Destroy,
    ContainerOfImplBase<SequenceContainerOfImpl<T, U, V, W, X>, T, U, V, W, X>:
        GetValue<T, V> + aggregate_of_impl::Mutate<V, Y, Z, T2, N, M>,
    SequenceContainerOfImplBase<T, U, V, W, X>: aggregate_of_impl::Init<V>,
{
    #[inline(always)]
    unsafe fn get_random_value(&self, ret: Ptr<T>, prng: BitGenRef) {
        DomainBase::<SequenceContainerOfImpl<T, U, V, W, X>, T, V, vector<V, allocator<V>>, vector<T, allocator<T>>>::get_random_value::<U, W, X, Y, Z, T2, N, M>(self, ret, prng)
    }
}

impl<ValueType: Copy> GetRandomValue_2<ValueType, false, (), (), (), 0>
    for DomainBase<ElementOfImpl<ValueType>, ValueType, ElementOfImplCorpusType>
where
    ElementOfImpl<ValueType>: GetValueElementOfImplCorpusType_2<ValueType> + Init,
{
    #[inline(always)]
    unsafe fn get_random_value(&self, ret: Ptr<ValueType>, prng: BitGenRef) {
        <DomainBase<ElementOfImpl<ValueType>, ValueType, ElementOfImplCorpusType>>::get_random_value_bit_gen_ref_2(
            self, ret, prng,
        )
    }
}

impl<ValueType: Copy, T: Copy> GetRandomValue<ValueType, 0, 0, (), ()>
    for DomainBase<ElementOfImpl<ValueType, T>, ValueType, ElementOfImplCorpusType, vector<usize, allocator<usize>>, T>
where
    ElementOfImpl<ValueType, T>: GetValueElementOfImplCorpusType<ValueType> + Init + MutateElementOfImplCorpusType,
{
    #[inline(always)]
    unsafe fn get_random_value(&self, prng: BitGenRef) -> ValueType {
        DomainBase::<ElementOfImpl<ValueType, T>, ValueType, ElementOfImplCorpusType, vector<usize, allocator<usize>>, T>::get_random_value_bit_gen_ref(self, prng)
    }
}

rt::forward!(DomainBaseFuzzBinopOpFilterImpl as GetRandomValue_2<vector<FuzzBinopOp, allocator<FuzzBinopOp>>, false, (), (), (), 0>: get_random_value(&self, ret: Ptr<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>, prng: BitGenRef) = Self::get_random_value_fuzz_binop_op);
rt::forward!(DomainBase<FilterImpl<Flags<i32, i32, i32>>, Flags<i32, i32, i32>, CopyableAny> as GetRandomValue<Flags<i32, i32, i32>, 0, 0, (), ()>: get_random_value(&self, prng: BitGenRef) -> Flags<i32, i32, i32> = Self::get_random_value_flags);

impl<ValueType: Copy> GetRandomValue<ValueType, 0, 0, (), ()>
    for DomainBase<
        InRangeImpl<ValueType>,
        ValueType,
        ValueType,
        vector<ValueType, allocator<ValueType>>,
        vector<ValueType, allocator<ValueType>>,
    >
where
    InRangeImpl<ValueType>: Init_2<ValueType>,
{
    #[inline(always)]
    unsafe fn get_random_value(&self, prng: BitGenRef) -> ValueType {
        DomainBase::<
            InRangeImpl<ValueType>,
            ValueType,
            ValueType,
            vector<ValueType, allocator<ValueType>>,
            vector<ValueType, allocator<ValueType>>,
        >::get_random_value_bit_gen_ref(self, prng)
    }
}

rt::forward!(DomainBaseInRegexpImpl as GetRandomValue_2<string, false, (), (), (), 0>: get_random_value(&self, ret: Ptr<string>, prng: BitGenRef) = Self::get_random_value_in_regexp_impl);
rt::forward!(DomainBase<MapImplBool, Value, TupleBool> as GetRandomValue_2<Value, false, (), (), (), 0>: get_random_value(&self, ret: Ptr<Value>, prng: BitGenRef) = <DomainBase<MapImplBool, Value, TupleBool>>::get_random_value_bit_gen_ref_2);
rt::forward!(DomainBase<MapImplF64, Value, TupleF64> as GetRandomValue_2<Value, false, (), (), (), 0>: get_random_value(&self, ret: Ptr<Value>, prng: BitGenRef) = <DomainBase<MapImplF64, Value, TupleF64>>::get_random_value_bit_gen_ref_2);
rt::forward!(DomainBase<MapImplStringBasicString, Value, TupleStringBasicStringI8> as GetRandomValue_2<Value, false, (), (), (), 0>: get_random_value(&self, ret: Ptr<Value>, prng: BitGenRef) = <DomainBase<MapImplStringBasicString, Value, TupleStringBasicStringI8>>::get_random_value_bit_gen_ref::<()>);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> GetRandomValue_2<T, false, Y, (), (), 0>
    for DomainBase<MapImpl<Option<unsafe fn(*mut T, *const U)>, V, T, W, X>, T, W>
where
    W: rt::Destroy,
    MapImplGetValueClosure<MapImpl<Option<unsafe fn(*mut T, *const U)>, V, T, W, X>, W>: Call_7<T, Y>,
    MapImpl<Option<unsafe fn(*mut T, *const U)>, V, T, W, X>: Init_4<W> + container_of_impl::Mutate<W>,
{
    #[inline(always)]
    unsafe fn get_random_value(&self, ret: Ptr<T>, prng: BitGenRef) {
        <DomainBase<MapImpl<Option<unsafe fn(*mut T, *const U)>, V, T, W, X>, T, W>>::get_random_value_bit_gen_ref::<Y>(
            self, ret, prng,
        )
    }
}

impl<ValueType: Copy, T: Copy, U: Copy, CorpusType: Copy, V: Copy, W: Copy> GetRandomValue<ValueType, 0, 0, (), ()>
    for DomainBase<
        MapImpl<T, U, ValueType, CorpusType, V, W>,
        ValueType,
        CorpusType,
        vector<CorpusType, allocator<CorpusType>>,
        W,
    >
where
    MapImplGetValueClosure<MapImpl<T, U, ValueType, CorpusType, V, W>, CorpusType>: Call_4<ValueType>,
    Self: MaybeGetRandomSeed<CorpusType>,
    optional<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>:
        ToBool + Deref<CorpusType>,
    MapImplInitClosure<T, U>: CallWithInner<U, CorpusType>,
    Ptr<V>: fast_hash::Get<U, U>,
    MapImpl<T, U, ValueType, CorpusType, V, W>: container_of_impl::Mutate<CorpusType>,
{
    #[inline(always)]
    unsafe fn get_random_value(&self, prng: BitGenRef) -> ValueType {
        DomainBase::<
            MapImpl<T, U, ValueType, CorpusType, V, W>,
            ValueType,
            CorpusType,
            vector<CorpusType, allocator<CorpusType>>,
            W,
        >::get_random_value_bit_gen_ref_3(self, prng)
    }
}

rt::forward!(DomainBaseExtMulPairwiseTreeClosure as GetRandomValue<FuzzExtMulPairwiseTree, 0, 0, (), ()>: get_random_value(&self, prng: BitGenRef) -> FuzzExtMulPairwiseTree = Self::get_random_value_ext_mul_pairwise_tree_closure);

impl<ValueType: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, const N: usize>
    GetRandomValue<ValueType, N, 0, (), ()>
    for DomainBase<MapImplConstructorOfClosure<T, U, V, ValueType, W, X, Y>, ValueType, tuple<W, X, Y>>
where
    MapImplGetValueClosure<MapImplConstructorOfClosure<T, U, V, ValueType, W, X, Y>, tuple<W, X, Y>>:
        CallWith2Values_8<ValueType>,
    Self: MaybeGetRandomSeed<tuple<W, X, Y>>,
    optional<tuple<W, X, Y>, OptionalMoveBaseTrue<tuple<W, X, Y>, __optional_copy_base<tuple<W, X, Y>>>>:
        ToBool + Deref<tuple<W, X, Y>>,
    MapImplInitClosure_2<ConstructorOfClosure<ValueType, T, U, V>, T, U, V>: CallWith3Inner<T, U, V, W, X, Y>,
    MapImplMutateClosure<MapImplConstructorOfClosure<T, U, V, ValueType, W, X, Y>, tuple<W, X, Y>>: CallWith2Values_5,
{
    #[inline(always)]
    unsafe fn get_random_value(&self, prng: BitGenRef) -> ValueType {
        <DomainBase<MapImplConstructorOfClosure<T, U, V, ValueType, W, X, Y>, ValueType, tuple<W, X, Y>>>::get_random_value_bit_gen_ref::<N>(self, prng)
    }
}

rt::forward!(DomainBase<MapImplBoolArbitraryImpl, SubType, TupleElementOfImplCorpusTypeVariantList> as GetRandomValue_2<SubType, false, (), (), (), 0>: get_random_value(&self, ret: Ptr<SubType>, prng: BitGenRef) = Self::get_random_value_constructor_of_closure);

impl<ValueType: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>
    GetRandomValue_2<ValueType, false, (), (), (), 0>
    for DomainBase<
        OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
        ValueType,
        variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
    >
where
    vector<ValueType, allocator<ValueType>>: rt::Destroy,
    __split_buffer<variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>>: rt::Destroy,
    optional<
        variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
        __optional_move_base<
            variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
            __optional_destruct_base<variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>>,
        >,
    >: rt::Destroy,
    variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>: rt::Destroy,
    SwitchClosure<
        4,
        OneOfImplGetValueClosure<
            OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
            variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
        >,
    >: CallWith3Values<
        unsafe fn(
            *mut ValueType,
            *mut OneOfImplGetValueClosure<
                OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
                variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
            >,
        ),
    >,
    VisitationBase: VisitAlt<
            __traits<X, Y, Z, T2>,
            T2_2,
            DestroyClosure<__traits<X, Y, Z, T2>>,
            Ptr<__dtor<__traits<X, Y, Z, T2>, T2_2>>,
        > + VisitAltAt<
            __traits<X, Y, Z, T2>,
            __move_constructor<__traits<X, Y, Z, T2>, T2_2>,
            T2_2,
            __move_constructor<__traits<X, Y, Z, T2>, T2_2>,
            GenericConstructClosure<__traits<X, Y, Z, T2>, __move_constructor<__traits<X, Y, Z, T2>, T2_2>, T2_2>,
        > + VisitAltAtCopyableAny<
            __traits<X, Y, Z, T2>,
            T2_2,
            GenericConstructClosure<__traits<X, Y, Z, T2>, Ptr<__copy_constructor<__traits<X, Y, Z, T2>, T2_2>>, T2_2>,
        >,
    __base<T2_2>: crate::lib::variant::Destroy,
    Self: ReportBadSeedAndExit<ValueType>,
    SwitchClosure<
        4,
        OneOfImplValidateCorpusValueClosure<
            OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
            variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
        >,
    >: CallWith3Values<
        unsafe fn(
            *mut Status,
            *mut OneOfImplValidateCorpusValueClosure<
                OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
                variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
            >,
        ),
    >,
    OneOfImplFromValueClosure<
        OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
        ValueType,
        optional<
            variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
            __optional_move_base<
                variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                __optional_destruct_base<
                    variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                >,
            >,
        >,
    >: one_of_impl::Call + Call_2 + Call_3 + one_of_impl::Call_4,
    T2_2: crate::lib::variant::New,
    __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
    OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>: HasProbabilityToReturnSeed<
            ValueType,
            variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
        >,
    SwitchClosure<4, OneOfImplInitClosure<OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>>>: CallWith3Values<
        unsafe fn(
            *mut variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
            *mut OneOfImplInitClosure<OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>>,
        ),
    >,
    SwitchClosure<
        4,
        OneOfImplMutateClosure<
            OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
            variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
        >,
    >: CallWith3Values<
        unsafe fn(
            *mut OneOfImplMutateClosure<
                OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
                variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
            >,
        ),
    >,
    SwitchClosure<
        4,
        OneOfImplMutateClosure_2<
            OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
            variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
        >,
    >: CallWith3Values<
        unsafe fn(
            *mut OneOfImplMutateClosure_2<
                OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
                variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
            >,
        ),
    >,
{
    #[inline(always)]
    unsafe fn get_random_value(&self, ret: Ptr<ValueType>, prng: BitGenRef) {
        <DomainBase<
            OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
            ValueType,
            variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
        >>::get_random_value_bit_gen_ref(self, ret, prng)
    }
}

rt::forward!(DomainBaseValueDomain as GetRandomValue_2<Value, false, (), (), (), 0>: get_random_value(&self, ret: Ptr<Value>, prng: BitGenRef) = Self::get_random_value_value_domain);
rt::forward!(DomainBase<OneOfImplRecursionGroup, RecursionGroup, VariantVariant> as GetRandomValue_2<RecursionGroup, false, (), (), (), 0>: get_random_value(&self, ret: Ptr<RecursionGroup>, prng: BitGenRef) = Self::get_random_value_recursion_group);
rt::forward!(DomainBaseFlagOneOfImpl as GetRandomValue<Flag, 0, 0, (), ()>: get_random_value(&self, prng: BitGenRef) -> Flag = Self::get_random_value_flag);
rt::forward!(DomainBaseI32ElementOfImpl as GetRandomValue<i32, 0, 0, (), ()>: get_random_value(&self, prng: BitGenRef) -> i32 = Self::get_random_value_i32_element_of_impl);
rt::forward!(DomainBaseU32ElementOfImpl as GetRandomValue<u32, 0, 0, (), ()>: get_random_value(&self, prng: BitGenRef) -> u32 = Self::get_random_value_u32);
rt::forward!(DomainBaseFuzzExtMulPairwiseTree as GetRandomValue<FuzzExtMulPairwiseTree, 0, 0, (), ()>: get_random_value(&self, prng: BitGenRef) -> FuzzExtMulPairwiseTree = Self::get_random_value_fuzz_ext_mul_pairwise_tree);
rt::forward!(DomainBaseI8OneOfImpl as GetRandomValue<i8, 0, 0, (), ()>: get_random_value(&self, prng: BitGenRef) -> i8 = Self::get_random_value_i8);
rt::forward!(DomainBaseConstructorOfClosureOneOfImpl as GetRandomValue<ValType, 0, 0, (), ()>: get_random_value(&self, prng: BitGenRef) -> ValType = Self::get_random_value_constructor_of_closure_one_of_impl);

impl<ValueType: Copy, T: Copy, U: Copy, V: Copy, CorpusType: Copy, W: Copy> GetRandomValue<ValueType, 0, 0, (), ()>
    for DomainBase<ReversibleMapImpl<T, U, V, ValueType, CorpusType, W>, ValueType, CorpusType>
where
    vector<ValueType, allocator<ValueType>>: rt::Destroy,
    ReversibleMapImplGetValueClosure<T, U, V, ValueType, CorpusType, W>: Call_11<ValueType>,
    Self: WithSeedsValue<vector<ValueType, allocator<ValueType>>, ReversibleMapImpl<T, U, V, ValueType, CorpusType, W>>,
    __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
    ReversibleMapImpl<T, U, V, ValueType, CorpusType, W>:
        HasProbabilityToReturnSeed_2<ValueType, CorpusType> + Mutate<CorpusType>,
    optional<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>:
        ToBool + Deref<CorpusType>,
    ReversibleMapImplInitClosure<T, U, V>: CallWithInnerU32<V, CorpusType>,
    Ptr<W>: fast_hash::Get<V, V>,
{
    #[inline(always)]
    unsafe fn get_random_value(&self, prng: BitGenRef) -> ValueType {
        <DomainBase<ReversibleMapImpl<T, U, V, ValueType, CorpusType, W>, ValueType, CorpusType>>::get_random_value_bit_gen_ref(self, prng)
    }
}

rt::forward!(DomainBaseGenericKind as GetRandomValue<variant_3<__traits_2<GenericKind, u32>, UnionGenericKind>, 0, 0, (), ()>: get_random_value(&self, prng: BitGenRef) -> variant_3<__traits_2<GenericKind, u32>, UnionGenericKind> = Self::get_random_value_generic_kind_variant);
rt::forward!(DomainBaseFunctionTypeVariant as GetRandomValue_2<variant_2<8, CopyAssignmentArrayType>, false, (), (), (), 0>: get_random_value(&self, ret: Ptr<variant_2<8, CopyAssignmentArrayType>>, prng: BitGenRef) = Self::get_random_value_function_type);
rt::forward!(DomainBaseNumType as GetRandomValue<VariantNumType, 0, 0, (), ()>: get_random_value(&self, prng: BitGenRef) -> VariantNumType = Self::get_random_value_num_type);
rt::forward!(DomainBase<InGrammarImpl, string, ASTNode> as GetRandomValue_2<string, false, (), (), (), 0>: get_random_value(&self, ret: Ptr<string>, prng: BitGenRef) = Self::get_random_value_pattern_node);

pub trait ConstructWithValue: Sized {
    unsafe fn construct(&self, v: Ptr<Status>);
}

pub trait Init: Sized {
    unsafe fn init(&self, prng: BitGenRef) -> ElementOfImplCorpusType;
}

pub trait Init_2<T>: Sized {
    unsafe fn init(&self, prng: BitGenRef) -> T;
}

pub trait Init_4<T>: Sized {
    unsafe fn init(&self, ret: Ptr<T>, prng: BitGenRef);
}

rt::forward!(DomainBaseBoolArbitraryImpl as InitWithTraversalCtx<bool, StatusOrData_2<bool>, InitTraversalContext<ArbitraryImplBool>>: init_with_traversal_ctx(&self, ret: Ptr<StatusOr<bool, StatusOrData_2<bool>>>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<ArbitraryImplBool>>) = Self::init_with_traversal_ctx);

impl<ValueType: Copy, T: Copy> InitWithTraversalCtx<ValueType, T, InitTraversalContext<ArbitraryImpl<ValueType>>>
    for DomainBase<
        ArbitraryImpl<ValueType>,
        ValueType,
        ValueType,
        vector<ValueType, allocator<ValueType>>,
        vector<ValueType, allocator<ValueType>>,
    >
where
    StatusOr<ValueType, T>: ConstructWithValue + ConstructInPlaceTDuration<ValueType, ValueType>,
    ArbitraryImpl<ValueType>: container_of_impl::Init<ValueType>,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<ValueType, T>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<ArbitraryImpl<ValueType>>>,
    ) {
        DomainBase::<
            ArbitraryImpl<ValueType>,
            ValueType,
            ValueType,
            vector<ValueType, allocator<ValueType>>,
            vector<ValueType, allocator<ValueType>>,
        >::init_with_traversal_ctx::<T>(self, ret, prng, ctx)
    }
}

impl<U: Copy, ValueType: Copy, T: Copy>
    InitWithTraversalCtxString<list<U, allocator<U>>, AssociativeContainerOfImpl<ValueType, T, U>>
    for DomainBase<AssociativeContainerOfImpl<ValueType, T, U>, ValueType, list<U, allocator<U>>>
where
    optional<
        list<U, allocator<U>>,
        __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
    >: rt::Destroy,
    list<U, allocator<U>>: rt::Destroy,
    vector<ValueType, allocator<ValueType>>: rt::Destroy,
    __split_buffer<list<U, allocator<U>>>: rt::Destroy,
    __list_imp<U, allocator<U>>: CreateNode<U, U, Ptr<U>> + DeleteNode<U, ()>,
    AssociativeContainerOfImpl<ValueType, T, U>: Grow<U> + HasProbabilityToReturnSeed<ValueType, list<U, allocator<U>>>,
    ContainerOfImplBase<AssociativeContainerOfImpl<ValueType, T, U>, ValueType, T, list<U, allocator<U>>>:
        aggregate_of_impl::FromValue<U, ValueType> + aggregate_of_impl::ValidateCorpusValue<list<U, allocator<U>>>,
    Self: ReportBadSeedAndExit<ValueType>,
    __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<list<U, allocator<U>>>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<AssociativeContainerOfImpl<ValueType, T, U>>>,
    ) {
        <DomainBase<AssociativeContainerOfImpl<ValueType, T, U>, ValueType, list<U, allocator<U>>>>::init_with_traversal_ctx(self, ret, prng, ctx)
    }
}

impl<ValueType: Copy, T: Copy>
    InitWithTraversalCtx<
        ElementOfImplCorpusType,
        StatusOrData<usize>,
        InitTraversalContext<ElementOfImpl<ValueType, T>>,
    >
    for DomainBase<ElementOfImpl<ValueType, T>, ValueType, ElementOfImplCorpusType, vector<usize, allocator<usize>>, T>
where
    ElementOfImpl<ValueType, T>: Init,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<usize>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<ElementOfImpl<ValueType, T>>>,
    ) {
        DomainBase::<ElementOfImpl<ValueType, T>, ValueType, ElementOfImplCorpusType, vector<usize, allocator<usize>>, T>::init_with_traversal_ctx(self, ret, prng, ctx)
    }
}

rt::forward!(DomainBase<ElementOfImplWasmOpcode, WasmOpcode, ElementOfImplCorpusType> as InitWithTraversalCtx<ElementOfImplCorpusType, StatusOrData<usize>, InitTraversalContextWasmOpcode>: init_with_traversal_ctx(&self, ret: Ptr<StatusOr<usize>>, prng: BitGenRef, ctx: Ptr<InitTraversalContextWasmOpcode>) = Self::init_with_traversal_ctx);

impl<ValueType: Copy, T: Copy> InitWithTraversalCtx<ValueType, T, InitTraversalContext<InRangeImpl<ValueType>>>
    for DomainBase<
        InRangeImpl<ValueType>,
        ValueType,
        ValueType,
        vector<ValueType, allocator<ValueType>>,
        vector<ValueType, allocator<ValueType>>,
    >
where
    StatusOr<ValueType, T>: ConstructWithValue + ConstructInPlaceTDuration<ValueType, ValueType>,
    InRangeImpl<ValueType>: Init_2<ValueType>,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<ValueType, T>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<InRangeImpl<ValueType>>>,
    ) {
        DomainBase::<
            InRangeImpl<ValueType>,
            ValueType,
            ValueType,
            vector<ValueType, allocator<ValueType>>,
            vector<ValueType, allocator<ValueType>>,
        >::init_with_traversal_ctx::<T>(self, ret, prng, ctx)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    InitWithTraversalCtx<T, U, InitTraversalContext<MapImpl<ArbitraryJsonPrimitiveClosure<V>, W, Value, T, X>>>
    for DomainBase<MapImpl<ArbitraryJsonPrimitiveClosure<V>, W, Value, T, X>, Value, T>
where
    StatusOr<T, U>: ConstructWithValue + ConstructInPlaceTDuration<T, T>,
    Self: MaybeGetRandomSeed<T>,
    optional<T, OptionalMoveBaseTrue<T, __optional_copy_base<T>>>: ToBool + Deref<T>,
    MapImplInitClosure<ArbitraryJsonPrimitiveClosure<V>, W>: CallWithInner<W, T>,
    Ptr<X>: fast_hash::Get<W, W>,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<T, U>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<MapImpl<ArbitraryJsonPrimitiveClosure<V>, W, Value, T, X>>>,
    ) {
        <DomainBase<MapImpl<ArbitraryJsonPrimitiveClosure<V>, W, Value, T, X>, Value, T>>::init_with_traversal_ctx::<U>(
            self, ret, prng, ctx,
        )
    }
}

rt::forward!(DomainBase<MapImplFlag, Flags<i32, i32, i32>, TupleFlagVariant> as InitWithTraversalCtx<TupleFlagVariant, StatusOrData<TupleFlagVariant>, InitTraversalContext<MapImplFlag>>: init_with_traversal_ctx(&self, ret: Ptr<StatusOr<TupleFlagVariant>>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<MapImplFlag>>) = <DomainBase<MapImplFlag, Flags<i32, i32, i32>, TupleFlagVariant>>::init_with_traversal_ctx::<StatusOrData<TupleFlagVariant>>);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    InitWithTraversalCtx<
        T,
        U,
        InitTraversalContext<MapImpl<ArbitraryBytesClosure<V>, W, V, T, X, vector<V, allocator<V>>>>,
    >
    for DomainBase<
        MapImpl<ArbitraryBytesClosure<V>, W, V, T, X, vector<V, allocator<V>>>,
        V,
        T,
        vector<T, allocator<T>>,
        vector<V, allocator<V>>,
    >
where
    StatusOr<T, U>: ConstructWithValue + ConstructInPlaceTDuration<T, T>,
    Self: MaybeGetRandomSeed<T>,
    optional<T, OptionalMoveBaseTrue<T, __optional_copy_base<T>>>: ToBool + Deref<T>,
    MapImplInitClosure<ArbitraryBytesClosure<V>, W>: CallWithInner<W, T>,
    Ptr<X>: fast_hash::Get<W, W>,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<T, U>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<MapImpl<ArbitraryBytesClosure<V>, W, V, T, X, vector<V, allocator<V>>>>>,
    ) {
        DomainBase::<
            MapImpl<ArbitraryBytesClosure<V>, W, V, T, X, vector<V, allocator<V>>>,
            V,
            T,
            vector<T, allocator<T>>,
            vector<V, allocator<V>>,
        >::init_with_traversal_ctx::<U>(self, ret, prng, ctx)
    }
}

rt::forward!(DomainBaseArbitraryBinopStructureClosure as InitWithTraversalCtx<tuple_1_2, StatusOrData<tuple_1_2>, InitTraversalContext<MapImplI32>>: init_with_traversal_ctx(&self, ret: Ptr<StatusOr<tuple_1_2>>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<MapImplI32>>) = Self::init_with_traversal_ctx::<StatusOrData<tuple_1_2>>);
rt::forward!(DomainBase<MapImplNumType, ValType, TupleTuple<tuple_1_3>> as InitWithTraversalCtx<TupleTuple<tuple_1_3>, StatusOrData<TupleTuple<tuple_1_3>>, InitTraversalContext<MapImplNumType>>: init_with_traversal_ctx(&self, ret: Ptr<StatusOr<TupleTuple<tuple_1_3>>>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<MapImplNumType>>) = <DomainBase<MapImplNumType, ValType, TupleTuple<tuple_1_3>>>::init_with_traversal_ctx::<StatusOrData<TupleTuple<tuple_1_3>>>);
rt::forward!(DomainBase<MapImplNumTypeVariant, ValType, TupleElementOfImplCorpusTypeVariant> as InitWithTraversalCtx<TupleElementOfImplCorpusTypeVariant, StatusOrData<TupleElementOfImplCorpusTypeVariant>, InitTraversalContext<MapImplNumTypeVariant>>: init_with_traversal_ctx(&self, ret: Ptr<StatusOr<TupleElementOfImplCorpusTypeVariant>>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<MapImplNumTypeVariant>>) = Self::init_with_traversal_ctx_constructor_of_closure);
rt::forward!(DomainBase<OneOfImplRecursionGroup, RecursionGroup, VariantVariant> as InitWithTraversalCtx<VariantVariant, StatusOrData<VariantVariant>, InitTraversalContext<OneOfImplRecursionGroup>>: init_with_traversal_ctx(&self, ret: Ptr<StatusOr<VariantVariant>>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<OneOfImplRecursionGroup>>) = Self::init_with_traversal_ctx);
rt::forward!(DomainBaseU32ElementOfImpl as domain_type_erasure::InitWithTraversalCtx<OneOfImplU32>: init_with_traversal_ctx(&self, ret: Ptr<StatusOrElementOfImplCorpusTypeVariantU32>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<OneOfImplU32>>) = Self::init_with_traversal_ctx);
rt::forward!(DomainBaseConstructorOfClosureOneOfImpl as InitWithTraversalCtxString<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>, OneOfImplConstructorOfClosure>: init_with_traversal_ctx(&self, ret: Ptr<StatusOr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<OneOfImplConstructorOfClosure>>) = Self::init_with_traversal_ctx);
rt::forward!(DomainBaseGenericKind as domain_type_erasure::InitWithTraversalCtx<VariantOfImplGenericKind>: init_with_traversal_ctx(&self, ret: Ptr<StatusOrElementOfImplCorpusTypeVariantU32>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<VariantOfImplGenericKind>>) = Self::init_with_traversal_ctx);

pub trait ToCorpus<T>: Sized {
    unsafe fn to_corpus(&self) -> optional_2<T>;
}

rt::forward!(DomainBaseBoolArbitraryImpl as ParseCorpus<bool>: parse_corpus(&self, obj: Ptr<IRObject>) -> optional_2<bool> = Self::parse_corpus);

impl<T: Copy> ParseCorpus<T> for DomainBase<ArbitraryImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>
where
    IRObject: ToCorpus<T>,
{
    #[inline(always)]
    unsafe fn parse_corpus(&self, obj: Ptr<IRObject>) -> optional_2<T> {
        DomainBase::<ArbitraryImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::parse_corpus(self, obj)
    }
}

rt::forward!(DomainBaseF64 as ParseCorpus<f64>: parse_corpus(&self, obj: Ptr<IRObject>) -> optional_2<f64> = Self::parse_corpus);

impl<T: Copy> ParseCorpus<T> for DomainBase<InRangeImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>
where
    IRObject: ToCorpus<T>,
{
    #[inline(always)]
    unsafe fn parse_corpus(&self, obj: Ptr<IRObject>) -> optional_2<T> {
        DomainBase::<InRangeImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::parse_corpus(self, obj)
    }
}

rt::forward!(DomainBaseFlag as ParseCorpus<Flag>: parse_corpus(&self, obj: Ptr<IRObject>) -> optional_2<i32> = Self::parse_corpus_flag);

pub trait ValidateCorpusValue<T>: Sized {
    unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<T>);
}

pub trait FromValue<T>: Sized {
    unsafe fn from_value(
        &self,
        ret: Ptr<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>,
        value: Ptr<T>,
    );
}

pub trait ReportBadSeedAndExit<ValueType>: Sized {
    unsafe fn report_bad_seed_and_exit(seed: Ptr<ValueType>, status: Ptr<Status>);
}

pub trait ValidateCorpusValueCopyableAny: Sized {
    unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>);
}

pub trait ValidateCorpusValueI8<T>: Sized {
    unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<T>);
}

rt::forward!(DomainBaseI32Array as WithSeedsI32<array<i32, 4>, AggregateOfImplI32ArbitraryImpl>: with_seeds(&self, seeds: Ptr<VectorI32Array>) -> Ptr<AggregateOfImplI32ArbitraryImpl> = Self::with_seeds);
rt::forward!(DomainBaseU8AggregateOfImpl as WithSeedsI32<array<u8, 16>, AggregateOfImplU8InRangeImplU8>: with_seeds(&self, seeds: Ptr<VectorU8Array16>) -> Ptr<AggregateOfImplU8InRangeImplU8> = Self::with_seeds);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    WithSeeds<T, AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, U, Domain<V>, W, X>>
    for DomainBase<AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, U, Domain<V>, W, X>, T, W>
where
    __split_buffer<W>: rt::Destroy,
    optional<W, __optional_move_base<W, __optional_destruct_base<W>>>: rt::Destroy,
    Ptr<W>: ConstructAtChunkSourceChunk<Ptr<W>, W, 0, 0, false> + DestroyAt<()>,
    AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, U, Domain<V>, W, X>:
        container_of_impl::ValidateCorpusValueCopyableAny<W>,
    AggregateOfImplFromValueClosure<T, AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, U, Domain<V>, W, X>>:
        CallWithUsize_4<W, (), ()>,
    AutodetectAggregatePrinter: PrintUserValue<T>,
{
    #[inline(always)]
    unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<T, allocator<T>>>,
    ) -> Ptr<AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, U, Domain<V>, W, X>> {
        <DomainBase<AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, U, Domain<V>, W, X>, T, W>>::with_seeds_vector::<(), ()>(self, seeds)
    }
}

rt::forward!(DomainBaseI32SetTuple as WithSeeds<TupleI32Set, AggregateOfImplI32Set>: with_seeds(&self, seeds: Ptr<vector<TupleI32Set, allocator<TupleI32Set>>>) -> Ptr<AggregateOfImplI32Set> = Self::with_seeds_vector::<SetI32AllocatorI32, InRangeImpl<i32>>);
rt::forward!(DomainBaseFunctionTypeAggregateOfImpl as WithSeeds<FunctionType, AggregateOfImplValType>: with_seeds(&self, seeds: Ptr<vector<FunctionType, allocator<FunctionType>>>) -> Ptr<AggregateOfImplValType> = Self::with_seeds_vector::<vector<ValType, allocator<ValType>>, MapImplNumTypeVariant>);
rt::forward!(DomainBase<AggregateOfImplSubType, RecursionGroup, TupleVariant> as WithSeeds<RecursionGroup, AggregateOfImplSubType>: with_seeds(&self, seeds: Ptr<vector<RecursionGroup, allocator<RecursionGroup>>>) -> Ptr<AggregateOfImplSubType> = <DomainBase<AggregateOfImplSubType, RecursionGroup, TupleVariant>>::with_seeds_vector::<(), ()>);

impl<ValueType: Copy, T: Copy, U: Copy, V: Copy>
    WithSeedsSimd128<ValueType, T, Domain<U>, Domain<U>, V, CopyableAny, CopyableAny>
    for DomainBase<
        AggregateOfImpl3<
            ValueType,
            { RequireCustomCorpusType::No as i32 },
            T,
            Domain<U>,
            Domain<U>,
            V,
            CopyableAny,
            CopyableAny,
        >,
        ValueType,
        tuple<V, CopyableAny, CopyableAny>,
    >
where
    __split_buffer<tuple<V, CopyableAny, CopyableAny>>: rt::Destroy,
    optional<
        tuple<V, CopyableAny, CopyableAny>,
        __optional_move_base<
            tuple<V, CopyableAny, CopyableAny>,
            __optional_destruct_base<tuple<V, CopyableAny, CopyableAny>>,
        >,
    >: rt::Destroy,
    Ptr<tuple<V, CopyableAny, CopyableAny>>: ConstructAtChunkSourceChunk<
            Ptr<tuple<V, CopyableAny, CopyableAny>>,
            tuple<V, CopyableAny, CopyableAny>,
            0,
            0,
            false,
        >,
    __tuple_impl_3<V, CopyableAny, CopyableAny>: Destroy_2,
    AggregateOfImplFromValueClosure<
        ValueType,
        AggregateOfImpl3<
            ValueType,
            { RequireCustomCorpusType::No as i32 },
            T,
            Domain<U>,
            Domain<U>,
            V,
            CopyableAny,
            CopyableAny,
        >,
    >: CallWith2Values_4<V, CopyableAny, CopyableAny>,
    AggregateOfImplValidateCorpusValueClosure<
        AggregateOfImpl3<
            ValueType,
            { RequireCustomCorpusType::No as i32 },
            T,
            Domain<U>,
            Domain<U>,
            V,
            CopyableAny,
            CopyableAny,
        >,
        tuple<V, CopyableAny, CopyableAny>,
    >: CallWith2Values_2,
    AutodetectAggregatePrinter: PrintUserValue<ValueType>,
{
    #[inline(always)]
    unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<ValueType, allocator<ValueType>>>,
    ) -> Ptr<
        AggregateOfImpl3<
            ValueType,
            { RequireCustomCorpusType::No as i32 },
            T,
            Domain<U>,
            Domain<U>,
            V,
            CopyableAny,
            CopyableAny,
        >,
    > {
        <DomainBase<
            AggregateOfImpl3<
                ValueType,
                { RequireCustomCorpusType::No as i32 },
                T,
                Domain<U>,
                Domain<U>,
                V,
                CopyableAny,
                CopyableAny,
            >,
            ValueType,
            tuple<V, CopyableAny, CopyableAny>,
        >>::with_seeds_vector(self, seeds)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    WithSeeds<
        T,
        AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, U, Domain<V>, W, X, tuple_4<Y, CopyableAny, Z, T2>>,
    >
    for DomainBase<
        AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, U, Domain<V>, W, X, tuple_4<Y, CopyableAny, Z, T2>>,
        T,
        tuple_4<Y, CopyableAny, Z, T2>,
    >
where
    __split_buffer<tuple_4<Y, CopyableAny, Z, T2>>: rt::Destroy,
    optional<
        tuple_4<Y, CopyableAny, Z, T2>,
        __optional_move_base<tuple_4<Y, CopyableAny, Z, T2>, __optional_destruct_base<tuple_4<Y, CopyableAny, Z, T2>>>,
    >: rt::Destroy,
    Ptr<tuple_4<Y, CopyableAny, Z, T2>>:
        ConstructAtChunkSourceChunk<Ptr<tuple_4<Y, CopyableAny, Z, T2>>, tuple_4<Y, CopyableAny, Z, T2>, 0, 0, false>,
    TupleImplUsize_2<Y, CopyableAny, Z, T2>: Destroy_3,
    AggregateOfImplFromValueClosure<
        T,
        AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, U, Domain<V>, W, X, tuple_4<Y, CopyableAny, Z, T2>>,
    >: CallWith3Values_5<Y, CopyableAny, Z, T2>,
    AggregateOfImplValidateCorpusValueClosure<
        AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, U, Domain<V>, W, X, tuple_4<Y, CopyableAny, Z, T2>>,
        tuple_4<Y, CopyableAny, Z, T2>,
    >: CallWith3Values_2,
    AutodetectAggregatePrinter: PrintUserValue<T>,
{
    #[inline(always)]
    unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<T, allocator<T>>>,
    ) -> Ptr<
        AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, U, Domain<V>, W, X, tuple_4<Y, CopyableAny, Z, T2>>,
    > {
        <DomainBase<
            AggregateOfImpl4<
                T,
                { RequireCustomCorpusType::No as i32 },
                U,
                Domain<V>,
                W,
                X,
                tuple_4<Y, CopyableAny, Z, T2>,
            >,
            T,
            tuple_4<Y, CopyableAny, Z, T2>,
        >>::with_seeds(self, seeds)
    }
}

rt::forward!(DomainBase<AggregateOfImplI32InRangeImplWasmOpcode, TupleWasmOpcodeBoolSimd128, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny> as WithSeeds<TupleWasmOpcodeBoolSimd128, AggregateOfImplI32InRangeImplWasmOpcode>: with_seeds(&self, seeds: Ptr<vector<TupleWasmOpcodeBoolSimd128, allocator<TupleWasmOpcodeBoolSimd128>>>) -> Ptr<AggregateOfImplI32InRangeImplWasmOpcode> = <DomainBase<AggregateOfImplI32InRangeImplWasmOpcode, TupleWasmOpcodeBoolSimd128, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>>::with_seeds);
rt::forward!(DomainBaseI32TupleI32 as WithSeeds<TupleI32I32U8Allocator, AggregateOfImplU8SequenceContainerOfImplBool>: with_seeds(&self, seeds: Ptr<vector<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>>) -> Ptr<AggregateOfImplU8SequenceContainerOfImplBool> = Self::with_seeds_i32);
rt::forward!(DomainBaseI32TupleU8 as WithSeedsSimd128<TupleI32I32U8, ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8, i32, i32, vector<u8, allocator<u8>>>: with_seeds(&self, seeds: Ptr<vector<TupleI32I32U8, allocator<TupleI32I32U8>>>) -> Ptr<AggregateOfImplU8SequenceContainerOfImplI32> = Self::with_seeds_i32);
rt::forward!(DomainBaseI32Tuple as WithSeedsValue<vector<tuple_1_2, allocator<tuple_1_2>>, AggregateOfImplI32>: with_seeds(&self, seeds: Ptr<vector<tuple_1_2, allocator<tuple_1_2>>>) -> Ptr<AggregateOfImplI32> = Self::with_seeds);
rt::forward!(DomainBaseStringTupleString as WithSeeds<TupleStringBasicStringString, AggregateOfImplStringStringSequenceContainerOfImpl>: with_seeds(&self, seeds: Ptr<vector<TupleStringBasicStringString, allocator<TupleStringBasicStringString>>>) -> Ptr<AggregateOfImplStringStringSequenceContainerOfImpl> = Self::with_seeds_tuple);
rt::forward!(DomainBaseI32VectorTuple as WithSeeds<TupleI32VectorI32, AggregateOfImplI32Vector>: with_seeds(&self, seeds: Ptr<vector<TupleI32VectorI32, allocator<TupleI32VectorI32>>>) -> Ptr<AggregateOfImplI32Vector> = Self::with_seeds_tuple);

impl<ValueType: Copy, const N: i32, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    WithSeeds<ValueType, AggregateOfImpl3<ValueType, N, T, U, V, W, X, Y>>
    for DomainBase<AggregateOfImpl3<ValueType, N, T, U, V, W, X, Y>, ValueType, tuple<W, X, Y>>
where
    __split_buffer<tuple<W, X, Y>>: rt::Destroy,
    optional<tuple<W, X, Y>, __optional_move_base<tuple<W, X, Y>, __optional_destruct_base<tuple<W, X, Y>>>>:
        rt::Destroy,
    Ptr<tuple<W, X, Y>>: ConstructAtChunkSourceChunk<Ptr<tuple<W, X, Y>>, tuple<W, X, Y>, 0, 0, false>,
    __tuple_impl_3<W, X, Y>: Destroy_2,
    AggregateOfImplFromValueClosure<ValueType, AggregateOfImpl3<ValueType, N, T, U, V, W, X, Y>>:
        CallWith2Values_4<W, X, Y>,
    Self: ReportBadSeedAndExit<ValueType>,
    AggregateOfImplValidateCorpusValueClosure<AggregateOfImpl3<ValueType, N, T, U, V, W, X, Y>, tuple<W, X, Y>>:
        CallWith2Values_2,
{
    #[inline(always)]
    unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<ValueType, allocator<ValueType>>>,
    ) -> Ptr<AggregateOfImpl3<ValueType, N, T, U, V, W, X, Y>> {
        <DomainBase<AggregateOfImpl3<ValueType, N, T, U, V, W, X, Y>, ValueType, tuple<W, X, Y>>>::with_seeds(
            self, seeds,
        )
    }
}

rt::forward!(DomainBaseStringTupleVoid as WithSeeds<TupleStringBasicStringI8, AggregateOfImplStringStringBasicString>: with_seeds(&self, seeds: Ptr<vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>>) -> Ptr<AggregateOfImplStringStringBasicString> = Self::with_seeds);
rt::forward!(DomainBase<AggregateOfImplFn, TupleStringBasicStringI8, TupleTuple<TupleCopyableAny>> as WithSeeds<TupleStringBasicStringI8, AggregateOfImplFn>: with_seeds(&self, seeds: Ptr<vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>>) -> Ptr<AggregateOfImplFn> = <DomainBase<AggregateOfImplFn, TupleStringBasicStringI8, TupleTuple<TupleCopyableAny>>>::with_seeds_vector);

impl<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy>
    WithSeeds<
        T,
        AggregateOfImpl1<
            T,
            N,
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            TupleList<list<W, allocator<W>>>,
        >,
    >
    for DomainBase<
        AggregateOfImpl1<
            T,
            N,
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            TupleList<list<W, allocator<W>>>,
        >,
        T,
        TupleList<list<W, allocator<W>>>,
    >
where
    __split_buffer<TupleList<list<W, allocator<W>>>>: rt::Destroy,
    optional<
        TupleList<list<W, allocator<W>>>,
        __optional_move_base<
            TupleList<list<W, allocator<W>>>,
            __optional_destruct_base<TupleList<list<W, allocator<W>>>>,
        >,
    >: rt::Destroy,
    TupleList<list<W, allocator<W>>>: rt::Destroy,
    optional<
        list<W, allocator<W>>,
        __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
    >: rt::Destroy,
    __list_imp<W, allocator<W>>: DeleteNode<W, ()>,
    Ptr<T>: BindAggregate<tuple_1<Ptr<vector<U, allocator<U>>>>>,
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
        vector<U, allocator<U>>,
        V,
        list<W, allocator<W>>,
    >: aggregate_of_impl::FromValue<W, vector<U, allocator<U>>>,
    AggregateOfImpl1<
        T,
        N,
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
        TupleList<list<W, allocator<W>>>,
    >: ValidateCorpusValue<TupleList<list<W, allocator<W>>>>,
    AutodetectAggregatePrinter: PrintUserValue<T>,
{
    #[inline(always)]
    unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<T, allocator<T>>>,
    ) -> Ptr<
        AggregateOfImpl1<
            T,
            N,
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            TupleList<list<W, allocator<W>>>,
        >,
    > {
        <DomainBase<
            AggregateOfImpl1<
                T,
                N,
                SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
                TupleList<list<W, allocator<W>>>,
            >,
            T,
            TupleList<list<W, allocator<W>>>,
        >>::with_seeds_vector(self, seeds)
    }
}

rt::forward!(DomainBase<AggregateOfImplModuleGraphSpec, TupleModuleGraphSpec, TupleU8Tuple> as WithSeeds<TupleModuleGraphSpec, AggregateOfImplModuleGraphSpec>: with_seeds(&self, seeds: Ptr<vector<TupleModuleGraphSpec, allocator<TupleModuleGraphSpec>>>) -> Ptr<AggregateOfImplModuleGraphSpec> = Self::with_seeds);
rt::forward!(DomainBaseWasmOpcodeWasmOpcode as WithSeeds<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, AggregateOfImplSimd128DomainFuzzBinopOp>: with_seeds(&self, seeds: Ptr<vector<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>>) -> Ptr<AggregateOfImplSimd128DomainFuzzBinopOp> = Self::with_seeds_wasm_opcode);
rt::forward!(DomainBase<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeWasmOpcodeSimd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny> as WithSeeds<TupleWasmOpcodeWasmOpcodeSimd128, AggregateOfImplWasmOpcodeElementOfImplWasmOpcode>: with_seeds(&self, seeds: Ptr<vector<TupleWasmOpcodeWasmOpcodeSimd128, allocator<TupleWasmOpcodeWasmOpcodeSimd128>>>) -> Ptr<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode> = Self::with_seeds);

impl<ValueType: Copy, T: Copy, U: Copy, CorpusType: Copy, V: Copy>
    WithSeedsValue<
        vector<ValueType, allocator<ValueType>>,
        AggregateOfImpl<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, U, CorpusType, V>,
    >
    for DomainBase<
        AggregateOfImpl<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, U, CorpusType, V>,
        ValueType,
        CorpusType,
    >
where
    __split_buffer<CorpusType>: rt::Destroy,
    FormatArgImpl: arg::Init<ValueType>,
    AggregateOfImpl<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, U, CorpusType, V>:
        container_of_impl::ValidateCorpusValueCopyableAny<CorpusType>,
    Ptr<CorpusType>: ConstructAtChunkSourceChunk<CorpusType, CorpusType, 0, 0, false>,
    AggregateOfImplFromValueClosure<
        ValueType,
        AggregateOfImpl<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, U, CorpusType, V>,
    >: CallWithUsize_3<CorpusType>,
{
    #[inline(always)]
    unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<ValueType, allocator<ValueType>>>,
    ) -> Ptr<AggregateOfImpl<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, U, CorpusType, V>> {
        <DomainBase<
            AggregateOfImpl<ValueType, { RequireCustomCorpusType::Yes as i32 }, T, U, CorpusType, V>,
            ValueType,
            CorpusType,
        >>::with_seeds_vector_2(self, seeds)
    }
}

rt::forward!(DomainBase<AggregateOfImplU8InRangeImplSourceModuleSpec, SourceModuleSpec, TupleU8ListU8> as WithSeeds<SourceModuleSpec, AggregateOfImplU8InRangeImplSourceModuleSpec>: with_seeds(&self, seeds: Ptr<vector<SourceModuleSpec, allocator<SourceModuleSpec>>>) -> Ptr<AggregateOfImplU8InRangeImplSourceModuleSpec> = Self::with_seeds);
rt::forward!(DomainBaseStmtSpecAggregateOfImpl as WithSeedsStmtSpec<StmtSpec, AggregateOfImplOpKind>: with_seeds(&self, seeds: Ptr<vector<StmtSpec, allocator<StmtSpec>>>) -> Ptr<AggregateOfImplOpKind> = Self::with_seeds_stmt_spec);
rt::forward!(DomainBaseThenExportSpec as WithSeedsStmtSpec<ThenExportSpec, AggregateOfImplU8ArbitraryImpl>: with_seeds(&self, seeds: Ptr<vector<ThenExportSpec, allocator<ThenExportSpec>>>) -> Ptr<AggregateOfImplU8ArbitraryImpl> = Self::with_seeds_then_export_spec);
rt::forward!(DomainBase<AggregateOfImplYes, ArrayType, TupleElementOfImplCorpusTypeTuple> as WithSeedsStmtSpec<ArrayType, AggregateOfImplYes>: with_seeds(&self, seeds: Ptr<vector<ArrayType, allocator<ArrayType>>>) -> Ptr<AggregateOfImplYes> = Self::with_seeds);
rt::forward!(DomainBase<AggregateOfImplConstructorOfClosure, FieldType, TupleElementOfImplCorpusTypeVariantVariant> as WithSeedsStmtSpec<FieldType, AggregateOfImplConstructorOfClosure>: with_seeds(&self, seeds: Ptr<vector<FieldType, allocator<FieldType>>>) -> Ptr<AggregateOfImplConstructorOfClosure> = Self::with_seeds);
rt::forward!(DomainBase<AggregateOfImpl_2, NumType, tuple_1_3> as WithSeedsValue<vector<NumType, allocator<NumType>>, AggregateOfImpl_2>: with_seeds(&self, seeds: Ptr<vector<NumType, allocator<NumType>>>) -> Ptr<AggregateOfImpl_2> = Self::with_seeds);

impl<ValueType: Copy> WithSeedsI8<vector<ValueType, allocator<ValueType>>, ArbitraryImpl<ValueType>>
    for DomainBase<
        ArbitraryImpl<ValueType>,
        ValueType,
        ValueType,
        vector<ValueType, allocator<ValueType>>,
        vector<ValueType, allocator<ValueType>>,
    >
where
    __split_buffer<ValueType>: rt::Destroy,
    Self: ReportBadSeedAndExit<ValueType>,
    Ptr<ValueType>: ConstructAtChunkSourceChunk<ValueType, ValueType, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn with_seeds(&self, seeds: Ptr<vector<ValueType, allocator<ValueType>>>) -> Ptr<ArbitraryImpl<ValueType>> {
        DomainBase::<
            ArbitraryImpl<ValueType>,
            ValueType,
            ValueType,
            vector<ValueType, allocator<ValueType>>,
            vector<ValueType, allocator<ValueType>>,
        >::with_seeds_vector(self, seeds)
    }
}

rt::forward!(DomainBaseF64 as WithSeedsI8<vector<f64, allocator<f64>>, ArbitraryImplF64>: with_seeds(&self, seeds: Ptr<vector<f64, allocator<f64>>>) -> Ptr<ArbitraryImplF64> = Self::with_seeds);

impl<T: Copy, U: Copy, V: Copy> WithSeeds<T, AssociativeContainerOfImpl<T, U, V>>
    for DomainBase<AssociativeContainerOfImpl<T, U, V>, T, list<V, allocator<V>>>
where
    __split_buffer<list<V, allocator<V>>>: rt::Destroy,
    optional<
        list<V, allocator<V>>,
        __optional_move_base<list<V, allocator<V>>, __optional_destruct_base<list<V, allocator<V>>>>,
    >: rt::Destroy,
    __list_imp<V, allocator<V>>: DeleteNode<V, ()>,
    ContainerOfImplBase<AssociativeContainerOfImpl<T, U, V>, T, U, list<V, allocator<V>>>:
        aggregate_of_impl::FromValue<V, T> + aggregate_of_impl::ValidateCorpusValue<list<V, allocator<V>>>,
    Self: ReportBadSeedAndExit<T>,
{
    #[inline(always)]
    unsafe fn with_seeds(&self, seeds: Ptr<vector<T, allocator<T>>>) -> Ptr<AssociativeContainerOfImpl<T, U, V>> {
        <DomainBase<AssociativeContainerOfImpl<T, U, V>, T, list<V, allocator<V>>>>::with_seeds::<U>(self, seeds)
    }
}

impl<T: Copy>
    WithSeeds<
        vector<T, allocator<T>>,
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
    >
    for DomainBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        vector<T, allocator<T>>,
        list<CopyableAny, allocator<CopyableAny>>,
    >
where
    Domain<T>: container_of_impl::FromValue<T, (), (), (), (), ()>
        + ValidateCorpusValueCopyableAnyCopyableAny<(), (), (), (), ()>,
    Self: ReportBadSeedAndExit<vector<T, allocator<T>>>,
{
    #[inline(always)]
    unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
    ) -> Ptr<SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>>
    {
        <DomainBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            vector<T, allocator<T>>,
            list<CopyableAny, allocator<CopyableAny>>,
        >>::with_seeds::<Domain<T>>(self, seeds)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    WithSeeds<
        vector<T, allocator<T>>,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            list<W, allocator<W>>,
        >,
    >
    for DomainBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            list<W, allocator<W>>,
        >,
        vector<T, allocator<T>>,
        list<W, allocator<W>>,
    >
where
    __split_buffer<list<W, allocator<W>>>: rt::Destroy,
    optional<
        list<W, allocator<W>>,
        __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
    >: rt::Destroy,
    list<W, allocator<W>>: rt::Destroy,
    __list_imp<W, allocator<W>>: DeleteNode<W, ()> + CreateNode<W, W, W>,
    optional<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>>: ToBool + container_of_impl::Deref<W>,
    Self: ReportBadSeedAndExit<vector<T, allocator<T>>>,
    MapImpl<U, V, T, W, X, vector<T, allocator<T>>>: container_of_impl::ValidateCorpusValue<W>,
{
    #[inline(always)]
    unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
    ) -> Ptr<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            list<W, allocator<W>>,
        >,
    > {
        <DomainBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
                list<W, allocator<W>>,
            >,
            vector<T, allocator<T>>,
            list<W, allocator<W>>,
        >>::with_seeds::<MapImpl<U, V, T, W, X, vector<T, allocator<T>>>>(self, seeds)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    WithSeeds<
        vector<T, allocator<T>>,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list<W, allocator<W>>,
        >,
    >
    for DomainBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list<W, allocator<W>>,
        >,
        vector<T, allocator<T>>,
        list<W, allocator<W>>,
    >
where
    __split_buffer<list<W, allocator<W>>>: rt::Destroy,
    optional<
        list<W, allocator<W>>,
        __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
    >: rt::Destroy,
    list<W, allocator<W>>: rt::Destroy,
    __list_imp<W, allocator<W>>: DeleteNode<W, ()> + CreateNode<W, W, W>,
    optional<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>>: ToBool + container_of_impl::Deref<W>,
    Self: ReportBadSeedAndExit<vector<T, allocator<T>>>,
    AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>:
        container_of_impl::ValidateCorpusValueCopyableAny<W>,
    AggregateOfImplFromValueClosure<T, AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>>:
        CallWithUsize_3<W>,
{
    #[inline(always)]
    unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
    ) -> Ptr<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list<W, allocator<W>>,
        >,
    > {
        <DomainBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                list<W, allocator<W>>,
            >,
            vector<T, allocator<T>>,
            list<W, allocator<W>>,
        >>::with_seeds::<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>>(self, seeds)
    }
}

rt::forward!(DomainBaseSourceModuleSpec as WithSeeds<vector<SourceModuleSpec, allocator<SourceModuleSpec>>, SequenceContainerOfImplSourceModuleSpec>: with_seeds(&self, seeds: Ptr<VectorSourceModuleSpec>) -> Ptr<SequenceContainerOfImplSourceModuleSpec> = Self::with_seeds::<AggregateOfImplU8InRangeImplSourceModuleSpec>);
rt::forward!(DomainBaseStmtSpecVector as WithSeeds<vector<StmtSpec, allocator<StmtSpec>>, SequenceContainerOfImplStmtSpec>: with_seeds(&self, seeds: Ptr<VectorStmtSpec>) -> Ptr<SequenceContainerOfImplStmtSpec> = Self::with_seeds::<AggregateOfImplOpKind>);
rt::forward!(DomainBaseRecursionGroup as WithSeeds<vector<RecursionGroup, allocator<RecursionGroup>>, SequenceContainerOfImplRecursionGroup>: with_seeds(&self, seeds: Ptr<VectorRecursionGroup>) -> Ptr<SequenceContainerOfImplRecursionGroup> = Self::with_seeds::<OneOfImplRecursionGroup>);
rt::forward!(DomainBaseSubType as WithSeeds<vector<SubType, allocator<SubType>>, SequenceContainerOfImplConstructorOfClosureSubType>: with_seeds(&self, seeds: Ptr<VectorSubType>) -> Ptr<SequenceContainerOfImplConstructorOfClosureSubType> = Self::with_seeds::<MapImplBoolArbitraryImpl>);
rt::forward!(DomainBaseBoolElementOfImpl as WithSeedsI8<VectorBool, ElementOfImpl<bool, VectorBool>>: with_seeds(&self, seeds: Ptr<VectorBool>) -> Ptr<ElementOfImpl<bool, VectorBool>> = Self::with_seeds);

impl<ValueType: Copy> WithSeedsI8<vector<ValueType, allocator<ValueType>>, ElementOfImpl<ValueType>>
    for DomainBase<ElementOfImpl<ValueType>, ValueType, ElementOfImplCorpusType>
where
    __wrap_iter<Ptr<ValueType>>: Find<ValueType, ()>,
    Self: ReportBadSeedAndExit<ValueType>,
{
    #[inline(always)]
    unsafe fn with_seeds(&self, seeds: Ptr<vector<ValueType, allocator<ValueType>>>) -> Ptr<ElementOfImpl<ValueType>> {
        <DomainBase<ElementOfImpl<ValueType>, ValueType, ElementOfImplCorpusType>>::with_seeds(self, seeds)
    }
}

impl<ValueType: Copy> WithSeedsI8<vector<ValueType, allocator<ValueType>>, InRangeImpl<ValueType>>
    for DomainBase<
        InRangeImpl<ValueType>,
        ValueType,
        ValueType,
        vector<ValueType, allocator<ValueType>>,
        vector<ValueType, allocator<ValueType>>,
    >
where
    __split_buffer<ValueType>: rt::Destroy,
    Self: ReportBadSeedAndExit<ValueType>,
    InRangeImpl<ValueType>: ValidateCorpusValueI8<ValueType>,
    Ptr<ValueType>: ConstructAtChunkSourceChunk<ValueType, ValueType, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn with_seeds(&self, seeds: Ptr<vector<ValueType, allocator<ValueType>>>) -> Ptr<InRangeImpl<ValueType>> {
        DomainBase::<
            InRangeImpl<ValueType>,
            ValueType,
            ValueType,
            vector<ValueType, allocator<ValueType>>,
            vector<ValueType, allocator<ValueType>>,
        >::with_seeds_vector(self, seeds)
    }
}

rt::forward!(DomainBaseInRegexpImpl as WithSeedsVector<string, InRegexpImpl>: with_seeds(&self, seeds: Ptr<vector<string, allocator<string>>>) -> Ptr<InRegexpImpl> = Self::with_seeds);

impl<ValueType: Copy, T: Copy, U: Copy, CorpusType: Copy, V: Copy>
    WithSeedsValue<
        vector<ValueType, allocator<ValueType>>,
        MapImpl<T, U, ValueType, CorpusType, V, vector<ValueType, allocator<ValueType>>>,
    >
    for DomainBase<
        MapImpl<T, U, ValueType, CorpusType, V, vector<ValueType, allocator<ValueType>>>,
        ValueType,
        CorpusType,
        vector<CorpusType, allocator<CorpusType>>,
        vector<ValueType, allocator<ValueType>>,
    >
where
    __split_buffer<CorpusType>: rt::Destroy,
    Self: ReportBadSeedAndExit<ValueType>,
    MapImpl<T, U, ValueType, CorpusType, V, vector<ValueType, allocator<ValueType>>>:
        container_of_impl::ValidateCorpusValue<CorpusType>,
    Ptr<CorpusType>: ConstructAtChunkSourceChunk<CorpusType, CorpusType, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<ValueType, allocator<ValueType>>>,
    ) -> Ptr<MapImpl<T, U, ValueType, CorpusType, V, vector<ValueType, allocator<ValueType>>>> {
        DomainBase::<
            MapImpl<T, U, ValueType, CorpusType, V, vector<ValueType, allocator<ValueType>>>,
            ValueType,
            CorpusType,
            vector<CorpusType, allocator<CorpusType>>,
            vector<ValueType, allocator<ValueType>>,
        >::with_seeds_vector(self, seeds)
    }
}

rt::forward!(DomainBase<MapImplStringBasicString, Value, TupleStringBasicStringI8> as WithSeeds<Value, MapImplStringBasicString>: with_seeds(&self, seeds: Ptr<vector<Value, allocator<Value>>>) -> Ptr<MapImplStringBasicString> = Self::with_seeds);
rt::forward!(DomainBaseArbitraryBinopStructureClosure as WithSeedsValue<VectorBool, MapImplI32>: with_seeds(&self, seeds: Ptr<VectorBool>) -> Ptr<MapImplI32> = Self::with_seeds);
rt::forward!(DomainBaseExtMulPairwiseTreeClosure as WithSeedsStmtSpec<FuzzExtMulPairwiseTree, MapImplWasmOpcode>: with_seeds(&self, seeds: Ptr<vector<FuzzExtMulPairwiseTree, allocator<FuzzExtMulPairwiseTree>>>) -> Ptr<MapImplWasmOpcode> = Self::with_seeds);
rt::forward!(DomainBaseConstructorOfClosure as WithSeedsValue<vector<FuzzBinopOp, allocator<FuzzBinopOp>>, MapImplI32InRangeImpl>: with_seeds(&self, seeds: Ptr<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>) -> Ptr<MapImplI32InRangeImpl> = Self::with_seeds);
rt::forward!(DomainBase<MapImplSharedFlag, RefType, crate::lib::tuple::TupleElementOfImplCorpusTypeVariant> as WithSeedsStmtSpec<RefType, MapImplSharedFlag>: with_seeds(&self, seeds: Ptr<vector<RefType, allocator<RefType>>>) -> Ptr<MapImplSharedFlag> = Self::with_seeds);
rt::forward!(DomainBase<MapImplBoolArbitraryImpl, SubType, TupleElementOfImplCorpusTypeVariantList> as WithSeeds<SubType, MapImplBoolArbitraryImpl>: with_seeds(&self, seeds: Ptr<vector<SubType, allocator<SubType>>>) -> Ptr<MapImplBoolArbitraryImpl> = Self::with_seeds);
rt::forward!(DomainBase<MapImplNumTypeVariant, ValType, TupleElementOfImplCorpusTypeVariant> as WithSeedsStmtSpec<ValType, MapImplNumTypeVariant>: with_seeds(&self, seeds: Ptr<vector<ValType, allocator<ValType>>>) -> Ptr<MapImplNumTypeVariant> = Self::with_seeds);

impl<ValueType: Copy, T: Copy, U: Copy, CorpusType: Copy, V: Copy>
    WithSeeds<ValueType, MapImpl<Option<unsafe fn(*mut ValueType, *const T)>, U, ValueType, CorpusType, V>>
    for DomainBase<
        MapImpl<Option<unsafe fn(*mut ValueType, *const T)>, U, ValueType, CorpusType, V>,
        ValueType,
        CorpusType,
    >
where
    __split_buffer<CorpusType>: rt::Destroy,
    optional<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>: rt::Destroy,
    Ptr<CorpusType>: ConstructAtChunkSourceChunk<Ptr<CorpusType>, CorpusType, 0, 0, false> + DestroyAt<()>,
    Self: ReportBadSeedAndExit<ValueType>,
    MapImpl<Option<unsafe fn(*mut ValueType, *const T)>, U, ValueType, CorpusType, V>:
        container_of_impl::ValidateCorpusValue<CorpusType>,
{
    #[inline(always)]
    unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<ValueType, allocator<ValueType>>>,
    ) -> Ptr<MapImpl<Option<unsafe fn(*mut ValueType, *const T)>, U, ValueType, CorpusType, V>> {
        <DomainBase<
            MapImpl<Option<unsafe fn(*mut ValueType, *const T)>, U, ValueType, CorpusType, V>,
            ValueType,
            CorpusType,
        >>::with_seeds_vector_2(self, seeds)
    }
}

impl<ValueType: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>
    WithSeeds<ValueType, OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>>
    for DomainBase<
        OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
        ValueType,
        variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
    >
where
    __split_buffer<variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>>: rt::Destroy,
    optional<
        variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
        __optional_move_base<
            variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
            __optional_destruct_base<variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>>,
        >,
    >: rt::Destroy,
    VisitationBase: VisitAlt<
            __traits<X, Y, Z, T2>,
            T2_2,
            DestroyClosure<__traits<X, Y, Z, T2>>,
            Ptr<__dtor<__traits<X, Y, Z, T2>, T2_2>>,
        > + VisitAltAt<
            __traits<X, Y, Z, T2>,
            __move_constructor<__traits<X, Y, Z, T2>, T2_2>,
            T2_2,
            __move_constructor<__traits<X, Y, Z, T2>, T2_2>,
            GenericConstructClosure<__traits<X, Y, Z, T2>, __move_constructor<__traits<X, Y, Z, T2>, T2_2>, T2_2>,
        >,
    __base<T2_2>: crate::lib::variant::Destroy,
    Self: ReportBadSeedAndExit<ValueType>,
    SwitchClosure<
        4,
        OneOfImplValidateCorpusValueClosure<
            OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
            variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
        >,
    >: CallWith3Values<
        unsafe fn(
            *mut Status,
            *mut OneOfImplValidateCorpusValueClosure<
                OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
                variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
            >,
        ),
    >,
    OneOfImplFromValueClosure<
        OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
        ValueType,
        optional<
            variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
            __optional_move_base<
                variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                __optional_destruct_base<
                    variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
                >,
            >,
        >,
    >: one_of_impl::Call + Call_2 + Call_3 + one_of_impl::Call_4,
    T2_2: crate::lib::variant::New,
{
    #[inline(always)]
    unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<ValueType, allocator<ValueType>>>,
    ) -> Ptr<OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>> {
        <DomainBase<
            OneOfImpl<T, U, V, W, ValueType, X, Y, Z, T2, T2_2>,
            ValueType,
            variant<__traits<X, Y, Z, T2>, __copy_constructor<__traits<X, Y, Z, T2>, T2_2>>,
        >>::with_seeds(self, seeds)
    }
}

rt::forward!(DomainBaseValueDomain as WithSeeds<Value, OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>>: with_seeds(&self, seeds: Ptr<vector<Value, allocator<Value>>>) -> Ptr<OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>> = Self::with_seeds);
rt::forward!(DomainBase<OneOfImplRecursionGroup, RecursionGroup, VariantVariant> as WithSeeds<RecursionGroup, OneOfImplRecursionGroup>: with_seeds(&self, seeds: Ptr<vector<RecursionGroup, allocator<RecursionGroup>>>) -> Ptr<OneOfImplRecursionGroup> = Self::with_seeds);
rt::forward!(DomainBaseI32ElementOfImpl as WithSeedsI32<i32, OneOfImplI32>: with_seeds(&self, seeds: Ptr<vector<i32, allocator<i32>>>) -> Ptr<OneOfImplI32> = Self::with_seeds);
rt::forward!(DomainBaseU32ElementOfImpl as WithSeedsI32<u32, OneOfImplU32>: with_seeds(&self, seeds: Ptr<vector<u32, allocator<u32>>>) -> Ptr<OneOfImplU32> = Self::with_seeds);
rt::forward!(DomainBaseFuzzExtMulPairwiseTree as WithSeedsStmtSpec<FuzzExtMulPairwiseTree, OneOfImplExtMulPairwiseTreeClosure>: with_seeds(&self, seeds: Ptr<vector<FuzzExtMulPairwiseTree, allocator<FuzzExtMulPairwiseTree>>>) -> Ptr<OneOfImplExtMulPairwiseTreeClosure> = Self::with_seeds);
rt::forward!(DomainBaseI8OneOfImpl as WithSeedsI32<i8, OneOfImplI8>: with_seeds(&self, seeds: Ptr<vector<i8, allocator<i8>>>) -> Ptr<OneOfImplI8> = Self::with_seeds);
rt::forward!(DomainBaseConstructorOfClosureOneOfImpl as WithSeedsStmtSpec<ValType, OneOfImplConstructorOfClosure>: with_seeds(&self, seeds: Ptr<vector<ValType, allocator<ValType>>>) -> Ptr<OneOfImplConstructorOfClosure> = Self::with_seeds);
rt::forward!(DomainBase<ReversibleMapImplArbitraryFloat32Closure, Float32, tuple_1_4> as WithSeedsValue<vector<Float32, allocator<Float32>>, ReversibleMapImplArbitraryFloat32Closure>: with_seeds(&self, seeds: Ptr<vector<Float32, allocator<Float32>>>) -> Ptr<ReversibleMapImplArbitraryFloat32Closure> = Self::with_seeds);
rt::forward!(DomainBaseArbitrarySimdClosure as WithSeedsValue<vector<Simd128, allocator<Simd128>>, ReversibleMapImplArbitrarySimdClosure>: with_seeds(&self, seeds: Ptr<vector<Simd128, allocator<Simd128>>>) -> Ptr<ReversibleMapImplArbitrarySimdClosure> = Self::with_seeds);

impl<ValueType: Copy, T: Copy>
    WithSeedsVector<
        ValueType,
        SequenceContainerOfImpl<
            ValueType,
            T,
            ValueType,
            ContainerDictionary<ValueType>,
            optional<
                DictionaryEntry<ValueType>,
                __optional_move_base<DictionaryEntry<ValueType>, __optional_destruct_base<DictionaryEntry<ValueType>>>,
            >,
        >,
    >
    for DomainBase<
        SequenceContainerOfImpl<
            ValueType,
            T,
            ValueType,
            ContainerDictionary<ValueType>,
            optional<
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
    optional<ValueType, __optional_move_base<ValueType, __optional_destruct_base<ValueType>>>: rt::Destroy,
    ContainerOfImplBase<
        SequenceContainerOfImpl<
            ValueType,
            T,
            ValueType,
            ContainerDictionary<ValueType>,
            optional<
                DictionaryEntry<ValueType>,
                __optional_move_base<DictionaryEntry<ValueType>, __optional_destruct_base<DictionaryEntry<ValueType>>>,
            >,
        >,
        ValueType,
        T,
        ValueType,
        ContainerDictionary<ValueType>,
        optional<
            DictionaryEntry<ValueType>,
            __optional_move_base<DictionaryEntry<ValueType>, __optional_destruct_base<DictionaryEntry<ValueType>>>,
        >,
    >: FromValue<ValueType> + aggregate_of_impl::ValidateCorpusValue<ValueType>,
    Self: ReportBadSeedAndExit<ValueType>,
    Ptr<ValueType>: ConstructAtChunkSourceChunk<Ptr<ValueType>, ValueType, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<ValueType, allocator<ValueType>>>,
    ) -> Ptr<
        SequenceContainerOfImpl<
            ValueType,
            T,
            ValueType,
            ContainerDictionary<ValueType>,
            optional<
                DictionaryEntry<ValueType>,
                __optional_move_base<DictionaryEntry<ValueType>, __optional_destruct_base<DictionaryEntry<ValueType>>>,
            >,
        >,
    > {
        DomainBase::<
            SequenceContainerOfImpl<
                ValueType,
                T,
                ValueType,
                ContainerDictionary<ValueType>,
                optional<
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
        >::with_seeds_vector(self, seeds)
    }
}

rt::forward!(DomainBaseSyntheticModuleKind as WithSeeds<vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>, SequenceContainerOfImplSyntheticModuleKind>: with_seeds(&self, seeds: Ptr<VectorSyntheticModuleKind>) -> Ptr<SequenceContainerOfImplSyntheticModuleKind> = Self::with_seeds_synthetic_module_kind);
rt::forward!(DomainBaseGenericKind as WithSeedsI32<variant_3<__traits_2<GenericKind, u32>, UnionGenericKind>, VariantOfImplGenericKind>: with_seeds(&self, seeds: Ptr<VectorGenericKind>) -> Ptr<VariantOfImplGenericKind> = Self::with_seeds);
rt::forward!(DomainBaseFunctionTypeVariant as WithSeeds<variant_2<8, CopyAssignmentArrayType>, VariantOfImplFunctionType>: with_seeds(&self, seeds: Ptr<VectorFunctionType>) -> Ptr<VariantOfImplFunctionType> = Self::with_seeds);
rt::forward!(DomainBaseNumType as WithSeedsStmtSpec<VariantNumType, VariantOfImplNumType>: with_seeds(&self, seeds: Ptr<vector<VariantNumType, allocator<VariantNumType>>>) -> Ptr<VariantOfImplNumType> = Self::with_seeds);
rt::forward!(DomainBase<InGrammarImpl, string, ASTNode> as WithSeeds<string, InGrammarImpl>: with_seeds(&self, seeds: Ptr<vector<string, allocator<string>>>) -> Ptr<InGrammarImpl> = Self::with_seeds);

pub trait Init_8<T>: Sized {
    unsafe fn init(&self, prng: BitGenRef) -> T;
}

pub trait Init_5<T>: Sized {
    unsafe fn init(&self, ret: Ptr<T>, prng: BitGenRef);
}

pub trait Init_3<T, U, V>: Sized {
    unsafe fn init(&self, ret: Ptr<tuple<T, U, V>>, prng: BitGenRef);
}

pub trait Init_6<T, U, V, W, const N: usize, const M: usize>: Sized {
    unsafe fn init(&self, ret: Ptr<tuple_4<T, U, V, W>>, prng: BitGenRef);
}

pub trait Init_7<T>: Sized {
    unsafe fn init(&self, ret: Ptr<T>, prng: BitGenRef);
}

pub trait Mutate<T>: Sized {
    unsafe fn mutate(&self, val: Ptr<T>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool);
}

rt::forward!(DomainBase<IndirectDomain, Value, CopyableAny> as domain_type_erasure::GetRandomCorpusValue_2<(), ()>: get_random_corpus_value(&self, ret: Ptr<CopyableAny>, prng: BitGenRef) = Self::get_random_corpus_value);
rt::forward!(DomainBase<OwningDomain, Value, CopyableAny> as domain_type_erasure::GetRandomCorpusValue_2<(), ()>: get_random_corpus_value(&self, ret: Ptr<CopyableAny>, prng: BitGenRef) = Self::get_random_corpus_value);

impl<CorpusType: Copy, ValueType: Copy, const N: i32, T: Copy, U: Copy, V: Copy> GetRandomCorpusValue_3<CorpusType, V>
    for DomainBase<
        AggregateOfImpl1<ValueType, N, T, CorpusType, U>,
        ValueType,
        CorpusType,
        vector<CorpusType, allocator<CorpusType>>,
        vector<ValueType, allocator<ValueType>>,
    >
where
    Self: MaybeGetRandomSeed<CorpusType>,
    optional<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>:
        ToBool + Deref<CorpusType>,
    AggregateOfImplInitClosure_4<ValueType, N, T>: CallWithInnerI32<T, CorpusType>,
    Ptr<U>: fast_hash::Get<T, T>,
    Ptr<CorpusType>: BindAggregate<tuple_1<Ptr<V>>>,
    SwitchClosure<1, AggregateOfImplMutateClosure<AggregateOfImpl1<ValueType, N, T, CorpusType, U>, tuple_1<Ptr<V>>>>:
        Call<ValueType, N, T, CorpusType, U, V>,
{
    #[inline(always)]
    unsafe fn get_random_corpus_value(&self, prng: BitGenRef) -> CorpusType {
        DomainBase::<
            AggregateOfImpl1<ValueType, N, T, CorpusType, U>,
            ValueType,
            CorpusType,
            vector<CorpusType, allocator<CorpusType>>,
            vector<ValueType, allocator<ValueType>>,
        >::get_random_corpus_value_bit_gen_ref::<V>(self, prng)
    }
}

impl<CorpusType: Copy, ValueType: Copy, const N: i32, T: Copy, U: Copy, V: Copy>
    domain_type_erasure::GetRandomCorpusValue<CorpusType, V>
    for DomainBase<
        AggregateOfImpl1<ValueType, N, T, CorpusType, U>,
        ValueType,
        CorpusType,
        vector<CorpusType, allocator<CorpusType>>,
        vector<ValueType, allocator<ValueType>>,
    >
where
    CorpusType: rt::Destroy,
    AggregateOfImpl1<ValueType, N, T, CorpusType, U>: Init_7<CorpusType>,
    Ptr<CorpusType>: BindAggregate<tuple_1<Ptr<V>>>,
    SwitchClosure<1, AggregateOfImplMutateClosure<AggregateOfImpl1<ValueType, N, T, CorpusType, U>, tuple_1<Ptr<V>>>>:
        Call<ValueType, N, T, CorpusType, U, V>,
{
    #[inline(always)]
    unsafe fn get_random_corpus_value(&self, ret: Ptr<CorpusType>, prng: BitGenRef) {
        DomainBase::<
            AggregateOfImpl1<ValueType, N, T, CorpusType, U>,
            ValueType,
            CorpusType,
            vector<CorpusType, allocator<CorpusType>>,
            vector<ValueType, allocator<ValueType>>,
        >::get_random_corpus_value::<V>(self, ret, prng)
    }
}

rt::forward!(DomainBaseF64 as GetRandomCorpusValue<f64>: get_random_corpus_value(&self, prng: BitGenRef) -> f64 = Self::get_random_corpus_value);

impl<U: Copy, ValueType: Copy, T: Copy, const N: bool> GetRandomCorpusValue_2<list<U, allocator<U>>, (), (), (), N, 0>
    for DomainBase<AssociativeContainerOfImpl<ValueType, T, U>, ValueType, list<U, allocator<U>>>
where
    optional<
        list<U, allocator<U>>,
        __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
    >: rt::Destroy,
    list<U, allocator<U>>: rt::Destroy,
    vector<ValueType, allocator<ValueType>>: rt::Destroy,
    __split_buffer<list<U, allocator<U>>>: rt::Destroy,
    __list_imp<U, allocator<U>>: CreateNode<U, U, Ptr<U>> + DeleteNode<U, ()>,
    AssociativeContainerOfImpl<ValueType, T, U>:
        Grow<U> + HasProbabilityToReturnSeed<ValueType, list<U, allocator<U>>> + MutateElementWithVal<U>,
    ContainerOfImplBase<AssociativeContainerOfImpl<ValueType, T, U>, ValueType, T, list<U, allocator<U>>>:
        aggregate_of_impl::FromValue<U, ValueType> + aggregate_of_impl::ValidateCorpusValue<list<U, allocator<U>>>,
    Self: ReportBadSeedAndExit<ValueType>,
    __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
{
    #[inline(always)]
    unsafe fn get_random_corpus_value(&self, ret: Ptr<list<U, allocator<U>>>, prng: BitGenRef) {
        <DomainBase<AssociativeContainerOfImpl<ValueType, T, U>, ValueType, list<U, allocator<U>>>>::get_random_corpus_value::<N>(self, ret, prng)
    }
}

rt::forward!(DomainBaseFlag as GetRandomCorpusValue<Flag>: get_random_corpus_value(&self, prng: BitGenRef) -> Flag = Self::get_random_corpus_value);

impl<ValueType: Copy, T: Copy, U: Copy> domain_type_erasure::GetRandomCorpusValue_2<T, U>
    for DomainBase<FilterImpl<ValueType>, ValueType, CopyableAny>
where
    vector<ValueType, allocator<ValueType>>: rt::Destroy,
    FilterImpl<ValueType>: ValidateCorpusValueCopyableAny + HasProbabilityToReturnSeed_9 + RunFilter,
    __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
{
    #[inline(always)]
    unsafe fn get_random_corpus_value(&self, ret: Ptr<CopyableAny>, prng: BitGenRef) {
        <DomainBase<FilterImpl<ValueType>, ValueType, CopyableAny>>::get_random_corpus_value::<T, U>(self, ret, prng)
    }
}

impl<CorpusType: Copy, T: Copy, U: Copy, ValueType: Copy, V: Copy, W: Copy> GetRandomCorpusValue_3<CorpusType, ()>
    for DomainBase<
        MapImpl<T, U, ValueType, CorpusType, V, W>,
        ValueType,
        CorpusType,
        vector<CorpusType, allocator<CorpusType>>,
        W,
    >
where
    Self: MaybeGetRandomSeed<CorpusType>,
    optional<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>:
        ToBool + Deref<CorpusType>,
    MapImplInitClosure<T, U>: CallWithInner<U, CorpusType>,
    Ptr<V>: fast_hash::Get<U, U>,
    MapImpl<T, U, ValueType, CorpusType, V, W>: container_of_impl::Mutate<CorpusType>,
{
    #[inline(always)]
    unsafe fn get_random_corpus_value(&self, prng: BitGenRef) -> CorpusType {
        DomainBase::<
            MapImpl<T, U, ValueType, CorpusType, V, W>,
            ValueType,
            CorpusType,
            vector<CorpusType, allocator<CorpusType>>,
            W,
        >::get_random_corpus_value(self, prng)
    }
}

impl<CorpusType: Copy, T: Copy, U: Copy, ValueType: Copy, V: Copy>
    domain_type_erasure::GetRandomCorpusValue<CorpusType, ()>
    for DomainBase<MapImpl<T, U, ValueType, CorpusType, V>, ValueType, CorpusType>
where
    CorpusType: rt::Destroy,
    MapImpl<T, U, ValueType, CorpusType, V>: Init_4<CorpusType> + container_of_impl::Mutate<CorpusType>,
{
    #[inline(always)]
    unsafe fn get_random_corpus_value(&self, ret: Ptr<CorpusType>, prng: BitGenRef) {
        <DomainBase<MapImpl<T, U, ValueType, CorpusType, V>, ValueType, CorpusType>>::get_random_corpus_value_bit_gen_ref(self, ret, prng)
    }
}

rt::forward!(DomainBaseU32ElementOfImpl as GetRandomCorpusValue_4: get_random_corpus_value(&self, prng: BitGenRef) -> variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32> = Self::get_random_corpus_value);

impl<
    CorpusType: Copy,
    ValueType: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    const N: bool,
    const M: usize,
> GetRandomCorpusValue_2<CorpusType, W, X, Y, N, M>
    for DomainBase<
        SequenceContainerOfImpl<ValueType, T, CorpusType, U, V>,
        ValueType,
        CorpusType,
        vector<CorpusType, allocator<CorpusType>>,
        vector<ValueType, allocator<ValueType>>,
    >
where
    CorpusType: rt::Destroy,
    SequenceContainerOfImplBase<ValueType, T, CorpusType, U, V>: aggregate_of_impl::Init<CorpusType>,
    ContainerOfImplBase<SequenceContainerOfImpl<ValueType, T, CorpusType, U, V>, ValueType, T, CorpusType, U, V>:
        aggregate_of_impl::Mutate<CorpusType, W, X, Y, N, M>,
{
    #[inline(always)]
    unsafe fn get_random_corpus_value(&self, ret: Ptr<CorpusType>, prng: BitGenRef) {
        DomainBase::<
            SequenceContainerOfImpl<ValueType, T, CorpusType, U, V>,
            ValueType,
            CorpusType,
            vector<CorpusType, allocator<CorpusType>>,
            vector<ValueType, allocator<ValueType>>,
        >::get_random_corpus_value::<W, X, Y, N, M>(self, ret, prng)
    }
}

rt::forward!(DomainBaseGenericKind as GetRandomCorpusValue_4: get_random_corpus_value(&self, prng: BitGenRef) -> variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32> = Self::get_random_corpus_value);

pub trait WithSeedsI32<ValueType, Derived>: Sized {
    unsafe fn with_seeds(&self, seeds: Ptr<vector<ValueType, allocator<ValueType>>>) -> Ptr<Derived>;
}

pub trait WithSeeds<ValueType, Derived>: Sized {
    unsafe fn with_seeds(&self, seeds: Ptr<vector<ValueType, allocator<ValueType>>>) -> Ptr<Derived>;
}

pub trait WithSeedsSimd128<ValueType, T, U, V, W, X, Y>: Sized {
    unsafe fn with_seeds(
        &self,
        seeds: Ptr<vector<ValueType, allocator<ValueType>>>,
    ) -> Ptr<AggregateOfImpl3<ValueType, { RequireCustomCorpusType::No as i32 }, T, U, V, W, X, Y>>;
}

pub trait WithSeedsValue<T, Derived>: Sized {
    unsafe fn with_seeds(&self, seeds: Ptr<T>) -> Ptr<Derived>;
}

pub trait WithSeedsStmtSpec<ValueType, Derived>: Sized {
    unsafe fn with_seeds(&self, seeds: Ptr<vector<ValueType, allocator<ValueType>>>) -> Ptr<Derived>;
}

pub trait WithSeedsI8<T, Derived>: Sized {
    unsafe fn with_seeds(&self, seeds: Ptr<T>) -> Ptr<Derived>;
}

pub trait WithSeedsVector<ValueType, Derived>: Sized {
    unsafe fn with_seeds(&self, seeds: Ptr<vector<ValueType, allocator<ValueType>>>) -> Ptr<Derived>;
}

pub trait HasProbabilityToReturnSeed_4<ValueType, CorpusType>: Sized {
    unsafe fn value() -> f64;
}

pub trait HasProbabilityToReturnSeed<ValueType, CorpusType>: Sized {
    unsafe fn value() -> f64;
}

pub trait HasProbabilityToReturnSeed_11<CorpusType>: Sized {
    unsafe fn value() -> f64;
}

pub trait HasProbabilityToReturnSeed_5: Sized {
    unsafe fn value() -> f64;
}

pub trait HasProbabilityToReturnSeed_3<ValueType, CorpusType>: Sized {
    unsafe fn value() -> f64;
}

pub trait HasProbabilityToReturnSeed_2<ValueType, CorpusType>: Sized {
    unsafe fn value() -> f64;
}

pub trait HasProbabilityToReturnSeed_6: Sized {
    unsafe fn value() -> f64;
}

pub trait HasProbabilityToReturnSeed_10<ValueType, CorpusType>: Sized {
    unsafe fn value() -> f64;
}

pub trait HasProbabilityToReturnSeed_7<ValueType, CorpusType>: Sized {
    unsafe fn value() -> f64;
}

pub trait HasProbabilityToReturnSeed_9: Sized {
    unsafe fn value() -> f64;
}

pub trait HasProbabilityToReturnSeed_12: Sized {
    unsafe fn value() -> f64;
}

pub trait HasProbabilityToReturnSeed_8<ValueType, CorpusType>: Sized {
    unsafe fn value() -> f64;
}

impl<T: Copy, U: Copy, V: Copy> MaybeGetRandomSeed<tuple_1_2>
    for DomainBase<T, U, tuple_1_2, vector<tuple_1_2, allocator<tuple_1_2>>, V>
where
    V: rt::Destroy,
    Self: WithSeedsValue<V, T>,
    __policy_func<unsafe fn(*mut V, *const __policy_storage)>: Assign,
    T: HasProbabilityToReturnSeed_2<U, tuple_1_2>,
{
    #[inline(always)]
    unsafe fn maybe_get_random_seed(&self, prng: BitGenRef) -> OptionalI32Tuple {
        DomainBase::<T, U, tuple_1_2, vector<tuple_1_2, allocator<tuple_1_2>>, V>::maybe_get_random_seed_bit_gen_ref_2(
            self, prng,
        )
    }
}

rt::forward!(DomainBase<AggregateOfImplDriverActionKind, DriverActionSpec, TupleElementOfImplCorpusTypeU8> as MaybeGetRandomSeed<TupleElementOfImplCorpusTypeU8>: maybe_get_random_seed(&self, prng: BitGenRef) -> OptionalElementOfImplCorpusTypeTupleU8 = <DomainBase<AggregateOfImplDriverActionKind, DriverActionSpec, TupleElementOfImplCorpusTypeU8>>::maybe_get_random_seed_bit_gen_ref_2);
rt::forward!(DomainBase<AggregateOfImplU8, EdgeSpec, TupleU8ElementOfImplCorpusType> as MaybeGetRandomSeed<TupleU8ElementOfImplCorpusType>: maybe_get_random_seed(&self, prng: BitGenRef) -> OptionalU8Tuple = <DomainBase<AggregateOfImplU8, EdgeSpec, TupleU8ElementOfImplCorpusType>>::maybe_get_random_seed_bit_gen_ref_2);
rt::forward!(DomainBase<AggregateOfImpl_2, NumType, tuple_1_3> as MaybeGetRandomSeed<tuple_1_3>: maybe_get_random_seed(&self, prng: BitGenRef) -> OptionalElementOfImplCorpusTypeTuple = <DomainBase<AggregateOfImpl_2, NumType, tuple_1_3>>::maybe_get_random_seed_bit_gen_ref_2);
rt::forward!(DomainBase<MapImplBool, Value, TupleBool> as MaybeGetRandomSeed<TupleBool>: maybe_get_random_seed(&self, prng: BitGenRef) -> OptionalBool = <DomainBase<MapImplBool, Value, TupleBool>>::maybe_get_random_seed_bit_gen_ref_2);
rt::forward!(DomainBase<MapImplF64, Value, TupleF64> as MaybeGetRandomSeed<TupleF64>: maybe_get_random_seed(&self, prng: BitGenRef) -> OptionalF64Tuple = <DomainBase<MapImplF64, Value, TupleF64>>::maybe_get_random_seed_bit_gen_ref_2);
rt::forward!(DomainBase<MapImplFlag, Flags<i32, i32, i32>, TupleFlagVariant> as MaybeGetRandomSeed<TupleFlagVariant>: maybe_get_random_seed(&self, prng: BitGenRef) -> OptionalFlagTuple = <DomainBase<MapImplFlag, Flags<i32, i32, i32>, TupleFlagVariant>>::maybe_get_random_seed_bit_gen_ref_2);

impl<T: Copy> MaybeGetRandomSeed<TupleI8>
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
    >: container_of_impl::ValidateCorpusValue<TupleI8> + HasProbabilityToReturnSeed_2<T, TupleI8>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
{
    #[inline(always)]
    unsafe fn maybe_get_random_seed(&self, prng: BitGenRef) -> OptionalI8Tuple {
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
        >::maybe_get_random_seed_bit_gen_ref_2(self, prng)
    }
}

rt::forward!(DomainBase<MapImplNumType, ValType, TupleTuple<tuple_1_3>> as MaybeGetRandomSeed<TupleTuple<tuple_1_3>>: maybe_get_random_seed(&self, prng: BitGenRef) -> optional<TupleTuple<tuple_1_3>, OptionalMoveBaseElementOfImplCorpusTypeTuple> = <DomainBase<MapImplNumType, ValType, TupleTuple<tuple_1_3>>>::maybe_get_random_seed_bit_gen_ref_2);
rt::forward!(DomainBaseConstructorOfClosure as MaybeGetRandomSeed<tuple<i32, i32, tuple_1_2>>: maybe_get_random_seed(&self, prng: BitGenRef) -> OptionalI32TupleI32 = Self::maybe_get_random_seed_bit_gen_ref_2);
rt::forward!(DomainBase<ReversibleMapImplArbitraryFloat32Closure, Float32, tuple_1_4> as MaybeGetRandomSeed<tuple_1_4>: maybe_get_random_seed(&self, prng: BitGenRef) -> OptionalU32Tuple = <DomainBase<ReversibleMapImplArbitraryFloat32Closure, Float32, tuple_1_4>>::maybe_get_random_seed_bit_gen_ref_2);
rt::forward!(DomainBaseArbitrarySimdClosure as MaybeGetRandomSeed<TupleArray<array<i32, 4>>>: maybe_get_random_seed(&self, prng: BitGenRef) -> OptionalI32Array = Self::maybe_get_random_seed_bit_gen_ref_2);
rt::forward!(DomainBaseStmtSpecAggregateOfImpl as MaybeGetRandomSeed<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>: maybe_get_random_seed(&self, prng: BitGenRef) -> OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType = Self::maybe_get_random_seed_bit_gen_ref);

impl<T: Copy, U: Copy, V: Copy, W: Copy> MaybeGetRandomSeed<tuple<T, ElementOfImplCorpusType, U>>
    for DomainBase<V, W, tuple<T, ElementOfImplCorpusType, U>>
where
    vector<W, allocator<W>>: rt::Destroy,
    Self: WithSeedsStmtSpec<W, V>,
    __policy_func<unsafe fn(*mut vector<W, allocator<W>>, *const __policy_storage)>: Assign,
    V: HasProbabilityToReturnSeed_7<W, tuple<T, ElementOfImplCorpusType, U>>,
{
    #[inline(always)]
    unsafe fn maybe_get_random_seed(
        &self,
        prng: BitGenRef,
    ) -> optional<
        tuple<T, ElementOfImplCorpusType, U>,
        OptionalMoveBaseTrue<
            tuple<T, ElementOfImplCorpusType, U>,
            __optional_copy_base<tuple<T, ElementOfImplCorpusType, U>>,
        >,
    > {
        <DomainBase<V, W, tuple<T, ElementOfImplCorpusType, U>>>::maybe_get_random_seed_bit_gen_ref(self, prng)
    }
}

rt::forward!(DomainBase<AggregateOfImplYes, ArrayType, TupleElementOfImplCorpusTypeTuple> as MaybeGetRandomSeed<TupleElementOfImplCorpusTypeTuple>: maybe_get_random_seed(&self, prng: BitGenRef) -> OptionalElementOfImplCorpusTypeVariantTuple = <DomainBase<AggregateOfImplYes, ArrayType, TupleElementOfImplCorpusTypeTuple>>::maybe_get_random_seed_bit_gen_ref);
rt::forward!(DomainBase<AggregateOfImplConstructorOfClosure, FieldType, TupleElementOfImplCorpusTypeVariantVariant> as MaybeGetRandomSeed<TupleElementOfImplCorpusTypeVariantVariant>: maybe_get_random_seed(&self, prng: BitGenRef) -> OptionalElementOfImplCorpusTypeVariant_4 = <DomainBase<AggregateOfImplConstructorOfClosure, FieldType, TupleElementOfImplCorpusTypeVariantVariant>>::maybe_get_random_seed_bit_gen_ref);
rt::forward!(DomainBaseExtMulPairwiseTreeClosure as MaybeGetRandomSeed<tuple_13<ElementOfImplCorpusType, u8, bool>>: maybe_get_random_seed(&self, prng: BitGenRef) -> OptionalElementOfImplCorpusTypeTupleU8U8 = Self::maybe_get_random_seed_bit_gen_ref);
rt::forward!(DomainBase<MapImplNumTypeVariant, ValType, TupleElementOfImplCorpusTypeVariant> as MaybeGetRandomSeed<TupleElementOfImplCorpusTypeVariant>: maybe_get_random_seed(&self, prng: BitGenRef) -> OptionalElementOfImplCorpusTypeVariant_3 = <DomainBase<MapImplNumTypeVariant, ValType, TupleElementOfImplCorpusTypeVariant>>::maybe_get_random_seed_bit_gen_ref);
rt::forward!(DomainBaseFuzzExtMulPairwiseTree as MaybeGetRandomSeed<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>: maybe_get_random_seed(&self, prng: BitGenRef) -> optional<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType> = Self::maybe_get_random_seed_bit_gen_ref);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    MaybeGetRandomSeed<variant_2<8, __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>>
    for DomainBase<W, X, variant_2<8, __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>>
where
    vector<X, allocator<X>>: rt::Destroy,
    Self: WithSeedsStmtSpec<X, W>,
    __policy_func<unsafe fn(*mut vector<X, allocator<X>>, *const __policy_storage)>: Assign,
    W: HasProbabilityToReturnSeed_7<
            X,
            variant_2<8, __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>,
        >,
{
    #[inline(always)]
    unsafe fn maybe_get_random_seed(
        &self,
        prng: BitGenRef,
    ) -> optional<
        variant_2<8, __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>,
        OptionalMoveBaseTrue<
            variant_2<8, __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>,
            __optional_copy_base<
                variant_2<8, __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>,
            >,
        >,
    > {
        <DomainBase<W, X, variant_2<8, __copy_assignment<__traits_2<T, U>, __copy_constructor_2<__traits_2<T, U>, V>>>>>::maybe_get_random_seed_bit_gen_ref(self, prng)
    }
}

impl<ValueType: Copy> MaybeGetRandomSeed<TupleI8Variant>
    for DomainBase<
        MapImpl<
            ArbitraryBytesClosure<ValueType>,
            OneOfImplI8,
            ValueType,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<ValueType, allocator<ValueType>>,
        >,
        ValueType,
        TupleI8Variant,
        vector<TupleI8Variant, allocator<TupleI8Variant>>,
        vector<ValueType, allocator<ValueType>>,
    >
where
    vector<ValueType, allocator<ValueType>>: rt::Destroy,
    IntegralPrinter: PrintUserValueI32<ValueType>,
    MapImpl<
        ArbitraryBytesClosure<ValueType>,
        OneOfImplI8,
        ValueType,
        TupleI8Variant,
        TupleOneOfImpl<OneOfImplI8>,
        vector<ValueType, allocator<ValueType>>,
    >: container_of_impl::ValidateCorpusValue<TupleI8Variant> + HasProbabilityToReturnSeed_6,
    __policy_func<unsafe fn(*mut vector<ValueType, allocator<ValueType>>, *const __policy_storage)>: Assign,
{
    #[inline(always)]
    unsafe fn maybe_get_random_seed(&self, prng: BitGenRef) -> OptionalI8Tuple_2 {
        DomainBase::<
            MapImpl<
                ArbitraryBytesClosure<ValueType>,
                OneOfImplI8,
                ValueType,
                TupleI8Variant,
                TupleOneOfImpl<OneOfImplI8>,
                vector<ValueType, allocator<ValueType>>,
            >,
            ValueType,
            TupleI8Variant,
            vector<TupleI8Variant, allocator<TupleI8Variant>>,
            vector<ValueType, allocator<ValueType>>,
        >::maybe_get_random_seed_bit_gen_ref_6(self, prng)
    }
}

rt::forward!(AggregateOfImplI32Vector as HasProbabilityToReturnSeed_4<TupleI32VectorI32, TupleI32VectorI32>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(SequenceContainerOfImplDriverActionSpec as HasProbabilityToReturnSeed<vector<DriverActionSpec, allocator<DriverActionSpec>>, list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplFloat32 as HasProbabilityToReturnSeed_11<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(ElementOfImpl<vector<u16, allocator<u16>>> as HasProbabilityToReturnSeed_5: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(ElementOfImpl<DriverActionKind> as HasProbabilityToReturnSeed_3<DriverActionKind, ElementOfImplCorpusType>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(ElementOfImpl<i32> as HasProbabilityToReturnSeed_3<i32, ElementOfImplCorpusType>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(ElementOfImpl<EdgeKind> as HasProbabilityToReturnSeed_3<EdgeKind, ElementOfImplCorpusType>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(SequenceContainerOfImplValue as HasProbabilityToReturnSeed<vector<Value, allocator<Value>>, list<CopyableAny, allocator<CopyableAny>>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(SequenceContainerOfImplConstructorOfClosureValType as HasProbabilityToReturnSeed<vector<ValType, allocator<ValType>>, list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplModuleGraphSpec as HasProbabilityToReturnSeed<TupleModuleGraphSpec, TupleU8Tuple>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(InRangeImpl<i32> as HasProbabilityToReturnSeed_3<i32, i32>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(SequenceContainerOfImplFieldType as HasProbabilityToReturnSeed<vector<FieldType, allocator<FieldType>>, list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplModule as HasProbabilityToReturnSeed<TupleModule, TupleList<list<CopyableAny, allocator<CopyableAny>>>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(MapImplFlag as HasProbabilityToReturnSeed_2<Flags<i32, i32, i32>, TupleFlagVariant>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(MapImplI8InRangeImpl as HasProbabilityToReturnSeed_6: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(ArbitraryImpl<u8> as HasProbabilityToReturnSeed_3<u8, u8>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(MapImplI8InRangeImpl_2 as HasProbabilityToReturnSeed_6: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(MapImplValueVector as HasProbabilityToReturnSeed<Value, TupleList<list<CopyableAny, allocator<CopyableAny>>>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(SequenceContainerOfImplArbitraryBytesClosureU16 as HasProbabilityToReturnSeed<vector<u16, allocator<u16>>, list<TupleI8, allocator<TupleI8>>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(InGrammarImpl as HasProbabilityToReturnSeed<string, ASTNode>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplFn as HasProbabilityToReturnSeed_4<TupleStringBasicStringI8, TupleTuple<TupleCopyableAny>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(ArbitraryImpl<i8> as HasProbabilityToReturnSeed_3<i8, i8>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(VariantOfImplGenericKind as HasProbabilityToReturnSeed_10<variant_3<__traits_2<GenericKind, u32>, UnionGenericKind>, variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(ElementOfImpl<bool, VectorBool> as HasProbabilityToReturnSeed_3<bool, ElementOfImplCorpusType>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplU8SequenceContainerOfImplBool as HasProbabilityToReturnSeed_4<TupleI32I32U8Allocator, TupleI32I32U8Allocator>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(MapImplWasmOpcode as HasProbabilityToReturnSeed_7<FuzzExtMulPairwiseTree, tuple_13<ElementOfImplCorpusType, u8, bool>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(MapImplStringMap as HasProbabilityToReturnSeed<Value, TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(MapImplValue as HasProbabilityToReturnSeed_4<string, TupleCopyableAny>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(ArbitraryImpl<u16> as HasProbabilityToReturnSeed_3<u16, u16>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(SequenceContainerOfImplEdgeSpec as HasProbabilityToReturnSeed<vector<EdgeSpec, allocator<EdgeSpec>>, list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplSimd128DomainFuzzBinopOp as HasProbabilityToReturnSeed_4<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(SequenceContainerOfImplSourceModuleSpec as HasProbabilityToReturnSeed<vector<SourceModuleSpec, allocator<SourceModuleSpec>>, list<TupleU8ListU8, allocator<TupleU8ListU8>>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(ReversibleMapImplArbitraryFloat32Closure as HasProbabilityToReturnSeed_2<Float32, tuple_1_4>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplSimd128DomainSimd128 as HasProbabilityToReturnSeed_11<tuple<CopyableAny, CopyableAny, CopyableAny>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(ElementOfImpl<SyntheticModuleKind> as HasProbabilityToReturnSeed_3<SyntheticModuleKind, ElementOfImplCorpusType>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplRecursionGroup as HasProbabilityToReturnSeed<Module, TupleList<list<VariantVariant, allocator<VariantVariant>>>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(MapImplBool as HasProbabilityToReturnSeed_2<Value, TupleBool>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>> as HasProbabilityToReturnSeed_9: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(ElementOfImpl<FuzzExtMulPairwiseTree> as HasProbabilityToReturnSeed_5: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(MapImplI8 as HasProbabilityToReturnSeed_2<u8, TupleI8>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(MapImplBoolArbitraryImpl as HasProbabilityToReturnSeed<SubType, TupleElementOfImplCorpusTypeVariantList>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(OneOfImplRecursionGroup as HasProbabilityToReturnSeed<RecursionGroup, VariantVariant>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(ArbitraryImplF64 as HasProbabilityToReturnSeed_3<f64, f64>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplU8SequenceContainerOfImplI32 as HasProbabilityToReturnSeed_11<TupleI32I32U8>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(VariantOfImplNumType as HasProbabilityToReturnSeed_7<VariantNumType, variant_2<8, CopyAssignmentElementOfImplCorpusType>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl as HasProbabilityToReturnSeed<vector<u16, allocator<u16>>, list<TupleI8Variant, allocator<TupleI8Variant>>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(InRangeImpl<u8> as HasProbabilityToReturnSeed_3<u8, u8>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32> as HasProbabilityToReturnSeed<SetI32AllocatorI32, list<i32, allocator<i32>>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(InRangeImpl<i8> as HasProbabilityToReturnSeed_3<i8, i8>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(SequenceContainerOfImplI8ArbitraryImpl as HasProbabilityToReturnSeed_12: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(SequenceContainerOfImplModule as HasProbabilityToReturnSeed<vector<Module, allocator<Module>>, list<CopyableAny, allocator<CopyableAny>>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(MapImplF64 as HasProbabilityToReturnSeed_2<Value, TupleF64>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplU8ArbitraryImpl as HasProbabilityToReturnSeed_7<ThenExportSpec, tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(ElementOfImpl<ValueType> as HasProbabilityToReturnSeed_5: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplYes as HasProbabilityToReturnSeed_7<ArrayType, TupleElementOfImplCorpusTypeTuple>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(SequenceContainerOfImplI8InRangeImpl as HasProbabilityToReturnSeed_12: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(SequenceContainerOfImplStmtSpec as HasProbabilityToReturnSeed<vector<StmtSpec, allocator<StmtSpec>>, ListElementOfImplCorpusType>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(MapImplStringBasicString as HasProbabilityToReturnSeed_4<Value, TupleStringBasicStringI8>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(OneOfImplU16 as HasProbabilityToReturnSeed<vector<u16, allocator<u16>>, VariantI8TupleU16>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(VariantOfImplFunctionType as HasProbabilityToReturnSeed<variant_2<8, CopyAssignmentArrayType>, VariantElementOfImplCorpusType>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(OneOfImplConstructorOfClosure as HasProbabilityToReturnSeed_7<ValType, variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplStringValue as HasProbabilityToReturnSeed_4<pair<string, Value>, TupleStringBasicStringCopyableAny>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplFieldType as HasProbabilityToReturnSeed<StructType, TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(ArbitraryImpl<i32> as HasProbabilityToReturnSeed_3<i32, i32>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(OneOfImplI32 as HasProbabilityToReturnSeed_10<i32, variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplOpKind as HasProbabilityToReturnSeed_7<StmtSpec, tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplSubType as HasProbabilityToReturnSeed<RecursionGroup, TupleVariant>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplU8InRangeImplU8 as HasProbabilityToReturnSeed_10<array<u8, 16>, array<u8, 16>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(ElementOfImpl<SharedFlag> as HasProbabilityToReturnSeed_5: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(OneOfImplValue as HasProbabilityToReturnSeed<Value, VariantCopyableAny>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplSimd128 as HasProbabilityToReturnSeed_4<array<Simd128, 2>, TupleCopyableAnyCopyableAny>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(MapImplI8_2 as HasProbabilityToReturnSeed_2<u16, TupleI8>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(MapImplI32 as HasProbabilityToReturnSeed_2<bool, tuple_1_2>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(SequenceContainerOfImplSyntheticModuleKind as HasProbabilityToReturnSeed<vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>, list<ElementOfImplCorpusType, allocator<usize>>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplConstructorOfClosure as HasProbabilityToReturnSeed_7<FieldType, TupleElementOfImplCorpusTypeVariantVariant>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplDriverActionKind as HasProbabilityToReturnSeed_2<DriverActionSpec, TupleElementOfImplCorpusTypeU8>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplStringStringBasicString as HasProbabilityToReturnSeed_4<TupleStringBasicStringI8, TupleStringBasicStringI8>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplI32InRangeImplWasmOpcode as HasProbabilityToReturnSeed_4<TupleWasmOpcodeBoolSimd128, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(ElementOfImpl<vector<u8, allocator<u8>>> as HasProbabilityToReturnSeed_5: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplI32ArbitraryImpl as HasProbabilityToReturnSeed_10<array<i32, 4>, array<i32, 4>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(ArbitraryImpl<u32> as HasProbabilityToReturnSeed_3<u32, u32>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap> as HasProbabilityToReturnSeed<Value, variant<TraitsString, CopyConstructorStringTuple>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplU8 as HasProbabilityToReturnSeed_2<EdgeSpec, TupleU8ElementOfImplCorpusType>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplU16 as HasProbabilityToReturnSeed<TupleStringBasicStringFlagsU16, tuple<ASTNode, CopyableAny, CopyableAny>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue> as HasProbabilityToReturnSeed<MapValueString, list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(SequenceContainerOfImplU8 as HasProbabilityToReturnSeed_8<vector<u8, allocator<u8>>, vector<u8, allocator<u8>>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(OneOfImplU8 as HasProbabilityToReturnSeed<vector<u8, allocator<u8>>, VariantI8TupleU8>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(MapImplNumType as HasProbabilityToReturnSeed_2<ValType, TupleTuple<tuple_1_3>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplWasmOpcodeElementOfImplWasmOpcode as HasProbabilityToReturnSeed_4<TupleWasmOpcodeWasmOpcodeSimd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(SequenceContainerOfImplFuzzBinopOp as HasProbabilityToReturnSeed<vector<FuzzBinopOp, allocator<FuzzBinopOp>>, list<CopyableAny, allocator<CopyableAny>>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(FilterImpl<Flags<i32, i32, i32>> as HasProbabilityToReturnSeed_9: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplI32 as HasProbabilityToReturnSeed_2<tuple_1_2, tuple_1_2>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(SequenceContainerOfImplU16 as HasProbabilityToReturnSeed_8<vector<u16, allocator<u16>>, vector<u16, allocator<u16>>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(ElementOfImpl<ThenSettleKind> as HasProbabilityToReturnSeed_3<ThenSettleKind, ElementOfImplCorpusType>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(ElementOfImpl<u32> as HasProbabilityToReturnSeed_3<u32, ElementOfImplCorpusType>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(InRangeImpl<u32> as HasProbabilityToReturnSeed_3<u32, u32>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(ElementOfImpl<DefaultExportKind> as HasProbabilityToReturnSeed_3<DefaultExportKind, ElementOfImplCorpusType>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(MapImplI32InRangeImpl as HasProbabilityToReturnSeed_2<FuzzBinopOp, tuple<i32, i32, tuple_1_2>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplI32Set as HasProbabilityToReturnSeed<TupleI32Set, TupleListList<list<i32, allocator<i32>>>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplWasmOpcode as HasProbabilityToReturnSeed_4<TupleWasmOpcode, TupleElementOfImplCorpusTypeCopyableAny>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(ElementOfImpl<Nullability> as HasProbabilityToReturnSeed_3<Nullability, ElementOfImplCorpusType>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(InRegexpImpl as HasProbabilityToReturnSeed_8<string, vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplSimd128DomainSimd128Domain as HasProbabilityToReturnSeed_4<array<Simd128, 4>, tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(ElementOfImpl<i8> as HasProbabilityToReturnSeed_3<i8, ElementOfImplCorpusType>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplI32InRangeImplSimd128 as HasProbabilityToReturnSeed_4<TupleSimd128ArraySimd128, TupleCopyableAnyTupleCopyableAny>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplValType as HasProbabilityToReturnSeed<FunctionType, TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(ReversibleMapImplArbitrarySimdClosure as HasProbabilityToReturnSeed_2<Simd128, TupleArray<array<i32, 4>>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(MapImplSharedFlag as HasProbabilityToReturnSeed_7<RefType, crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl as HasProbabilityToReturnSeed<vector<u8, allocator<u8>>, list<TupleI8Variant, allocator<TupleI8Variant>>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(SequenceContainerOfImplRecursionGroup as HasProbabilityToReturnSeed<vector<RecursionGroup, allocator<RecursionGroup>>, list<VariantVariant, allocator<VariantVariant>>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(ElementOfImpl<OpKind> as HasProbabilityToReturnSeed_3<OpKind, ElementOfImplCorpusType>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(SequenceContainerOfImplConstructorOfClosureSubType as HasProbabilityToReturnSeed<vector<SubType, allocator<SubType>>, list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplDriverActionSpec as HasProbabilityToReturnSeed<ModuleGraphSpec, TupleU8ListTupleU8>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(ElementOfImpl<WrapperKind> as HasProbabilityToReturnSeed_3<WrapperKind, ElementOfImplCorpusType>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplStringStringSequenceContainerOfImpl as HasProbabilityToReturnSeed_4<TupleStringBasicStringString, TupleStringBasicStringString>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(SequenceContainerOfImplArbitraryBytesClosureU8 as HasProbabilityToReturnSeed<vector<u8, allocator<u8>>, list<TupleI8, allocator<TupleI8>>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplU8InRangeImplSourceModuleSpec as HasProbabilityToReturnSeed<SourceModuleSpec, TupleU8ListU8>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(OneOfImplU32 as HasProbabilityToReturnSeed_10<u32, variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(OneOfImplExtMulPairwiseTreeClosure as HasProbabilityToReturnSeed_7<FuzzExtMulPairwiseTree, variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(OneOfImplI8 as HasProbabilityToReturnSeed_10<i8, variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(ElementOfImpl<Value> as HasProbabilityToReturnSeed_5: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(MapImplNumTypeVariant as HasProbabilityToReturnSeed_7<ValType, TupleElementOfImplCorpusTypeVariant>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImpl_2 as HasProbabilityToReturnSeed_2<NumType, tuple_1_3>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(AggregateOfImplU8Domain as HasProbabilityToReturnSeed<TupleStringBasicStringFlagsU8, tuple<ASTNode, CopyableAny, CopyableAny>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);
rt::forward!(SequenceContainerOfImplI32 as HasProbabilityToReturnSeed_8<vector<i32, allocator<i32>>, vector<i32, allocator<i32>>>: value() -> f64 = const PROBABILITY_TO_RETURN_SEED);

pub trait PrintUserValueI8<T>: Sized {
    unsafe fn print_user_value(&self, v: T, out: FormatRawSink, mode: PrintMode);
}

pub trait PrintUserValueI32<T>: Sized {
    unsafe fn print_user_value(&self, v: T, out: FormatRawSink, mode: PrintMode);
}

pub trait PrintUserValueString<T>: Sized {
    unsafe fn print_user_value(&self, v: Ptr<T>, out: FormatRawSink, mode: PrintMode);
}

pub trait PrintUserValue<T>: Sized {
    unsafe fn print_user_value(&self, v: Ptr<T>, out: FormatRawSink, mode: PrintMode);
}

impl<T: Copy, const N: usize, U: Copy, V: Copy> ReportBadSeedAndExit<array<T, N>>
    for DomainBase<U, array<T, N>, V, vector<V, allocator<V>>, vector<array<T, N>, allocator<array<T, N>>>>
where
    AutodetectAggregatePrinter: PrintUserValue<array<T, N>>,
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: Ptr<array<T, N>>, status: Ptr<Status>) {
        DomainBase::<U, array<T, N>, V, vector<V, allocator<V>>, vector<array<T, N>, allocator<array<T, N>>>>::report_bad_seed_and_exit(seed, status)
    }
}

rt::forward!(DomainBaseStringPair as ReportBadSeedAndExit<pair<string, Value>>: report_bad_seed_and_exit(seed: Ptr<pair<string, Value>>, status: Ptr<Status>) = Self::report_bad_seed_and_exit);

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
    unsafe fn report_bad_seed_and_exit(seed: Ptr<tuple_4<T, U, V, W>>, status: Ptr<Status>) {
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
    unsafe fn report_bad_seed_and_exit(seed: Ptr<tuple<T, U, V>>, status: Ptr<Status>) {
        DomainBase::<
            AggregateOfImpl3<tuple<T, U, V>, { RequireCustomCorpusType::No as i32 }, W, X, Y, Z, T2, T2_2>,
            tuple<T, U, V>,
            tuple<Z, T2, T2_2>,
            vector<tuple<Z, T2, T2_2>, allocator<tuple<Z, T2, T2_2>>>,
            vector<tuple<T, U, V>, allocator<tuple<T, U, V>>>,
        >::report_bad_seed_and_exit(seed, status)
    }
}

rt::forward!(DomainBaseI32Tuple as ReportBadSeedAndExit<tuple_1_2>: report_bad_seed_and_exit(seed: Ptr<tuple_1_2>, status: Ptr<Status>) = Self::report_bad_seed_and_exit);
rt::forward!(DomainBaseI32SetTuple as ReportBadSeedAndExit<TupleI32Set>: report_bad_seed_and_exit(seed: Ptr<TupleI32Set>, status: Ptr<Status>) = Self::report_bad_seed_and_exit);
rt::forward!(DomainBaseStringTupleString as ReportBadSeedAndExit<TupleStringBasicStringString>: report_bad_seed_and_exit(seed: Ptr<TupleStringBasicStringString>, status: Ptr<Status>) = Self::report_bad_seed_and_exit);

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
    unsafe fn report_bad_seed_and_exit(seed: Ptr<TupleStringBasicStringI8>, status: Ptr<Status>) {
        DomainBase::<
            AggregateOfImpl1<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, T, U, V>,
            TupleStringBasicStringI8,
            U,
            vector<U, allocator<U>>,
            vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>,
        >::report_bad_seed_and_exit(seed, status)
    }
}

rt::forward!(DomainBaseI32VectorTuple as ReportBadSeedAndExit<TupleI32VectorI32>: report_bad_seed_and_exit(seed: Ptr<TupleI32VectorI32>, status: Ptr<Status>) = Self::report_bad_seed_and_exit);
rt::forward!(DomainBaseModuleTuple as ReportBadSeedAndExit<TupleModule>: report_bad_seed_and_exit(seed: Ptr<TupleModule>, status: Ptr<Status>) = Self::report_bad_seed_and_exit);
rt::forward!(DomainBase<AggregateOfImplModuleGraphSpec, TupleModuleGraphSpec, TupleU8Tuple> as ReportBadSeedAndExit<TupleModuleGraphSpec>: report_bad_seed_and_exit(seed: Ptr<TupleModuleGraphSpec>, status: Ptr<Status>) = <DomainBase<AggregateOfImplModuleGraphSpec, TupleModuleGraphSpec, TupleU8Tuple>>::report_bad_seed_and_exit);
rt::forward!(DomainBase<AggregateOfImplWasmOpcode, TupleWasmOpcode, TupleElementOfImplCorpusTypeCopyableAny> as ReportBadSeedAndExit<TupleWasmOpcode>: report_bad_seed_and_exit(seed: Ptr<TupleWasmOpcode>, status: Ptr<Status>) = <DomainBase<AggregateOfImplWasmOpcode, TupleWasmOpcode, TupleElementOfImplCorpusTypeCopyableAny>>::report_bad_seed_and_exit);
rt::forward!(DomainBase<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeSimd128Simd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2> as ReportBadSeedAndExit<TupleWasmOpcodeSimd128Simd128>: report_bad_seed_and_exit(seed: Ptr<TupleWasmOpcodeSimd128Simd128>, status: Ptr<Status>) = <DomainBase<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeSimd128Simd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>>::report_bad_seed_and_exit);
rt::forward!(DomainBase<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeWasmOpcodeSimd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny> as ReportBadSeedAndExit<TupleWasmOpcodeWasmOpcodeSimd128>: report_bad_seed_and_exit(seed: Ptr<TupleWasmOpcodeWasmOpcodeSimd128>, status: Ptr<Status>) = <DomainBase<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeWasmOpcodeSimd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>>::report_bad_seed_and_exit);
rt::forward!(DomainBase<AggregateOfImplYes, ArrayType, TupleElementOfImplCorpusTypeTuple> as ReportBadSeedAndExit<ArrayType>: report_bad_seed_and_exit(seed: Ptr<ArrayType>, status: Ptr<Status>) = <DomainBase<AggregateOfImplYes, ArrayType, TupleElementOfImplCorpusTypeTuple>>::report_bad_seed_and_exit);
rt::forward!(DomainBase<AggregateOfImplConstructorOfClosure, FieldType, TupleElementOfImplCorpusTypeVariantVariant> as ReportBadSeedAndExit<FieldType>: report_bad_seed_and_exit(seed: Ptr<FieldType>, status: Ptr<Status>) = <DomainBase<AggregateOfImplConstructorOfClosure, FieldType, TupleElementOfImplCorpusTypeVariantVariant>>::report_bad_seed_and_exit);
rt::forward!(DomainBaseFunctionTypeAggregateOfImpl as ReportBadSeedAndExit<FunctionType>: report_bad_seed_and_exit(seed: Ptr<FunctionType>, status: Ptr<Status>) = Self::report_bad_seed_and_exit);
rt::forward!(DomainBaseModule as ReportBadSeedAndExit<Module>: report_bad_seed_and_exit(seed: Ptr<Module>, status: Ptr<Status>) = Self::report_bad_seed_and_exit);
rt::forward!(DomainBase<AggregateOfImpl_2, NumType, tuple_1_3> as ReportBadSeedAndExit<NumType>: report_bad_seed_and_exit(seed: Ptr<NumType>, status: Ptr<Status>) = <DomainBase<AggregateOfImpl_2, NumType, tuple_1_3>>::report_bad_seed_and_exit);

impl<T: Copy, U: Copy> ReportBadSeedAndExit<RecursionGroup> for DomainBase<T, RecursionGroup, U> {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: Ptr<RecursionGroup>, status: Ptr<Status>) {
        <DomainBase<T, RecursionGroup, U>>::report_bad_seed_and_exit(seed, status)
    }
}

rt::forward!(DomainBaseStructType as ReportBadSeedAndExit<StructType>: report_bad_seed_and_exit(seed: Ptr<StructType>, status: Ptr<Status>) = Self::report_bad_seed_and_exit);

impl<T: Copy, U: Copy> ReportBadSeedAndExit<FuzzExtMulPairwiseTree> for DomainBase<T, FuzzExtMulPairwiseTree, U> {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: Ptr<FuzzExtMulPairwiseTree>, status: Ptr<Status>) {
        <DomainBase<T, FuzzExtMulPairwiseTree, U>>::report_bad_seed_and_exit(seed, status)
    }
}

rt::forward!(DomainBase<ElementOfImpl<ValueType>, ValueType, ElementOfImplCorpusType> as ReportBadSeedAndExit<ValueType>: report_bad_seed_and_exit(seed: Ptr<ValueType>, status: Ptr<Status>) = <DomainBase<ElementOfImpl<ValueType>, ValueType, ElementOfImplCorpusType>>::report_bad_seed_and_exit);
rt::forward!(DomainBaseConstructorOfClosure as ReportBadSeedAndExit<FuzzBinopOp>: report_bad_seed_and_exit(seed: Ptr<FuzzBinopOp>, status: Ptr<Status>) = Self::report_bad_seed_and_exit);
rt::forward!(DomainBase<AggregateOfImplDriverActionKind, DriverActionSpec, TupleElementOfImplCorpusTypeU8> as ReportBadSeedAndExit<DriverActionSpec>: report_bad_seed_and_exit(seed: Ptr<DriverActionSpec>, status: Ptr<Status>) = <DomainBase<AggregateOfImplDriverActionKind, DriverActionSpec, TupleElementOfImplCorpusTypeU8>>::report_bad_seed_and_exit_3);
rt::forward!(DomainBase<AggregateOfImplU8, EdgeSpec, TupleU8ElementOfImplCorpusType> as ReportBadSeedAndExit<EdgeSpec>: report_bad_seed_and_exit(seed: Ptr<EdgeSpec>, status: Ptr<Status>) = <DomainBase<AggregateOfImplU8, EdgeSpec, TupleU8ElementOfImplCorpusType>>::report_bad_seed_and_exit_3);
rt::forward!(DomainBase<AggregateOfImplDriverActionSpec, ModuleGraphSpec, TupleU8ListTupleU8> as ReportBadSeedAndExit<ModuleGraphSpec>: report_bad_seed_and_exit(seed: Ptr<ModuleGraphSpec>, status: Ptr<Status>) = <DomainBase<AggregateOfImplDriverActionSpec, ModuleGraphSpec, TupleU8ListTupleU8>>::report_bad_seed_and_exit_3);
rt::forward!(DomainBase<AggregateOfImplU8InRangeImplSourceModuleSpec, SourceModuleSpec, TupleU8ListU8> as ReportBadSeedAndExit<SourceModuleSpec>: report_bad_seed_and_exit(seed: Ptr<SourceModuleSpec>, status: Ptr<Status>) = <DomainBase<AggregateOfImplU8InRangeImplSourceModuleSpec, SourceModuleSpec, TupleU8ListU8>>::report_bad_seed_and_exit_3);
rt::forward!(DomainBaseStmtSpecAggregateOfImpl as ReportBadSeedAndExit<StmtSpec>: report_bad_seed_and_exit(seed: Ptr<StmtSpec>, status: Ptr<Status>) = Self::report_bad_seed_and_exit_3);
rt::forward!(DomainBaseThenExportSpec as ReportBadSeedAndExit<ThenExportSpec>: report_bad_seed_and_exit(seed: Ptr<ThenExportSpec>, status: Ptr<Status>) = Self::report_bad_seed_and_exit_3);
rt::forward!(DomainBase<ReversibleMapImplArbitraryFloat32Closure, Float32, tuple_1_4> as ReportBadSeedAndExit<Float32>: report_bad_seed_and_exit(seed: Ptr<Float32>, status: Ptr<Status>) = <DomainBase<ReversibleMapImplArbitraryFloat32Closure, Float32, tuple_1_4>>::report_bad_seed_and_exit_3);
rt::forward!(DomainBaseArbitrarySimdClosure as ReportBadSeedAndExit<Simd128>: report_bad_seed_and_exit(seed: Ptr<Simd128>, status: Ptr<Status>) = Self::report_bad_seed_and_exit_3);

impl<T: Copy, U: Copy, V: Copy> ReportBadSeedAndExit<bool> for DomainBase<T, bool, U, V, VectorBool> {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: Ptr<bool>, status: Ptr<Status>) {
        DomainBase::<T, bool, U, V, VectorBool>::report_bad_seed_and_exit_5(seed, status)
    }
}

impl<T: Copy, U: Copy> ReportBadSeedAndExit<i8>
    for DomainBase<T, i8, U, vector<U, allocator<U>>, vector<i8, allocator<i8>>>
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: Ptr<i8>, status: Ptr<Status>) {
        DomainBase::<T, i8, U, vector<U, allocator<U>>, vector<i8, allocator<i8>>>::report_bad_seed_and_exit_5(
            seed, status,
        )
    }
}

impl<T: Copy, U: Copy> ReportBadSeedAndExit<i32>
    for DomainBase<T, i32, U, vector<U, allocator<U>>, vector<i32, allocator<i32>>>
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: Ptr<i32>, status: Ptr<Status>) {
        DomainBase::<T, i32, U, vector<U, allocator<U>>, vector<i32, allocator<i32>>>::report_bad_seed_and_exit_4(
            seed, status,
        )
    }
}

impl<T: Copy, U: Copy> ReportBadSeedAndExit<u8>
    for DomainBase<T, u8, U, vector<U, allocator<U>>, vector<u8, allocator<u8>>>
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: Ptr<u8>, status: Ptr<Status>) {
        DomainBase::<T, u8, U, vector<U, allocator<U>>, vector<u8, allocator<u8>>>::report_bad_seed_and_exit_4(
            seed, status,
        )
    }
}

impl<T: Copy, U: Copy> ReportBadSeedAndExit<u32>
    for DomainBase<T, u32, U, vector<U, allocator<U>>, vector<u32, allocator<u32>>>
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: Ptr<u32>, status: Ptr<Status>) {
        DomainBase::<T, u32, U, vector<U, allocator<U>>, vector<u32, allocator<u32>>>::report_bad_seed_and_exit_4(
            seed, status,
        )
    }
}

impl<T: Copy, U: Copy> ReportBadSeedAndExit<u16>
    for DomainBase<T, u16, U, vector<U, allocator<U>>, vector<u16, allocator<u16>>>
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: Ptr<u16>, status: Ptr<Status>) {
        DomainBase::<T, u16, U, vector<U, allocator<U>>, vector<u16, allocator<u16>>>::report_bad_seed_and_exit_4(
            seed, status,
        )
    }
}

rt::forward!(DomainBase<ElementOfImpl<DefaultExportKind>, DefaultExportKind, ElementOfImplCorpusType> as ReportBadSeedAndExit<DefaultExportKind>: report_bad_seed_and_exit(seed: Ptr<DefaultExportKind>, status: Ptr<Status>) = <DomainBase<ElementOfImpl<DefaultExportKind>, DefaultExportKind, ElementOfImplCorpusType>>::report_bad_seed_and_exit_4);
rt::forward!(DomainBase<ElementOfImpl<DriverActionKind>, DriverActionKind, ElementOfImplCorpusType> as ReportBadSeedAndExit<DriverActionKind>: report_bad_seed_and_exit(seed: Ptr<DriverActionKind>, status: Ptr<Status>) = <DomainBase<ElementOfImpl<DriverActionKind>, DriverActionKind, ElementOfImplCorpusType>>::report_bad_seed_and_exit_4);
rt::forward!(DomainBase<ElementOfImpl<EdgeKind>, EdgeKind, ElementOfImplCorpusType> as ReportBadSeedAndExit<EdgeKind>: report_bad_seed_and_exit(seed: Ptr<EdgeKind>, status: Ptr<Status>) = <DomainBase<ElementOfImpl<EdgeKind>, EdgeKind, ElementOfImplCorpusType>>::report_bad_seed_and_exit_4);
rt::forward!(DomainBase<ElementOfImpl<OpKind>, OpKind, ElementOfImplCorpusType> as ReportBadSeedAndExit<OpKind>: report_bad_seed_and_exit(seed: Ptr<OpKind>, status: Ptr<Status>) = <DomainBase<ElementOfImpl<OpKind>, OpKind, ElementOfImplCorpusType>>::report_bad_seed_and_exit_4);
rt::forward!(DomainBase<ElementOfImpl<SyntheticModuleKind>, SyntheticModuleKind, ElementOfImplCorpusType> as ReportBadSeedAndExit<SyntheticModuleKind>: report_bad_seed_and_exit(seed: Ptr<SyntheticModuleKind>, status: Ptr<Status>) = <DomainBase<ElementOfImpl<SyntheticModuleKind>, SyntheticModuleKind, ElementOfImplCorpusType>>::report_bad_seed_and_exit_4);
rt::forward!(DomainBase<ElementOfImpl<ThenSettleKind>, ThenSettleKind, ElementOfImplCorpusType> as ReportBadSeedAndExit<ThenSettleKind>: report_bad_seed_and_exit(seed: Ptr<ThenSettleKind>, status: Ptr<Status>) = <DomainBase<ElementOfImpl<ThenSettleKind>, ThenSettleKind, ElementOfImplCorpusType>>::report_bad_seed_and_exit_4);
rt::forward!(DomainBase<ElementOfImpl<WrapperKind>, WrapperKind, ElementOfImplCorpusType> as ReportBadSeedAndExit<WrapperKind>: report_bad_seed_and_exit(seed: Ptr<WrapperKind>, status: Ptr<Status>) = <DomainBase<ElementOfImpl<WrapperKind>, WrapperKind, ElementOfImplCorpusType>>::report_bad_seed_and_exit_4);
rt::forward!(DomainBase<ElementOfImpl<Nullability>, Nullability, ElementOfImplCorpusType> as ReportBadSeedAndExit<Nullability>: report_bad_seed_and_exit(seed: Ptr<Nullability>, status: Ptr<Status>) = <DomainBase<ElementOfImpl<Nullability>, Nullability, ElementOfImplCorpusType>>::report_bad_seed_and_exit_4);
rt::forward!(DomainBaseStringMap as ReportBadSeedAndExit<MapValueString>: report_bad_seed_and_exit(seed: Ptr<MapValueString>, status: Ptr<Status>) = Self::report_bad_seed_and_exit_2);
rt::forward!(DomainBaseI32SetAssociativeContainerOfImpl as ReportBadSeedAndExit<SetI32AllocatorI32>: report_bad_seed_and_exit(seed: Ptr<SetI32AllocatorI32>, status: Ptr<Status>) = Self::report_bad_seed_and_exit_2);

impl<T: Copy, U: Copy> ReportBadSeedAndExit<Value> for DomainBase<T, Value, U> {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: Ptr<Value>, status: Ptr<Status>) {
        <DomainBase<T, Value, U>>::report_bad_seed_and_exit_2(seed, status)
    }
}

impl<T: Copy, U: Copy> ReportBadSeedAndExit<vector<u16, allocator<u16>>>
    for DomainBase<T, vector<u16, allocator<u16>>, U, vector<U, allocator<U>>, VectorU16Vector>
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: Ptr<vector<u16, allocator<u16>>>, status: Ptr<Status>) {
        DomainBase::<T, vector<u16, allocator<u16>>, U, vector<U, allocator<U>>, VectorU16Vector>::report_bad_seed_and_exit_2(seed, status)
    }
}

rt::forward!(DomainBase<ElementOfImpl<SharedFlag>, SharedFlag, ElementOfImplCorpusType> as ReportBadSeedAndExit<SharedFlag>: report_bad_seed_and_exit(seed: Ptr<SharedFlag>, status: Ptr<Status>) = <DomainBase<ElementOfImpl<SharedFlag>, SharedFlag, ElementOfImplCorpusType>>::report_bad_seed_and_exit_2);

impl<T: Copy, U: Copy> ReportBadSeedAndExit<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>
    for DomainBase<T, vector<FuzzBinopOp, allocator<FuzzBinopOp>>, U>
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: Ptr<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>, status: Ptr<Status>) {
        <DomainBase<T, vector<FuzzBinopOp, allocator<FuzzBinopOp>>, U>>::report_bad_seed_and_exit_2(seed, status)
    }
}

impl<T: Copy, U: Copy> ReportBadSeedAndExit<Flags<i32, i32, i32>> for DomainBase<T, Flags<i32, i32, i32>, U> {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: Ptr<Flags<i32, i32, i32>>, status: Ptr<Status>) {
        <DomainBase<T, Flags<i32, i32, i32>, U>>::report_bad_seed_and_exit_2(seed, status)
    }
}

impl<T: Copy, U: Copy> ReportBadSeedAndExit<ValType> for DomainBase<T, ValType, U> {
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: Ptr<ValType>, status: Ptr<Status>) {
        <DomainBase<T, ValType, U>>::report_bad_seed_and_exit_2(seed, status)
    }
}

rt::forward!(DomainBase<MapImplSharedFlag, RefType, crate::lib::tuple::TupleElementOfImplCorpusTypeVariant> as ReportBadSeedAndExit<RefType>: report_bad_seed_and_exit(seed: Ptr<RefType>, status: Ptr<Status>) = <DomainBase<MapImplSharedFlag, RefType, crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>>::report_bad_seed_and_exit_2);
rt::forward!(DomainBase<MapImplBoolArbitraryImpl, SubType, TupleElementOfImplCorpusTypeVariantList> as ReportBadSeedAndExit<SubType>: report_bad_seed_and_exit(seed: Ptr<SubType>, status: Ptr<Status>) = <DomainBase<MapImplBoolArbitraryImpl, SubType, TupleElementOfImplCorpusTypeVariantList>>::report_bad_seed_and_exit_2);
rt::forward!(DomainBaseValueVector as ReportBadSeedAndExit<vector<Value, allocator<Value>>>: report_bad_seed_and_exit(seed: Ptr<vector<Value, allocator<Value>>>, status: Ptr<Status>) = Self::report_bad_seed_and_exit_2);
rt::forward!(DomainBaseI32VectorSequenceContainerOfImpl as ReportBadSeedAndExit<vector<i32, allocator<i32>>>: report_bad_seed_and_exit(seed: Ptr<vector<i32, allocator<i32>>>, status: Ptr<Status>) = Self::report_bad_seed_and_exit_2);
rt::forward!(DomainBaseDriverActionSpec as ReportBadSeedAndExit<vector<DriverActionSpec, allocator<DriverActionSpec>>>: report_bad_seed_and_exit(seed: Ptr<vector<DriverActionSpec, allocator<DriverActionSpec>>>, status: Ptr<Status>) = Self::report_bad_seed_and_exit_2);
rt::forward!(DomainBaseEdgeSpec as ReportBadSeedAndExit<vector<EdgeSpec, allocator<EdgeSpec>>>: report_bad_seed_and_exit(seed: Ptr<vector<EdgeSpec, allocator<EdgeSpec>>>, status: Ptr<Status>) = Self::report_bad_seed_and_exit_2);
rt::forward!(DomainBaseSourceModuleSpec as ReportBadSeedAndExit<vector<SourceModuleSpec, allocator<SourceModuleSpec>>>: report_bad_seed_and_exit(seed: Ptr<vector<SourceModuleSpec, allocator<SourceModuleSpec>>>, status: Ptr<Status>) = Self::report_bad_seed_and_exit_2);
rt::forward!(DomainBaseStmtSpecVector as ReportBadSeedAndExit<vector<StmtSpec, allocator<StmtSpec>>>: report_bad_seed_and_exit(seed: Ptr<vector<StmtSpec, allocator<StmtSpec>>>, status: Ptr<Status>) = Self::report_bad_seed_and_exit_2);
rt::forward!(DomainBaseSyntheticModuleKind as ReportBadSeedAndExit<vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>>: report_bad_seed_and_exit(seed: Ptr<vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>>, status: Ptr<Status>) = Self::report_bad_seed_and_exit_2);
rt::forward!(DomainBaseFieldType as ReportBadSeedAndExit<vector<FieldType, allocator<FieldType>>>: report_bad_seed_and_exit(seed: Ptr<vector<FieldType, allocator<FieldType>>>, status: Ptr<Status>) = Self::report_bad_seed_and_exit_2);
rt::forward!(DomainBaseModuleSequenceContainerOfImpl as ReportBadSeedAndExit<vector<Module, allocator<Module>>>: report_bad_seed_and_exit(seed: Ptr<vector<Module, allocator<Module>>>, status: Ptr<Status>) = Self::report_bad_seed_and_exit_2);
rt::forward!(DomainBaseRecursionGroup as ReportBadSeedAndExit<vector<RecursionGroup, allocator<RecursionGroup>>>: report_bad_seed_and_exit(seed: Ptr<vector<RecursionGroup, allocator<RecursionGroup>>>, status: Ptr<Status>) = Self::report_bad_seed_and_exit_2);
rt::forward!(DomainBaseSubType as ReportBadSeedAndExit<vector<SubType, allocator<SubType>>>: report_bad_seed_and_exit(seed: Ptr<vector<SubType, allocator<SubType>>>, status: Ptr<Status>) = Self::report_bad_seed_and_exit_2);
rt::forward!(DomainBaseValType as ReportBadSeedAndExit<vector<ValType, allocator<ValType>>>: report_bad_seed_and_exit(seed: Ptr<vector<ValType, allocator<ValType>>>, status: Ptr<Status>) = Self::report_bad_seed_and_exit_2);
rt::forward!(DomainBaseGenericKind as ReportBadSeedAndExit<variant_3<__traits_2<GenericKind, u32>, UnionGenericKind>>: report_bad_seed_and_exit(seed: Ptr<variant_3<__traits_2<GenericKind, u32>, UnionGenericKind>>, status: Ptr<Status>) = Self::report_bad_seed_and_exit_2);

impl<const N: usize, T: Copy, U: Copy, V: Copy, W: Copy> ReportBadSeedAndExit<variant_2<N, T>>
    for DomainBase<U, variant_2<N, T>, variant_2<8, __copy_assignment<V, W>>>
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: Ptr<variant_2<N, T>>, status: Ptr<Status>) {
        <DomainBase<U, variant_2<N, T>, variant_2<8, __copy_assignment<V, W>>>>::report_bad_seed_and_exit_2(
            seed, status,
        )
    }
}

impl<T: Copy, U: Copy> ReportBadSeedAndExit<vector<u8, allocator<u8>>>
    for DomainBase<T, vector<u8, allocator<u8>>, U, vector<U, allocator<U>>, VectorU8Vector>
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: Ptr<vector<u8, allocator<u8>>>, status: Ptr<Status>) {
        DomainBase::<T, vector<u8, allocator<u8>>, U, vector<U, allocator<U>>, VectorU8Vector>::report_bad_seed_and_exit_6(seed, status)
    }
}

impl<T: Copy, U: Copy> ReportBadSeedAndExit<string>
    for DomainBase<T, string, U, vector<U, allocator<U>>, vector<string, allocator<string>>>
{
    #[inline(always)]
    unsafe fn report_bad_seed_and_exit(seed: Ptr<string>, status: Ptr<Status>) {
        DomainBase::<T, string, U, vector<U, allocator<U>>, vector<string, allocator<string>>>::report_bad_seed_and_exit_6(seed, status)
    }
}
