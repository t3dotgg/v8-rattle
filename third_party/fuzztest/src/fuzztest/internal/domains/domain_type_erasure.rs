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
// From third_party/fuzztest/src/fuzztest/internal/domains/domain_type_erasure.h

use crate::lib::optional::optional_2;
use crate::lib::tuple::{tuple, tuple_4};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::AggregatePrinter;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "unittests")]
use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, ModuleGraphSpec, OpKind,
    SourceModuleSpec, StmtSpec, SyntheticModuleKind, ThenExportSpec, ThenSettleKind, WrapperKind,
};
#[cfg(feature = "unittests")]
use crate::imports::construct_with_file;
#[cfg(feature = "unittests")]
use crate::lib::absl::log::internal::log_message::LogMessageFatal;
#[cfg(feature = "unittests")]
use crate::lib::absl::log::internal::voidify::Voidify;
#[cfg(feature = "unittests")]
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
#[cfg(feature = "unittests")]
use crate::lib::json::value::Value;
#[cfg(feature = "unittests")]
use crate::lib::map::MapValueString;
#[cfg(feature = "unittests")]
use crate::lib::memory::{
    UniquePtrArrayTypeTypedDomainConcept, UniquePtrDefaultExportKindTypedDomainConcept,
    UniquePtrDriverActionKindTypedDomainConcept, UniquePtrDriverActionSpecTypedDomainConcept,
    UniquePtrDriverActionSpecVector, UniquePtrEdgeKindTypedDomainConcept, UniquePtrEdgeSpecTypedDomainConcept,
    UniquePtrEdgeSpecVector, UniquePtrFieldTypeTypedDomainConcept, UniquePtrFieldTypeVector, UniquePtrFloat32,
    UniquePtrFunctionTypeDefaultDelete, UniquePtrFunctionTypeTypedDomainConcept,
    UniquePtrFuzzBinopOpTypedDomainConcept, UniquePtrFuzzBinopOpVector, UniquePtrFuzzExtMulPairwiseTreeDefaultDelete,
    UniquePtrI32SetTypedDomainConcept, UniquePtrI32VectorTuple_2, UniquePtrModule, UniquePtrModuleDefaultDeleteVector,
    UniquePtrModuleGraphSpecDefaultDelete, UniquePtrModuleGraphSpecTypedDomainConcept,
    UniquePtrModuleTypedDomainConcept, UniquePtrNullabilityTypedDomainConcept, UniquePtrNumTypeDefaultDelete,
    UniquePtrNumTypeTypedDomainConcept, UniquePtrOpKindTypedDomainConcept, UniquePtrRecursionGroupDefaultDelete,
    UniquePtrRecursionGroupTypedDomainConcept, UniquePtrRefType, UniquePtrSharedFlagTypedDomainConcept,
    UniquePtrSimd128, UniquePtrSimd128DefaultDelete2, UniquePtrSimd128DefaultDelete3, UniquePtrSimd128DefaultDelete4,
    UniquePtrSimd128TypedDomainConcept, UniquePtrSourceModuleSpecTypedDomainConcept, UniquePtrSourceModuleSpecVector,
    UniquePtrStmtSpecTypedDomainConcept, UniquePtrStmtSpecVector, UniquePtrStringMapTypedDomainConcept,
    UniquePtrStringPairTypedDomainConcept, UniquePtrStringTupleTypedDomainConceptI8,
    UniquePtrStringTupleTypedDomainConceptString, UniquePtrStructTypeTypedDomainConcept,
    UniquePtrSubTypeTypedDomainConcept, UniquePtrSubTypeVector, UniquePtrSyntheticModuleKindTypedDomainConcept,
    UniquePtrSyntheticModuleKindVector, UniquePtrThenExportSpecTypedDomainConcept,
    UniquePtrThenSettleKindTypedDomainConcept, UniquePtrValTypeTypedDomainConcept, UniquePtrValTypeVector,
    UniquePtrValueTypeTypedDomainConcept, UniquePtrValueTypedDomainConcept, UniquePtrValueVector,
    UniquePtrWasmOpcodeTypedDomainConcept, UniquePtrWasmOpcodeTypedDomainConceptFloat32,
    UniquePtrWasmOpcodeTypedDomainConceptFuzzBinopOp, UniquePtrWasmOpcodeTypedDomainConceptI32,
    UniquePtrWasmOpcodeTypedDomainConceptSimd128, UniquePtrWasmOpcodeTypedDomainConceptU8,
    UniquePtrWrapperKindTypedDomainConcept,
};
#[cfg(feature = "unittests")]
use crate::lib::optional::{
    OptionalASTNodeTuple, OptionalCopyableAny, OptionalCopyableAnyList, OptionalI8List, OptionalI8TupleList,
    OptionalMoveBaseStringDictionaryEntry,
};
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    TupleI8Variant, TupleSimd128ArraySimd128, TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
    TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128,
};
#[cfg(feature = "unittests")]
use crate::lib::variant::{CopyAssignmentArrayType, VariantNumType};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::memory::{
    UniquePtrFlagDefaultDelete, UniquePtrGenericKindTypedDomainConcept, UniquePtrWasmOpcodeDefaultDelete,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleI32Set, TupleI32VectorI32, TupleI8, TupleModule, TupleModuleGraphSpec, TupleStringBasicStringI8,
    TupleStringBasicStringString, TupleWasmOpcode,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::utility::{
    IN_PLACE_TYPE_AST_NODE_TUPLE, IN_PLACE_TYPE_COPYABLE_ANY, IN_PLACE_TYPE_COPYABLE_ANY_LIST,
    IN_PLACE_TYPE_COPYABLE_ANY_LIST_TUPLE, IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE,
    IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_5, IN_PLACE_TYPE_I32, IN_PLACE_TYPE_I32_TUPLE_4,
    IN_PLACE_TYPE_I8, IN_PLACE_TYPE_I8_LIST_TUPLE, IN_PLACE_TYPE_I8_LIST_VARIANT, IN_PLACE_TYPE_I8_TUPLE_TUPLE,
    IN_PLACE_TYPE_I8_TUPLE_VARIANT, IN_PLACE_TYPE_STRING_BASIC_STRING, IN_PLACE_TYPE_STRING_TUPLE_5, IN_PLACE_TYPE_U32,
    IN_PLACE_TYPE_U8,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplU8InRangeImplSourceModuleSpec, AggregateOfImplU8InRangeImplU8,
    AggregateOfImplWasmOpcodeElementOfImplSimd128, AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    DomainModelGenericKindElementOfImpl, DomainModelWasmOpcodeElementOfImpl,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImplGenericKind, ElementOfImplWasmOpcode,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplConstructorOfClosure, OneOfImplFlag, OneOfImplI32, OneOfImplI8, OneOfImplRecursionGroup, OneOfImplU32,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::regexp::regexp_fuzzer::ArbitraryBytesClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, Module, NumType, RecursionGroup, RefType, StructType, SubType, ValType,
};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::OperatorBaseElementOfImplCorpusTypeVariantU32;
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOrElementOfImplCorpusTypeVariantU32;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::domain_core::{IndirectDomain, OwningDomain};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::serialization;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::{CopyableAny, MoveOnlyAny, TypeId};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{container_of_impl, domain, domain_base, map_impl};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl, AggregateOfImpl1, AggregateOfImpl3, AggregateOfImpl4, AggregateOfImplConstructorOfClosure,
    AggregateOfImplDriverActionKind, AggregateOfImplDriverActionSpec, AggregateOfImplFieldType, AggregateOfImplFloat32,
    AggregateOfImplFn, AggregateOfImplI32, AggregateOfImplI32ArbitraryImpl, AggregateOfImplI32InRangeImplSimd128,
    AggregateOfImplI32InRangeImplWasmOpcode, AggregateOfImplI32Set, AggregateOfImplI32Vector, AggregateOfImplModule,
    AggregateOfImplModuleGraphSpec, AggregateOfImplMutateClosure, AggregateOfImplOpKind, AggregateOfImplRecursionGroup,
    AggregateOfImplSimd128, AggregateOfImplSimd128DomainFuzzBinopOp, AggregateOfImplSimd128DomainSimd128,
    AggregateOfImplSimd128DomainSimd128Domain, AggregateOfImplStringStringBasicString,
    AggregateOfImplStringStringSequenceContainerOfImpl, AggregateOfImplStringValue, AggregateOfImplSubType,
    AggregateOfImplU16, AggregateOfImplU8, AggregateOfImplU8ArbitraryImpl, AggregateOfImplU8Domain,
    AggregateOfImplU8SequenceContainerOfImplBool, AggregateOfImplU8SequenceContainerOfImplI32, AggregateOfImplValType,
    AggregateOfImplWasmOpcode, AggregateOfImplYes, AggregateOfImpl_2, InitWithTraversalCtxDomain, Mutate,
    MutateElementOfImplCorpusType, MutateI8, MutateI8_2, MutateMut, SerializeWithDomainTuple,
    SerializeWithDomainTupleModuleGraphSpec, UpdateMemoryDictionaryClosure,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplF64,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, ContainerOfImplBase, FailWithBudgetExceeded, FailWithBudgetExceeded_2,
    FailWithBudgetExceeded_5, Init_2, ParseCorpus, SequenceContainerOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU16, SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU8, SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl,
    SequenceContainerOfImplBase, SequenceContainerOfImplConstructorOfClosureSubType,
    SequenceContainerOfImplConstructorOfClosureValType, SequenceContainerOfImplDriverActionSpec,
    SequenceContainerOfImplEdgeSpec, SequenceContainerOfImplFieldType, SequenceContainerOfImplFuzzBinopOp,
    SequenceContainerOfImplI32, SequenceContainerOfImplI8ArbitraryImpl, SequenceContainerOfImplI8InRangeImpl,
    SequenceContainerOfImplModule, SequenceContainerOfImplRecursionGroup, SequenceContainerOfImplSourceModuleSpec,
    SequenceContainerOfImplStmtSpec, SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplU16,
    SequenceContainerOfImplU8, SequenceContainerOfImplValue, ValidateCorpusValueCopyableAny,
    ValidateCorpusValueCopyableAnyCopyableAny,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{
    Domain, TypedFromValue, TypedGetValue, UntypedInit, UntypedInitWithTraversalCtx, UntypedMutate, UntypedParseCorpus,
    UntypedSerializeCorpus, UntypedValidateCorpusValue,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    Construct, DomainBase, GetValue, GetValueAstNode, GetValueCopyableAny, GetValueElementOfImplCorpusType,
    GetValueElementOfImplCorpusType_2, GetValueI32, GetValueString, HasProbabilityToReturnSeed,
    HasProbabilityToReturnSeed_12, HasProbabilityToReturnSeed_2, HasProbabilityToReturnSeed_6,
    HasProbabilityToReturnSeed_9, Init, PrintUserValue, PrintUserValueI32, ReportBadSeedAndExit, ValidateCorpusValueI8,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::{FilterImpl, RunFilter};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_regexp_impl::InRegexpImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl, MapImplBool, MapImplBoolArbitraryImpl, MapImplConstructorOfClosure, MapImplF64, MapImplFlag,
    MapImplGetValueClosure, MapImplI32, MapImplI32InRangeImpl, MapImplI8, MapImplI8InRangeImpl, MapImplI8InRangeImpl_2,
    MapImplI8_2, MapImplMutateClosure, MapImplNumType, MapImplNumTypeVariant, MapImplSharedFlag,
    MapImplStringBasicString, MapImplStringMap, MapImplValidateCorpusValueClosure, MapImplValue, MapImplValueVector,
    MapImplWasmOpcode, ReversibleMapImpl, ReversibleMapImplArbitraryFloat32Closure,
    ReversibleMapImplArbitrarySimdClosure, ReversibleMapImplGetValueClosure, SerializeWithDomainTupleI32,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImpl, OneOfImplExtMulPairwiseTreeClosure, OneOfImplMapImpl, OneOfImplMutateClosure, OneOfImplMutateClosure_2,
    OneOfImplU16, OneOfImplU8, OneOfImplValue,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers::{
    SerializeWithDomainTupleClosure, SerializeWithDomainVariantClosure,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::{
    InitTraversalContext, TraversalContext,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImplFunctionType, VariantOfImplGenericKind, VariantOfImplNumType,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    Call, CallWith2Values, CallWith2Values_2, CallWith2Values_3, CallWith2Values_5, CallWith2Values_6,
    CallWith2Values_7, CallWith2Values_8, CallWith2Values_9, CallWith3Values, CallWith3Values_2, CallWith3Values_4,
    CallWith3Values_6, CallWith3Values_7, CallWithIsAnd2Is, CallWithIsAnd3Is, CallWithUsize, CallWithUsize_2, Call_11,
    Call_14, Call_4, Call_7, SwitchClosure,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::printer::PrintMode;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::{Apply, FromCorpusClosure, IRObject};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry, Get, GetMatchingIntegerDictionaryEntries, TableOfRecentCompares,
    TablesOfRecentCompares,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::AggregatePrinterPrintFormattedAggregateValueClosure;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::ValueType;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::{functional, memory};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::functional::function_ref::FunctionRef;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::array::array;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::{Assign, __policy_func, __policy_storage};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::list::list;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{
    ConstructAtChunkSourceChunk, ConstructCopy, DestroyAt, UniquePtrBoolTypedDomainConcept,
    UniquePtrF64TypedDomainConcept, UniquePtrFlagsTypedDomainConcept, UniquePtrI32ArrayTypedDomainConcept,
    UniquePtrI32SetDefaultDelete, UniquePtrI32TupleTypedDomainConcept, UniquePtrI32TupleTypedDomainConceptBool,
    UniquePtrI32TupleTypedDomainConceptI32, UniquePtrI32TypedDomainConcept, UniquePtrI32VectorTypedDomainConcept,
    UniquePtrI8, UniquePtrStringTupleTypedDomainConceptU16, UniquePtrStringTupleTypedDomainConceptU8,
    UniquePtrStringTypedDomainConcept, UniquePtrU16DefaultDelete, UniquePtrU16TypedDomainConcept,
    UniquePtrU32TypedDomainConcept, UniquePtrU8Array, UniquePtrU8TypedDomainConcept,
    UniquePtrU8VectorTypedDomainConcept, allocator, default_delete, make_unique, make_unique_domain_model, unique_ptr,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::{NULLOPT, OptionalStringBasicString, __optional_destruct_base, __optional_move_base, optional};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::set::SetI32AllocatorI32;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::split_buffer::__split_buffer;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::string;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::{
    TupleI32I32U8, TupleI32I32U8Allocator, TupleImplUsize_2, TupleInRangeImpl, TupleList, TupleOneOfImpl,
    TupleStringBasicStringFlagsU16, TupleStringBasicStringFlagsU8, tuple_1, tuple_1_2, tuple_2,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::pair;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::vector;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::flags::Flags;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::{
    OperatorBase, StatusOrData, StatusOrData_2,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplGetValueClosure, AggregateOfImplValidateCorpusValueClosure, BindAggregate, RequireCustomCorpusType,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{AutodetectAggregatePrinter, IntegralPrinter};
#[cfg(not(feature = "libv8.so"))]
use std::ptr;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::variant;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::strings::str_format::FormatRawSink;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::variant::{
    DestroyClosure, UnionElementOfImplCorpusTypeU32, UnionGenericKind, VisitAlt, VisitationBase, __base,
    __copy_constructor, __dtor, __traits, __traits_2, __traits_3, variant_2, variant_3,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::strong_alias::SharedFlag;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::simd128::Simd128;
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
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    Index, OneOfImplGetValueClosure, OneOfImplValidateCorpusValueClosure,
};

/// `UntypedDomainConcept` erases value_type/corpus_type type information for all
/// inputs and outputs. All the `Untyped[Name]` functions implement the same API
/// as the `[Name]` functions, but marshall the inputs and output through the
/// generic types.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntypedDomainConcept {
    pub vptr: Ptr<rt::Table>,
}

impl UntypedDomainConcept {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(UNTYPED_DOMAIN_CONCEPT_VTABLE)) } }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { vptr: Ptr::new(rt::table!(UNTYPED_DOMAIN_CONCEPT_VTABLE)) }
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<UntypedDomainConceptVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn untyped_init(&self, ret: Ptr<CopyableAny>, p1: BitGenRef) {
        ((*self.p().cast::<Ptr<UntypedDomainConceptVtable>>()).untyped_init)(ret.raw(), self.p().raw(), p1)
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn untyped_init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<CopyableAny>>,
        p1: BitGenRef,
        p2: Ptr<InitTraversalContext<Self>>,
    ) {
        ((*self.p().cast::<Ptr<UntypedDomainConceptVtable>>()).untyped_init_with_traversal_ctx)(
            ret.raw(),
            self.p().raw(),
            p1,
            p2.raw(),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn untyped_mutate(
        &self,
        val: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) {
        ((*self.p().cast::<Ptr<UntypedDomainConceptVtable>>()).untyped_mutate)(
            self.p().raw(),
            val.raw(),
            prng,
            metadata.raw(),
            only_shrink,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn untyped_update_memory_dictionary(
        &self,
        val: Ptr<CopyableAny>,
        cmp_tables: Ptr<TablesOfRecentCompares>,
    ) {
        ((*self.p().cast::<Ptr<UntypedDomainConceptVtable>>()).untyped_update_memory_dictionary)(
            self.p().raw(),
            val.raw(),
            cmp_tables.raw(),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn untyped_parse_corpus(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) {
        ((*self.p().cast::<Ptr<UntypedDomainConceptVtable>>()).untyped_parse_corpus)(
            ret.raw(),
            self.p().raw(),
            obj.raw(),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn untyped_validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>) {
        ((*self.p().cast::<Ptr<UntypedDomainConceptVtable>>()).untyped_validate_corpus_value)(
            ret.raw(),
            self.p().raw(),
            corpus_value.raw(),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn untyped_serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<CopyableAny>) {
        ((*self.p().cast::<Ptr<UntypedDomainConceptVtable>>()).untyped_serialize_corpus)(
            ret.raw(),
            self.p().raw(),
            v.raw(),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn untyped_count_number_of_fields(&self, p1: Ptr<CopyableAny>) -> usize {
        ((*self.p().cast::<Ptr<UntypedDomainConceptVtable>>()).untyped_count_number_of_fields)(self.p().raw(), p1.raw())
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn untyped_mutate_selected_field(
        &self,
        p1: Ptr<CopyableAny>,
        p2: BitGenRef,
        p3: Ptr<MutationMetadata>,
        p4: bool,
        p5: usize,
    ) -> usize {
        ((*self.p().cast::<Ptr<UntypedDomainConceptVtable>>()).untyped_mutate_selected_field)(
            self.p().raw(),
            p1.raw(),
            p2,
            p3.raw(),
            p4,
            p5,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn untyped_get_value(&self, ret: Ptr<MoveOnlyAny>, v: Ptr<CopyableAny>) {
        ((*self.p().cast::<Ptr<UntypedDomainConceptVtable>>()).untyped_get_value)(ret.raw(), self.p().raw(), v.raw())
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn untyped_print_corpus_value(&self, val: Ptr<CopyableAny>, out: FormatRawSink, mode: PrintMode) {
        ((*self.p().cast::<Ptr<UntypedDomainConceptVtable>>()).untyped_print_corpus_value)(
            self.p().raw(),
            val.raw(),
            out,
            mode as i32,
        )
    }

    /// Prints the value from an aggregate domain in a formatted way: prints
    /// `prefix`, then calls `element_formatter` for each element with `out`,
    /// the element's index, and the element's string representation, and
    /// finally prints `suffix`. This is what the runtime uses to print out the
    /// arguments when it finds a counterexample.
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn untyped_print_formatted_aggregate_value(
        &self,
        val: Ptr<CopyableAny>,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        ((*self.p().cast::<Ptr<UntypedDomainConceptVtable>>()).untyped_print_formatted_aggregate_value)(
            self.p().raw(),
            val.raw(),
            out,
            mode as i32,
            prefix,
            suffix,
            element_formatter,
        )
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntypedDomainConceptVtable {
    pub destroy: unsafe fn(*mut UntypedDomainConcept),
    pub delete: unsafe fn(*mut UntypedDomainConcept),
    pub untyped_clone: unsafe fn(
        *const UntypedDomainConcept,
    ) -> unique_ptr<UntypedDomainConcept, default_delete<UntypedDomainConcept>>,
    pub untyped_init: unsafe fn(*mut CopyableAny, *mut UntypedDomainConcept, BitGenRef),
    pub untyped_init_with_traversal_ctx: unsafe fn(
        *mut StatusOr<CopyableAny>,
        *mut UntypedDomainConcept,
        BitGenRef,
        *mut InitTraversalContext<UntypedDomainConcept>,
    ),
    pub untyped_mutate:
        unsafe fn(*mut UntypedDomainConcept, *mut CopyableAny, BitGenRef, *const MutationMetadata, bool),
    pub untyped_update_memory_dictionary:
        unsafe fn(*mut UntypedDomainConcept, *const CopyableAny, *const TablesOfRecentCompares),
    pub untyped_parse_corpus: unsafe fn(*mut OptionalCopyableAny, *const UntypedDomainConcept, *const IRObject),
    pub untyped_validate_corpus_value: unsafe fn(*mut Status, *const UntypedDomainConcept, *const CopyableAny),
    pub untyped_serialize_corpus: unsafe fn(*mut IRObject, *const UntypedDomainConcept, *const CopyableAny),
    pub untyped_count_number_of_fields: unsafe fn(*mut UntypedDomainConcept, *mut CopyableAny) -> usize,
    pub untyped_mutate_selected_field: unsafe fn(
        *mut UntypedDomainConcept,
        *mut CopyableAny,
        BitGenRef,
        *const MutationMetadata,
        bool,
        usize,
    ) -> usize,
    pub untyped_get_random_corpus_value: unsafe fn(*mut CopyableAny, *mut UntypedDomainConcept, BitGenRef),
    pub untyped_get_value: unsafe fn(*mut MoveOnlyAny, *const UntypedDomainConcept, *const CopyableAny),
    pub untyped_print_corpus_value: unsafe fn(*const UntypedDomainConcept, *const CopyableAny, FormatRawSink, i32),
    pub untyped_print_formatted_aggregate_value: unsafe fn(
        *const UntypedDomainConcept,
        *const CopyableAny,
        FormatRawSink,
        i32,
        string_view,
        string_view,
        FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ),
}

#[cfg(feature = "unittests")]
pub static UNTYPED_DOMAIN_CONCEPT_VTABLE: rt::Const<(rt::VTable<UntypedDomainConceptVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UntypedDomainConceptVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            untyped_clone: |p0| rt::pure_virtual(),
            untyped_init: |p0, p1, p2| rt::pure_virtual(),
            untyped_init_with_traversal_ctx: |p0, p1, p2, p3| rt::pure_virtual(),
            untyped_mutate: |p0, p1, p2, p3, p4| rt::pure_virtual(),
            untyped_update_memory_dictionary: |p0, p1, p2| rt::pure_virtual(),
            untyped_parse_corpus: |p0, p1, p2| rt::pure_virtual(),
            untyped_validate_corpus_value: |p0, p1, p2| rt::pure_virtual(),
            untyped_serialize_corpus: |p0, p1, p2| rt::pure_virtual(),
            untyped_count_number_of_fields: |p0, p1| rt::pure_virtual(),
            untyped_mutate_selected_field: |p0, p1, p2, p3, p4, p5| rt::pure_virtual(),
            untyped_get_random_corpus_value: |p0, p1, p2| rt::pure_virtual(),
            untyped_get_value: |p0, p1, p2| rt::pure_virtual(),
            untyped_print_corpus_value: |p0, p1, p2, p3| rt::pure_virtual(),
            untyped_print_formatted_aggregate_value: |p0, p1, p2, p3, p4, p5, p6| rt::pure_virtual(),
        },
    },));

/// `TypedDomainConcept<ValueType>` extends `UntypedDomainConcept` with methods
/// that handle `ValueType` inputs/outputs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedDomainConcept<ValueType> {
    pub base: UntypedDomainConcept,
    pub _of: PhantomData<ValueType>,
}

rt::derives!([ValueType: Copy] TypedDomainConcept<ValueType>, base: UntypedDomainConcept);

impl<ValueType: Copy> TypedDomainConcept<ValueType> {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn delete<T: Copy, U: Copy, V: Copy>(&self) {
        ((*self.p().cast::<Ptr<TypedDomainConceptVtable<ValueType, T, U, V>>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { UntypedDomainConcept::destroy(self); }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn typed_clone<T: Copy, U: Copy, V: Copy>(&self) -> T {
        ((*self.p().cast::<Ptr<TypedDomainConceptVtable<ValueType, T, U, V>>>()).typed_clone)(self.p().raw())
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn typed_get_value_2(&self, ret: Ptr<ValueType>, v: Ptr<CopyableAny>) {
        ((*self.p().cast::<Ptr<
            TypedDomainConceptVtable<
                ValueType,
                unique_ptr<Self, default_delete<Self>>,
                unsafe fn(*mut ValueType, *mut Self, BitGenRef),
                unsafe fn(*mut ValueType, *const Self, *const CopyableAny),
            >,
        >>())
        .typed_get_value)(ret.raw(), self.p().raw(), v.raw())
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn typed_get_value<T: Copy>(&self, v: Ptr<CopyableAny>) -> ValueType {
        ((*self.p().cast::<Ptr<TypedDomainConceptVtable<ValueType, T>>>()).typed_get_value)(self.p().raw(), v.raw())
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn typed_from_value<T: Copy, U: Copy>(&self, ret: Ptr<OptionalCopyableAny>, v: Ptr<ValueType>) {
        ((*self.p().cast::<Ptr<TypedDomainConceptVtable<ValueType, unique_ptr<Self, default_delete<Self>>, T, U>>>())
            .typed_from_value)(ret.raw(), self.p().raw(), v.raw())
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_clone_3(&self) -> unique_ptr<UntypedDomainConcept, default_delete<UntypedDomainConcept>>
    where
        unique_ptr<Self, default_delete<Self>>: rt::Destroy,
    {
        unique_ptr::<UntypedDomainConcept, default_delete<UntypedDomainConcept>>::from_unique_ptr(
            Ptr::to(
                &mut rt::scoped(self.typed_clone::<unique_ptr<
                    TypedDomainConcept<ValueType>,
                    default_delete<TypedDomainConcept<ValueType>>,
                >, unsafe fn(*mut ValueType, *mut TypedDomainConcept<ValueType>, BitGenRef), unsafe fn(
                    *mut ValueType,
                    *const TypedDomainConcept<ValueType>,
                    *const CopyableAny,
                )>())
                .0,
            ),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_clone_2(&self) -> unique_ptr<UntypedDomainConcept, default_delete<UntypedDomainConcept>>
    where
        unique_ptr<Self, default_delete<Self>>: rt::Destroy,
    {
        unique_ptr::<UntypedDomainConcept, default_delete<UntypedDomainConcept>>::from_unique_ptr(Ptr::to(&mut rt::scoped(self.typed_clone::<unique_ptr<TypedDomainConcept<ValueType>, default_delete<TypedDomainConcept<ValueType>>>, unsafe fn(*mut TypedDomainConcept<ValueType>, BitGenRef) -> ValueType, unsafe fn(*const TypedDomainConcept<ValueType>, *const CopyableAny) -> ValueType>()).0))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_clone<T: Copy, U: Copy>(
        &self,
    ) -> unique_ptr<UntypedDomainConcept, default_delete<UntypedDomainConcept>>
    where
        T: rt::Destroy,
        unique_ptr<UntypedDomainConcept, default_delete<UntypedDomainConcept>>: New<T, Self, default_delete<Self>>,
        U: TypedClone<T>,
    {
        <unique_ptr<UntypedDomainConcept, default_delete<UntypedDomainConcept>> as New<T, Self, default_delete<Self>>>::new(Ptr::to(&mut rt::scoped(self.p().cast::<U>().typed_clone()).0))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_clone_4(&self) -> unique_ptr<UntypedDomainConcept, default_delete<UntypedDomainConcept>>
    where
        unique_ptr<
            DomainModel<ElementOfImpl<ValueType>, ValueType>,
            default_delete<DomainModel<ElementOfImpl<ValueType>, ValueType>>,
        >: rt::Destroy,
        unique_ptr<Self, default_delete<Self>>: rt::Destroy,
        DomainModel<ElementOfImpl<ValueType>, ValueType>: NewCopy,
    {
        unique_ptr::<UntypedDomainConcept, default_delete<UntypedDomainConcept>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(self.p().cast::<DomainModel<ElementOfImpl<ValueType>, ValueType>>().typed_clone_2()).0,
        ))
    }
}

#[cfg(feature = "unittests")]
pub type TypedDomainConceptGenericKind = TypedDomainConcept<variant_3<__traits_2<GenericKind, u32>, UnionGenericKind>>;

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedDomainConceptVtable<
    ValueType,
    T = unique_ptr<TypedDomainConcept<ValueType>, default_delete<TypedDomainConcept<ValueType>>>,
    U = unsafe fn(*mut TypedDomainConcept<ValueType>, BitGenRef) -> ValueType,
    V = unsafe fn(*const TypedDomainConcept<ValueType>, *const CopyableAny) -> ValueType,
> {
    pub destroy: unsafe fn(*mut TypedDomainConcept<ValueType>),
    pub delete: unsafe fn(*mut TypedDomainConcept<ValueType>),
    pub untyped_clone: unsafe fn(
        *const TypedDomainConcept<ValueType>,
    ) -> unique_ptr<UntypedDomainConcept, default_delete<UntypedDomainConcept>>,
    pub untyped_init: unsafe fn(*mut CopyableAny, *mut TypedDomainConcept<ValueType>, BitGenRef),
    pub untyped_init_with_traversal_ctx: unsafe fn(
        *mut StatusOr<CopyableAny>,
        *mut TypedDomainConcept<ValueType>,
        BitGenRef,
        *mut InitTraversalContext<UntypedDomainConcept>,
    ),
    pub untyped_mutate:
        unsafe fn(*mut TypedDomainConcept<ValueType>, *mut CopyableAny, BitGenRef, *const MutationMetadata, bool),
    pub untyped_update_memory_dictionary:
        unsafe fn(*mut TypedDomainConcept<ValueType>, *const CopyableAny, *const TablesOfRecentCompares),
    pub untyped_parse_corpus:
        unsafe fn(*mut OptionalCopyableAny, *const TypedDomainConcept<ValueType>, *const IRObject),
    pub untyped_validate_corpus_value: unsafe fn(*mut Status, *const TypedDomainConcept<ValueType>, *const CopyableAny),
    pub untyped_serialize_corpus: unsafe fn(*mut IRObject, *const TypedDomainConcept<ValueType>, *const CopyableAny),
    pub untyped_count_number_of_fields: unsafe fn(*mut TypedDomainConcept<ValueType>, *mut CopyableAny) -> usize,
    pub untyped_mutate_selected_field: unsafe fn(
        *mut TypedDomainConcept<ValueType>,
        *mut CopyableAny,
        BitGenRef,
        *const MutationMetadata,
        bool,
        usize,
    ) -> usize,
    pub untyped_get_random_corpus_value: unsafe fn(*mut CopyableAny, *mut TypedDomainConcept<ValueType>, BitGenRef),
    pub untyped_get_value: unsafe fn(*mut MoveOnlyAny, *const TypedDomainConcept<ValueType>, *const CopyableAny),
    pub untyped_print_corpus_value:
        unsafe fn(*const TypedDomainConcept<ValueType>, *const CopyableAny, FormatRawSink, i32),
    pub untyped_print_formatted_aggregate_value: unsafe fn(
        *const TypedDomainConcept<ValueType>,
        *const CopyableAny,
        FormatRawSink,
        i32,
        string_view,
        string_view,
        FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ),
    pub typed_clone: unsafe fn(*const TypedDomainConcept<ValueType>) -> T,
    pub typed_get_random_value: U,
    pub typed_get_value: V,
    pub typed_from_value: unsafe fn(*mut OptionalCopyableAny, *const TypedDomainConcept<ValueType>, *const ValueType),
}

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableValue = TypedDomainConceptVtable<
    Value,
    UniquePtrValueTypedDomainConcept,
    unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef),
    unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableStringMap = TypedDomainConceptVtable<
    MapValueString,
    UniquePtrStringMapTypedDomainConcept,
    unsafe fn(*mut MapValueString, *mut TypedDomainConcept<MapValueString>, BitGenRef),
    unsafe fn(*mut MapValueString, *const TypedDomainConcept<MapValueString>, *const CopyableAny),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableStringPair = TypedDomainConceptVtable<
    pair<string, Value>,
    UniquePtrStringPairTypedDomainConcept,
    unsafe fn(*mut pair<string, Value>, *mut TypedDomainConcept<pair<string, Value>>, BitGenRef),
    unsafe fn(*mut pair<string, Value>, *const TypedDomainConcept<pair<string, Value>>, *const CopyableAny),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableI32Set = TypedDomainConceptVtable<
    SetI32AllocatorI32,
    UniquePtrI32SetDefaultDelete,
    unsafe fn(*mut SetI32AllocatorI32, *mut TypedDomainConcept<SetI32AllocatorI32>, BitGenRef),
    unsafe fn(*mut SetI32AllocatorI32, *const TypedDomainConcept<SetI32AllocatorI32>, *const CopyableAny),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableStringBasicString = TypedDomainConceptVtable<
    string,
    UniquePtrStringTypedDomainConcept,
    unsafe fn(*mut string, *mut TypedDomainConcept<string>, BitGenRef),
    unsafe fn(*mut string, *const TypedDomainConcept<string>, *const CopyableAny),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableI32TupleBool = TypedDomainConceptVtable<
    TupleI32I32U8Allocator,
    UniquePtrI32TupleTypedDomainConceptBool,
    unsafe fn(*mut TupleI32I32U8Allocator, *mut TypedDomainConcept<TupleI32I32U8Allocator>, BitGenRef),
    unsafe fn(*mut TupleI32I32U8Allocator, *const TypedDomainConcept<TupleI32I32U8Allocator>, *const CopyableAny),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableI32TupleU8 = TypedDomainConceptVtable<
    TupleI32I32U8,
    UniquePtrI32TupleTypedDomainConceptI32,
    unsafe fn(*mut TupleI32I32U8, *mut TypedDomainConcept<TupleI32I32U8>, BitGenRef),
    unsafe fn(*mut TupleI32I32U8, *const TypedDomainConcept<TupleI32I32U8>, *const CopyableAny),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableI32SetTuple = TypedDomainConceptVtable<
    TupleI32Set,
    UniquePtrI32SetTypedDomainConcept,
    unsafe fn(*mut TupleI32Set, *mut TypedDomainConcept<TupleI32Set>, BitGenRef),
    unsafe fn(*mut TupleI32Set, *const TypedDomainConcept<TupleI32Set>, *const CopyableAny),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableStringTupleI8 = TypedDomainConceptVtable<
    TupleStringBasicStringString,
    UniquePtrStringTupleTypedDomainConceptString,
    unsafe fn(*mut TupleStringBasicStringString, *mut TypedDomainConcept<TupleStringBasicStringString>, BitGenRef),
    unsafe fn(
        *mut TupleStringBasicStringString,
        *const TypedDomainConcept<TupleStringBasicStringString>,
        *const CopyableAny,
    ),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableStringTupleU8 = TypedDomainConceptVtable<
    TupleStringBasicStringFlagsU8,
    UniquePtrStringTupleTypedDomainConceptU8,
    unsafe fn(*mut TupleStringBasicStringFlagsU8, *mut TypedDomainConcept<TupleStringBasicStringFlagsU8>, BitGenRef),
    unsafe fn(
        *mut TupleStringBasicStringFlagsU8,
        *const TypedDomainConcept<TupleStringBasicStringFlagsU8>,
        *const CopyableAny,
    ),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableStringTupleU16 = TypedDomainConceptVtable<
    TupleStringBasicStringFlagsU16,
    UniquePtrStringTupleTypedDomainConceptU16,
    unsafe fn(*mut TupleStringBasicStringFlagsU16, *mut TypedDomainConcept<TupleStringBasicStringFlagsU16>, BitGenRef),
    unsafe fn(
        *mut TupleStringBasicStringFlagsU16,
        *const TypedDomainConcept<TupleStringBasicStringFlagsU16>,
        *const CopyableAny,
    ),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableStringTupleI8CharTraits = TypedDomainConceptVtable<
    TupleStringBasicStringI8,
    UniquePtrStringTupleTypedDomainConceptI8,
    unsafe fn(*mut TupleStringBasicStringI8, *mut TypedDomainConcept<TupleStringBasicStringI8>, BitGenRef),
    unsafe fn(*mut TupleStringBasicStringI8, *const TypedDomainConcept<TupleStringBasicStringI8>, *const CopyableAny),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableI32VectorTuple = TypedDomainConceptVtable<
    TupleI32VectorI32,
    UniquePtrI32VectorTuple_2,
    unsafe fn(*mut TupleI32VectorI32, *mut TypedDomainConcept<TupleI32VectorI32>, BitGenRef),
    unsafe fn(*mut TupleI32VectorI32, *const TypedDomainConcept<TupleI32VectorI32>, *const CopyableAny),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableModuleTuple = TypedDomainConceptVtable<
    TupleModule,
    UniquePtrModuleTypedDomainConcept,
    unsafe fn(*mut TupleModule, *mut TypedDomainConcept<TupleModule>, BitGenRef),
    unsafe fn(*mut TupleModule, *const TypedDomainConcept<TupleModule>, *const CopyableAny),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableModuleGraphSpecTuple = TypedDomainConceptVtable<
    TupleModuleGraphSpec,
    UniquePtrModuleGraphSpecTypedDomainConcept,
    unsafe fn(*mut TupleModuleGraphSpec, *mut TypedDomainConcept<TupleModuleGraphSpec>, BitGenRef),
    unsafe fn(*mut TupleModuleGraphSpec, *const TypedDomainConcept<TupleModuleGraphSpec>, *const CopyableAny),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableWasmOpcode = TypedDomainConceptVtable<
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
    UniquePtrWasmOpcodeTypedDomainConceptFuzzBinopOp,
    unsafe fn(
        *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
        *mut TypedDomainConcept<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
        BitGenRef,
    ),
    unsafe fn(
        *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
        *const TypedDomainConcept<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
        *const CopyableAny,
    ),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableGenericKind =
    TypedDomainConceptVtable<variant_3<__traits_2<GenericKind, u32>, UnionGenericKind>>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableFunctionTypeVariant = TypedDomainConceptVtable<
    variant_2<8, CopyAssignmentArrayType>,
    UniquePtrFunctionTypeTypedDomainConcept,
    unsafe fn(
        *mut variant_2<8, CopyAssignmentArrayType>,
        *mut TypedDomainConcept<variant_2<8, CopyAssignmentArrayType>>,
        BitGenRef,
    ),
    unsafe fn(
        *mut variant_2<8, CopyAssignmentArrayType>,
        *const TypedDomainConcept<variant_2<8, CopyAssignmentArrayType>>,
        *const CopyableAny,
    ),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableValueVector = TypedDomainConceptVtable<
    vector<Value, allocator<Value>>,
    UniquePtrValueVector,
    unsafe fn(
        *mut vector<Value, allocator<Value>>,
        *mut TypedDomainConcept<vector<Value, allocator<Value>>>,
        BitGenRef,
    ),
    unsafe fn(
        *mut vector<Value, allocator<Value>>,
        *const TypedDomainConcept<vector<Value, allocator<Value>>>,
        *const CopyableAny,
    ),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableI32Vector = TypedDomainConceptVtable<
    vector<i32, allocator<i32>>,
    UniquePtrI32VectorTypedDomainConcept,
    unsafe fn(*mut vector<i32, allocator<i32>>, *mut TypedDomainConcept<vector<i32, allocator<i32>>>, BitGenRef),
    unsafe fn(
        *mut vector<i32, allocator<i32>>,
        *const TypedDomainConcept<vector<i32, allocator<i32>>>,
        *const CopyableAny,
    ),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableU8 = TypedDomainConceptVtable<
    vector<u8, allocator<u8>>,
    UniquePtrU8VectorTypedDomainConcept,
    unsafe fn(*mut vector<u8, allocator<u8>>, *mut TypedDomainConcept<vector<u8, allocator<u8>>>, BitGenRef),
    unsafe fn(*mut vector<u8, allocator<u8>>, *const TypedDomainConcept<vector<u8, allocator<u8>>>, *const CopyableAny),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableU16 = TypedDomainConceptVtable<
    vector<u16, allocator<u16>>,
    UniquePtrU16TypedDomainConcept,
    unsafe fn(*mut vector<u16, allocator<u16>>, *mut TypedDomainConcept<vector<u16, allocator<u16>>>, BitGenRef),
    unsafe fn(
        *mut vector<u16, allocator<u16>>,
        *const TypedDomainConcept<vector<u16, allocator<u16>>>,
        *const CopyableAny,
    ),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableDriverActionSpec = TypedDomainConceptVtable<
    vector<DriverActionSpec, allocator<DriverActionSpec>>,
    UniquePtrDriverActionSpecVector,
    unsafe fn(
        *mut vector<DriverActionSpec, allocator<DriverActionSpec>>,
        *mut TypedDomainConcept<vector<DriverActionSpec, allocator<DriverActionSpec>>>,
        BitGenRef,
    ),
    unsafe fn(
        *mut vector<DriverActionSpec, allocator<DriverActionSpec>>,
        *const TypedDomainConcept<vector<DriverActionSpec, allocator<DriverActionSpec>>>,
        *const CopyableAny,
    ),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableEdgeSpec = TypedDomainConceptVtable<
    vector<EdgeSpec, allocator<EdgeSpec>>,
    UniquePtrEdgeSpecVector,
    unsafe fn(
        *mut vector<EdgeSpec, allocator<EdgeSpec>>,
        *mut TypedDomainConcept<vector<EdgeSpec, allocator<EdgeSpec>>>,
        BitGenRef,
    ),
    unsafe fn(
        *mut vector<EdgeSpec, allocator<EdgeSpec>>,
        *const TypedDomainConcept<vector<EdgeSpec, allocator<EdgeSpec>>>,
        *const CopyableAny,
    ),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableSourceModuleSpecVector = TypedDomainConceptVtable<
    vector<SourceModuleSpec, allocator<SourceModuleSpec>>,
    UniquePtrSourceModuleSpecVector,
    unsafe fn(
        *mut vector<SourceModuleSpec, allocator<SourceModuleSpec>>,
        *mut TypedDomainConcept<vector<SourceModuleSpec, allocator<SourceModuleSpec>>>,
        BitGenRef,
    ),
    unsafe fn(
        *mut vector<SourceModuleSpec, allocator<SourceModuleSpec>>,
        *const TypedDomainConcept<vector<SourceModuleSpec, allocator<SourceModuleSpec>>>,
        *const CopyableAny,
    ),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableStmtSpec = TypedDomainConceptVtable<
    vector<StmtSpec, allocator<StmtSpec>>,
    UniquePtrStmtSpecVector,
    unsafe fn(
        *mut vector<StmtSpec, allocator<StmtSpec>>,
        *mut TypedDomainConcept<vector<StmtSpec, allocator<StmtSpec>>>,
        BitGenRef,
    ),
    unsafe fn(
        *mut vector<StmtSpec, allocator<StmtSpec>>,
        *const TypedDomainConcept<vector<StmtSpec, allocator<StmtSpec>>>,
        *const CopyableAny,
    ),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableSyntheticModuleKindVector = TypedDomainConceptVtable<
    vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
    UniquePtrSyntheticModuleKindVector,
    unsafe fn(
        *mut vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
        *mut TypedDomainConcept<vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>>,
        BitGenRef,
    ),
    unsafe fn(
        *mut vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
        *const TypedDomainConcept<vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>>,
        *const CopyableAny,
    ),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableFuzzBinopOp = TypedDomainConceptVtable<
    vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
    UniquePtrFuzzBinopOpVector,
    unsafe fn(
        *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
        *mut TypedDomainConcept<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
        BitGenRef,
    ),
    unsafe fn(
        *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
        *const TypedDomainConcept<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
        *const CopyableAny,
    ),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableFieldType = TypedDomainConceptVtable<
    vector<FieldType, allocator<FieldType>>,
    UniquePtrFieldTypeVector,
    unsafe fn(
        *mut vector<FieldType, allocator<FieldType>>,
        *mut TypedDomainConcept<vector<FieldType, allocator<FieldType>>>,
        BitGenRef,
    ),
    unsafe fn(
        *mut vector<FieldType, allocator<FieldType>>,
        *const TypedDomainConcept<vector<FieldType, allocator<FieldType>>>,
        *const CopyableAny,
    ),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableModuleVector = TypedDomainConceptVtable<
    vector<Module, allocator<Module>>,
    UniquePtrModuleDefaultDeleteVector,
    unsafe fn(
        *mut vector<Module, allocator<Module>>,
        *mut TypedDomainConcept<vector<Module, allocator<Module>>>,
        BitGenRef,
    ),
    unsafe fn(
        *mut vector<Module, allocator<Module>>,
        *const TypedDomainConcept<vector<Module, allocator<Module>>>,
        *const CopyableAny,
    ),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableRecursionGroupVector = TypedDomainConceptVtable<
    vector<RecursionGroup, allocator<RecursionGroup>>,
    UniquePtrRecursionGroupTypedDomainConcept,
    unsafe fn(
        *mut vector<RecursionGroup, allocator<RecursionGroup>>,
        *mut TypedDomainConcept<vector<RecursionGroup, allocator<RecursionGroup>>>,
        BitGenRef,
    ),
    unsafe fn(
        *mut vector<RecursionGroup, allocator<RecursionGroup>>,
        *const TypedDomainConcept<vector<RecursionGroup, allocator<RecursionGroup>>>,
        *const CopyableAny,
    ),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableSubTypeVector = TypedDomainConceptVtable<
    vector<SubType, allocator<SubType>>,
    UniquePtrSubTypeVector,
    unsafe fn(
        *mut vector<SubType, allocator<SubType>>,
        *mut TypedDomainConcept<vector<SubType, allocator<SubType>>>,
        BitGenRef,
    ),
    unsafe fn(
        *mut vector<SubType, allocator<SubType>>,
        *const TypedDomainConcept<vector<SubType, allocator<SubType>>>,
        *const CopyableAny,
    ),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableValType = TypedDomainConceptVtable<
    vector<ValType, allocator<ValType>>,
    UniquePtrValTypeVector,
    unsafe fn(
        *mut vector<ValType, allocator<ValType>>,
        *mut TypedDomainConcept<vector<ValType, allocator<ValType>>>,
        BitGenRef,
    ),
    unsafe fn(
        *mut vector<ValType, allocator<ValType>>,
        *const TypedDomainConcept<vector<ValType, allocator<ValType>>>,
        *const CopyableAny,
    ),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableDefaultExportKind = TypedDomainConceptVtable<
    DefaultExportKind,
    UniquePtrDefaultExportKindTypedDomainConcept,
    unsafe fn(*mut TypedDomainConcept<DefaultExportKind>, BitGenRef) -> u8,
    unsafe fn(*const TypedDomainConcept<DefaultExportKind>, *const CopyableAny) -> u8,
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableDriverActionKind = TypedDomainConceptVtable<
    DriverActionKind,
    UniquePtrDriverActionKindTypedDomainConcept,
    unsafe fn(*mut TypedDomainConcept<DriverActionKind>, BitGenRef) -> u8,
    unsafe fn(*const TypedDomainConcept<DriverActionKind>, *const CopyableAny) -> u8,
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableEdgeKind = TypedDomainConceptVtable<
    EdgeKind,
    UniquePtrEdgeKindTypedDomainConcept,
    unsafe fn(*mut TypedDomainConcept<EdgeKind>, BitGenRef) -> u8,
    unsafe fn(*const TypedDomainConcept<EdgeKind>, *const CopyableAny) -> u8,
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableModuleGraphSpec = TypedDomainConceptVtable<
    ModuleGraphSpec,
    UniquePtrModuleGraphSpecDefaultDelete,
    unsafe fn(*mut ModuleGraphSpec, *mut TypedDomainConcept<ModuleGraphSpec>, BitGenRef),
    unsafe fn(*mut ModuleGraphSpec, *const TypedDomainConcept<ModuleGraphSpec>, *const CopyableAny),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableOpKind = TypedDomainConceptVtable<
    OpKind,
    UniquePtrOpKindTypedDomainConcept,
    unsafe fn(*mut TypedDomainConcept<OpKind>, BitGenRef) -> u8,
    unsafe fn(*const TypedDomainConcept<OpKind>, *const CopyableAny) -> u8,
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableSourceModuleSpec = TypedDomainConceptVtable<
    SourceModuleSpec,
    UniquePtrSourceModuleSpecTypedDomainConcept,
    unsafe fn(*mut SourceModuleSpec, *mut TypedDomainConcept<SourceModuleSpec>, BitGenRef),
    unsafe fn(*mut SourceModuleSpec, *const TypedDomainConcept<SourceModuleSpec>, *const CopyableAny),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableSyntheticModuleKind = TypedDomainConceptVtable<
    SyntheticModuleKind,
    UniquePtrSyntheticModuleKindTypedDomainConcept,
    unsafe fn(*mut TypedDomainConcept<SyntheticModuleKind>, BitGenRef) -> u8,
    unsafe fn(*const TypedDomainConcept<SyntheticModuleKind>, *const CopyableAny) -> u8,
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableThenSettleKind = TypedDomainConceptVtable<
    ThenSettleKind,
    UniquePtrThenSettleKindTypedDomainConcept,
    unsafe fn(*mut TypedDomainConcept<ThenSettleKind>, BitGenRef) -> u8,
    unsafe fn(*const TypedDomainConcept<ThenSettleKind>, *const CopyableAny) -> u8,
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableWrapperKind = TypedDomainConceptVtable<
    WrapperKind,
    UniquePtrWrapperKindTypedDomainConcept,
    unsafe fn(*mut TypedDomainConcept<WrapperKind>, BitGenRef) -> u8,
    unsafe fn(*const TypedDomainConcept<WrapperKind>, *const CopyableAny) -> u8,
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableNullability = TypedDomainConceptVtable<
    Nullability,
    UniquePtrNullabilityTypedDomainConcept,
    unsafe fn(*mut TypedDomainConcept<Nullability>, BitGenRef) -> u8,
    unsafe fn(*const TypedDomainConcept<Nullability>, *const CopyableAny) -> u8,
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableFunctionType = TypedDomainConceptVtable<
    FunctionType,
    UniquePtrFunctionTypeDefaultDelete,
    unsafe fn(*mut FunctionType, *mut TypedDomainConcept<FunctionType>, BitGenRef),
    unsafe fn(*mut FunctionType, *const TypedDomainConcept<FunctionType>, *const CopyableAny),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableModule = TypedDomainConceptVtable<
    Module,
    UniquePtrModule,
    unsafe fn(*mut Module, *mut TypedDomainConcept<Module>, BitGenRef),
    unsafe fn(*mut Module, *const TypedDomainConcept<Module>, *const CopyableAny),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableRecursionGroup = TypedDomainConceptVtable<
    RecursionGroup,
    UniquePtrRecursionGroupDefaultDelete,
    unsafe fn(*mut RecursionGroup, *mut TypedDomainConcept<RecursionGroup>, BitGenRef),
    unsafe fn(*mut RecursionGroup, *const TypedDomainConcept<RecursionGroup>, *const CopyableAny),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableStructType = TypedDomainConceptVtable<
    StructType,
    UniquePtrStructTypeTypedDomainConcept,
    unsafe fn(*mut StructType, *mut TypedDomainConcept<StructType>, BitGenRef),
    unsafe fn(*mut StructType, *const TypedDomainConcept<StructType>, *const CopyableAny),
>;

#[cfg(feature = "unittests")]
pub type TypedDomainConceptVtableSubType = TypedDomainConceptVtable<
    SubType,
    UniquePtrSubTypeTypedDomainConcept,
    unsafe fn(*mut SubType, *mut TypedDomainConcept<SubType>, BitGenRef),
    unsafe fn(*mut SubType, *const TypedDomainConcept<SubType>, *const CopyableAny),
>;

pub trait TypedClone<T>: Sized {
    unsafe fn typed_clone(&self) -> T;
}

pub trait New<T, _Up, _Ep>: Sized {
    unsafe fn new(__u: Ptr<T>) -> Self;
}

pub trait Destroy_2: Sized {
    unsafe fn destroy(&self);
}

pub trait Destroy_3: Sized {
    unsafe fn destroy(&self);
}

pub trait Destroy: Sized {
    unsafe fn destroy(&self);
}

/// `DomainModel<D>` is a wrapper around a concrete domain `D`. It implements the
/// concept classes `UntypedDomainConcept` and `TypedDomainConcept<ValueType>` by
/// delegating the calls to `Untyped[Name]` and `typed[Name]` functions to the
/// corresponding `[Name]` functions on the wrapped domain.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainModel<D, T> {
    pub base: TypedDomainConcept<T>,
    pub domain: D,
    pub _of: PhantomData<T>,
}

rt::derives!([D: Copy, T: Copy] DomainModel<D, T>, base: TypedDomainConcept<T>);

#[cfg(not(feature = "libv8.so"))]
impl<D: Copy, T: Copy> DomainModel<D, T> {
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn delete<U: Copy, V: Copy, W: Copy>(&self) {
        ((*self.p().cast::<Ptr<DomainModelVtable<D, Self, U, V, W, T>>>()).delete)(self.p().raw())
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn typed_clone_2(&self) -> unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>
    where
        unique_ptr<Self, default_delete<Self>>: rt::Destroy,
        Self: NewCopy,
    {
        unique_ptr::<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<DomainModel<D, T>, default_delete<DomainModel<D, T>>>>(
                <Self as NewCopy>::new_copy(self.p()),
            ))
            .0,
        ))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn typed_clone(&self) -> unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>
    where
        unique_ptr<Self, default_delete<Self>>: rt::Destroy,
        Self: ConstructCopy,
    {
        unique_ptr::<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_domain_model::<D, T>(self.p())).0,
        ))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_init_with_traversal_ctx_3(
        &self,
        ret: Ptr<StatusOr<CopyableAny>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<UntypedDomainConcept>>,
    ) where
        InitTraversalContext<D>: rt::Destroy,
        DomainBase<D, T, variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>:
            InitWithTraversalCtx<D>,
    {
        let mut value_or = rt::room!(StatusOrElementOfImplCorpusTypeVariantU32);
        {
            rt::object!(
                InitTraversalContext<D>,
                t = InitTraversalContext::<D>::passthrough::<UntypedDomainConcept>(ctx)
            );
            <DomainBase<D, T, variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>> as InitWithTraversalCtx<D>>::init_with_traversal_ctx(&self.domain.p().cast::<DomainBase<D, T, variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>>(), value_or.p(), prng, t);
        }
        let _value_or = rt::guard(value_or.p());
        if !value_or.ok() {
            {
                rt::object!(Status, t = value_or.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        let res = *value_or.p().cast::<OperatorBaseElementOfImplCorpusTypeVariantU32>().value();
        ret.construct_from_value(Ptr::to(
            &mut rt::scoped(CopyableAny::new(IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_5, res)).0,
        ));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_mutate<
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        const N: bool,
        const M: usize,
    >(
        &self,
        val: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) where
        ContainerOfImplBase<D, T, U, V, W, X>: Mutate<V, Y, Z, T2, N, M>,
        V: TypeId,
    {
        <ContainerOfImplBase<D, T, U, V, W, X> as Mutate<V, Y, Z, T2, N, M>>::mutate(
            &self.domain.p().cast::<ContainerOfImplBase<D, T, U, V, W, X>>(),
            val.get_as_mut::<V>(),
            prng,
            metadata,
            only_shrink,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_update_memory_dictionary<U: Copy, V: Copy, W: Copy>(
        &self,
        val: Ptr<CopyableAny>,
        cmp_tables: Ptr<TablesOfRecentCompares>,
    ) where
        U: TypeId,
    {
        self.domain.p().cast::<DomainBase<D, T, U, V, W>>().update_memory_dictionary(val.get_as::<U>(), cmp_tables);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_update_memory_dictionary_copyable_any<U: Copy, V: Copy, W: Copy, X: Copy>(
        &self,
        val: Ptr<CopyableAny>,
        cmp_tables: Ptr<TablesOfRecentCompares>,
    ) where
        ContainerOfImplBase<D, T, U, V, W, X>: UpdateMemoryDictionaryString<V>,
        V: TypeId,
    {
        <ContainerOfImplBase<D, T, U, V, W, X> as UpdateMemoryDictionaryString<V>>::update_memory_dictionary(
            &self.domain.p().cast::<ContainerOfImplBase<D, T, U, V, W, X>>(),
            val.get_as::<V>(),
            cmp_tables,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn typed_get_random_value_2<U: Copy, const N: bool, V: Copy, W: Copy, X: Copy, const M: usize>(
        &self,
        ret: Ptr<T>,
        prng: BitGenRef,
    ) where
        DomainBase<D, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>: GetRandomValue_2<T, N, V, W, X, M>,
    {
        <DomainBase<D, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>> as GetRandomValue_2<T, N, V, W, X, M>>::get_random_value(&self.domain.p().cast::<DomainBase<D, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>>(), ret, prng);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn typed_get_random_value<U: Copy, V: Copy, W: Copy, const N: usize, const M: usize, X: Copy, Y: Copy>(
        &self,
        prng: BitGenRef,
    ) -> T
    where
        DomainBase<D, T, U, V, W>: GetRandomValue<T, N, M, X, Y>,
    {
        <DomainBase<D, T, U, V, W> as GetRandomValue<T, N, M, X, Y>>::get_random_value(
            &self.domain.p().cast::<DomainBase<D, T, U, V, W>>(),
            prng,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn typed_get_random_value_3(&self, prng: BitGenRef) -> T
    where
        DomainBase<D, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>: domain_base::GetRandomCorpusValue<T>,
    {
        self.domain
            .p()
            .cast::<DomainBase<D, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>>()
            .get_random_value_bit_gen_ref_4(prng)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn typed_get_value_copyable_any_2(&self, v: Ptr<CopyableAny>) -> T
    where
        T: TypeId,
    {
        self.domain
            .p()
            .cast::<DomainBase<D, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>>()
            .get_value(*v.get_as::<T>())
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn typed_get_value<U: Copy, V: Copy, W: Copy, X: Copy>(&self, ret: Ptr<T>, v: Ptr<CopyableAny>)
    where
        ContainerOfImplBase<D, T, U, V, W, X>: GetValue<T, V>,
        V: TypeId,
    {
        <ContainerOfImplBase<D, T, U, V, W, X> as GetValue<T, V>>::get_value(
            &self.domain.p().cast::<ContainerOfImplBase<D, T, U, V, W, X>>(),
            ret,
            v.get_as::<V>(),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_get_random_corpus_value_2<U: Copy, V: Copy>(&self, ret: Ptr<CopyableAny>, prng: BitGenRef)
    where
        DomainBase<D, T, CopyableAny>: GetRandomCorpusValue_2<U, V>,
    {
        *ret.m() = {
            rt::object!(CopyableAny, t => <DomainBase<D, T, CopyableAny> as GetRandomCorpusValue_2<U, V>>::get_random_corpus_value(&self.domain.p().cast::<DomainBase<D, T, CopyableAny>>(), t, prng));
            CopyableAny::new_2(IN_PLACE_TYPE_COPYABLE_ANY, t)
        };
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_get_random_corpus_value_3<U: Copy, V: Copy>(&self, ret: Ptr<CopyableAny>, prng: BitGenRef)
    where
        DomainBase<D, T, tuple_1_2, vector<tuple_1_2, allocator<tuple_1_2>>, U>: GetRandomCorpusValue_3<tuple_1_2, V>,
    {
        *ret.m() = CopyableAny::new(
            IN_PLACE_TYPE_I32_TUPLE_4,
            <DomainBase<D, T, tuple_1_2, vector<tuple_1_2, allocator<tuple_1_2>>, U> as GetRandomCorpusValue_3<
                tuple_1_2,
                V,
            >>::get_random_corpus_value(
                &self.domain.p().cast::<DomainBase<D, T, tuple_1_2, vector<tuple_1_2, allocator<tuple_1_2>>, U>>(),
                prng,
            ),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_get_random_corpus_value_4<U: Copy>(&self, ret: Ptr<CopyableAny>, prng: BitGenRef)
    where
        DomainBase<
            D,
            T,
            TupleStringBasicStringI8,
            vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>,
            vector<T, allocator<T>>,
        >: GetRandomCorpusValue<TupleStringBasicStringI8, U>,
    {
        *ret.m() = {
            rt::object!(TupleStringBasicStringI8, t => <DomainBase<D, T, TupleStringBasicStringI8, vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>, vector<T, allocator<T>>> as GetRandomCorpusValue<TupleStringBasicStringI8, U>>::get_random_corpus_value(&self.domain.p().cast::<DomainBase<D, T, TupleStringBasicStringI8, vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>, vector<T, allocator<T>>>>(), t, prng));
            CopyableAny::new_string_3(IN_PLACE_TYPE_STRING_TUPLE_5, t)
        };
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_get_random_corpus_value_5<U: Copy>(&self, ret: Ptr<CopyableAny>, prng: BitGenRef)
    where
        DomainBase<D, T, TupleList<list<CopyableAny, allocator<CopyableAny>>>>:
            GetRandomCorpusValue<TupleList<list<CopyableAny, allocator<CopyableAny>>>, U>,
    {
        *ret.m() = {
            rt::object!(TupleList<list<CopyableAny, allocator<CopyableAny>>>, t => <DomainBase<D, T, TupleList<list<CopyableAny, allocator<CopyableAny>>>> as GetRandomCorpusValue<TupleList<list<CopyableAny, allocator<CopyableAny>>>, U>>::get_random_corpus_value(&self.domain.p().cast::<DomainBase<D, T, TupleList<list<CopyableAny, allocator<CopyableAny>>>>>(), t, prng));
            CopyableAny::new_list_tuple(IN_PLACE_TYPE_COPYABLE_ANY_LIST_TUPLE, t)
        };
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_get_random_corpus_value_6(&self, ret: Ptr<CopyableAny>, prng: BitGenRef)
    where
        DomainBase<D, T, variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>:
            GetRandomCorpusValue_4,
    {
        *ret.m() = CopyableAny::new(IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_5, <DomainBase<D, T, variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>> as GetRandomCorpusValue_4>::get_random_corpus_value(&self.domain.p().cast::<DomainBase<D, T, variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>>(), prng));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_serialize_corpus_copyable_any_2<U: Copy>(&self, ret: Ptr<IRObject>, v: Ptr<CopyableAny>)
    where
        IRObject: serialization::New<T>,
        T: TypeId,
    {
        self.domain.p().cast::<DomainBase<D, T, T, U, U>>().serialize_corpus(ret, *v.get_as::<T>());
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_serialize_corpus<U: Copy, V: Copy, W: Copy, X: Copy>(
        &self,
        ret: Ptr<IRObject>,
        v: Ptr<CopyableAny>,
    ) where
        ContainerOfImplBase<D, T, U, V, W, X>: SerializeCorpus<V>,
        V: TypeId,
    {
        <ContainerOfImplBase<D, T, U, V, W, X> as SerializeCorpus<V>>::serialize_corpus(
            &self.domain.p().cast::<ContainerOfImplBase<D, T, U, V, W, X>>(),
            ret,
            v.get_as::<V>(),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_validate_corpus_value<U: Copy, V: Copy, W: Copy, X: Copy>(
        &self,
        ret: Ptr<Status>,
        corpus_value: Ptr<CopyableAny>,
    ) where
        ContainerOfImplBase<D, T, U, V, W, X>: aggregate_of_impl::ValidateCorpusValue<V>,
        V: TypeId,
    {
        <ContainerOfImplBase<D, T, U, V, W, X> as aggregate_of_impl::ValidateCorpusValue<V>>::validate_corpus_value(
            &self.domain.p().cast::<ContainerOfImplBase<D, T, U, V, W, X>>(),
            ret,
            corpus_value.get_as::<V>(),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_count_number_of_fields<U: Copy, V: Copy, W: Copy>(&self, v: Ptr<CopyableAny>) -> usize
    where
        U: TypeId,
    {
        self.domain.p().cast::<DomainBase<D, T, U, V, W>>().count_number_of_fields(v.get_as_mut::<U>())
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_mutate_selected_field<U: Copy, V: Copy, W: Copy>(
        &self,
        v: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize
    where
        U: TypeId,
    {
        self.domain.p().cast::<DomainBase<D, T, U, V, W>>().mutate_selected_field(
            v.get_as_mut::<U>(),
            prng,
            metadata,
            only_shrink,
            selected_field_index,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_print_corpus_value<
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        const N: usize,
        const M: usize,
    >(
        &self,
        val: Ptr<CopyableAny>,
        out: FormatRawSink,
        mode: PrintMode,
    ) where
        Ptr<D>: PrintValue<U, V, W, X, Y, N, M>,
        U: TypeId,
    {
        <Ptr<D> as PrintValue<U, V, W, X, Y, N, M>>::print_value(self.domain.p(), val.get_as::<U>(), out, mode);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_print_corpus_value_copyable_any_2(
        &self,
        val: Ptr<CopyableAny>,
        out: FormatRawSink,
        mode: PrintMode,
    ) where
        Ptr<D>: PrintValueI32<T>,
        T: TypeId,
    {
        let domain = self.domain.p();
        <Ptr<D> as PrintValueI32<T>>::print_value(domain, *val.get_as::<T>(), out, mode);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_print_formatted_aggregate_value(
        &self,
        val: Ptr<CopyableAny>,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        rt::temp!(t, LogMessageFatal);
        construct_with_file(
            t.p().raw(),
            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_type_erasure.h".as_ptr(),
            251,
        );
        rt::zeroed!(Voidify).and(t.live().internal_stream().shl_i8::<71>(Ptr::new(rt::literal(
            b"PrintFormattedAggregateValue() can only be called on AggregatePrinter!\0",
        ))));
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    DomainModel<AggregateOfImpl4<T, N, U, V, W, X, Y>, T>
{
    #[inline]
    pub unsafe fn destroy(&self)
    where
        AggregateOfImpl4<T, N, U, V, W, X, Y>: Destroy_2,
    {
        <AggregateOfImpl4<T, N, U, V, W, X, Y> as Destroy_2>::destroy(&self.domain);
        TypedDomainConcept::<T>::destroy(self);
    }

    #[inline]
    pub unsafe fn untyped_mutate_copyable_any<Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy>(
        &self,
        val: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) where
        Ptr<Y>: BindAggregate<tuple_4<Ptr<Z>, Ptr<T2>, Ptr<T2_2>, Ptr<T2_3>>>,
        SwitchClosure<
            4,
            AggregateOfImplMutateClosure<
                AggregateOfImpl4<T, N, U, V, W, X, Y>,
                tuple_4<Ptr<Z>, Ptr<T2>, Ptr<T2_2>, Ptr<T2_3>>,
            >,
        >: CallWith3Values<
            unsafe fn(
                *mut AggregateOfImplMutateClosure<
                    AggregateOfImpl4<T, N, U, V, W, X, Y>,
                    tuple_4<Ptr<Z>, Ptr<T2>, Ptr<T2_2>, Ptr<T2_3>>,
                >,
            ),
        >,
        Y: TypeId,
    {
        self.domain.mutate::<Z, T2, T2_2, T2_3>(val.get_as_mut::<Y>(), prng, metadata, only_shrink);
    }

    #[inline]
    pub unsafe fn untyped_update_memory_dictionary_copyable_any_2<Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy>(
        &self,
        val: Ptr<CopyableAny>,
        cmp_tables: Ptr<TablesOfRecentCompares>,
    ) where
        Ptr<Y>: BindAggregate<tuple_4<Ptr<Z>, Ptr<T2>, Ptr<T2_2>, Ptr<T2_3>>>,
        UpdateMemoryDictionaryClosure<
            AggregateOfImpl4<T, N, U, V, W, X, Y>,
            tuple_4<Ptr<Z>, Ptr<T2>, Ptr<T2_2>, Ptr<T2_3>>,
        >: CallWith3Values_4,
        Y: TypeId,
    {
        self.domain.update_memory_dictionary::<Z, T2, T2_2, T2_3>(val.get_as::<Y>(), cmp_tables);
    }

    #[inline]
    pub unsafe fn untyped_validate_corpus_value_copyable_any(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>)
    where
        AggregateOfImplValidateCorpusValueClosure<AggregateOfImpl4<T, N, U, V, W, X, Y>, Y>: CallWith3Values_2,
        Y: TypeId,
    {
        self.domain.validate_corpus_value(ret, corpus_value.get_as::<Y>());
    }

    #[inline]
    pub unsafe fn untyped_print_formatted_aggregate_value_copyable_any<
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        const M: usize,
        const K: usize,
    >(
        &self,
        val: Ptr<CopyableAny>,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) where
        AggregateOfImpl4<T, N, U, V, W, X, Y>: GetPrinter_3<U, V, W, X>,
        Ptr<Y>: BindAggregate<tuple_4<Ptr<Z>, Ptr<T2>, Ptr<T2_2>, Ptr<T2_3>>>,
        AggregatePrinterPrintFormattedAggregateValueClosure<
            AggregateOfImpl4<T, N, U, V, W, X, Y>,
            tuple_4<U, V, W, X>,
            tuple_4<Ptr<Z>, Ptr<T2>, Ptr<T2_2>, Ptr<T2_3>>,
        >: CallWithIsAnd3Is<M, K>,
        Y: TypeId,
    {
        let printer = <AggregateOfImpl4<T, N, U, V, W, X, Y> as GetPrinter_3<U, V, W, X>>::get_printer(&self.domain);
        printer.print_formatted_aggregate_value::<_, tuple_4<Ptr<Z>, Ptr<T2>, Ptr<T2_2>, Ptr<T2_3>>, 4, M, K>(
            val.get_as::<Y>(),
            out,
            mode,
            prefix,
            suffix,
            element_formatter,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy, X: Copy> DomainModel<AggregateOfImpl<T, N, U, V, W, X>, T> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        AggregateOfImpl<T, N, U, V, W, X>: container_of_impl::Destroy_3,
    {
        <AggregateOfImpl<T, N, U, V, W, X> as container_of_impl::Destroy_3>::destroy(&self.domain);
        TypedDomainConcept::<T>::destroy(self);
    }

    #[inline]
    pub unsafe fn untyped_mutate_copyable_any<Y: Copy, Z: Copy>(
        &self,
        val: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) where
        Ptr<W>: BindAggregate<tuple_2<Ptr<Y>, Ptr<Z>>>,
        SwitchClosure<2, AggregateOfImplMutateClosure<AggregateOfImpl<T, N, U, V, W, X>, tuple_2<Ptr<Y>, Ptr<Z>>>>:
            CallWithUsize<
                unsafe fn(
                    *mut AggregateOfImplMutateClosure<AggregateOfImpl<T, N, U, V, W, X>, tuple_2<Ptr<Y>, Ptr<Z>>>,
                ),
            >,
        W: TypeId,
    {
        self.domain.mutate::<Y, Z>(val.get_as_mut::<W>(), prng, metadata, only_shrink);
    }

    #[inline]
    pub unsafe fn untyped_update_memory_dictionary_copyable_any_2(
        &self,
        val: Ptr<CopyableAny>,
        cmp_tables: Ptr<TablesOfRecentCompares>,
    ) where
        AggregateOfImpl<T, N, U, V, W, X>: UpdateMemoryDictionary<W>,
        W: TypeId,
    {
        <AggregateOfImpl<T, N, U, V, W, X> as UpdateMemoryDictionary<W>>::update_memory_dictionary(
            &self.domain,
            val.get_as::<W>(),
            cmp_tables,
        );
    }

    #[inline]
    pub unsafe fn untyped_update_memory_dictionary_copyable_any_3<Y: Copy, Z: Copy>(
        &self,
        val: Ptr<CopyableAny>,
        cmp_tables: Ptr<TablesOfRecentCompares>,
    ) where
        Ptr<W>: BindAggregate<tuple_2<Ptr<Y>, Ptr<Z>>>,
        W: TypeId,
    {
        self.domain.update_memory_dictionary::<Y, Z>(val.get_as::<W>(), cmp_tables);
    }

    #[inline]
    pub unsafe fn typed_get_value_copyable_any_3(&self, v: Ptr<CopyableAny>) -> T
    where
        AggregateOfImplGetValueClosure<AggregateOfImpl<T, N, U, V, W, X>, W>: CallWithUsize_2<T>,
        W: TypeId,
    {
        self.domain.get_value_2(v.get_as::<W>())
    }

    #[inline]
    pub unsafe fn typed_get_value_copyable_any(&self, ret: Ptr<T>, v: Ptr<CopyableAny>)
    where
        AggregateOfImpl<T, N, U, V, W, X>: GetValueString<T, W>,
        W: TypeId,
    {
        <AggregateOfImpl<T, N, U, V, W, X> as GetValueString<T, W>>::get_value(&self.domain, ret, v.get_as::<W>());
    }

    #[inline]
    pub unsafe fn untyped_serialize_corpus_copyable_any(&self, ret: Ptr<IRObject>, v: Ptr<CopyableAny>)
    where
        Ptr<IRObject>: SerializeWithDomainTuple<X, W>,
        W: TypeId,
    {
        self.domain.serialize_corpus(ret, v.get_as::<W>());
    }

    #[inline]
    pub unsafe fn untyped_validate_corpus_value_copyable_any(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>)
    where
        AggregateOfImpl<T, N, U, V, W, X>: ValidateCorpusValueCopyableAny<W>,
        W: TypeId,
    {
        <AggregateOfImpl<T, N, U, V, W, X> as ValidateCorpusValueCopyableAny<W>>::validate_corpus_value(
            &self.domain,
            ret,
            corpus_value.get_as::<W>(),
        );
    }

    #[inline]
    pub unsafe fn untyped_print_formatted_aggregate_value_copyable_any(
        &self,
        val: Ptr<CopyableAny>,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) where
        AggregateOfImpl<T, N, U, V, W, X>: GetPrinter<X>,
        AggregatePrinter<AggregateOfImpl<T, N, U, V, W, X>, X>: PrintFormattedAggregateValue<W>,
        W: TypeId,
    {
        let printer = <AggregateOfImpl<T, N, U, V, W, X> as GetPrinter<X>>::get_printer(&self.domain);
        <AggregatePrinter<AggregateOfImpl<T, N, U, V, W, X>, X> as PrintFormattedAggregateValue<W>>::print_formatted_aggregate_value(&printer, val.get_as::<W>(), out, mode, prefix, suffix, element_formatter);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    DomainModel<AggregateOfImpl3<T, N, U, V, W, X, Y, Z>, T>
{
    #[inline]
    pub unsafe fn destroy(&self)
    where
        AggregateOfImpl3<T, N, U, V, W, X, Y, Z>: Destroy_3,
    {
        <AggregateOfImpl3<T, N, U, V, W, X, Y, Z> as Destroy_3>::destroy(&self.domain);
        TypedDomainConcept::<T>::destroy(self);
    }

    #[inline]
    pub unsafe fn untyped_mutate_copyable_any(
        &self,
        val: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) where
        SwitchClosure<
            3,
            AggregateOfImplMutateClosure<AggregateOfImpl3<T, N, U, V, W, X, Y, Z>, tuple<Ptr<X>, Ptr<Y>, Ptr<Z>>>,
        >: CallWith2Values<
            unsafe fn(
                *mut AggregateOfImplMutateClosure<
                    AggregateOfImpl3<T, N, U, V, W, X, Y, Z>,
                    tuple<Ptr<X>, Ptr<Y>, Ptr<Z>>,
                >,
            ),
        >,
        tuple<X, Y, Z>: TypeId,
    {
        self.domain.mutate(val.get_as_mut::<tuple<X, Y, Z>>(), prng, metadata, only_shrink);
    }

    #[inline]
    pub unsafe fn untyped_update_memory_dictionary_copyable_any_2(
        &self,
        val: Ptr<CopyableAny>,
        cmp_tables: Ptr<TablesOfRecentCompares>,
    ) where
        UpdateMemoryDictionaryClosure<AggregateOfImpl3<T, N, U, V, W, X, Y, Z>, tuple<Ptr<X>, Ptr<Y>, Ptr<Z>>>:
            CallWith2Values_7,
        tuple<X, Y, Z>: TypeId,
    {
        self.domain.update_memory_dictionary(val.get_as::<tuple<X, Y, Z>>(), cmp_tables);
    }

    #[inline]
    pub unsafe fn typed_get_value_copyable_any_3(&self, v: Ptr<CopyableAny>) -> T
    where
        AggregateOfImplGetValueClosure<AggregateOfImpl3<T, N, U, V, W, X, Y, Z>, tuple<X, Y, Z>>: CallWith2Values_6<T>,
        tuple<X, Y, Z>: TypeId,
    {
        self.domain.get_value(v.get_as::<tuple<X, Y, Z>>())
    }

    #[inline]
    pub unsafe fn typed_get_value_copyable_any(&self, ret: Ptr<T>, v: Ptr<CopyableAny>)
    where
        AggregateOfImpl3<T, N, U, V, W, X, Y, Z>: GetValueAstNode<T, X, Y, Z>,
        tuple<X, Y, Z>: TypeId,
    {
        <AggregateOfImpl3<T, N, U, V, W, X, Y, Z> as GetValueAstNode<T, X, Y, Z>>::get_value(
            &self.domain,
            ret,
            v.get_as::<tuple<X, Y, Z>>(),
        );
    }

    #[inline]
    pub unsafe fn untyped_serialize_corpus_copyable_any(&self, ret: Ptr<IRObject>, v: Ptr<CopyableAny>)
    where
        SerializeWithDomainTupleClosure<tuple<U, V, W>, tuple<X, Y, Z>>: CallWith2Values_3,
        tuple<X, Y, Z>: TypeId,
    {
        self.domain.serialize_corpus(ret, v.get_as::<tuple<X, Y, Z>>());
    }

    #[inline]
    pub unsafe fn untyped_validate_corpus_value_copyable_any(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>)
    where
        tuple<X, Y, Z>: TypeId,
        AggregateOfImplValidateCorpusValueClosure<AggregateOfImpl3<T, N, U, V, W, X, Y, Z>, tuple<X, Y, Z>>:
            CallWith2Values_2,
    {
        self.domain.validate_corpus_value(ret, corpus_value.get_as::<tuple<X, Y, Z>>());
    }

    #[inline]
    pub unsafe fn untyped_print_formatted_aggregate_value_copyable_any(
        &self,
        val: Ptr<CopyableAny>,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) where
        AggregateOfImpl3<T, N, U, V, W, X, Y, Z>: GetPrinter_4<U, V, W>,
        AggregatePrinterPrintFormattedAggregateValueClosure<
            AggregateOfImpl3<T, N, U, V, W, X, Y, Z>,
            tuple<U, V, W>,
            tuple<Ptr<X>, Ptr<Y>, Ptr<Z>>,
        >: CallWithIsAnd2Is,
        tuple<X, Y, Z>: TypeId,
    {
        let printer = <AggregateOfImpl3<T, N, U, V, W, X, Y, Z> as GetPrinter_4<U, V, W>>::get_printer(&self.domain);
        printer.print_formatted_aggregate_value::<_, _, 3, 0, 0>(
            val.get_as::<tuple<X, Y, Z>>(),
            out,
            mode,
            prefix,
            suffix,
            element_formatter,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy> DomainModel<AggregateOfImpl1<T, N, U, V, W>, T> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        AggregateOfImpl1<T, N, U, V, W>: Destroy,
    {
        <AggregateOfImpl1<T, N, U, V, W> as Destroy>::destroy(&self.domain);
        TypedDomainConcept::<T>::destroy(self);
    }

    #[inline]
    pub unsafe fn untyped_mutate_copyable_any<X: Copy>(
        &self,
        val: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) where
        Ptr<V>: BindAggregate<tuple_1<Ptr<X>>>,
        SwitchClosure<1, AggregateOfImplMutateClosure<AggregateOfImpl1<T, N, U, V, W>, tuple_1<Ptr<X>>>>:
            Call<T, N, U, V, W, X>,
        V: TypeId,
    {
        self.domain.mutate::<X>(val.get_as_mut::<V>(), prng, metadata, only_shrink);
    }

    #[inline]
    pub unsafe fn untyped_update_memory_dictionary_copyable_any_2<X: Copy>(
        &self,
        val: Ptr<CopyableAny>,
        cmp_tables: Ptr<TablesOfRecentCompares>,
    ) where
        Ptr<V>: BindAggregate<tuple_1<Ptr<X>>>,
        V: TypeId,
    {
        self.domain.update_memory_dictionary::<X>(val.get_as::<V>(), cmp_tables);
    }

    #[inline]
    pub unsafe fn typed_get_value_copyable_any(&self, ret: Ptr<T>, v: Ptr<CopyableAny>)
    where
        AggregateOfImpl1<T, N, U, V, W>: GetValueCopyableAny<T, V>,
        V: TypeId,
    {
        <AggregateOfImpl1<T, N, U, V, W> as GetValueCopyableAny<T, V>>::get_value(&self.domain, ret, v.get_as::<V>());
    }

    #[inline]
    pub unsafe fn untyped_serialize_corpus_copyable_any(&self, ret: Ptr<IRObject>, v: Ptr<CopyableAny>)
    where
        Ptr<IRObject>: SerializeWithDomainTupleModuleGraphSpec<W, V>,
        V: TypeId,
    {
        self.domain.serialize_corpus(ret, v.get_as::<V>());
    }

    #[inline]
    pub unsafe fn untyped_validate_corpus_value_copyable_any(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>)
    where
        AggregateOfImpl1<T, N, U, V, W>: domain_base::ValidateCorpusValue<V>,
        V: TypeId,
    {
        <AggregateOfImpl1<T, N, U, V, W> as domain_base::ValidateCorpusValue<V>>::validate_corpus_value(
            &self.domain,
            ret,
            corpus_value.get_as::<V>(),
        );
    }

    #[inline]
    pub unsafe fn untyped_print_formatted_aggregate_value_copyable_any(
        &self,
        val: Ptr<CopyableAny>,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) where
        AggregateOfImpl1<T, N, U, V, W>: GetPrinter_2<W>,
        AggregatePrinter<AggregateOfImpl1<T, N, U, V, W>, W>: PrintFormattedAggregateValueI32<V>,
        V: TypeId,
    {
        let printer = <AggregateOfImpl1<T, N, U, V, W> as GetPrinter_2<W>>::get_printer(&self.domain);
        <AggregatePrinter<AggregateOfImpl1<T, N, U, V, W>, W> as PrintFormattedAggregateValueI32<V>>::print_formatted_aggregate_value(&printer, val.get_as::<V>(), out, mode, prefix, suffix, element_formatter);
    }
}

#[cfg(feature = "unittests")]
pub type DomainModelWasmOpcodeTuple = DomainModel<AggregateOfImplFloat32, tuple<WasmOpcode, Float32, Float32>>;

#[cfg(feature = "unittests")]
impl<T: Copy> DomainModel<ArbitraryImpl<T>, T> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    {
        self.domain.destroy();
        TypedDomainConcept::<T>::destroy(self);
    }

    #[inline]
    pub unsafe fn untyped_mutate_copyable_any(
        &self,
        val: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) where
        ArbitraryImpl<T>: MutateI8<T>,
        T: TypeId,
    {
        <ArbitraryImpl<T> as MutateI8<T>>::mutate(&self.domain, val.get_as_mut::<T>(), prng, metadata, only_shrink);
    }

    #[inline]
    pub unsafe fn untyped_update_memory_dictionary_copyable_any_2(
        &self,
        val: Ptr<CopyableAny>,
        cmp_tables: Ptr<TablesOfRecentCompares>,
    ) where
        ArbitraryImpl<T>: UpdateMemoryDictionaryI8<T>,
        T: TypeId,
    {
        <ArbitraryImpl<T> as UpdateMemoryDictionaryI8<T>>::update_memory_dictionary(
            &self.domain,
            val.get_as::<T>(),
            cmp_tables,
        );
    }

    #[inline]
    pub unsafe fn untyped_validate_corpus_value_copyable_any(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>)
    where
        T: TypeId,
    {
        self.domain.validate_corpus_value(ret, corpus_value.get_as::<T>());
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> DomainModel<AssociativeContainerOfImpl<T, U, V>, T> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        ContainerOfImplBase<AssociativeContainerOfImpl<T, U, V>, T, U, list<V, allocator<V>>>:
            container_of_impl::Destroy_2,
    {
        self.domain.destroy();
        TypedDomainConcept::<T>::destroy(self);
    }
}

#[cfg(feature = "unittests")]
pub type DomainModelI32Set =
    DomainModel<AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>, SetI32AllocatorI32>;

#[cfg(feature = "unittests")]
impl<T: Copy> DomainModel<ElementOfImpl<T>, T> {
    #[inline]
    pub unsafe fn destroy_2(&self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
        Ptr<T>: DestroyAt<()>,
    {
        self.domain.destroy_2();
        TypedDomainConcept::<T>::destroy(self);
    }

    #[inline]
    pub unsafe fn typed_get_value_copyable_any_3(&self, ret: Ptr<T>, v: Ptr<CopyableAny>)
    where
        ElementOfImpl<T>: GetValueElementOfImplCorpusType_2<T>,
    {
        <ElementOfImpl<T> as GetValueElementOfImplCorpusType_2<T>>::get_value(
            &self.domain,
            ret,
            *v.get_as::<ElementOfImplCorpusType>(),
        );
    }

    #[inline]
    pub unsafe fn typed_from_value_2(&self, ret: Ptr<OptionalCopyableAny>, v: Ptr<T>) {
        let c = self.domain.from_value_2(v);
        if c.to_bool() {
            *ret.m() = {
                OptionalCopyableAny::from_value(Ptr::to(
                    &mut rt::scoped(CopyableAny::new(IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE, *c.deref_move())).0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> DomainModel<ElementOfImpl<T, U>, T> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        ElementOfImpl<T, U>: Destroy_4,
    {
        <ElementOfImpl<T, U> as Destroy_4>::destroy(&self.domain);
        TypedDomainConcept::<T>::destroy(self);
    }

    #[inline]
    pub unsafe fn untyped_init(&self, ret: Ptr<CopyableAny>, prng: BitGenRef)
    where
        ElementOfImpl<T, U>: Init,
    {
        *ret.m() = CopyableAny::new(
            IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE,
            <ElementOfImpl<T, U> as Init>::init(&self.domain, prng),
        );
    }

    #[inline]
    pub unsafe fn untyped_init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<CopyableAny>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<UntypedDomainConcept>>,
    ) where
        InitTraversalContext<ElementOfImpl<T, U>>: rt::Destroy,
        ElementOfImpl<T, U>: Init,
    {
        let mut value_or = rt::room!(StatusOr<usize>);
        {
            rt::object!(
                InitTraversalContext<ElementOfImpl<T, U>>,
                t = InitTraversalContext::<ElementOfImpl<T, U>>::passthrough::<UntypedDomainConcept>(ctx)
            );
            self.domain.init_with_traversal_ctx(value_or.p(), prng, t);
        }
        let _value_or = rt::guard(value_or.p());
        if !value_or.ok() {
            {
                rt::object!(Status, t = value_or.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        let res = *value_or.p().cast::<OperatorBase<usize>>().value();
        ret.construct_from_value(Ptr::to(
            &mut rt::scoped(CopyableAny::new(IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE, res)).0,
        ));
    }

    #[inline]
    pub unsafe fn untyped_mutate_copyable_any(
        &self,
        val: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) where
        ElementOfImpl<T, U>: MutateElementOfImplCorpusType,
    {
        <ElementOfImpl<T, U> as MutateElementOfImplCorpusType>::mutate(
            &self.domain,
            val.get_as_mut::<ElementOfImplCorpusType>(),
            prng,
            metadata,
            only_shrink,
        );
    }

    #[inline]
    pub unsafe fn typed_get_value_copyable_any(&self, v: Ptr<CopyableAny>) -> T
    where
        ElementOfImpl<T, U>: GetValueElementOfImplCorpusType<T>,
    {
        <ElementOfImpl<T, U> as GetValueElementOfImplCorpusType<T>>::get_value(
            &self.domain,
            *v.get_as::<ElementOfImplCorpusType>(),
        )
    }

    #[inline]
    pub unsafe fn typed_from_value(&self, ret: Ptr<OptionalCopyableAny>, v: Ptr<T>)
    where
        ElementOfImpl<T, U>: FromValue<T>,
    {
        let c = <ElementOfImpl<T, U> as FromValue<T>>::from_value(&self.domain, *v);
        if c.to_bool() {
            *ret.m() = {
                OptionalCopyableAny::from_value(Ptr::to(
                    &mut rt::scoped(CopyableAny::new(IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE, *c.deref_move())).0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
        }
    }

    #[inline]
    pub unsafe fn untyped_get_random_corpus_value(&self, ret: Ptr<CopyableAny>, prng: BitGenRef)
    where
        ElementOfImpl<T, U>: Init + MutateElementOfImplCorpusType,
    {
        *ret.m() =
            CopyableAny::new(IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE, self.domain.get_random_corpus_value(prng));
    }

    #[inline]
    pub unsafe fn untyped_parse_corpus(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) {
        let res = self.domain.parse_corpus(obj);
        if res.to_bool() {
            *ret.m() = {
                OptionalCopyableAny::from_value(Ptr::to(
                    &mut rt::scoped(CopyableAny::new(IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE, *res.deref_move())).0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
        }
    }

    #[inline]
    pub unsafe fn untyped_serialize_corpus_copyable_any(&self, ret: Ptr<IRObject>, v: Ptr<CopyableAny>) {
        self.domain.serialize_corpus(ret, *v.get_as::<ElementOfImplCorpusType>());
    }

    #[inline]
    pub unsafe fn untyped_validate_corpus_value_copyable_any(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>)
    where
        ElementOfImpl<T, U>: ValidateCorpusValueElementOfImplCorpusType,
    {
        <ElementOfImpl<T, U> as ValidateCorpusValueElementOfImplCorpusType>::validate_corpus_value(
            &self.domain,
            ret,
            *corpus_value.get_as::<ElementOfImplCorpusType>(),
        );
    }

    #[inline]
    pub unsafe fn untyped_print_corpus_value_copyable_any(
        &self,
        val: Ptr<CopyableAny>,
        out: FormatRawSink,
        mode: PrintMode,
    ) where
        Ptr<ElementOfImpl<T, U>>: PrintValueI32<ElementOfImplCorpusType>,
    {
        let domain = self.domain.p();
        <Ptr<ElementOfImpl<T, U>> as PrintValueI32<ElementOfImplCorpusType>>::print_value(
            domain,
            *val.get_as::<ElementOfImplCorpusType>(),
            out,
            mode,
        );
    }
}

#[cfg(feature = "unittests")]
pub type DomainModelU8ElementOfImpl = DomainModel<ElementOfImpl<vector<u8, allocator<u8>>>, vector<u8, allocator<u8>>>;

#[cfg(feature = "unittests")]
pub type DomainModelU16ElementOfImpl =
    DomainModel<ElementOfImpl<vector<u16, allocator<u16>>>, vector<u16, allocator<u16>>>;

#[cfg(feature = "unittests")]
pub type DomainModelFuzzBinopOpFilterImpl =
    DomainModel<FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>, vector<FuzzBinopOp, allocator<FuzzBinopOp>>>;

#[cfg(feature = "unittests")]
impl<T: Copy> DomainModel<FilterImpl<T>, T> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        Domain<T>: container_of_impl::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *const T) -> bool>: functional::Destroy_2,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    {
        self.domain.destroy();
        TypedDomainConcept::<T>::destroy(self);
    }

    #[inline]
    pub unsafe fn untyped_init<U: Copy, V: Copy>(&self, ret: Ptr<CopyableAny>, prng: BitGenRef)
    where
        vector<T, allocator<T>>: rt::Destroy,
        FilterImpl<T>: domain_base::ValidateCorpusValueCopyableAny + HasProbabilityToReturnSeed_9 + RunFilter,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
    {
        *ret.m() = {
            rt::object!(CopyableAny, t = self.domain.init::<U, V>(prng));
            CopyableAny::new_2(IN_PLACE_TYPE_COPYABLE_ANY, t)
        };
    }

    #[inline]
    pub unsafe fn untyped_init_with_traversal_ctx<U: Copy, V: Copy>(
        &self,
        ret: Ptr<StatusOr<CopyableAny>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<UntypedDomainConcept>>,
    ) where
        vector<T, allocator<T>>: rt::Destroy,
        InitTraversalContext<Domain<T>>: rt::Destroy,
        InitTraversalContext<FilterImpl<T>>: rt::Destroy,
        FilterImpl<T>: domain_base::ValidateCorpusValueCopyableAny + HasProbabilityToReturnSeed_9 + RunFilter,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
    {
        let mut value_or = rt::room!(StatusOr<CopyableAny>);
        {
            rt::object!(
                InitTraversalContext<FilterImpl<T>>,
                t = InitTraversalContext::<FilterImpl<T>>::passthrough::<UntypedDomainConcept>(ctx)
            );
            self.domain.init_with_traversal_ctx::<U, V>(value_or.p(), prng, t);
        }
        let _value_or = rt::guard(value_or.p());
        if !value_or.ok() {
            {
                rt::object!(Status, t = value_or.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::scoped!(CopyableAny, res = CopyableAny::new_move(value_or.p().cast::<OperatorBase<CopyableAny>>().value()));
        ret.construct_from_value(Ptr::to(&mut rt::scoped(CopyableAny::new_2(IN_PLACE_TYPE_COPYABLE_ANY, res.p())).0));
    }

    #[inline]
    pub unsafe fn untyped_mutate_copyable_any(
        &self,
        val: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) where
        FilterImpl<T>: RunFilter,
    {
        self.domain.mutate(val.get_as_mut::<CopyableAny>(), prng, metadata, only_shrink);
    }

    #[inline]
    pub unsafe fn typed_from_value<U: Copy, V: Copy>(&self, ret: Ptr<OptionalCopyableAny>, v: Ptr<T>) {
        rt::object!(OptionalCopyableAny, mut c = self.domain.from_value::<U, V>(v));
        if c.to_bool() {
            *ret.m() = {
                OptionalCopyableAny::from_value(Ptr::to(
                    &mut rt::scoped(CopyableAny::new_2(IN_PLACE_TYPE_COPYABLE_ANY, c.deref_move())).0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
        }
    }

    #[inline]
    pub unsafe fn untyped_parse_corpus(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) {
        rt::object!(OptionalCopyableAny, mut res = self.domain.parse_corpus(obj));
        if res.to_bool() {
            *ret.m() = {
                OptionalCopyableAny::from_value(Ptr::to(
                    &mut rt::scoped(CopyableAny::new_2(IN_PLACE_TYPE_COPYABLE_ANY, res.deref_move())).0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
        }
    }

    #[inline]
    pub unsafe fn untyped_serialize_corpus_copyable_any(&self, ret: Ptr<IRObject>, v: Ptr<CopyableAny>) {
        self.domain.serialize_corpus(ret, v.get_as::<CopyableAny>());
    }

    #[inline]
    pub unsafe fn untyped_validate_corpus_value_copyable_any(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>)
    where
        FilterImpl<T>: domain_base::ValidateCorpusValueCopyableAny,
    {
        <FilterImpl<T> as domain_base::ValidateCorpusValueCopyableAny>::validate_corpus_value(
            &self.domain,
            ret,
            corpus_value.get_as::<CopyableAny>(),
        );
    }

    #[inline]
    pub unsafe fn untyped_print_formatted_aggregate_value_copyable_any(
        &self,
        val: Ptr<CopyableAny>,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ) {
        let printer = self.domain.get_printer();
        printer.print_formatted_aggregate_value(
            val.get_as::<CopyableAny>(),
            out,
            mode,
            prefix,
            suffix,
            element_formatter,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> DomainModel<InRangeImpl<T>, T> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    {
        self.domain.destroy();
        TypedDomainConcept::<T>::destroy(self);
    }

    #[inline]
    pub unsafe fn untyped_mutate_copyable_any(
        &self,
        val: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) where
        InRangeImpl<T>: MutateI8_2<T>,
        T: TypeId,
    {
        <InRangeImpl<T> as MutateI8_2<T>>::mutate(&self.domain, val.get_as_mut::<T>(), prng, metadata, only_shrink);
    }

    #[inline]
    pub unsafe fn untyped_update_memory_dictionary_copyable_any_2<U: Copy, const N: usize, const M: i32>(
        &self,
        val: Ptr<CopyableAny>,
        cmp_tables: Ptr<TablesOfRecentCompares>,
    ) where
        vector<T, allocator<T>>: rt::Destroy,
        __split_buffer<T>: rt::Destroy,
        TablesOfRecentCompares: Get<U, N, M>,
        TableOfRecentCompares<U, N>: GetMatchingIntegerDictionaryEntries<T>,
        Ptr<T>: ConstructAtChunkSourceChunk<T, Ptr<T>, 0, 0, false>,
        T: TypeId,
    {
        self.domain.update_memory_dictionary::<U, N, M>(val.get_as::<T>(), cmp_tables);
    }

    #[inline]
    pub unsafe fn untyped_validate_corpus_value_copyable_any(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>)
    where
        InRangeImpl<T>: ValidateCorpusValueI8<T>,
        T: TypeId,
    {
        <InRangeImpl<T> as ValidateCorpusValueI8<T>>::validate_corpus_value(
            &self.domain,
            ret,
            corpus_value.get_as::<T>(),
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> DomainModel<MapImpl<T, U, V, W, X, Y>, V> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        MapImpl<T, U, V, W, X, Y>: container_of_impl::Destroy_4,
    {
        <MapImpl<T, U, V, W, X, Y> as container_of_impl::Destroy_4>::destroy(&self.domain);
        TypedDomainConcept::<V>::destroy(self);
    }

    #[inline]
    pub unsafe fn untyped_mutate_copyable_any(
        &self,
        val: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) where
        MapImpl<T, U, V, W, X, Y>: container_of_impl::Mutate<W>,
        W: TypeId,
    {
        <MapImpl<T, U, V, W, X, Y> as container_of_impl::Mutate<W>>::mutate(
            &self.domain,
            val.get_as_mut::<W>(),
            prng,
            metadata,
            only_shrink,
        );
    }

    #[inline]
    pub unsafe fn typed_get_value_copyable_any(&self, v: Ptr<CopyableAny>) -> V
    where
        MapImplGetValueClosure<MapImpl<T, U, V, W, X, Y>, W>: Call_4<V>,
        W: TypeId,
    {
        self.domain.get_value(v.get_as::<W>())
    }

    #[inline]
    pub unsafe fn untyped_serialize_corpus_copyable_any(&self, ret: Ptr<IRObject>, v: Ptr<CopyableAny>)
    where
        Ptr<IRObject>: map_impl::SerializeWithDomainTuple<X, W>,
        W: TypeId,
    {
        self.domain.serialize_corpus(ret, v.get_as::<W>());
    }

    #[inline]
    pub unsafe fn untyped_validate_corpus_value_copyable_any(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>)
    where
        MapImpl<T, U, V, W, X, Y>: container_of_impl::ValidateCorpusValue<W>,
        W: TypeId,
    {
        <MapImpl<T, U, V, W, X, Y> as container_of_impl::ValidateCorpusValue<W>>::validate_corpus_value(
            &self.domain,
            ret,
            corpus_value.get_as::<W>(),
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    DomainModel<MapImplConstructorOfClosure<T, U, V, W, X, Y, Z>, W>
{
    #[inline]
    pub unsafe fn destroy(&self)
    where
        MapImplConstructorOfClosure<T, U, V, W, X, Y, Z>: Destroy_5,
    {
        <MapImplConstructorOfClosure<T, U, V, W, X, Y, Z> as Destroy_5>::destroy(&self.domain);
        TypedDomainConcept::<W>::destroy(self);
    }

    #[inline]
    pub unsafe fn untyped_mutate_copyable_any(
        &self,
        val: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) where
        tuple<X, Y, Z>: TypeId,
        MapImplMutateClosure<MapImplConstructorOfClosure<T, U, V, W, X, Y, Z>, tuple<X, Y, Z>>: CallWith2Values_5,
    {
        self.domain.mutate(val.get_as_mut::<tuple<X, Y, Z>>(), prng, metadata, only_shrink);
    }

    #[inline]
    pub unsafe fn typed_get_value_copyable_any(&self, v: Ptr<CopyableAny>) -> W
    where
        MapImplGetValueClosure<MapImplConstructorOfClosure<T, U, V, W, X, Y, Z>, tuple<X, Y, Z>>: CallWith2Values_8<W>,
        tuple<X, Y, Z>: TypeId,
    {
        self.domain.get_value(v.get_as::<tuple<X, Y, Z>>())
    }

    #[inline]
    pub unsafe fn untyped_serialize_corpus_copyable_any(&self, ret: Ptr<IRObject>, v: Ptr<CopyableAny>)
    where
        tuple<X, Y, Z>: TypeId,
        SerializeWithDomainTupleClosure<tuple<T, U, V>, tuple<X, Y, Z>>: CallWith2Values_3,
    {
        self.domain.serialize_corpus(ret, v.get_as::<tuple<X, Y, Z>>());
    }

    #[inline]
    pub unsafe fn untyped_validate_corpus_value_copyable_any(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>)
    where
        tuple<X, Y, Z>: TypeId,
        MapImplValidateCorpusValueClosure<MapImplConstructorOfClosure<T, U, V, W, X, Y, Z>, tuple<X, Y, Z>>:
            CallWith2Values_9,
    {
        self.domain.validate_corpus_value(ret, corpus_value.get_as::<tuple<X, Y, Z>>());
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy>
    DomainModel<OneOfImpl<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>, X>
{
    #[inline]
    pub unsafe fn destroy(&self)
    where
        TupleImplUsize_2<T, U, V, W>: crate::lib::tuple::Destroy_3,
        __policy_func<unsafe fn(*mut vector<X, allocator<X>>, *const __policy_storage)>: functional::Destroy,
        VisitationBase: VisitAlt<
                __traits<Y, Z, T2, T2_2>,
                T2_3,
                DestroyClosure<__traits<Y, Z, T2, T2_2>>,
                Ptr<__dtor<__traits<Y, Z, T2, T2_2>, T2_3>>,
            >,
        __base<T2_3>: variant::Destroy,
    {
        self.domain.destroy();
        TypedDomainConcept::<X>::destroy(self);
    }

    #[inline]
    pub unsafe fn untyped_mutate_copyable_any(
        &self,
        val: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) where
        SwitchClosure<
            4,
            OneOfImplMutateClosure<
                OneOfImpl<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>,
                variant::variant<__traits<Y, Z, T2, T2_2>, __copy_constructor<__traits<Y, Z, T2, T2_2>, T2_3>>,
            >,
        >: CallWith3Values<
            unsafe fn(
                *mut OneOfImplMutateClosure<
                    OneOfImpl<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>,
                    variant::variant<__traits<Y, Z, T2, T2_2>, __copy_constructor<__traits<Y, Z, T2, T2_2>, T2_3>>,
                >,
            ),
        >,
        SwitchClosure<
            4,
            OneOfImplMutateClosure_2<
                OneOfImpl<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>,
                variant::variant<__traits<Y, Z, T2, T2_2>, __copy_constructor<__traits<Y, Z, T2, T2_2>, T2_3>>,
            >,
        >: CallWith3Values<
            unsafe fn(
                *mut OneOfImplMutateClosure_2<
                    OneOfImpl<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>,
                    variant::variant<__traits<Y, Z, T2, T2_2>, __copy_constructor<__traits<Y, Z, T2, T2_2>, T2_3>>,
                >,
            ),
        >,
        variant::variant<__traits<Y, Z, T2, T2_2>, __copy_constructor<__traits<Y, Z, T2, T2_2>, T2_3>>: TypeId,
    {
        self.domain.mutate(val.get_as_mut::<variant::variant<__traits<Y, Z, T2, T2_2>, __copy_constructor<__traits<Y, Z, T2, T2_2>, T2_3>>>(), prng, metadata, only_shrink);
    }

    #[inline]
    pub unsafe fn typed_get_value_copyable_any(&self, ret: Ptr<X>, v: Ptr<CopyableAny>)
    where
        SwitchClosure<
            4,
            OneOfImplGetValueClosure<
                OneOfImpl<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>,
                variant::variant<__traits<Y, Z, T2, T2_2>, __copy_constructor<__traits<Y, Z, T2, T2_2>, T2_3>>,
            >,
        >: CallWith3Values<
            unsafe fn(
                *mut X,
                *mut OneOfImplGetValueClosure<
                    OneOfImpl<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>,
                    variant::variant<__traits<Y, Z, T2, T2_2>, __copy_constructor<__traits<Y, Z, T2, T2_2>, T2_3>>,
                >,
            ),
        >,
        variant::variant<__traits<Y, Z, T2, T2_2>, __copy_constructor<__traits<Y, Z, T2, T2_2>, T2_3>>: TypeId,
    {
        self.domain.get_value(
            ret,
            v.get_as::<variant::variant<__traits<Y, Z, T2, T2_2>, __copy_constructor<__traits<Y, Z, T2, T2_2>, T2_3>>>(
            ),
        );
    }

    #[inline]
    pub unsafe fn untyped_serialize_corpus_copyable_any(&self, ret: Ptr<IRObject>, v: Ptr<CopyableAny>)
    where
        SwitchClosure<
            4,
            SerializeWithDomainVariantClosure<
                tuple_4<T, U, V, W>,
                variant::variant<__traits<Y, Z, T2, T2_2>, __copy_constructor<__traits<Y, Z, T2, T2_2>, T2_3>>,
            >,
        >: CallWith3Values<
            unsafe fn(
                *mut SerializeWithDomainVariantClosure<
                    tuple_4<T, U, V, W>,
                    variant::variant<__traits<Y, Z, T2, T2_2>, __copy_constructor<__traits<Y, Z, T2, T2_2>, T2_3>>,
                >,
            ),
        >,
        variant::variant<__traits<Y, Z, T2, T2_2>, __copy_constructor<__traits<Y, Z, T2, T2_2>, T2_3>>: TypeId,
    {
        self.domain.serialize_corpus(
            ret,
            v.get_as::<variant::variant<__traits<Y, Z, T2, T2_2>, __copy_constructor<__traits<Y, Z, T2, T2_2>, T2_3>>>(
            ),
        );
    }

    #[inline]
    pub unsafe fn untyped_validate_corpus_value_copyable_any(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>)
    where
        SwitchClosure<
            4,
            OneOfImplValidateCorpusValueClosure<
                OneOfImpl<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>,
                variant::variant<__traits<Y, Z, T2, T2_2>, __copy_constructor<__traits<Y, Z, T2, T2_2>, T2_3>>,
            >,
        >: CallWith3Values<
            unsafe fn(
                *mut Status,
                *mut OneOfImplValidateCorpusValueClosure<
                    OneOfImpl<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>,
                    variant::variant<__traits<Y, Z, T2, T2_2>, __copy_constructor<__traits<Y, Z, T2, T2_2>, T2_3>>,
                >,
            ),
        >,
        variant::variant<__traits<Y, Z, T2, T2_2>, __copy_constructor<__traits<Y, Z, T2, T2_2>, T2_3>>: TypeId,
    {
        self.domain.validate_corpus_value(ret, corpus_value.get_as::<variant::variant<__traits<Y, Z, T2, T2_2>, __copy_constructor<__traits<Y, Z, T2, T2_2>, T2_3>>>());
    }
}

#[cfg(feature = "unittests")]
pub type DomainModelValueDomain =
    DomainModel<OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>, Value>;

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    DomainModel<OneOfImplMapImpl<T, U, V, W, X, Y, Z, T2>, W>
{
    #[inline]
    pub unsafe fn destroy(&self)
    where
        OneOfImplMapImpl<T, U, V, W, X, Y, Z, T2>: Destroy_6,
    {
        <OneOfImplMapImpl<T, U, V, W, X, Y, Z, T2> as Destroy_6>::destroy(&self.domain);
        TypedDomainConcept::<W>::destroy(self);
    }

    #[inline]
    pub unsafe fn untyped_mutate_copyable_any(
        &self,
        val: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) where
        variant::variant<__traits_3<X, Y, Z>, T2>: Index + TypeId,
        SwitchClosure<
            3,
            OneOfImplMutateClosure<
                OneOfImplMapImpl<T, U, V, W, X, Y, Z, T2>,
                variant::variant<__traits_3<X, Y, Z>, T2>,
            >,
        >: CallWith2Values<
            unsafe fn(
                *mut OneOfImplMutateClosure<
                    OneOfImplMapImpl<T, U, V, W, X, Y, Z, T2>,
                    variant::variant<__traits_3<X, Y, Z>, T2>,
                >,
            ),
        >,
        SwitchClosure<
            3,
            OneOfImplMutateClosure_2<
                OneOfImplMapImpl<T, U, V, W, X, Y, Z, T2>,
                variant::variant<__traits_3<X, Y, Z>, T2>,
            >,
        >: CallWith2Values<
            unsafe fn(
                *mut OneOfImplMutateClosure_2<
                    OneOfImplMapImpl<T, U, V, W, X, Y, Z, T2>,
                    variant::variant<__traits_3<X, Y, Z>, T2>,
                >,
            ),
        >,
    {
        self.domain.mutate(val.get_as_mut::<variant::variant<__traits_3<X, Y, Z>, T2>>(), prng, metadata, only_shrink);
    }

    #[inline]
    pub unsafe fn untyped_serialize_corpus_copyable_any(&self, ret: Ptr<IRObject>, v: Ptr<CopyableAny>)
    where
        variant::variant<__traits_3<X, Y, Z>, T2>: Index + TypeId,
        SwitchClosure<3, SerializeWithDomainVariantClosure<tuple<T, U, V>, variant::variant<__traits_3<X, Y, Z>, T2>>>:
            CallWith2Values<
                unsafe fn(
                    *mut SerializeWithDomainVariantClosure<tuple<T, U, V>, variant::variant<__traits_3<X, Y, Z>, T2>>,
                ),
            >,
    {
        self.domain.serialize_corpus(ret, v.get_as::<variant::variant<__traits_3<X, Y, Z>, T2>>());
    }

    #[inline]
    pub unsafe fn untyped_validate_corpus_value_copyable_any(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>)
    where
        variant::variant<__traits_3<X, Y, Z>, T2>: Index + TypeId,
        SwitchClosure<
            3,
            OneOfImplValidateCorpusValueClosure<
                OneOfImplMapImpl<T, U, V, W, X, Y, Z, T2>,
                variant::variant<__traits_3<X, Y, Z>, T2>,
            >,
        >: CallWith2Values<
            unsafe fn(
                *mut Status,
                *mut OneOfImplValidateCorpusValueClosure<
                    OneOfImplMapImpl<T, U, V, W, X, Y, Z, T2>,
                    variant::variant<__traits_3<X, Y, Z>, T2>,
                >,
            ),
        >,
    {
        self.domain.validate_corpus_value(ret, corpus_value.get_as::<variant::variant<__traits_3<X, Y, Z>, T2>>());
    }
}

#[cfg(feature = "unittests")]
pub type DomainModelU8OneOfImpl = DomainModel<OneOfImplU8, vector<u8, allocator<u8>>>;

#[cfg(feature = "unittests")]
pub type DomainModelU16OneOfImpl = DomainModel<OneOfImplU16, vector<u16, allocator<u16>>>;

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> DomainModel<ReversibleMapImpl<T, U, V, W, X, Y>, W> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        ReversibleMapImpl<T, U, V, W, X, Y>: Destroy_7,
    {
        <ReversibleMapImpl<T, U, V, W, X, Y> as Destroy_7>::destroy(&self.domain);
        TypedDomainConcept::<W>::destroy(self);
    }

    #[inline]
    pub unsafe fn untyped_mutate_copyable_any(
        &self,
        val: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) where
        ReversibleMapImpl<T, U, V, W, X, Y>: domain_base::Mutate<X>,
        X: TypeId,
    {
        <ReversibleMapImpl<T, U, V, W, X, Y> as domain_base::Mutate<X>>::mutate(
            &self.domain,
            val.get_as_mut::<X>(),
            prng,
            metadata,
            only_shrink,
        );
    }

    #[inline]
    pub unsafe fn typed_get_value_copyable_any(&self, v: Ptr<CopyableAny>) -> W
    where
        X: TypeId,
        ReversibleMapImplGetValueClosure<T, U, V, W, X, Y>: Call_11<W>,
    {
        self.domain.get_value(v.get_as::<X>())
    }

    #[inline]
    pub unsafe fn untyped_serialize_corpus_copyable_any(&self, ret: Ptr<IRObject>, v: Ptr<CopyableAny>)
    where
        Ptr<IRObject>: SerializeWithDomainTupleI32<Y, X>,
        X: TypeId,
    {
        self.domain.serialize_corpus(ret, v.get_as::<X>());
    }

    #[inline]
    pub unsafe fn untyped_validate_corpus_value_copyable_any(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>)
    where
        ReversibleMapImpl<T, U, V, W, X, Y>: ValidateCorpusValue<X>,
        X: TypeId,
    {
        <ReversibleMapImpl<T, U, V, W, X, Y> as ValidateCorpusValue<X>>::validate_corpus_value(
            &self.domain,
            ret,
            corpus_value.get_as::<X>(),
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> DomainModel<SequenceContainerOfImpl<T, U, V, W, X>, T> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        ContainerOfImplBase<SequenceContainerOfImpl<T, U, V, W, X>, T, U, V, W, X>: container_of_impl::Destroy_2,
    {
        self.domain.destroy();
        TypedDomainConcept::<T>::destroy(self);
    }

    #[inline]
    pub unsafe fn untyped_count_number_of_fields_copyable_any(&self, v: Ptr<CopyableAny>) -> usize
    where
        SequenceContainerOfImplBase<T, U, V, W, X>: CountNumberOfFields<V>,
        V: TypeId,
    {
        <SequenceContainerOfImplBase<T, U, V, W, X> as CountNumberOfFields<V>>::count_number_of_fields(
            &self.domain,
            v.get_as_mut::<V>(),
        )
    }

    #[inline]
    pub unsafe fn untyped_mutate_selected_field_copyable_any(
        &self,
        v: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize
    where
        SequenceContainerOfImplBase<T, U, V, W, X>: MutateSelectedField<V>,
        V: TypeId,
    {
        <SequenceContainerOfImplBase<T, U, V, W, X> as MutateSelectedField<V>>::mutate_selected_field(
            &self.domain,
            v.get_as_mut::<V>(),
            prng,
            metadata,
            only_shrink,
            selected_field_index,
        )
    }
}

#[cfg(feature = "unittests")]
pub type DomainModelValueVector = DomainModel<SequenceContainerOfImplValue, vector<Value, allocator<Value>>>;

#[cfg(feature = "unittests")]
pub type DomainModelI32Vector = DomainModel<SequenceContainerOfImplI32, vector<i32, allocator<i32>>>;

#[cfg(feature = "unittests")]
pub type DomainModelU8SequenceContainerOfImplVoid = DomainModel<SequenceContainerOfImplU8, vector<u8, allocator<u8>>>;

#[cfg(feature = "unittests")]
pub type DomainModelU8SequenceContainerOfImplI8 =
    DomainModel<SequenceContainerOfImplArbitraryBytesClosureU8, vector<u8, allocator<u8>>>;

#[cfg(feature = "unittests")]
pub type DomainModelU8SequenceContainerOfImplI8OneOfImpl =
    DomainModel<SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl, vector<u8, allocator<u8>>>;

#[cfg(feature = "unittests")]
pub type DomainModelU16SequenceContainerOfImplVoid =
    DomainModel<SequenceContainerOfImplU16, vector<u16, allocator<u16>>>;

#[cfg(feature = "unittests")]
pub type DomainModelU16SequenceContainerOfImplI8 =
    DomainModel<SequenceContainerOfImplArbitraryBytesClosureU16, vector<u16, allocator<u16>>>;

#[cfg(feature = "unittests")]
pub type DomainModelU16SequenceContainerOfImplI8OneOfImpl =
    DomainModel<SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl, vector<u16, allocator<u16>>>;

#[cfg(feature = "unittests")]
pub type DomainModelDriverActionSpec =
    DomainModel<SequenceContainerOfImplDriverActionSpec, vector<DriverActionSpec, allocator<DriverActionSpec>>>;

#[cfg(feature = "unittests")]
pub type DomainModelEdgeSpec = DomainModel<SequenceContainerOfImplEdgeSpec, vector<EdgeSpec, allocator<EdgeSpec>>>;

#[cfg(feature = "unittests")]
pub type DomainModelSourceModuleSpec =
    DomainModel<SequenceContainerOfImplSourceModuleSpec, vector<SourceModuleSpec, allocator<SourceModuleSpec>>>;

#[cfg(feature = "unittests")]
pub type DomainModelStmtSpec = DomainModel<SequenceContainerOfImplStmtSpec, vector<StmtSpec, allocator<StmtSpec>>>;

#[cfg(feature = "unittests")]
pub type DomainModelSyntheticModuleKind = DomainModel<
    SequenceContainerOfImplSyntheticModuleKind,
    vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelFuzzBinopOpSequenceContainerOfImpl =
    DomainModel<SequenceContainerOfImplFuzzBinopOp, vector<FuzzBinopOp, allocator<FuzzBinopOp>>>;

#[cfg(feature = "unittests")]
pub type DomainModelFieldType = DomainModel<SequenceContainerOfImplFieldType, vector<FieldType, allocator<FieldType>>>;

#[cfg(feature = "unittests")]
pub type DomainModelModule = DomainModel<SequenceContainerOfImplModule, vector<Module, allocator<Module>>>;

#[cfg(feature = "unittests")]
pub type DomainModelRecursionGroup =
    DomainModel<SequenceContainerOfImplRecursionGroup, vector<RecursionGroup, allocator<RecursionGroup>>>;

#[cfg(feature = "unittests")]
pub type DomainModelSubType =
    DomainModel<SequenceContainerOfImplConstructorOfClosureSubType, vector<SubType, allocator<SubType>>>;

#[cfg(feature = "unittests")]
pub type DomainModelValType =
    DomainModel<SequenceContainerOfImplConstructorOfClosureValType, vector<ValType, allocator<ValType>>>;

#[cfg(feature = "unittests")]
pub type DomainModelGenericKindVariant =
    DomainModel<VariantOfImplGenericKind, variant_3<__traits_2<GenericKind, u32>, UnionGenericKind>>;

pub trait Destroy_4: Sized {
    unsafe fn destroy(&self);
}

pub trait Destroy_5: Sized {
    unsafe fn destroy(&self);
}

pub trait Destroy_7: Sized {
    unsafe fn destroy(&self);
}

pub trait Destroy_6: Sized {
    unsafe fn destroy(&self);
}

#[cfg(feature = "unittests")]
rt::forward!(DomainModel<IndirectDomain, Value> as NewCopy: new_copy(other: Ptr<DomainModel<IndirectDomain, Value>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<OwningDomain, Value> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<OwningDomain, Value>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplI32ArbitraryImpl, array<i32, 4>> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplI32ArbitraryImpl, array<i32, 4>>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplU8InRangeImplU8, array<u8, 16>> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplU8InRangeImplU8, array<u8, 16>>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplSimd128, array<Simd128, 2>> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplSimd128, array<Simd128, 2>>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplSimd128DomainSimd128, array<Simd128, 3>> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplSimd128DomainSimd128, array<Simd128, 3>>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplSimd128DomainSimd128Domain, array<Simd128, 4>> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplSimd128DomainSimd128Domain, array<Simd128, 4>>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplStringValue, pair<string, Value>> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplStringValue, pair<string, Value>>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplU8SequenceContainerOfImplBool, TupleI32I32U8Allocator> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplU8SequenceContainerOfImplBool, TupleI32I32U8Allocator>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplU8SequenceContainerOfImplI32, TupleI32I32U8> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplU8SequenceContainerOfImplI32, TupleI32I32U8>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplI32, tuple_1_2> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplI32, tuple_1_2>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplI32InRangeImplSimd128, TupleSimd128ArraySimd128> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplI32InRangeImplSimd128, TupleSimd128ArraySimd128>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplI32Set, TupleI32Set> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplI32Set, TupleI32Set>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplStringStringSequenceContainerOfImpl, TupleStringBasicStringString> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplStringStringSequenceContainerOfImpl, TupleStringBasicStringString>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplU8Domain, TupleStringBasicStringFlagsU8> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplU8Domain, TupleStringBasicStringFlagsU8>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplU16, TupleStringBasicStringFlagsU16> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplU16, TupleStringBasicStringFlagsU16>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplStringStringBasicString, TupleStringBasicStringI8> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplStringStringBasicString, TupleStringBasicStringI8>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplFn, TupleStringBasicStringI8> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplFn, TupleStringBasicStringI8>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplI32Vector, TupleI32VectorI32> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplI32Vector, TupleI32VectorI32>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplModule, TupleModule> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplModule, TupleModule>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplModuleGraphSpec, TupleModuleGraphSpec> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplModuleGraphSpec, TupleModuleGraphSpec>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplI32InRangeImplWasmOpcode, TupleWasmOpcodeBoolSimd128> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplI32InRangeImplWasmOpcode, TupleWasmOpcodeBoolSimd128>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelWasmOpcodeTuple as ConstructCopy: construct_copy(&self, other: Ptr<DomainModelWasmOpcodeTuple>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplWasmOpcode, TupleWasmOpcode> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplWasmOpcode, TupleWasmOpcode>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplSimd128DomainFuzzBinopOp, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplSimd128DomainFuzzBinopOp, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeSimd128Simd128> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeSimd128Simd128>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeWasmOpcodeSimd128> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeWasmOpcodeSimd128>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplDriverActionKind, DriverActionSpec> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplDriverActionKind, DriverActionSpec>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplU8, EdgeSpec> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplU8, EdgeSpec>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplDriverActionSpec, ModuleGraphSpec> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplDriverActionSpec, ModuleGraphSpec>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplU8InRangeImplSourceModuleSpec, SourceModuleSpec> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplU8InRangeImplSourceModuleSpec, SourceModuleSpec>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplOpKind, StmtSpec> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplOpKind, StmtSpec>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplU8ArbitraryImpl, ThenExportSpec> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplU8ArbitraryImpl, ThenExportSpec>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplYes, ArrayType> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplYes, ArrayType>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplConstructorOfClosure, FieldType> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplConstructorOfClosure, FieldType>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplValType, FunctionType> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplValType, FunctionType>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplRecursionGroup, Module> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplRecursionGroup, Module>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImpl_2, NumType> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImpl_2, NumType>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplSubType, RecursionGroup> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplSubType, RecursionGroup>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplFieldType, StructType> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AggregateOfImplFieldType, StructType>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ArbitraryImplBool, bool> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<ArbitraryImplBool, bool>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ArbitraryImpl<i8>, i8> as NewCopy: new_copy(other: Ptr<DomainModel<ArbitraryImpl<i8>, i8>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ArbitraryImplF64, f64> as NewCopy: new_copy(other: Ptr<DomainModel<ArbitraryImplF64, f64>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ArbitraryImpl<i32>, i32> as NewCopy: new_copy(other: Ptr<DomainModel<ArbitraryImpl<i32>, i32>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ArbitraryImpl<u8>, u8> as NewCopy: new_copy(other: Ptr<DomainModel<ArbitraryImpl<u8>, u8>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ArbitraryImpl<u32>, u32> as NewCopy: new_copy(other: Ptr<DomainModel<ArbitraryImpl<u32>, u32>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ArbitraryImpl<u16>, u16> as NewCopy: new_copy(other: Ptr<DomainModel<ArbitraryImpl<u16>, u16>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>, MapValueString> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>, MapValueString>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelI32Set as ConstructCopy: construct_copy(&self, other: Ptr<DomainModelI32Set>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<Value>, Value> as NewCopy: new_copy(other: Ptr<DomainModel<ElementOfImpl<Value>, Value>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<bool, VectorBool>, bool> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<ElementOfImpl<bool, VectorBool>, bool>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<i8>, i8> as NewCopy: new_copy(other: Ptr<DomainModel<ElementOfImpl<i8>, i8>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<i32>, i32> as NewCopy: new_copy(other: Ptr<DomainModel<ElementOfImpl<i32>, i32>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelU8ElementOfImpl as NewCopy: new_copy(other: Ptr<DomainModelU8ElementOfImpl>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelU16ElementOfImpl as NewCopy: new_copy(other: Ptr<DomainModelU16ElementOfImpl>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<u32>, u32> as NewCopy: new_copy(other: Ptr<DomainModel<ElementOfImpl<u32>, u32>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<DefaultExportKind>, DefaultExportKind> as NewCopy: new_copy(other: Ptr<DomainModel<ElementOfImpl<DefaultExportKind>, DefaultExportKind>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<DriverActionKind>, DriverActionKind> as NewCopy: new_copy(other: Ptr<DomainModel<ElementOfImpl<DriverActionKind>, DriverActionKind>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<EdgeKind>, EdgeKind> as NewCopy: new_copy(other: Ptr<DomainModel<ElementOfImpl<EdgeKind>, EdgeKind>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<OpKind>, OpKind> as NewCopy: new_copy(other: Ptr<DomainModel<ElementOfImpl<OpKind>, OpKind>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<SyntheticModuleKind>, SyntheticModuleKind> as NewCopy: new_copy(other: Ptr<DomainModel<ElementOfImpl<SyntheticModuleKind>, SyntheticModuleKind>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<ThenSettleKind>, ThenSettleKind> as NewCopy: new_copy(other: Ptr<DomainModel<ElementOfImpl<ThenSettleKind>, ThenSettleKind>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<WrapperKind>, WrapperKind> as NewCopy: new_copy(other: Ptr<DomainModel<ElementOfImpl<WrapperKind>, WrapperKind>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<SharedFlag>, SharedFlag> as NewCopy: new_copy(other: Ptr<DomainModel<ElementOfImpl<SharedFlag>, SharedFlag>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<FuzzExtMulPairwiseTree>, FuzzExtMulPairwiseTree> as NewCopy: new_copy(other: Ptr<DomainModel<ElementOfImpl<FuzzExtMulPairwiseTree>, FuzzExtMulPairwiseTree>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<Nullability>, Nullability> as NewCopy: new_copy(other: Ptr<DomainModel<ElementOfImpl<Nullability>, Nullability>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<ValueType>, ValueType> as NewCopy: new_copy(other: Ptr<DomainModel<ElementOfImpl<ValueType>, ValueType>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelFuzzBinopOpFilterImpl as ConstructCopy: construct_copy(&self, other: Ptr<DomainModelFuzzBinopOpFilterImpl>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<FilterImpl<Flags<i32, i32, i32>>, Flags<i32, i32, i32>> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<FilterImpl<Flags<i32, i32, i32>>, Flags<i32, i32, i32>>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<InRangeImpl<i8>, i8> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<InRangeImpl<i8>, i8>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<InRangeImpl<i32>, i32> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<InRangeImpl<i32>, i32>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<InRangeImpl<u8>, u8> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<InRangeImpl<u8>, u8>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<InRangeImpl<u32>, u32> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<InRangeImpl<u32>, u32>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<InRegexpImpl, string> as NewCopy: new_copy(other: Ptr<DomainModel<InRegexpImpl, string>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplBool, Value> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<MapImplBool, Value>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplF64, Value> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<MapImplF64, Value>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplStringBasicString, Value> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<MapImplStringBasicString, Value>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplFlag, Flags<i32, i32, i32>> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<MapImplFlag, Flags<i32, i32, i32>>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplI8, u8> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<MapImplI8, u8>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplI8_2, u16> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<MapImplI8_2, u16>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplI8InRangeImpl_2, u16> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<MapImplI8InRangeImpl_2, u16>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplI8InRangeImpl, u8> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<MapImplI8InRangeImpl, u8>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplI32, bool> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<MapImplI32, bool>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplWasmOpcode, FuzzExtMulPairwiseTree> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<MapImplWasmOpcode, FuzzExtMulPairwiseTree>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplNumType, ValType> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<MapImplNumType, ValType>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplI32InRangeImpl, FuzzBinopOp> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<MapImplI32InRangeImpl, FuzzBinopOp>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplSharedFlag, RefType> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<MapImplSharedFlag, RefType>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplBoolArbitraryImpl, SubType> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<MapImplBoolArbitraryImpl, SubType>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplNumTypeVariant, ValType> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<MapImplNumTypeVariant, ValType>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplStringMap, Value> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<MapImplStringMap, Value>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplValueVector, Value> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<MapImplValueVector, Value>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplValue, string> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<MapImplValue, string>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<OneOfImplValue, Value> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<OneOfImplValue, Value>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelValueDomain as ConstructCopy: construct_copy(&self, other: Ptr<DomainModelValueDomain>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<OneOfImplRecursionGroup, RecursionGroup> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<OneOfImplRecursionGroup, RecursionGroup>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<OneOfImplFlag, Flag> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<OneOfImplFlag, Flag>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<OneOfImplI32, i32> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<OneOfImplI32, i32>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelU8OneOfImpl as ConstructCopy: construct_copy(&self, other: Ptr<DomainModelU8OneOfImpl>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelU16OneOfImpl as ConstructCopy: construct_copy(&self, other: Ptr<DomainModelU16OneOfImpl>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<OneOfImplU32, u32> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<OneOfImplU32, u32>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<OneOfImplExtMulPairwiseTreeClosure, FuzzExtMulPairwiseTree> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<OneOfImplExtMulPairwiseTreeClosure, FuzzExtMulPairwiseTree>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<OneOfImplI8, i8> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<OneOfImplI8, i8>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<OneOfImplConstructorOfClosure, ValType> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<OneOfImplConstructorOfClosure, ValType>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ReversibleMapImplArbitraryFloat32Closure, Float32> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<ReversibleMapImplArbitraryFloat32Closure, Float32>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ReversibleMapImplArbitrarySimdClosure, Simd128> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<ReversibleMapImplArbitrarySimdClosure, Simd128>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<SequenceContainerOfImplI8ArbitraryImpl, string> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<SequenceContainerOfImplI8ArbitraryImpl, string>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<SequenceContainerOfImplI8InRangeImpl, string> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<SequenceContainerOfImplI8InRangeImpl, string>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelValueVector as ConstructCopy: construct_copy(&self, other: Ptr<DomainModelValueVector>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelI32Vector as ConstructCopy: construct_copy(&self, other: Ptr<DomainModelI32Vector>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelU8SequenceContainerOfImplVoid as ConstructCopy: construct_copy(&self, other: Ptr<DomainModelU8SequenceContainerOfImplVoid>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelU8SequenceContainerOfImplI8 as ConstructCopy: construct_copy(&self, other: Ptr<DomainModelU8SequenceContainerOfImplI8>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelU8SequenceContainerOfImplI8OneOfImpl as ConstructCopy: construct_copy(&self, other: Ptr<DomainModelU8SequenceContainerOfImplI8OneOfImpl>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelU16SequenceContainerOfImplVoid as ConstructCopy: construct_copy(&self, other: Ptr<DomainModelU16SequenceContainerOfImplVoid>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelU16SequenceContainerOfImplI8 as ConstructCopy: construct_copy(&self, other: Ptr<DomainModelU16SequenceContainerOfImplI8>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelU16SequenceContainerOfImplI8OneOfImpl as ConstructCopy: construct_copy(&self, other: Ptr<DomainModelU16SequenceContainerOfImplI8OneOfImpl>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelDriverActionSpec as ConstructCopy: construct_copy(&self, other: Ptr<DomainModelDriverActionSpec>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelEdgeSpec as ConstructCopy: construct_copy(&self, other: Ptr<DomainModelEdgeSpec>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelSourceModuleSpec as ConstructCopy: construct_copy(&self, other: Ptr<DomainModelSourceModuleSpec>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelStmtSpec as ConstructCopy: construct_copy(&self, other: Ptr<DomainModelStmtSpec>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelSyntheticModuleKind as ConstructCopy: construct_copy(&self, other: Ptr<DomainModelSyntheticModuleKind>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelFuzzBinopOpSequenceContainerOfImpl as ConstructCopy: construct_copy(&self, other: Ptr<DomainModelFuzzBinopOpSequenceContainerOfImpl>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelFieldType as ConstructCopy: construct_copy(&self, other: Ptr<DomainModelFieldType>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelModule as ConstructCopy: construct_copy(&self, other: Ptr<DomainModelModule>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelRecursionGroup as ConstructCopy: construct_copy(&self, other: Ptr<DomainModelRecursionGroup>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelSubType as ConstructCopy: construct_copy(&self, other: Ptr<DomainModelSubType>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelValType as ConstructCopy: construct_copy(&self, other: Ptr<DomainModelValType>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelGenericKindVariant as ConstructCopy: construct_copy(&self, other: Ptr<DomainModelGenericKindVariant>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<VariantOfImplFunctionType, variant_2<8, CopyAssignmentArrayType>> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<VariantOfImplFunctionType, variant_2<8, CopyAssignmentArrayType>>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<VariantOfImplNumType, VariantNumType> as ConstructCopy: construct_copy(&self, other: Ptr<DomainModel<VariantOfImplNumType, VariantNumType>>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<InGrammarImpl, string> as NewCopy: new_copy(other: Ptr<DomainModel<InGrammarImpl, string>>) -> Self = Self::new_copy);

#[cfg(feature = "unittests")]
impl<T: Copy>
    DomainModel<
        AggregateOfImpl3<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >,
        tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
    >
{
    #[inline]
    pub unsafe fn untyped_init(&self, ret: Ptr<CopyableAny>, prng: BitGenRef)
    where
        vector<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            allocator<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
        >: rt::Destroy,
        AutodetectAggregatePrinter: PrintUserValue<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
        __policy_func<
            unsafe fn(
                *mut vector<
                    tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                    allocator<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
                >,
                *const __policy_storage,
            ),
        >: Assign,
        AggregateOfImpl3<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >: HasProbabilityToReturnSeed<
                tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                tuple<ASTNode, CopyableAny, CopyableAny>,
            >,
    {
        *ret.m() = {
            rt::object!(tuple<ASTNode, CopyableAny, CopyableAny>, t = self.domain.init_bit_gen_ref(prng));
            CopyableAny::new_tuple_2(IN_PLACE_TYPE_AST_NODE_TUPLE, t)
        };
    }

    #[inline]
    pub unsafe fn untyped_init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<CopyableAny>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<UntypedDomainConcept>>,
    ) where
        vector<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            allocator<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
        >: rt::Destroy,
        InitTraversalContext<Domain<vector<T, allocator<T>>>>: rt::Destroy,
        InitTraversalContext<
            AggregateOfImpl3<
                tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                { RequireCustomCorpusType::No as i32 },
                InGrammarImpl,
                Domain<Flags<i32, i32, i32>>,
                Domain<vector<T, allocator<T>>>,
                ASTNode,
            >,
        >: rt::Destroy,
        AutodetectAggregatePrinter: PrintUserValue<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
        __policy_func<
            unsafe fn(
                *mut vector<
                    tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                    allocator<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
                >,
                *const __policy_storage,
            ),
        >: Assign,
        AggregateOfImpl3<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >: HasProbabilityToReturnSeed<
                tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                tuple<ASTNode, CopyableAny, CopyableAny>,
            >,
    {
        let mut value_or = rt::room!(StatusOr<tuple<ASTNode, CopyableAny, CopyableAny>>);
        {
            rt::object!(
                InitTraversalContext<
                    AggregateOfImpl3<
                        tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                        { RequireCustomCorpusType::No as i32 },
                        InGrammarImpl,
                        Domain<Flags<i32, i32, i32>>,
                        Domain<vector<T, allocator<T>>>,
                        ASTNode,
                    >,
                >,
                t = InitTraversalContext::<
                    AggregateOfImpl3<
                        tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                        { RequireCustomCorpusType::No as i32 },
                        InGrammarImpl,
                        Domain<Flags<i32, i32, i32>>,
                        Domain<vector<T, allocator<T>>>,
                        ASTNode,
                    >,
                >::passthrough::<UntypedDomainConcept>(ctx)
            );
            self.domain.init_with_traversal_ctx_bit_gen_ref(value_or.p(), prng, t);
        }
        let _value_or = rt::guard(value_or.p());
        if !value_or.ok() {
            {
                rt::object!(Status, t = value_or.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(
            res = tuple::<ASTNode, CopyableAny, CopyableAny>::construct_move(
                value_or.p().cast::<OperatorBase<tuple<ASTNode, CopyableAny, CopyableAny>>>().value()
            )
        );
        ret.construct_from_value(Ptr::to(
            &mut rt::scoped(CopyableAny::new_tuple_2(IN_PLACE_TYPE_AST_NODE_TUPLE, res)).0,
        ));
    }

    #[inline]
    pub unsafe fn typed_from_value(
        &self,
        ret: Ptr<OptionalCopyableAny>,
        v: Ptr<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
    ) {
        rt::object!(OptionalASTNodeTuple, mut c = self.domain.from_value(v));
        if c.to_bool_2() {
            *ret.m() = {
                OptionalCopyableAny::from_value(Ptr::to(
                    &mut rt::scoped(CopyableAny::new_tuple_2(IN_PLACE_TYPE_AST_NODE_TUPLE, c.deref_move_2())).0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
        }
    }

    #[inline]
    pub unsafe fn untyped_get_random_corpus_value(&self, ret: Ptr<CopyableAny>, prng: BitGenRef)
    where
        vector<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            allocator<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
        >: rt::Destroy,
        AutodetectAggregatePrinter: PrintUserValue<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
        __policy_func<
            unsafe fn(
                *mut vector<
                    tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                    allocator<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
                >,
                *const __policy_storage,
            ),
        >: Assign,
        AggregateOfImpl3<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >: HasProbabilityToReturnSeed<
                tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                tuple<ASTNode, CopyableAny, CopyableAny>,
            >,
        SwitchClosure<
            3,
            AggregateOfImplMutateClosure<
                AggregateOfImpl3<
                    tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                    { RequireCustomCorpusType::No as i32 },
                    InGrammarImpl,
                    Domain<Flags<i32, i32, i32>>,
                    Domain<vector<T, allocator<T>>>,
                    ASTNode,
                >,
                tuple<Ptr<ASTNode>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
            >,
        >: CallWith2Values<
            unsafe fn(
                *mut AggregateOfImplMutateClosure<
                    AggregateOfImpl3<
                        tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                        { RequireCustomCorpusType::No as i32 },
                        InGrammarImpl,
                        Domain<Flags<i32, i32, i32>>,
                        Domain<vector<T, allocator<T>>>,
                        ASTNode,
                    >,
                    tuple<Ptr<ASTNode>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
                >,
            ),
        >,
    {
        *ret.m() = {
            rt::object!(tuple<ASTNode, CopyableAny, CopyableAny>, t = self.domain.get_random_corpus_value(prng));
            CopyableAny::new_tuple_2(IN_PLACE_TYPE_AST_NODE_TUPLE, t)
        };
    }

    #[inline]
    pub unsafe fn untyped_parse_corpus(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) {
        rt::object!(OptionalASTNodeTuple, mut res = self.domain.parse_corpus(obj));
        if res.to_bool_2() {
            *ret.m() = {
                OptionalCopyableAny::from_value(Ptr::to(
                    &mut rt::scoped(CopyableAny::new_tuple_2(IN_PLACE_TYPE_AST_NODE_TUPLE, res.deref_move_2())).0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    DomainModel<
        MapImpl<
            ArbitraryBytesClosure<T>,
            InRangeImpl<i8>,
            T,
            TupleI8,
            TupleInRangeImpl<InRangeImpl<i8>>,
            vector<T, allocator<T>>,
        >,
        T,
    >
{
    #[inline]
    pub unsafe fn untyped_init(&self, ret: Ptr<CopyableAny>, prng: BitGenRef)
    where
        vector<T, allocator<T>>: rt::Destroy,
        DomainBase<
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
        >: ReportBadSeedAndExit<T>,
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
        *ret.m() = CopyableAny::new(IN_PLACE_TYPE_I8_TUPLE_TUPLE, self.domain.init(prng));
    }

    #[inline]
    pub unsafe fn untyped_init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<CopyableAny>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<UntypedDomainConcept>>,
    ) where
        vector<T, allocator<T>>: rt::Destroy,
        InitTraversalContext<
            MapImpl<
                ArbitraryBytesClosure<T>,
                InRangeImpl<i8>,
                T,
                TupleI8,
                TupleInRangeImpl<InRangeImpl<i8>>,
                vector<T, allocator<T>>,
            >,
        >: rt::Destroy,
        DomainBase<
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
        >: ReportBadSeedAndExit<T>,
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
        let mut value_or = rt::room!(StatusOr<TupleI8, StatusOrData_2<TupleI8>>);
        {
            rt::object!(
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
                t = InitTraversalContext::<
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        InRangeImpl<i8>,
                        T,
                        TupleI8,
                        TupleInRangeImpl<InRangeImpl<i8>>,
                        vector<T, allocator<T>>,
                    >,
                >::passthrough::<UntypedDomainConcept>(ctx)
            );
            self.domain.init_with_traversal_ctx::<StatusOrData_2<TupleI8>>(value_or.p(), prng, t);
        }
        let _value_or = rt::guard(value_or.p());
        if !value_or.ok() {
            {
                rt::object!(Status, t = value_or.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        let res = *value_or.p().cast::<OperatorBase<TupleI8>>().value_2();
        ret.construct_from_value(Ptr::to(&mut rt::scoped(CopyableAny::new(IN_PLACE_TYPE_I8_TUPLE_TUPLE, res)).0));
    }

    #[inline]
    pub unsafe fn typed_from_value(&self, ret: Ptr<OptionalCopyableAny>, v: Ptr<T>) {
        let c = self.domain.from_value(v);
        if c.to_bool_2() {
            *ret.m() = {
                OptionalCopyableAny::from_value(Ptr::to(
                    &mut rt::scoped(CopyableAny::new(IN_PLACE_TYPE_I8_TUPLE_TUPLE, *c.deref_move_2())).0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
        }
    }

    #[inline]
    pub unsafe fn untyped_get_random_corpus_value(&self, ret: Ptr<CopyableAny>, prng: BitGenRef)
    where
        vector<T, allocator<T>>: rt::Destroy,
        DomainBase<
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
        >: ReportBadSeedAndExit<T>,
        MapImpl<
            ArbitraryBytesClosure<T>,
            InRangeImpl<i8>,
            T,
            TupleI8,
            TupleInRangeImpl<InRangeImpl<i8>>,
            vector<T, allocator<T>>,
        >: container_of_impl::ValidateCorpusValue<TupleI8>
            + HasProbabilityToReturnSeed_2<T, TupleI8>
            + container_of_impl::Mutate<TupleI8>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
    {
        *ret.m() = CopyableAny::new(IN_PLACE_TYPE_I8_TUPLE_TUPLE, self.domain.get_random_corpus_value(prng));
    }

    #[inline]
    pub unsafe fn untyped_parse_corpus(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) {
        let res = self.domain.parse_corpus(obj);
        if res.to_bool_2() {
            *ret.m() = {
                OptionalCopyableAny::from_value(Ptr::to(
                    &mut rt::scoped(CopyableAny::new(IN_PLACE_TYPE_I8_TUPLE_TUPLE, *res.deref_move_2())).0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    DomainModel<
        MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >,
        T,
    >
{
    #[inline]
    pub unsafe fn untyped_init(&self, ret: Ptr<CopyableAny>, prng: BitGenRef)
    where
        vector<T, allocator<T>>: rt::Destroy,
        IntegralPrinter: PrintUserValueI32<T>,
        MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >: container_of_impl::ValidateCorpusValue<TupleI8Variant> + HasProbabilityToReturnSeed_6,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
    {
        *ret.m() = CopyableAny::new(IN_PLACE_TYPE_I8_TUPLE_VARIANT, self.domain.init(prng));
    }

    #[inline]
    pub unsafe fn untyped_init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<CopyableAny>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<UntypedDomainConcept>>,
    ) where
        vector<T, allocator<T>>: rt::Destroy,
        InitTraversalContext<
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                TupleI8Variant,
                TupleOneOfImpl<OneOfImplI8>,
                vector<T, allocator<T>>,
            >,
        >: rt::Destroy,
        IntegralPrinter: PrintUserValueI32<T>,
        MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >: container_of_impl::ValidateCorpusValue<TupleI8Variant> + HasProbabilityToReturnSeed_6,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
    {
        let mut value_or = rt::room!(StatusOr<TupleI8Variant>);
        {
            rt::object!(
                InitTraversalContext<
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        TupleI8Variant,
                        TupleOneOfImpl<OneOfImplI8>,
                        vector<T, allocator<T>>,
                    >,
                >,
                t = InitTraversalContext::<
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        TupleI8Variant,
                        TupleOneOfImpl<OneOfImplI8>,
                        vector<T, allocator<T>>,
                    >,
                >::passthrough::<UntypedDomainConcept>(ctx)
            );
            self.domain.init_with_traversal_ctx::<StatusOrData<TupleI8Variant>>(value_or.p(), prng, t);
        }
        let _value_or = rt::guard(value_or.p());
        if !value_or.ok() {
            {
                rt::object!(Status, t = value_or.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        let res = *value_or.p().cast::<OperatorBase<TupleI8Variant>>().value();
        ret.construct_from_value(Ptr::to(&mut rt::scoped(CopyableAny::new(IN_PLACE_TYPE_I8_TUPLE_VARIANT, res)).0));
    }

    #[inline]
    pub unsafe fn typed_from_value(&self, ret: Ptr<OptionalCopyableAny>, v: Ptr<T>) {
        let c = self.domain.from_value(v);
        if c.to_bool() {
            *ret.m() = {
                OptionalCopyableAny::from_value(Ptr::to(
                    &mut rt::scoped(CopyableAny::new(IN_PLACE_TYPE_I8_TUPLE_VARIANT, *c.deref_move())).0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
        }
    }

    #[inline]
    pub unsafe fn untyped_get_random_corpus_value(&self, ret: Ptr<CopyableAny>, prng: BitGenRef)
    where
        vector<T, allocator<T>>: rt::Destroy,
        IntegralPrinter: PrintUserValueI32<T>,
        MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >: container_of_impl::ValidateCorpusValue<TupleI8Variant>
            + HasProbabilityToReturnSeed_6
            + container_of_impl::Mutate<TupleI8Variant>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
    {
        *ret.m() = CopyableAny::new(IN_PLACE_TYPE_I8_TUPLE_VARIANT, self.domain.get_random_corpus_value(prng));
    }

    #[inline]
    pub unsafe fn untyped_parse_corpus(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) {
        let res = self.domain.parse_corpus(obj);
        if res.to_bool() {
            *ret.m() = {
                OptionalCopyableAny::from_value(Ptr::to(
                    &mut rt::scoped(CopyableAny::new(IN_PLACE_TYPE_I8_TUPLE_VARIANT, *res.deref_move())).0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    DomainModel<
        SequenceContainerOfImpl<
            string,
            T,
            string,
            ContainerDictionary<string>,
            optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >,
        string,
    >
{
    #[inline]
    pub unsafe fn untyped_init(&self, ret: Ptr<CopyableAny>, prng: BitGenRef)
    where
        SequenceContainerOfImplBase<
            string,
            T,
            string,
            ContainerDictionary<string>,
            optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >: aggregate_of_impl::Init<string>,
    {
        *ret.m() = {
            rt::object!(string, t => <SequenceContainerOfImplBase<string, T, string, ContainerDictionary<string>, optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>> as aggregate_of_impl::Init<string>>::init(&self.domain, t, prng));
            CopyableAny::new_2(IN_PLACE_TYPE_STRING_BASIC_STRING, t)
        };
    }

    #[inline]
    pub unsafe fn untyped_init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<CopyableAny>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<UntypedDomainConcept>>,
    ) where
        InitTraversalContext<T>: rt::Destroy,
        InitTraversalContext<
            SequenceContainerOfImpl<
                string,
                T,
                string,
                ContainerDictionary<string>,
                optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
            >,
        >: rt::Destroy,
        TraversalContext<
            SequenceContainerOfImpl<
                string,
                T,
                string,
                ContainerDictionary<string>,
                optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
            >,
        >: FailWithBudgetExceeded_5,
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
        DomainBase<T, i8, i8, vector<i8, allocator<i8>>, vector<i8, allocator<i8>>>:
            aggregate_of_impl::InitWithTraversalCtx<i8, StatusOrData_2<i8>, InitTraversalContext<T>>,
    {
        let mut value_or = rt::room!(StatusOr<string>);
        {
            rt::object!(
                InitTraversalContext<
                    SequenceContainerOfImpl<
                        string,
                        T,
                        string,
                        ContainerDictionary<string>,
                        optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                    >,
                >,
                t = InitTraversalContext::<
                    SequenceContainerOfImpl<
                        string,
                        T,
                        string,
                        ContainerDictionary<string>,
                        optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                    >,
                >::passthrough::<UntypedDomainConcept>(ctx)
            );
            self.domain.init_with_traversal_ctx(value_or.p(), prng, t);
        }
        let _value_or = rt::guard(value_or.p());
        if !value_or.ok() {
            {
                rt::object!(Status, t = value_or.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::scoped!(string, res = string::new_move(value_or.p().cast::<OperatorBase<string>>().value()));
        ret.construct_from_value(Ptr::to(
            &mut rt::scoped(CopyableAny::new_2(IN_PLACE_TYPE_STRING_BASIC_STRING, res.p())).0,
        ));
    }

    #[inline]
    pub unsafe fn typed_from_value(&self, ret: Ptr<OptionalCopyableAny>, v: Ptr<string>) {
        rt::object!(OptionalStringBasicString, mut c = self.domain.from_value(v));
        if c.to_bool() {
            *ret.m() = {
                OptionalCopyableAny::from_value(Ptr::to(
                    &mut rt::scoped(CopyableAny::new_2(IN_PLACE_TYPE_STRING_BASIC_STRING, c.deref_move())).0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
        }
    }

    #[inline]
    pub unsafe fn untyped_get_random_corpus_value(&self, ret: Ptr<CopyableAny>, prng: BitGenRef)
    where
        SequenceContainerOfImplBase<
            string,
            T,
            string,
            ContainerDictionary<string>,
            optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >: aggregate_of_impl::Init<string>,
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
        >: Mutate<string, (), (), (), false, 0>,
    {
        *ret.m() = {
            rt::object!(string, t = self.domain.get_random_corpus_value::<(), (), (), false, 0>(prng));
            CopyableAny::new_2(IN_PLACE_TYPE_STRING_BASIC_STRING, t)
        };
    }

    #[inline]
    pub unsafe fn untyped_parse_corpus(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) {
        rt::object!(OptionalStringBasicString, mut res = self.domain.parse_corpus(obj));
        if res.to_bool() {
            *ret.m() = {
                OptionalCopyableAny::from_value(Ptr::to(
                    &mut rt::scoped(CopyableAny::new_2(IN_PLACE_TYPE_STRING_BASIC_STRING, res.deref_move())).0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    DomainModel<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        vector<T, allocator<T>>,
    >
{
    #[inline]
    pub unsafe fn untyped_init(&self, ret: Ptr<CopyableAny>, prng: BitGenRef)
    where
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        Domain<T>: Init_2
            + container_of_impl::FromValue<T, (), (), (), (), ()>
            + ValidateCorpusValueCopyableAnyCopyableAny<(), (), (), (), ()>,
        DomainBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            vector<T, allocator<T>>,
            list<CopyableAny, allocator<CopyableAny>>,
        >: ReportBadSeedAndExit<vector<T, allocator<T>>>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: Assign,
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>:
            HasProbabilityToReturnSeed<vector<T, allocator<T>>, list<CopyableAny, allocator<CopyableAny>>>,
    {
        *ret.m() = {
            rt::object!(list<CopyableAny, allocator<CopyableAny>>, t = self.domain.init(prng));
            CopyableAny::new_list(IN_PLACE_TYPE_COPYABLE_ANY_LIST, t)
        };
    }

    #[inline]
    pub unsafe fn untyped_init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<CopyableAny>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<UntypedDomainConcept>>,
    ) where
        InitTraversalContext<Domain<T>>: rt::Destroy,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        InitTraversalContext<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        >: rt::Destroy,
        TraversalContext<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        >: FailWithBudgetExceeded_2,
        Domain<T>: InitWithTraversalCtxDomain
            + container_of_impl::FromValue<T, (), (), (), (), ()>
            + ValidateCorpusValueCopyableAnyCopyableAny<(), (), (), (), ()>,
        DomainBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            vector<T, allocator<T>>,
            list<CopyableAny, allocator<CopyableAny>>,
        >: ReportBadSeedAndExit<vector<T, allocator<T>>>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: Assign,
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>:
            HasProbabilityToReturnSeed<vector<T, allocator<T>>, list<CopyableAny, allocator<CopyableAny>>>,
    {
        let mut value_or = rt::room!(StatusOr<list<CopyableAny, allocator<CopyableAny>>>);
        {
            rt::object!(
                InitTraversalContext<
                    SequenceContainerOfImpl<
                        vector<T, allocator<T>>,
                        Domain<T>,
                        list<CopyableAny, allocator<CopyableAny>>,
                    >,
                >,
                t = InitTraversalContext::<
                    SequenceContainerOfImpl<
                        vector<T, allocator<T>>,
                        Domain<T>,
                        list<CopyableAny, allocator<CopyableAny>>,
                    >,
                >::passthrough::<UntypedDomainConcept>(ctx)
            );
            self.domain.init_with_traversal_ctx_bit_gen_ref(value_or.p(), prng, t);
        }
        let _value_or = rt::guard(value_or.p());
        if !value_or.ok() {
            {
                rt::object!(Status, t = value_or.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(
            res = list::<CopyableAny, allocator<CopyableAny>>::construct_move(
                value_or.p().cast::<OperatorBase<list<CopyableAny, allocator<CopyableAny>>>>().value()
            )
        );
        ret.construct_from_value(Ptr::to(
            &mut rt::scoped(CopyableAny::new_list(IN_PLACE_TYPE_COPYABLE_ANY_LIST, res)).0,
        ));
    }

    #[inline]
    pub unsafe fn typed_from_value(&self, ret: Ptr<OptionalCopyableAny>, v: Ptr<vector<T, allocator<T>>>)
    where
        Domain<T>: container_of_impl::FromValue<T, (), (), (), (), ()>,
    {
        rt::object!(OptionalCopyableAnyList, mut c = self.domain.from_value(v));
        if c.to_bool() {
            *ret.m() = {
                OptionalCopyableAny::from_value(Ptr::to(
                    &mut rt::scoped(CopyableAny::new_list(IN_PLACE_TYPE_COPYABLE_ANY_LIST, c.deref_move())).0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
        }
    }

    #[inline]
    pub unsafe fn untyped_get_random_corpus_value(&self, ret: Ptr<CopyableAny>, prng: BitGenRef)
    where
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        Domain<T>: Init_2
            + container_of_impl::FromValue<T, (), (), (), (), ()>
            + ValidateCorpusValueCopyableAnyCopyableAny<(), (), (), (), ()>
            + MutateMut,
        DomainBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            vector<T, allocator<T>>,
            list<CopyableAny, allocator<CopyableAny>>,
        >: ReportBadSeedAndExit<vector<T, allocator<T>>>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: Assign,
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>:
            HasProbabilityToReturnSeed<vector<T, allocator<T>>, list<CopyableAny, allocator<CopyableAny>>>,
    {
        *ret.m() = {
            rt::object!(list<CopyableAny, allocator<CopyableAny>>, t = self.domain.get_random_corpus_value::<(), (), (), false, 0>(prng));
            CopyableAny::new_list(IN_PLACE_TYPE_COPYABLE_ANY_LIST, t)
        };
    }

    #[inline]
    pub unsafe fn untyped_parse_corpus(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>)
    where
        Domain<T>: ParseCorpus,
    {
        rt::object!(OptionalCopyableAnyList, mut res = self.domain.parse_corpus(obj));
        if res.to_bool() {
            *ret.m() = {
                OptionalCopyableAny::from_value(Ptr::to(
                    &mut rt::scoped(CopyableAny::new_list(IN_PLACE_TYPE_COPYABLE_ANY_LIST, res.deref_move())).0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
        }
    }

    #[inline]
    pub unsafe fn untyped_count_number_of_fields_copyable_any_2(&self, v: Ptr<CopyableAny>) -> usize
    where
        Domain<T>: container_of_impl::CountNumberOfFields,
    {
        self.domain.count_number_of_fields_copyable_any(v.get_as_mut::<list<CopyableAny, allocator<CopyableAny>>>())
    }

    #[inline]
    pub unsafe fn untyped_mutate_selected_field_copyable_any_2(
        &self,
        v: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize
    where
        Domain<T>: container_of_impl::MutateSelectedField,
    {
        self.domain.mutate_selected_field_copyable_any(
            v.get_as_mut::<list<CopyableAny, allocator<CopyableAny>>>(),
            prng,
            metadata,
            only_shrink,
            selected_field_index,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    DomainModel<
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
    >
{
    #[inline]
    pub unsafe fn untyped_init(&self, ret: Ptr<CopyableAny>, prng: BitGenRef)
    where
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        DomainBase<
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
        >: ReportBadSeedAndExit<T>,
        MapImpl<
            ArbitraryBytesClosure<T>,
            InRangeImpl<i8>,
            T,
            TupleI8,
            TupleInRangeImpl<InRangeImpl<i8>>,
            vector<T, allocator<T>>,
        >: container_of_impl::ValidateCorpusValue<TupleI8> + HasProbabilityToReturnSeed_2<T, TupleI8>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        DomainBase<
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
        >: ReportBadSeedAndExit<vector<T, allocator<T>>>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: Assign,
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
        >: HasProbabilityToReturnSeed<vector<T, allocator<T>>, list<TupleI8, allocator<TupleI8>>>,
    {
        *ret.m() = {
            rt::object!(list<TupleI8, allocator<TupleI8>>, t = self.domain.init(prng));
            CopyableAny::new_list(IN_PLACE_TYPE_I8_LIST_TUPLE, t)
        };
    }

    #[inline]
    pub unsafe fn untyped_init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<CopyableAny>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<UntypedDomainConcept>>,
    ) where
        InitTraversalContext<
            MapImpl<
                ArbitraryBytesClosure<T>,
                InRangeImpl<i8>,
                T,
                TupleI8,
                TupleInRangeImpl<InRangeImpl<i8>>,
                vector<T, allocator<T>>,
            >,
        >: rt::Destroy,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        InitTraversalContext<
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
        >: rt::Destroy,
        TraversalContext<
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
        >: FailWithBudgetExceeded,
        DomainBase<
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
        >: ReportBadSeedAndExit<T>,
        MapImpl<
            ArbitraryBytesClosure<T>,
            InRangeImpl<i8>,
            T,
            TupleI8,
            TupleInRangeImpl<InRangeImpl<i8>>,
            vector<T, allocator<T>>,
        >: container_of_impl::ValidateCorpusValue<TupleI8> + HasProbabilityToReturnSeed_2<T, TupleI8>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        DomainBase<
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
        >: ReportBadSeedAndExit<vector<T, allocator<T>>>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: Assign,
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
        >: HasProbabilityToReturnSeed<vector<T, allocator<T>>, list<TupleI8, allocator<TupleI8>>>,
    {
        let mut value_or = rt::room!(StatusOr<list<TupleI8, allocator<TupleI8>>>);
        {
            rt::object!(
                InitTraversalContext<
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
                >,
                t = InitTraversalContext::<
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
                >::passthrough::<UntypedDomainConcept>(ctx)
            );
            self.domain.init_with_traversal_ctx::<StatusOrData_2<TupleI8>>(value_or.p(), prng, t);
        }
        let _value_or = rt::guard(value_or.p());
        if !value_or.ok() {
            {
                rt::object!(Status, t = value_or.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(
            res = list::<TupleI8, allocator<TupleI8>>::construct_move(
                value_or.p().cast::<OperatorBase<list<TupleI8, allocator<TupleI8>>>>().value()
            )
        );
        ret.construct_from_value(Ptr::to(&mut rt::scoped(CopyableAny::new_list(IN_PLACE_TYPE_I8_LIST_TUPLE, res)).0));
    }

    #[inline]
    pub unsafe fn typed_from_value(&self, ret: Ptr<OptionalCopyableAny>, v: Ptr<vector<T, allocator<T>>>) {
        rt::object!(OptionalI8List, mut c = self.domain.from_value(v));
        if c.to_bool() {
            *ret.m() = {
                OptionalCopyableAny::from_value(Ptr::to(
                    &mut rt::scoped(CopyableAny::new_list(IN_PLACE_TYPE_I8_LIST_TUPLE, c.deref_move())).0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
        }
    }

    #[inline]
    pub unsafe fn untyped_get_random_corpus_value(&self, ret: Ptr<CopyableAny>, prng: BitGenRef)
    where
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        DomainBase<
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
        >: ReportBadSeedAndExit<T>,
        MapImpl<
            ArbitraryBytesClosure<T>,
            InRangeImpl<i8>,
            T,
            TupleI8,
            TupleInRangeImpl<InRangeImpl<i8>>,
            vector<T, allocator<T>>,
        >: container_of_impl::ValidateCorpusValue<TupleI8>
            + HasProbabilityToReturnSeed_2<T, TupleI8>
            + container_of_impl::Mutate<TupleI8>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        DomainBase<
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
        >: ReportBadSeedAndExit<vector<T, allocator<T>>>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: Assign,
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
        >: HasProbabilityToReturnSeed<vector<T, allocator<T>>, list<TupleI8, allocator<TupleI8>>>,
    {
        *ret.m() = {
            rt::object!(list<TupleI8, allocator<TupleI8>>, t = self.domain.get_random_corpus_value::<(), (), (), false, 0>(prng));
            CopyableAny::new_list(IN_PLACE_TYPE_I8_LIST_TUPLE, t)
        };
    }

    #[inline]
    pub unsafe fn untyped_parse_corpus(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) {
        rt::object!(OptionalI8List, mut res = self.domain.parse_corpus(obj));
        if res.to_bool() {
            *ret.m() = {
                OptionalCopyableAny::from_value(Ptr::to(
                    &mut rt::scoped(CopyableAny::new_list(IN_PLACE_TYPE_I8_LIST_TUPLE, res.deref_move())).0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    DomainModel<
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
    >
{
    #[inline]
    pub unsafe fn untyped_init(&self, ret: Ptr<CopyableAny>, prng: BitGenRef)
    where
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        IntegralPrinter: PrintUserValueI32<T>,
        MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >: container_of_impl::ValidateCorpusValue<TupleI8Variant> + HasProbabilityToReturnSeed_6,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        DomainBase<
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
        >: ReportBadSeedAndExit<vector<T, allocator<T>>>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: Assign,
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
        >: HasProbabilityToReturnSeed<vector<T, allocator<T>>, list<TupleI8Variant, allocator<TupleI8Variant>>>,
    {
        *ret.m() = {
            rt::object!(list<TupleI8Variant, allocator<TupleI8Variant>>, t = self.domain.init(prng));
            CopyableAny::new_list(IN_PLACE_TYPE_I8_LIST_VARIANT, t)
        };
    }

    #[inline]
    pub unsafe fn untyped_init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<CopyableAny>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<UntypedDomainConcept>>,
    ) where
        InitTraversalContext<
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                TupleI8Variant,
                TupleOneOfImpl<OneOfImplI8>,
                vector<T, allocator<T>>,
            >,
        >: rt::Destroy,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        InitTraversalContext<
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
        >: rt::Destroy,
        TraversalContext<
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
        >: FailWithBudgetExceeded,
        IntegralPrinter: PrintUserValueI32<T>,
        MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >: container_of_impl::ValidateCorpusValue<TupleI8Variant> + HasProbabilityToReturnSeed_6,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        DomainBase<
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
        >: ReportBadSeedAndExit<vector<T, allocator<T>>>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: Assign,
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
        >: HasProbabilityToReturnSeed<vector<T, allocator<T>>, list<TupleI8Variant, allocator<TupleI8Variant>>>,
    {
        let mut value_or = rt::room!(StatusOr<list<TupleI8Variant, allocator<TupleI8Variant>>>);
        {
            rt::object!(
                InitTraversalContext<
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
                >,
                t = InitTraversalContext::<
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
                >::passthrough::<UntypedDomainConcept>(ctx)
            );
            self.domain.init_with_traversal_ctx::<StatusOrData<TupleI8Variant>>(value_or.p(), prng, t);
        }
        let _value_or = rt::guard(value_or.p());
        if !value_or.ok() {
            {
                rt::object!(Status, t = value_or.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        rt::object!(
            res = list::<TupleI8Variant, allocator<TupleI8Variant>>::construct_move(
                value_or.p().cast::<OperatorBase<list<TupleI8Variant, allocator<TupleI8Variant>>>>().value()
            )
        );
        ret.construct_from_value(Ptr::to(&mut rt::scoped(CopyableAny::new_list(IN_PLACE_TYPE_I8_LIST_VARIANT, res)).0));
    }

    #[inline]
    pub unsafe fn typed_from_value(&self, ret: Ptr<OptionalCopyableAny>, v: Ptr<vector<T, allocator<T>>>) {
        rt::object!(OptionalI8TupleList, mut c = self.domain.from_value(v));
        if c.to_bool() {
            *ret.m() = {
                OptionalCopyableAny::from_value(Ptr::to(
                    &mut rt::scoped(CopyableAny::new_list(IN_PLACE_TYPE_I8_LIST_VARIANT, c.deref_move())).0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
        }
    }

    #[inline]
    pub unsafe fn untyped_get_random_corpus_value(&self, ret: Ptr<CopyableAny>, prng: BitGenRef)
    where
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        IntegralPrinter: PrintUserValueI32<T>,
        MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >: container_of_impl::ValidateCorpusValue<TupleI8Variant>
            + HasProbabilityToReturnSeed_6
            + container_of_impl::Mutate<TupleI8Variant>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        DomainBase<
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
        >: ReportBadSeedAndExit<vector<T, allocator<T>>>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: Assign,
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
        >: HasProbabilityToReturnSeed<vector<T, allocator<T>>, list<TupleI8Variant, allocator<TupleI8Variant>>>,
    {
        *ret.m() = {
            rt::object!(list<TupleI8Variant, allocator<TupleI8Variant>>, t = self.domain.get_random_corpus_value::<(), (), (), false, 0>(prng));
            CopyableAny::new_list(IN_PLACE_TYPE_I8_LIST_VARIANT, t)
        };
    }

    #[inline]
    pub unsafe fn untyped_parse_corpus(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) {
        rt::object!(OptionalI8TupleList, mut res = self.domain.parse_corpus(obj));
        if res.to_bool() {
            *ret.m() = {
                OptionalCopyableAny::from_value(Ptr::to(
                    &mut rt::scoped(CopyableAny::new_list(IN_PLACE_TYPE_I8_LIST_VARIANT, res.deref_move())).0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<D: Copy> DomainModel<D, i8> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_init_with_traversal_ctx_2(
        &self,
        ret: Ptr<StatusOr<CopyableAny>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<UntypedDomainConcept>>,
    ) where
        InitTraversalContext<D>: rt::Destroy,
        DomainBase<D, i8, i8, vector<i8, allocator<i8>>, vector<i8, allocator<i8>>>:
            aggregate_of_impl::InitWithTraversalCtx<i8, StatusOrData_2<i8>, InitTraversalContext<D>>,
    {
        let mut value_or = rt::room!(StatusOr<i8, StatusOrData_2<i8>>);
        {
            rt::object!(
                InitTraversalContext<D>,
                t = InitTraversalContext::<D>::passthrough::<UntypedDomainConcept>(ctx)
            );
            <DomainBase<D, i8, i8, vector<i8, allocator<i8>>, vector<i8, allocator<i8>>> as aggregate_of_impl::InitWithTraversalCtx<i8, StatusOrData_2<i8>, InitTraversalContext<D>>>::init_with_traversal_ctx(&self.domain.p().cast::<DomainBase<D, i8, i8, vector<i8, allocator<i8>>, vector<i8, allocator<i8>>>>(), value_or.p(), prng, t);
        }
        let _value_or = rt::guard(value_or.p());
        if !value_or.ok() {
            {
                rt::object!(Status, t = value_or.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        let res = *value_or.p().cast::<OperatorBase<i8>>().value_2();
        ret.construct_from_value(Ptr::to(&mut rt::scoped(CopyableAny::new(IN_PLACE_TYPE_I8, res)).0));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn typed_from_value_i8(&self, ret: Ptr<OptionalCopyableAny>, v: Ptr<i8>) {
        let c = self
            .domain
            .p()
            .cast::<DomainBase<D, i8, i8, vector<i8, allocator<i8>>, vector<i8, allocator<i8>>>>()
            .from_value(*v);
        if c.to_bool() {
            *ret.m() = {
                OptionalCopyableAny::from_value(Ptr::to(
                    &mut rt::scoped(CopyableAny::new(IN_PLACE_TYPE_I8, *c.deref_move())).0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_parse_corpus_2(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) {
        let res = self
            .domain
            .p()
            .cast::<DomainBase<D, i8, i8, vector<i8, allocator<i8>>, vector<i8, allocator<i8>>>>()
            .parse_corpus(obj);
        if res.to_bool() {
            *ret.m() = {
                OptionalCopyableAny::from_value(Ptr::to(
                    &mut rt::scoped(CopyableAny::new(IN_PLACE_TYPE_I8, *res.deref_move())).0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<D: Copy> DomainModel<D, i32> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_init_with_traversal_ctx_2(
        &self,
        ret: Ptr<StatusOr<CopyableAny>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<UntypedDomainConcept>>,
    ) where
        InitTraversalContext<D>: rt::Destroy,
        DomainBase<D, i32, i32, vector<i32, allocator<i32>>, vector<i32, allocator<i32>>>:
            aggregate_of_impl::InitWithTraversalCtx<i32, StatusOrData<i32>, InitTraversalContext<D>>,
    {
        let mut value_or = rt::room!(StatusOr<i32>);
        {
            rt::object!(
                InitTraversalContext<D>,
                t = InitTraversalContext::<D>::passthrough::<UntypedDomainConcept>(ctx)
            );
            <DomainBase<D, i32, i32, vector<i32, allocator<i32>>, vector<i32, allocator<i32>>> as aggregate_of_impl::InitWithTraversalCtx<i32, StatusOrData<i32>, InitTraversalContext<D>>>::init_with_traversal_ctx(&self.domain.p().cast::<DomainBase<D, i32, i32, vector<i32, allocator<i32>>, vector<i32, allocator<i32>>>>(), value_or.p(), prng, t);
        }
        let _value_or = rt::guard(value_or.p());
        if !value_or.ok() {
            {
                rt::object!(Status, t = value_or.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        let res = *value_or.p().cast::<OperatorBase<i32>>().value();
        ret.construct_from_value(Ptr::to(&mut rt::scoped(CopyableAny::new(IN_PLACE_TYPE_I32, res)).0));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn typed_from_value_i32(&self, ret: Ptr<OptionalCopyableAny>, v: Ptr<i32>) {
        let c = self
            .domain
            .p()
            .cast::<DomainBase<D, i32, i32, vector<i32, allocator<i32>>, vector<i32, allocator<i32>>>>()
            .from_value(*v);
        if c.to_bool() {
            *ret.m() = {
                OptionalCopyableAny::from_value(Ptr::to(
                    &mut rt::scoped(CopyableAny::new(IN_PLACE_TYPE_I32, *c.deref_move())).0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_parse_corpus_2(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) {
        let res = self
            .domain
            .p()
            .cast::<DomainBase<D, i32, i32, vector<i32, allocator<i32>>, vector<i32, allocator<i32>>>>()
            .parse_corpus(obj);
        if res.to_bool() {
            *ret.m() = {
                OptionalCopyableAny::from_value(Ptr::to(
                    &mut rt::scoped(CopyableAny::new(IN_PLACE_TYPE_I32, *res.deref_move())).0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<D: Copy> DomainModel<D, u8> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_init_with_traversal_ctx_2(
        &self,
        ret: Ptr<StatusOr<CopyableAny>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<UntypedDomainConcept>>,
    ) where
        InitTraversalContext<D>: rt::Destroy,
        DomainBase<D, u8, u8, vector<u8, allocator<u8>>, vector<u8, allocator<u8>>>:
            aggregate_of_impl::InitWithTraversalCtx<u8, StatusOrData_2<u8>, InitTraversalContext<D>>,
    {
        let mut value_or = rt::room!(StatusOr<u8, StatusOrData_2<u8>>);
        {
            rt::object!(
                InitTraversalContext<D>,
                t = InitTraversalContext::<D>::passthrough::<UntypedDomainConcept>(ctx)
            );
            <DomainBase<D, u8, u8, vector<u8, allocator<u8>>, vector<u8, allocator<u8>>> as aggregate_of_impl::InitWithTraversalCtx<u8, StatusOrData_2<u8>, InitTraversalContext<D>>>::init_with_traversal_ctx(&self.domain.p().cast::<DomainBase<D, u8, u8, vector<u8, allocator<u8>>, vector<u8, allocator<u8>>>>(), value_or.p(), prng, t);
        }
        let _value_or = rt::guard(value_or.p());
        if !value_or.ok() {
            {
                rt::object!(Status, t = value_or.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        let res = *value_or.p().cast::<OperatorBase<u8>>().value_2();
        ret.construct_from_value(Ptr::to(&mut rt::scoped(CopyableAny::new(IN_PLACE_TYPE_U8, res)).0));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn typed_from_value_u8(&self, ret: Ptr<OptionalCopyableAny>, v: Ptr<u8>) {
        let c = self
            .domain
            .p()
            .cast::<DomainBase<D, u8, u8, vector<u8, allocator<u8>>, vector<u8, allocator<u8>>>>()
            .from_value(*v);
        if c.to_bool() {
            *ret.m() = {
                OptionalCopyableAny::from_value(Ptr::to(
                    &mut rt::scoped(CopyableAny::new(IN_PLACE_TYPE_U8, *c.deref_move())).0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_parse_corpus_2(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) {
        let res = self
            .domain
            .p()
            .cast::<DomainBase<D, u8, u8, vector<u8, allocator<u8>>, vector<u8, allocator<u8>>>>()
            .parse_corpus(obj);
        if res.to_bool() {
            *ret.m() = {
                OptionalCopyableAny::from_value(Ptr::to(
                    &mut rt::scoped(CopyableAny::new(IN_PLACE_TYPE_U8, *res.deref_move())).0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<D: Copy> DomainModel<D, u32> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_init_with_traversal_ctx_2(
        &self,
        ret: Ptr<StatusOr<CopyableAny>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<UntypedDomainConcept>>,
    ) where
        InitTraversalContext<D>: rt::Destroy,
        DomainBase<D, u32, u32, vector<u32, allocator<u32>>, vector<u32, allocator<u32>>>:
            aggregate_of_impl::InitWithTraversalCtx<u32, StatusOrData<u32>, InitTraversalContext<D>>,
    {
        let mut value_or = rt::room!(StatusOr<u32>);
        {
            rt::object!(
                InitTraversalContext<D>,
                t = InitTraversalContext::<D>::passthrough::<UntypedDomainConcept>(ctx)
            );
            <DomainBase<D, u32, u32, vector<u32, allocator<u32>>, vector<u32, allocator<u32>>> as aggregate_of_impl::InitWithTraversalCtx<u32, StatusOrData<u32>, InitTraversalContext<D>>>::init_with_traversal_ctx(&self.domain.p().cast::<DomainBase<D, u32, u32, vector<u32, allocator<u32>>, vector<u32, allocator<u32>>>>(), value_or.p(), prng, t);
        }
        let _value_or = rt::guard(value_or.p());
        if !value_or.ok() {
            {
                rt::object!(Status, t = value_or.status_move());
                ret.construct_from_status(t);
            }
            return;
        }
        let res = *value_or.p().cast::<OperatorBase<u32>>().value();
        ret.construct_from_value(Ptr::to(&mut rt::scoped(CopyableAny::new(IN_PLACE_TYPE_U32, res)).0));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn typed_from_value_u32(&self, ret: Ptr<OptionalCopyableAny>, v: Ptr<u32>) {
        let c = self
            .domain
            .p()
            .cast::<DomainBase<D, u32, u32, vector<u32, allocator<u32>>, vector<u32, allocator<u32>>>>()
            .from_value(*v);
        if c.to_bool() {
            *ret.m() = {
                OptionalCopyableAny::from_value(Ptr::to(
                    &mut rt::scoped(CopyableAny::new(IN_PLACE_TYPE_U32, *c.deref_move())).0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn untyped_parse_corpus_2(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) {
        let res = self
            .domain
            .p()
            .cast::<DomainBase<D, u32, u32, vector<u32, allocator<u32>>, vector<u32, allocator<u32>>>>()
            .parse_corpus(obj);
        if res.to_bool() {
            *ret.m() = {
                OptionalCopyableAny::from_value(Ptr::to(
                    &mut rt::scoped(CopyableAny::new(IN_PLACE_TYPE_U32, *res.deref_move())).0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAny::from_nullopt_t(NULLOPT);
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>
    DomainModel<AggregateOfImpl4<T, N, U, V, W, X, tuple_4<Y, Z, T2, T2_2>>, T>
{
    #[inline]
    pub unsafe fn typed_get_value_copyable_any(&self, v: Ptr<CopyableAny>) -> T
    where
        AggregateOfImplGetValueClosure<
            AggregateOfImpl4<T, N, U, V, W, X, tuple_4<Y, Z, T2, T2_2>>,
            tuple_4<Y, Z, T2, T2_2>,
        >: CallWith3Values_6<T>,
        tuple_4<Y, Z, T2, T2_2>: TypeId,
    {
        self.domain.get_value(v.get_as::<tuple_4<Y, Z, T2, T2_2>>())
    }

    #[inline]
    pub unsafe fn untyped_serialize_corpus_copyable_any(&self, ret: Ptr<IRObject>, v: Ptr<CopyableAny>)
    where
        SerializeWithDomainTupleClosure<tuple_4<U, V, W, X>, tuple_4<Y, Z, T2, T2_2>>: CallWith3Values_7,
        tuple_4<Y, Z, T2, T2_2>: TypeId,
    {
        self.domain.serialize_corpus(ret, v.get_as::<tuple_4<Y, Z, T2, T2_2>>());
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>
    DomainModel<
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
    >
{
    #[inline]
    pub unsafe fn typed_get_value_copyable_any_3(&self, ret: Ptr<tuple_4<T, T, U, V>>, v: Ptr<CopyableAny>)
    where
        AggregateOfImpl4<
            tuple_4<T, T, U, V>,
            { RequireCustomCorpusType::No as i32 },
            W,
            W,
            X,
            Y,
            tuple_4<Z, Z, T2, T2_2>,
        >: GetValueI32<T, U, V, Z, T2, T2_2>,
        tuple_4<Z, Z, T2, T2_2>: TypeId,
    {
        <AggregateOfImpl4<
            tuple_4<T, T, U, V>,
            { RequireCustomCorpusType::No as i32 },
            W,
            W,
            X,
            Y,
            tuple_4<Z, Z, T2, T2_2>,
        > as GetValueI32<T, U, V, Z, T2, T2_2>>::get_value(
            &self.domain, ret, v.get_as::<tuple_4<Z, Z, T2, T2_2>>()
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy>
    DomainModel<AggregateOfImpl1<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W>, T>
{
    #[inline]
    pub unsafe fn typed_get_value_copyable_any_3(&self, v: Ptr<CopyableAny>) -> T
    where
        AggregateOfImplGetValueClosure<AggregateOfImpl1<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W>, V>:
            Call_14<T>,
        V: TypeId,
    {
        self.domain.get_value(v.get_as::<V>())
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> DomainModel<MapImpl<T, U, V, W, X>, V> {
    #[inline]
    pub unsafe fn typed_get_value_copyable_any_3<Y: Copy>(&self, ret: Ptr<V>, v: Ptr<CopyableAny>)
    where
        MapImplGetValueClosure<MapImpl<T, U, V, W, X>, W>: Call_7<V, Y>,
        W: TypeId,
    {
        self.domain.get_value_2::<Y>(ret, v.get_as::<W>());
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy>
    DomainModel<
        AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, ArbitraryImpl<i32>, ArbitraryImpl<i32>, U, V>,
        T,
    >
{
    #[inline]
    pub unsafe fn untyped_serialize_corpus_copyable_any_3(&self, ret: Ptr<IRObject>, v: Ptr<CopyableAny>)
    where
        Ptr<IRObject>: Apply<FromCorpusClosure<T>, T, Ptr<T>, 0, 0>,
        T: TypeId,
    {
        self.domain.serialize_corpus_2(ret, v.get_as::<T>());
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> DomainModel<AggregateOfImpl1<T, { RequireCustomCorpusType::No as i32 }, U, T, V>, T> {
    #[inline]
    pub unsafe fn untyped_serialize_corpus_copyable_any_3(&self, ret: Ptr<IRObject>, v: Ptr<CopyableAny>)
    where
        Ptr<IRObject>: Apply<FromCorpusClosure<T>, T, Ptr<T>, 0, 0>,
        T: TypeId,
    {
        self.domain.serialize_corpus_2(ret, v.get_as::<T>());
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    DomainModel<
        AggregateOfImpl<
            T,
            { RequireCustomCorpusType::No as i32 },
            SequenceContainerOfImpl<
                U,
                InRangeImpl<V>,
                U,
                ContainerDictionary<U>,
                optional<
                    DictionaryEntry<U>,
                    __optional_move_base<DictionaryEntry<U>, __optional_destruct_base<DictionaryEntry<U>>>,
                >,
            >,
            W,
            T,
            X,
        >,
        T,
    >
{
    #[inline]
    pub unsafe fn untyped_serialize_corpus_copyable_any_3(&self, ret: Ptr<IRObject>, v: Ptr<CopyableAny>)
    where
        Ptr<IRObject>: Apply<FromCorpusClosure<T>, T, Ptr<T>, 0, 0>,
        T: TypeId,
    {
        self.domain.serialize_corpus_2(ret, v.get_as::<T>());
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainModelVtable<D, T, U, V, W, X> {
    pub destroy: unsafe fn(*mut T),
    pub delete: unsafe fn(*mut T),
    pub untyped_clone: unsafe fn(*const T) -> unique_ptr<UntypedDomainConcept, default_delete<UntypedDomainConcept>>,
    pub untyped_init: unsafe fn(*mut CopyableAny, *mut T, BitGenRef),
    pub untyped_init_with_traversal_ctx:
        unsafe fn(*mut StatusOr<CopyableAny>, *mut T, BitGenRef, *mut InitTraversalContext<UntypedDomainConcept>),
    pub untyped_mutate: unsafe fn(*mut T, *mut CopyableAny, BitGenRef, *const MutationMetadata, bool),
    pub untyped_update_memory_dictionary: unsafe fn(*mut T, *const CopyableAny, *const TablesOfRecentCompares),
    pub untyped_parse_corpus: unsafe fn(*mut OptionalCopyableAny, *const T, *const IRObject),
    pub untyped_validate_corpus_value: unsafe fn(*mut Status, *const T, *const CopyableAny),
    pub untyped_serialize_corpus: unsafe fn(*mut IRObject, *const T, *const CopyableAny),
    pub untyped_count_number_of_fields: unsafe fn(*mut T, *mut CopyableAny) -> usize,
    pub untyped_mutate_selected_field:
        unsafe fn(*mut T, *mut CopyableAny, BitGenRef, *const MutationMetadata, bool, usize) -> usize,
    pub untyped_get_random_corpus_value: unsafe fn(*mut CopyableAny, *mut T, BitGenRef),
    pub untyped_get_value: unsafe fn(*mut MoveOnlyAny, *const T, *const CopyableAny),
    pub untyped_print_corpus_value: unsafe fn(*const T, *const CopyableAny, FormatRawSink, i32),
    pub untyped_print_formatted_aggregate_value: unsafe fn(
        *const T,
        *const CopyableAny,
        FormatRawSink,
        i32,
        string_view,
        string_view,
        FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    ),
    pub typed_clone: unsafe fn(*const T) -> U,
    pub typed_get_random_value: V,
    pub typed_get_value: W,
    pub typed_from_value: unsafe fn(*mut OptionalCopyableAny, *const T, *const X),
    pub _of: PhantomData<D>,
}

#[cfg(feature = "unittests")]
pub type DomainModelVtableValueIndirectDomain = DomainModelVtable<
    IndirectDomain,
    DomainModel<IndirectDomain, Value>,
    UniquePtrValueTypedDomainConcept,
    unsafe fn(*mut Value, *mut DomainModel<IndirectDomain, Value>, BitGenRef),
    unsafe fn(*mut Value, *const DomainModel<IndirectDomain, Value>, *const CopyableAny),
    Value,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableValueOwningDomain = DomainModelVtable<
    OwningDomain,
    DomainModel<OwningDomain, Value>,
    UniquePtrValueTypedDomainConcept,
    unsafe fn(*mut Value, *mut DomainModel<OwningDomain, Value>, BitGenRef),
    unsafe fn(*mut Value, *const DomainModel<OwningDomain, Value>, *const CopyableAny),
    Value,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableI32Array = DomainModelVtable<
    AggregateOfImplI32ArbitraryImpl,
    DomainModel<AggregateOfImplI32ArbitraryImpl, array<i32, 4>>,
    UniquePtrI32ArrayTypedDomainConcept,
    unsafe fn(*mut DomainModel<AggregateOfImplI32ArbitraryImpl, array<i32, 4>>, BitGenRef) -> array<i32, 4>,
    unsafe fn(*const DomainModel<AggregateOfImplI32ArbitraryImpl, array<i32, 4>>, *const CopyableAny) -> array<i32, 4>,
    array<i32, 4>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableU8AggregateOfImpl = DomainModelVtable<
    AggregateOfImplU8InRangeImplU8,
    DomainModel<AggregateOfImplU8InRangeImplU8, array<u8, 16>>,
    UniquePtrU8Array,
    unsafe fn(*mut DomainModel<AggregateOfImplU8InRangeImplU8, array<u8, 16>>, BitGenRef) -> array<u8, 16>,
    unsafe fn(*const DomainModel<AggregateOfImplU8InRangeImplU8, array<u8, 16>>, *const CopyableAny) -> array<u8, 16>,
    array<u8, 16>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableSimd128AggregateOfImpl2 = DomainModelVtable<
    AggregateOfImplSimd128,
    DomainModel<AggregateOfImplSimd128, array<Simd128, 2>>,
    UniquePtrSimd128DefaultDelete2,
    unsafe fn(*mut DomainModel<AggregateOfImplSimd128, array<Simd128, 2>>, BitGenRef) -> array<Simd128, 2>,
    unsafe fn(*const DomainModel<AggregateOfImplSimd128, array<Simd128, 2>>, *const CopyableAny) -> array<Simd128, 2>,
    array<Simd128, 2>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableSimd128AggregateOfImplSimd128 = DomainModelVtable<
    AggregateOfImplSimd128DomainSimd128,
    DomainModel<AggregateOfImplSimd128DomainSimd128, array<Simd128, 3>>,
    UniquePtrSimd128DefaultDelete3,
    unsafe fn(*mut DomainModel<AggregateOfImplSimd128DomainSimd128, array<Simd128, 3>>, BitGenRef) -> array<Simd128, 3>,
    unsafe fn(
        *const DomainModel<AggregateOfImplSimd128DomainSimd128, array<Simd128, 3>>,
        *const CopyableAny,
    ) -> array<Simd128, 3>,
    array<Simd128, 3>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableSimd128AggregateOfImplSimd128Domain = DomainModelVtable<
    AggregateOfImplSimd128DomainSimd128Domain,
    DomainModel<AggregateOfImplSimd128DomainSimd128Domain, array<Simd128, 4>>,
    UniquePtrSimd128DefaultDelete4,
    unsafe fn(
        *mut DomainModel<AggregateOfImplSimd128DomainSimd128Domain, array<Simd128, 4>>,
        BitGenRef,
    ) -> array<Simd128, 4>,
    unsafe fn(
        *const DomainModel<AggregateOfImplSimd128DomainSimd128Domain, array<Simd128, 4>>,
        *const CopyableAny,
    ) -> array<Simd128, 4>,
    array<Simd128, 4>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableStringPair = DomainModelVtable<
    AggregateOfImplStringValue,
    DomainModel<AggregateOfImplStringValue, pair<string, Value>>,
    UniquePtrStringPairTypedDomainConcept,
    unsafe fn(*mut pair<string, Value>, *mut DomainModel<AggregateOfImplStringValue, pair<string, Value>>, BitGenRef),
    unsafe fn(
        *mut pair<string, Value>,
        *const DomainModel<AggregateOfImplStringValue, pair<string, Value>>,
        *const CopyableAny,
    ),
    pair<string, Value>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableI32TupleBool = DomainModelVtable<
    AggregateOfImplU8SequenceContainerOfImplBool,
    DomainModel<AggregateOfImplU8SequenceContainerOfImplBool, TupleI32I32U8Allocator>,
    UniquePtrI32TupleTypedDomainConceptBool,
    unsafe fn(
        *mut TupleI32I32U8Allocator,
        *mut DomainModel<AggregateOfImplU8SequenceContainerOfImplBool, TupleI32I32U8Allocator>,
        BitGenRef,
    ),
    unsafe fn(
        *mut TupleI32I32U8Allocator,
        *const DomainModel<AggregateOfImplU8SequenceContainerOfImplBool, TupleI32I32U8Allocator>,
        *const CopyableAny,
    ),
    TupleI32I32U8Allocator,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableI32TupleI32 = DomainModelVtable<
    AggregateOfImplU8SequenceContainerOfImplI32,
    DomainModel<AggregateOfImplU8SequenceContainerOfImplI32, TupleI32I32U8>,
    UniquePtrI32TupleTypedDomainConceptI32,
    unsafe fn(
        *mut TupleI32I32U8,
        *mut DomainModel<AggregateOfImplU8SequenceContainerOfImplI32, TupleI32I32U8>,
        BitGenRef,
    ),
    unsafe fn(
        *mut TupleI32I32U8,
        *const DomainModel<AggregateOfImplU8SequenceContainerOfImplI32, TupleI32I32U8>,
        *const CopyableAny,
    ),
    TupleI32I32U8,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableI32Tuple = DomainModelVtable<
    AggregateOfImplI32,
    DomainModel<AggregateOfImplI32, tuple_1_2>,
    UniquePtrI32TupleTypedDomainConcept,
    unsafe fn(*mut DomainModel<AggregateOfImplI32, tuple_1_2>, BitGenRef) -> tuple_1_2,
    unsafe fn(*const DomainModel<AggregateOfImplI32, tuple_1_2>, *const CopyableAny) -> tuple_1_2,
    tuple_1_2,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableSimd128Tuple = DomainModelVtable<
    AggregateOfImplI32InRangeImplSimd128,
    DomainModel<AggregateOfImplI32InRangeImplSimd128, TupleSimd128ArraySimd128>,
    UniquePtrSimd128TypedDomainConcept,
    unsafe fn(
        *mut DomainModel<AggregateOfImplI32InRangeImplSimd128, TupleSimd128ArraySimd128>,
        BitGenRef,
    ) -> TupleSimd128ArraySimd128,
    unsafe fn(
        *const DomainModel<AggregateOfImplI32InRangeImplSimd128, TupleSimd128ArraySimd128>,
        *const CopyableAny,
    ) -> TupleSimd128ArraySimd128,
    TupleSimd128ArraySimd128,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableI32SetTuple = DomainModelVtable<
    AggregateOfImplI32Set,
    DomainModel<AggregateOfImplI32Set, TupleI32Set>,
    UniquePtrI32SetTypedDomainConcept,
    unsafe fn(*mut TupleI32Set, *mut DomainModel<AggregateOfImplI32Set, TupleI32Set>, BitGenRef),
    unsafe fn(*mut TupleI32Set, *const DomainModel<AggregateOfImplI32Set, TupleI32Set>, *const CopyableAny),
    TupleI32Set,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableStringTupleStringSequenceContainerOfImpl = DomainModelVtable<
    AggregateOfImplStringStringSequenceContainerOfImpl,
    DomainModel<AggregateOfImplStringStringSequenceContainerOfImpl, TupleStringBasicStringString>,
    UniquePtrStringTupleTypedDomainConceptString,
    unsafe fn(
        *mut TupleStringBasicStringString,
        *mut DomainModel<AggregateOfImplStringStringSequenceContainerOfImpl, TupleStringBasicStringString>,
        BitGenRef,
    ),
    unsafe fn(
        *mut TupleStringBasicStringString,
        *const DomainModel<AggregateOfImplStringStringSequenceContainerOfImpl, TupleStringBasicStringString>,
        *const CopyableAny,
    ),
    TupleStringBasicStringString,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableStringTuplePatternNodeU8 = DomainModelVtable<
    AggregateOfImplU8Domain,
    DomainModel<AggregateOfImplU8Domain, TupleStringBasicStringFlagsU8>,
    UniquePtrStringTupleTypedDomainConceptU8,
    unsafe fn(
        *mut TupleStringBasicStringFlagsU8,
        *mut DomainModel<AggregateOfImplU8Domain, TupleStringBasicStringFlagsU8>,
        BitGenRef,
    ),
    unsafe fn(
        *mut TupleStringBasicStringFlagsU8,
        *const DomainModel<AggregateOfImplU8Domain, TupleStringBasicStringFlagsU8>,
        *const CopyableAny,
    ),
    TupleStringBasicStringFlagsU8,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableStringTuplePatternNodeU16 = DomainModelVtable<
    AggregateOfImplU16,
    DomainModel<AggregateOfImplU16, TupleStringBasicStringFlagsU16>,
    UniquePtrStringTupleTypedDomainConceptU16,
    unsafe fn(
        *mut TupleStringBasicStringFlagsU16,
        *mut DomainModel<AggregateOfImplU16, TupleStringBasicStringFlagsU16>,
        BitGenRef,
    ),
    unsafe fn(
        *mut TupleStringBasicStringFlagsU16,
        *const DomainModel<AggregateOfImplU16, TupleStringBasicStringFlagsU16>,
        *const CopyableAny,
    ),
    TupleStringBasicStringFlagsU16,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableStringTupleStringArbitraryImpl = DomainModelVtable<
    AggregateOfImplStringStringBasicString,
    DomainModel<AggregateOfImplStringStringBasicString, TupleStringBasicStringI8>,
    UniquePtrStringTupleTypedDomainConceptI8,
    unsafe fn(
        *mut TupleStringBasicStringI8,
        *mut DomainModel<AggregateOfImplStringStringBasicString, TupleStringBasicStringI8>,
        BitGenRef,
    ),
    unsafe fn(
        *mut TupleStringBasicStringI8,
        *const DomainModel<AggregateOfImplStringStringBasicString, TupleStringBasicStringI8>,
        *const CopyableAny,
    ),
    TupleStringBasicStringI8,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableStringTupleFn = DomainModelVtable<
    AggregateOfImplFn,
    DomainModel<AggregateOfImplFn, TupleStringBasicStringI8>,
    UniquePtrStringTupleTypedDomainConceptI8,
    unsafe fn(*mut TupleStringBasicStringI8, *mut DomainModel<AggregateOfImplFn, TupleStringBasicStringI8>, BitGenRef),
    unsafe fn(
        *mut TupleStringBasicStringI8,
        *const DomainModel<AggregateOfImplFn, TupleStringBasicStringI8>,
        *const CopyableAny,
    ),
    TupleStringBasicStringI8,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableI32VectorTuple = DomainModelVtable<
    AggregateOfImplI32Vector,
    DomainModel<AggregateOfImplI32Vector, TupleI32VectorI32>,
    UniquePtrI32VectorTuple_2,
    unsafe fn(*mut TupleI32VectorI32, *mut DomainModel<AggregateOfImplI32Vector, TupleI32VectorI32>, BitGenRef),
    unsafe fn(
        *mut TupleI32VectorI32,
        *const DomainModel<AggregateOfImplI32Vector, TupleI32VectorI32>,
        *const CopyableAny,
    ),
    TupleI32VectorI32,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableModuleTuple = DomainModelVtable<
    AggregateOfImplModule,
    DomainModel<AggregateOfImplModule, TupleModule>,
    UniquePtrModuleTypedDomainConcept,
    unsafe fn(*mut TupleModule, *mut DomainModel<AggregateOfImplModule, TupleModule>, BitGenRef),
    unsafe fn(*mut TupleModule, *const DomainModel<AggregateOfImplModule, TupleModule>, *const CopyableAny),
    TupleModule,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableWasmOpcodeTupleBool = DomainModelVtable<
    AggregateOfImplI32InRangeImplWasmOpcode,
    DomainModel<AggregateOfImplI32InRangeImplWasmOpcode, TupleWasmOpcodeBoolSimd128>,
    UniquePtrWasmOpcodeTypedDomainConceptSimd128,
    unsafe fn(
        *mut DomainModel<AggregateOfImplI32InRangeImplWasmOpcode, TupleWasmOpcodeBoolSimd128>,
        BitGenRef,
    ) -> TupleWasmOpcodeBoolSimd128,
    unsafe fn(
        *const DomainModel<AggregateOfImplI32InRangeImplWasmOpcode, TupleWasmOpcodeBoolSimd128>,
        *const CopyableAny,
    ) -> TupleWasmOpcodeBoolSimd128,
    TupleWasmOpcodeBoolSimd128,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableWasmOpcodeTupleWasmOpcode = DomainModelVtable<
    AggregateOfImplFloat32,
    DomainModelWasmOpcodeTuple,
    UniquePtrWasmOpcodeTypedDomainConceptFloat32,
    unsafe fn(*mut DomainModelWasmOpcodeTuple, BitGenRef) -> tuple<WasmOpcode, Float32, Float32>,
    unsafe fn(*const DomainModelWasmOpcodeTuple, *const CopyableAny) -> tuple<WasmOpcode, Float32, Float32>,
    tuple<WasmOpcode, Float32, Float32>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableWasmOpcodeTupleFloat32 = DomainModelVtable<
    AggregateOfImplWasmOpcode,
    DomainModel<AggregateOfImplWasmOpcode, TupleWasmOpcode>,
    UniquePtrWasmOpcodeTypedDomainConcept,
    unsafe fn(*mut DomainModel<AggregateOfImplWasmOpcode, TupleWasmOpcode>, BitGenRef) -> TupleWasmOpcode,
    unsafe fn(*const DomainModel<AggregateOfImplWasmOpcode, TupleWasmOpcode>, *const CopyableAny) -> TupleWasmOpcode,
    TupleWasmOpcode,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableWasmOpcodeTupleFuzzBinopOp = DomainModelVtable<
    AggregateOfImplSimd128DomainFuzzBinopOp,
    DomainModel<AggregateOfImplSimd128DomainFuzzBinopOp, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
    UniquePtrWasmOpcodeTypedDomainConceptFuzzBinopOp,
    unsafe fn(
        *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
        *mut DomainModel<AggregateOfImplSimd128DomainFuzzBinopOp, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
        BitGenRef,
    ),
    unsafe fn(
        *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
        *const DomainModel<AggregateOfImplSimd128DomainFuzzBinopOp, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
        *const CopyableAny,
    ),
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableWasmOpcodeTupleSimd128 = DomainModelVtable<
    AggregateOfImplWasmOpcodeElementOfImplSimd128,
    DomainModel<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeSimd128Simd128>,
    UniquePtrWasmOpcodeTypedDomainConceptU8,
    unsafe fn(
        *mut DomainModel<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeSimd128Simd128>,
        BitGenRef,
    ) -> TupleWasmOpcodeSimd128Simd128,
    unsafe fn(
        *const DomainModel<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeSimd128Simd128>,
        *const CopyableAny,
    ) -> TupleWasmOpcodeSimd128Simd128,
    TupleWasmOpcodeSimd128Simd128,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableWasmOpcodeTupleWasmOpcodeElementOfImpl = DomainModelVtable<
    AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
    DomainModel<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeWasmOpcodeSimd128>,
    UniquePtrWasmOpcodeTypedDomainConceptI32,
    unsafe fn(
        *mut DomainModel<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeWasmOpcodeSimd128>,
        BitGenRef,
    ) -> TupleWasmOpcodeWasmOpcodeSimd128,
    unsafe fn(
        *const DomainModel<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeWasmOpcodeSimd128>,
        *const CopyableAny,
    ) -> TupleWasmOpcodeWasmOpcodeSimd128,
    TupleWasmOpcodeWasmOpcodeSimd128,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableDriverActionSpecAggregateOfImpl = DomainModelVtable<
    AggregateOfImplDriverActionKind,
    DomainModel<AggregateOfImplDriverActionKind, DriverActionSpec>,
    UniquePtrDriverActionSpecTypedDomainConcept,
    unsafe fn(*mut DomainModel<AggregateOfImplDriverActionKind, DriverActionSpec>, BitGenRef) -> DriverActionSpec,
    unsafe fn(
        *const DomainModel<AggregateOfImplDriverActionKind, DriverActionSpec>,
        *const CopyableAny,
    ) -> DriverActionSpec,
    DriverActionSpec,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableEdgeSpecAggregateOfImpl = DomainModelVtable<
    AggregateOfImplU8,
    DomainModel<AggregateOfImplU8, EdgeSpec>,
    UniquePtrEdgeSpecTypedDomainConcept,
    unsafe fn(*mut DomainModel<AggregateOfImplU8, EdgeSpec>, BitGenRef) -> EdgeSpec,
    unsafe fn(*const DomainModel<AggregateOfImplU8, EdgeSpec>, *const CopyableAny) -> EdgeSpec,
    EdgeSpec,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableModuleGraphSpec = DomainModelVtable<
    AggregateOfImplDriverActionSpec,
    DomainModel<AggregateOfImplDriverActionSpec, ModuleGraphSpec>,
    UniquePtrModuleGraphSpecDefaultDelete,
    unsafe fn(*mut ModuleGraphSpec, *mut DomainModel<AggregateOfImplDriverActionSpec, ModuleGraphSpec>, BitGenRef),
    unsafe fn(
        *mut ModuleGraphSpec,
        *const DomainModel<AggregateOfImplDriverActionSpec, ModuleGraphSpec>,
        *const CopyableAny,
    ),
    ModuleGraphSpec,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableSourceModuleSpecAggregateOfImpl = DomainModelVtable<
    AggregateOfImplU8InRangeImplSourceModuleSpec,
    DomainModel<AggregateOfImplU8InRangeImplSourceModuleSpec, SourceModuleSpec>,
    UniquePtrSourceModuleSpecTypedDomainConcept,
    unsafe fn(
        *mut SourceModuleSpec,
        *mut DomainModel<AggregateOfImplU8InRangeImplSourceModuleSpec, SourceModuleSpec>,
        BitGenRef,
    ),
    unsafe fn(
        *mut SourceModuleSpec,
        *const DomainModel<AggregateOfImplU8InRangeImplSourceModuleSpec, SourceModuleSpec>,
        *const CopyableAny,
    ),
    SourceModuleSpec,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableStmtSpecAggregateOfImpl = DomainModelVtable<
    AggregateOfImplOpKind,
    DomainModel<AggregateOfImplOpKind, StmtSpec>,
    UniquePtrStmtSpecTypedDomainConcept,
    unsafe fn(*mut DomainModel<AggregateOfImplOpKind, StmtSpec>, BitGenRef) -> StmtSpec,
    unsafe fn(*const DomainModel<AggregateOfImplOpKind, StmtSpec>, *const CopyableAny) -> StmtSpec,
    StmtSpec,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableThenExportSpec = DomainModelVtable<
    AggregateOfImplU8ArbitraryImpl,
    DomainModel<AggregateOfImplU8ArbitraryImpl, ThenExportSpec>,
    UniquePtrThenExportSpecTypedDomainConcept,
    unsafe fn(*mut DomainModel<AggregateOfImplU8ArbitraryImpl, ThenExportSpec>, BitGenRef) -> ThenExportSpec,
    unsafe fn(*const DomainModel<AggregateOfImplU8ArbitraryImpl, ThenExportSpec>, *const CopyableAny) -> ThenExportSpec,
    ThenExportSpec,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableArrayType = DomainModelVtable<
    AggregateOfImplYes,
    DomainModel<AggregateOfImplYes, ArrayType>,
    UniquePtrArrayTypeTypedDomainConcept,
    unsafe fn(*mut DomainModel<AggregateOfImplYes, ArrayType>, BitGenRef) -> ArrayType,
    unsafe fn(*const DomainModel<AggregateOfImplYes, ArrayType>, *const CopyableAny) -> ArrayType,
    ArrayType,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableFieldTypeAggregateOfImpl = DomainModelVtable<
    AggregateOfImplConstructorOfClosure,
    DomainModel<AggregateOfImplConstructorOfClosure, FieldType>,
    UniquePtrFieldTypeTypedDomainConcept,
    unsafe fn(*mut DomainModel<AggregateOfImplConstructorOfClosure, FieldType>, BitGenRef) -> FieldType,
    unsafe fn(*const DomainModel<AggregateOfImplConstructorOfClosure, FieldType>, *const CopyableAny) -> FieldType,
    FieldType,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableFunctionTypeAggregateOfImpl = DomainModelVtable<
    AggregateOfImplValType,
    DomainModel<AggregateOfImplValType, FunctionType>,
    UniquePtrFunctionTypeDefaultDelete,
    unsafe fn(*mut FunctionType, *mut DomainModel<AggregateOfImplValType, FunctionType>, BitGenRef),
    unsafe fn(*mut FunctionType, *const DomainModel<AggregateOfImplValType, FunctionType>, *const CopyableAny),
    FunctionType,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableModule = DomainModelVtable<
    AggregateOfImplRecursionGroup,
    DomainModel<AggregateOfImplRecursionGroup, Module>,
    UniquePtrModule,
    unsafe fn(*mut Module, *mut DomainModel<AggregateOfImplRecursionGroup, Module>, BitGenRef),
    unsafe fn(*mut Module, *const DomainModel<AggregateOfImplRecursionGroup, Module>, *const CopyableAny),
    Module,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableNumTypeAggregateOfImpl = DomainModelVtable<
    AggregateOfImpl_2,
    DomainModel<AggregateOfImpl_2, NumType>,
    UniquePtrNumTypeDefaultDelete,
    unsafe fn(*mut DomainModel<AggregateOfImpl_2, NumType>, BitGenRef) -> NumType,
    unsafe fn(*const DomainModel<AggregateOfImpl_2, NumType>, *const CopyableAny) -> NumType,
    NumType,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableRecursionGroup = DomainModelVtable<
    AggregateOfImplSubType,
    DomainModel<AggregateOfImplSubType, RecursionGroup>,
    UniquePtrRecursionGroupDefaultDelete,
    unsafe fn(*mut RecursionGroup, *mut DomainModel<AggregateOfImplSubType, RecursionGroup>, BitGenRef),
    unsafe fn(*mut RecursionGroup, *const DomainModel<AggregateOfImplSubType, RecursionGroup>, *const CopyableAny),
    RecursionGroup,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableStructType = DomainModelVtable<
    AggregateOfImplFieldType,
    DomainModel<AggregateOfImplFieldType, StructType>,
    UniquePtrStructTypeTypedDomainConcept,
    unsafe fn(*mut StructType, *mut DomainModel<AggregateOfImplFieldType, StructType>, BitGenRef),
    unsafe fn(*mut StructType, *const DomainModel<AggregateOfImplFieldType, StructType>, *const CopyableAny),
    StructType,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableBoolArbitraryImpl = DomainModelVtable<
    ArbitraryImplBool,
    DomainModel<ArbitraryImplBool, bool>,
    UniquePtrBoolTypedDomainConcept,
    unsafe fn(*mut DomainModel<ArbitraryImplBool, bool>, BitGenRef) -> bool,
    unsafe fn(*const DomainModel<ArbitraryImplBool, bool>, *const CopyableAny) -> bool,
    bool,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableI8ArbitraryImpl = DomainModelVtable<
    ArbitraryImpl<i8>,
    DomainModel<ArbitraryImpl<i8>, i8>,
    UniquePtrI8,
    unsafe fn(*mut DomainModel<ArbitraryImpl<i8>, i8>, BitGenRef) -> i8,
    unsafe fn(*const DomainModel<ArbitraryImpl<i8>, i8>, *const CopyableAny) -> i8,
    i8,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableF64 = DomainModelVtable<
    ArbitraryImplF64,
    DomainModel<ArbitraryImplF64, f64>,
    UniquePtrF64TypedDomainConcept,
    unsafe fn(*mut DomainModel<ArbitraryImplF64, f64>, BitGenRef) -> f64,
    unsafe fn(*const DomainModel<ArbitraryImplF64, f64>, *const CopyableAny) -> f64,
    f64,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableI32ArbitraryImpl = DomainModelVtable<
    ArbitraryImpl<i32>,
    DomainModel<ArbitraryImpl<i32>, i32>,
    UniquePtrI32TypedDomainConcept,
    unsafe fn(*mut DomainModel<ArbitraryImpl<i32>, i32>, BitGenRef) -> i32,
    unsafe fn(*const DomainModel<ArbitraryImpl<i32>, i32>, *const CopyableAny) -> i32,
    i32,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableU8ArbitraryImpl = DomainModelVtable<
    ArbitraryImpl<u8>,
    DomainModel<ArbitraryImpl<u8>, u8>,
    UniquePtrU8TypedDomainConcept,
    unsafe fn(*mut DomainModel<ArbitraryImpl<u8>, u8>, BitGenRef) -> u8,
    unsafe fn(*const DomainModel<ArbitraryImpl<u8>, u8>, *const CopyableAny) -> u8,
    u8,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableU32ArbitraryImpl = DomainModelVtable<
    ArbitraryImpl<u32>,
    DomainModel<ArbitraryImpl<u32>, u32>,
    UniquePtrU32TypedDomainConcept,
    unsafe fn(*mut DomainModel<ArbitraryImpl<u32>, u32>, BitGenRef) -> u32,
    unsafe fn(*const DomainModel<ArbitraryImpl<u32>, u32>, *const CopyableAny) -> u32,
    u32,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableU16ArbitraryImpl = DomainModelVtable<
    ArbitraryImpl<u16>,
    DomainModel<ArbitraryImpl<u16>, u16>,
    UniquePtrU16DefaultDelete,
    unsafe fn(*mut DomainModel<ArbitraryImpl<u16>, u16>, BitGenRef) -> u16,
    unsafe fn(*const DomainModel<ArbitraryImpl<u16>, u16>, *const CopyableAny) -> u16,
    u16,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableStringMap = DomainModelVtable<
    AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>,
    DomainModel<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>, MapValueString>,
    UniquePtrStringMapTypedDomainConcept,
    unsafe fn(
        *mut MapValueString,
        *mut DomainModel<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>, MapValueString>,
        BitGenRef,
    ),
    unsafe fn(
        *mut MapValueString,
        *const DomainModel<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>, MapValueString>,
        *const CopyableAny,
    ),
    MapValueString,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableI32SetAssociativeContainerOfImpl = DomainModelVtable<
    AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>,
    DomainModelI32Set,
    UniquePtrI32SetDefaultDelete,
    unsafe fn(*mut SetI32AllocatorI32, *mut DomainModelI32Set, BitGenRef),
    unsafe fn(*mut SetI32AllocatorI32, *const DomainModelI32Set, *const CopyableAny),
    SetI32AllocatorI32,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableFlag = DomainModelVtable<
    BitFlagCombinationOfImpl,
    DomainModel<BitFlagCombinationOfImpl, Flag>,
    UniquePtrFlagDefaultDelete,
    unsafe fn(*mut DomainModel<BitFlagCombinationOfImpl, Flag>, BitGenRef) -> Flag,
    unsafe fn(*const DomainModel<BitFlagCombinationOfImpl, Flag>, *const CopyableAny) -> Flag,
    Flag,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableValueElementOfImpl = DomainModelVtable<
    ElementOfImpl<Value>,
    DomainModel<ElementOfImpl<Value>, Value>,
    UniquePtrValueTypedDomainConcept,
    unsafe fn(*mut Value, *mut DomainModel<ElementOfImpl<Value>, Value>, BitGenRef),
    unsafe fn(*mut Value, *const DomainModel<ElementOfImpl<Value>, Value>, *const CopyableAny),
    Value,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableBoolElementOfImpl = DomainModelVtable<
    ElementOfImpl<bool, VectorBool>,
    DomainModel<ElementOfImpl<bool, VectorBool>, bool>,
    UniquePtrBoolTypedDomainConcept,
    unsafe fn(*mut DomainModel<ElementOfImpl<bool, VectorBool>, bool>, BitGenRef) -> bool,
    unsafe fn(*const DomainModel<ElementOfImpl<bool, VectorBool>, bool>, *const CopyableAny) -> bool,
    bool,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableI8ElementOfImpl = DomainModelVtable<
    ElementOfImpl<i8>,
    DomainModel<ElementOfImpl<i8>, i8>,
    UniquePtrI8,
    unsafe fn(*mut DomainModel<ElementOfImpl<i8>, i8>, BitGenRef) -> i8,
    unsafe fn(*const DomainModel<ElementOfImpl<i8>, i8>, *const CopyableAny) -> i8,
    i8,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableI32ElementOfImpl = DomainModelVtable<
    ElementOfImpl<i32>,
    DomainModel<ElementOfImpl<i32>, i32>,
    UniquePtrI32TypedDomainConcept,
    unsafe fn(*mut DomainModel<ElementOfImpl<i32>, i32>, BitGenRef) -> i32,
    unsafe fn(*const DomainModel<ElementOfImpl<i32>, i32>, *const CopyableAny) -> i32,
    i32,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableU8ElementOfImpl = DomainModelVtable<
    ElementOfImpl<vector<u8, allocator<u8>>>,
    DomainModelU8ElementOfImpl,
    UniquePtrU8VectorTypedDomainConcept,
    unsafe fn(*mut vector<u8, allocator<u8>>, *mut DomainModelU8ElementOfImpl, BitGenRef),
    unsafe fn(*mut vector<u8, allocator<u8>>, *const DomainModelU8ElementOfImpl, *const CopyableAny),
    vector<u8, allocator<u8>>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableU16ElementOfImpl = DomainModelVtable<
    ElementOfImpl<vector<u16, allocator<u16>>>,
    DomainModelU16ElementOfImpl,
    UniquePtrU16TypedDomainConcept,
    unsafe fn(*mut vector<u16, allocator<u16>>, *mut DomainModelU16ElementOfImpl, BitGenRef),
    unsafe fn(*mut vector<u16, allocator<u16>>, *const DomainModelU16ElementOfImpl, *const CopyableAny),
    vector<u16, allocator<u16>>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableU32ElementOfImpl = DomainModelVtable<
    ElementOfImpl<u32>,
    DomainModel<ElementOfImpl<u32>, u32>,
    UniquePtrU32TypedDomainConcept,
    unsafe fn(*mut DomainModel<ElementOfImpl<u32>, u32>, BitGenRef) -> u32,
    unsafe fn(*const DomainModel<ElementOfImpl<u32>, u32>, *const CopyableAny) -> u32,
    u32,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableDefaultExportKind = DomainModelVtable<
    ElementOfImpl<DefaultExportKind>,
    DomainModel<ElementOfImpl<DefaultExportKind>, DefaultExportKind>,
    UniquePtrDefaultExportKindTypedDomainConcept,
    unsafe fn(*mut DomainModel<ElementOfImpl<DefaultExportKind>, DefaultExportKind>, BitGenRef) -> u8,
    unsafe fn(*const DomainModel<ElementOfImpl<DefaultExportKind>, DefaultExportKind>, *const CopyableAny) -> u8,
    DefaultExportKind,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableDriverActionKind = DomainModelVtable<
    ElementOfImpl<DriverActionKind>,
    DomainModel<ElementOfImpl<DriverActionKind>, DriverActionKind>,
    UniquePtrDriverActionKindTypedDomainConcept,
    unsafe fn(*mut DomainModel<ElementOfImpl<DriverActionKind>, DriverActionKind>, BitGenRef) -> u8,
    unsafe fn(*const DomainModel<ElementOfImpl<DriverActionKind>, DriverActionKind>, *const CopyableAny) -> u8,
    DriverActionKind,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableEdgeKind = DomainModelVtable<
    ElementOfImpl<EdgeKind>,
    DomainModel<ElementOfImpl<EdgeKind>, EdgeKind>,
    UniquePtrEdgeKindTypedDomainConcept,
    unsafe fn(*mut DomainModel<ElementOfImpl<EdgeKind>, EdgeKind>, BitGenRef) -> u8,
    unsafe fn(*const DomainModel<ElementOfImpl<EdgeKind>, EdgeKind>, *const CopyableAny) -> u8,
    EdgeKind,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableOpKind = DomainModelVtable<
    ElementOfImpl<OpKind>,
    DomainModel<ElementOfImpl<OpKind>, OpKind>,
    UniquePtrOpKindTypedDomainConcept,
    unsafe fn(*mut DomainModel<ElementOfImpl<OpKind>, OpKind>, BitGenRef) -> u8,
    unsafe fn(*const DomainModel<ElementOfImpl<OpKind>, OpKind>, *const CopyableAny) -> u8,
    OpKind,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableSyntheticModuleKindElementOfImpl = DomainModelVtable<
    ElementOfImpl<SyntheticModuleKind>,
    DomainModel<ElementOfImpl<SyntheticModuleKind>, SyntheticModuleKind>,
    UniquePtrSyntheticModuleKindTypedDomainConcept,
    unsafe fn(*mut DomainModel<ElementOfImpl<SyntheticModuleKind>, SyntheticModuleKind>, BitGenRef) -> u8,
    unsafe fn(*const DomainModel<ElementOfImpl<SyntheticModuleKind>, SyntheticModuleKind>, *const CopyableAny) -> u8,
    SyntheticModuleKind,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableThenSettleKind = DomainModelVtable<
    ElementOfImpl<ThenSettleKind>,
    DomainModel<ElementOfImpl<ThenSettleKind>, ThenSettleKind>,
    UniquePtrThenSettleKindTypedDomainConcept,
    unsafe fn(*mut DomainModel<ElementOfImpl<ThenSettleKind>, ThenSettleKind>, BitGenRef) -> u8,
    unsafe fn(*const DomainModel<ElementOfImpl<ThenSettleKind>, ThenSettleKind>, *const CopyableAny) -> u8,
    ThenSettleKind,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableWrapperKind = DomainModelVtable<
    ElementOfImpl<WrapperKind>,
    DomainModel<ElementOfImpl<WrapperKind>, WrapperKind>,
    UniquePtrWrapperKindTypedDomainConcept,
    unsafe fn(*mut DomainModel<ElementOfImpl<WrapperKind>, WrapperKind>, BitGenRef) -> u8,
    unsafe fn(*const DomainModel<ElementOfImpl<WrapperKind>, WrapperKind>, *const CopyableAny) -> u8,
    WrapperKind,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableSharedFlag = DomainModelVtable<
    ElementOfImpl<SharedFlag>,
    DomainModel<ElementOfImpl<SharedFlag>, SharedFlag>,
    UniquePtrSharedFlagTypedDomainConcept,
    unsafe fn(*mut DomainModel<ElementOfImpl<SharedFlag>, SharedFlag>, BitGenRef) -> SharedFlag,
    unsafe fn(*const DomainModel<ElementOfImpl<SharedFlag>, SharedFlag>, *const CopyableAny) -> SharedFlag,
    SharedFlag,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableFuzzExtMulPairwiseTree = DomainModelVtable<
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    DomainModel<ElementOfImpl<FuzzExtMulPairwiseTree>, FuzzExtMulPairwiseTree>,
    UniquePtrFuzzExtMulPairwiseTreeDefaultDelete,
    unsafe fn(
        *mut DomainModel<ElementOfImpl<FuzzExtMulPairwiseTree>, FuzzExtMulPairwiseTree>,
        BitGenRef,
    ) -> FuzzExtMulPairwiseTree,
    unsafe fn(
        *const DomainModel<ElementOfImpl<FuzzExtMulPairwiseTree>, FuzzExtMulPairwiseTree>,
        *const CopyableAny,
    ) -> FuzzExtMulPairwiseTree,
    FuzzExtMulPairwiseTree,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableGenericKindElementOfImpl = DomainModelVtable<
    ElementOfImplGenericKind,
    DomainModelGenericKindElementOfImpl,
    UniquePtrGenericKindTypedDomainConcept,
    unsafe fn(*mut DomainModelGenericKindElementOfImpl, BitGenRef) -> GenericKind,
    unsafe fn(*const DomainModelGenericKindElementOfImpl, *const CopyableAny) -> GenericKind,
    GenericKind,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableNullability = DomainModelVtable<
    ElementOfImpl<Nullability>,
    DomainModel<ElementOfImpl<Nullability>, Nullability>,
    UniquePtrNullabilityTypedDomainConcept,
    unsafe fn(*mut DomainModel<ElementOfImpl<Nullability>, Nullability>, BitGenRef) -> u8,
    unsafe fn(*const DomainModel<ElementOfImpl<Nullability>, Nullability>, *const CopyableAny) -> u8,
    Nullability,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableValueType = DomainModelVtable<
    ElementOfImpl<ValueType>,
    DomainModel<ElementOfImpl<ValueType>, ValueType>,
    UniquePtrValueTypeTypedDomainConcept,
    unsafe fn(*mut DomainModel<ElementOfImpl<ValueType>, ValueType>, BitGenRef) -> ValueType,
    unsafe fn(*const DomainModel<ElementOfImpl<ValueType>, ValueType>, *const CopyableAny) -> ValueType,
    ValueType,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableWasmOpcodeElementOfImpl = DomainModelVtable<
    ElementOfImplWasmOpcode,
    DomainModelWasmOpcodeElementOfImpl,
    UniquePtrWasmOpcodeDefaultDelete,
    unsafe fn(*mut DomainModelWasmOpcodeElementOfImpl, BitGenRef) -> WasmOpcode,
    unsafe fn(*const DomainModelWasmOpcodeElementOfImpl, *const CopyableAny) -> WasmOpcode,
    WasmOpcode,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableFuzzBinopOpFilterImpl = DomainModelVtable<
    FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
    DomainModelFuzzBinopOpFilterImpl,
    UniquePtrFuzzBinopOpVector,
    unsafe fn(*mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>, *mut DomainModelFuzzBinopOpFilterImpl, BitGenRef),
    unsafe fn(
        *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
        *const DomainModelFuzzBinopOpFilterImpl,
        *const CopyableAny,
    ),
    vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableFlags = DomainModelVtable<
    FilterImpl<Flags<i32, i32, i32>>,
    DomainModel<FilterImpl<Flags<i32, i32, i32>>, Flags<i32, i32, i32>>,
    UniquePtrFlagsTypedDomainConcept,
    unsafe fn(
        *mut DomainModel<FilterImpl<Flags<i32, i32, i32>>, Flags<i32, i32, i32>>,
        BitGenRef,
    ) -> Flags<i32, i32, i32>,
    unsafe fn(
        *const DomainModel<FilterImpl<Flags<i32, i32, i32>>, Flags<i32, i32, i32>>,
        *const CopyableAny,
    ) -> Flags<i32, i32, i32>,
    Flags<i32, i32, i32>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableI8InRangeImpl = DomainModelVtable<
    InRangeImpl<i8>,
    DomainModel<InRangeImpl<i8>, i8>,
    UniquePtrI8,
    unsafe fn(*mut DomainModel<InRangeImpl<i8>, i8>, BitGenRef) -> i8,
    unsafe fn(*const DomainModel<InRangeImpl<i8>, i8>, *const CopyableAny) -> i8,
    i8,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableI32InRangeImpl = DomainModelVtable<
    InRangeImpl<i32>,
    DomainModel<InRangeImpl<i32>, i32>,
    UniquePtrI32TypedDomainConcept,
    unsafe fn(*mut DomainModel<InRangeImpl<i32>, i32>, BitGenRef) -> i32,
    unsafe fn(*const DomainModel<InRangeImpl<i32>, i32>, *const CopyableAny) -> i32,
    i32,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableU8InRangeImpl = DomainModelVtable<
    InRangeImpl<u8>,
    DomainModel<InRangeImpl<u8>, u8>,
    UniquePtrU8TypedDomainConcept,
    unsafe fn(*mut DomainModel<InRangeImpl<u8>, u8>, BitGenRef) -> u8,
    unsafe fn(*const DomainModel<InRangeImpl<u8>, u8>, *const CopyableAny) -> u8,
    u8,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableU32InRangeImpl = DomainModelVtable<
    InRangeImpl<u32>,
    DomainModel<InRangeImpl<u32>, u32>,
    UniquePtrU32TypedDomainConcept,
    unsafe fn(*mut DomainModel<InRangeImpl<u32>, u32>, BitGenRef) -> u32,
    unsafe fn(*const DomainModel<InRangeImpl<u32>, u32>, *const CopyableAny) -> u32,
    u32,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableInRegexpImpl = DomainModelVtable<
    InRegexpImpl,
    DomainModel<InRegexpImpl, string>,
    UniquePtrStringTypedDomainConcept,
    unsafe fn(*mut string, *mut DomainModel<InRegexpImpl, string>, BitGenRef),
    unsafe fn(*mut string, *const DomainModel<InRegexpImpl, string>, *const CopyableAny),
    string,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableArbitraryJsonPrimitiveClosureBool = DomainModelVtable<
    MapImplBool,
    DomainModel<MapImplBool, Value>,
    UniquePtrValueTypedDomainConcept,
    unsafe fn(*mut Value, *mut DomainModel<MapImplBool, Value>, BitGenRef),
    unsafe fn(*mut Value, *const DomainModel<MapImplBool, Value>, *const CopyableAny),
    Value,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableArbitraryJsonPrimitiveClosureF64 = DomainModelVtable<
    MapImplF64,
    DomainModel<MapImplF64, Value>,
    UniquePtrValueTypedDomainConcept,
    unsafe fn(*mut Value, *mut DomainModel<MapImplF64, Value>, BitGenRef),
    unsafe fn(*mut Value, *const DomainModel<MapImplF64, Value>, *const CopyableAny),
    Value,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableArbitraryJsonPrimitiveClosureString = DomainModelVtable<
    MapImplStringBasicString,
    DomainModel<MapImplStringBasicString, Value>,
    UniquePtrValueTypedDomainConcept,
    unsafe fn(*mut Value, *mut DomainModel<MapImplStringBasicString, Value>, BitGenRef),
    unsafe fn(*mut Value, *const DomainModel<MapImplStringBasicString, Value>, *const CopyableAny),
    Value,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableArbitraryFlagsClosure = DomainModelVtable<
    MapImplFlag,
    DomainModel<MapImplFlag, Flags<i32, i32, i32>>,
    UniquePtrFlagsTypedDomainConcept,
    unsafe fn(*mut DomainModel<MapImplFlag, Flags<i32, i32, i32>>, BitGenRef) -> Flags<i32, i32, i32>,
    unsafe fn(*const DomainModel<MapImplFlag, Flags<i32, i32, i32>>, *const CopyableAny) -> Flags<i32, i32, i32>,
    Flags<i32, i32, i32>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableArbitraryBytesClosure = DomainModelVtable<
    MapImplI8,
    DomainModel<MapImplI8, u8>,
    UniquePtrU8TypedDomainConcept,
    unsafe fn(*mut DomainModel<MapImplI8, u8>, BitGenRef) -> u8,
    unsafe fn(*const DomainModel<MapImplI8, u8>, *const CopyableAny) -> u8,
    u8,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableArbitraryBytesClosure_2 = DomainModelVtable<
    MapImplI8_2,
    DomainModel<MapImplI8_2, u16>,
    UniquePtrU16DefaultDelete,
    unsafe fn(*mut DomainModel<MapImplI8_2, u16>, BitGenRef) -> u16,
    unsafe fn(*const DomainModel<MapImplI8_2, u16>, *const CopyableAny) -> u16,
    u16,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableArbitraryBytesClosureOneOfImpl_2 = DomainModelVtable<
    MapImplI8InRangeImpl_2,
    DomainModel<MapImplI8InRangeImpl_2, u16>,
    UniquePtrU16DefaultDelete,
    unsafe fn(*mut DomainModel<MapImplI8InRangeImpl_2, u16>, BitGenRef) -> u16,
    unsafe fn(*const DomainModel<MapImplI8InRangeImpl_2, u16>, *const CopyableAny) -> u16,
    u16,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableArbitraryBytesClosureOneOfImpl = DomainModelVtable<
    MapImplI8InRangeImpl,
    DomainModel<MapImplI8InRangeImpl, u8>,
    UniquePtrU8TypedDomainConcept,
    unsafe fn(*mut DomainModel<MapImplI8InRangeImpl, u8>, BitGenRef) -> u8,
    unsafe fn(*const DomainModel<MapImplI8InRangeImpl, u8>, *const CopyableAny) -> u8,
    u8,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableArbitraryBinopStructureClosure = DomainModelVtable<
    MapImplI32,
    DomainModel<MapImplI32, bool>,
    UniquePtrBoolTypedDomainConcept,
    unsafe fn(*mut DomainModel<MapImplI32, bool>, BitGenRef) -> bool,
    unsafe fn(*const DomainModel<MapImplI32, bool>, *const CopyableAny) -> bool,
    bool,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableExtMulPairwiseTreeClosure = DomainModelVtable<
    MapImplWasmOpcode,
    DomainModel<MapImplWasmOpcode, FuzzExtMulPairwiseTree>,
    UniquePtrFuzzExtMulPairwiseTreeDefaultDelete,
    unsafe fn(*mut DomainModel<MapImplWasmOpcode, FuzzExtMulPairwiseTree>, BitGenRef) -> FuzzExtMulPairwiseTree,
    unsafe fn(
        *const DomainModel<MapImplWasmOpcode, FuzzExtMulPairwiseTree>,
        *const CopyableAny,
    ) -> FuzzExtMulPairwiseTree,
    FuzzExtMulPairwiseTree,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableConstructorOfClosureNumTypeAggregateOfImpl = DomainModelVtable<
    MapImplNumType,
    DomainModel<MapImplNumType, ValType>,
    UniquePtrValTypeTypedDomainConcept,
    unsafe fn(*mut DomainModel<MapImplNumType, ValType>, BitGenRef) -> ValType,
    unsafe fn(*const DomainModel<MapImplNumType, ValType>, *const CopyableAny) -> ValType,
    ValType,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableConstructorOfClosureI32 = DomainModelVtable<
    MapImplI32InRangeImpl,
    DomainModel<MapImplI32InRangeImpl, FuzzBinopOp>,
    UniquePtrFuzzBinopOpTypedDomainConcept,
    unsafe fn(*mut DomainModel<MapImplI32InRangeImpl, FuzzBinopOp>, BitGenRef) -> FuzzBinopOp,
    unsafe fn(*const DomainModel<MapImplI32InRangeImpl, FuzzBinopOp>, *const CopyableAny) -> FuzzBinopOp,
    FuzzBinopOp,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableConstructorOfClosureGenericKind = DomainModelVtable<
    MapImplSharedFlag,
    DomainModel<MapImplSharedFlag, RefType>,
    UniquePtrRefType,
    unsafe fn(*mut DomainModel<MapImplSharedFlag, RefType>, BitGenRef) -> RefType,
    unsafe fn(*const DomainModel<MapImplSharedFlag, RefType>, *const CopyableAny) -> RefType,
    RefType,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableConstructorOfClosureFunctionType = DomainModelVtable<
    MapImplBoolArbitraryImpl,
    DomainModel<MapImplBoolArbitraryImpl, SubType>,
    UniquePtrSubTypeTypedDomainConcept,
    unsafe fn(*mut SubType, *mut DomainModel<MapImplBoolArbitraryImpl, SubType>, BitGenRef),
    unsafe fn(*mut SubType, *const DomainModel<MapImplBoolArbitraryImpl, SubType>, *const CopyableAny),
    SubType,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableConstructorOfClosureNumTypeVariant = DomainModelVtable<
    MapImplNumTypeVariant,
    DomainModel<MapImplNumTypeVariant, ValType>,
    UniquePtrValTypeTypedDomainConcept,
    unsafe fn(*mut DomainModel<MapImplNumTypeVariant, ValType>, BitGenRef) -> ValType,
    unsafe fn(*const DomainModel<MapImplNumTypeVariant, ValType>, *const CopyableAny) -> ValType,
    ValType,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableFnString = DomainModelVtable<
    MapImplStringMap,
    DomainModel<MapImplStringMap, Value>,
    UniquePtrValueTypedDomainConcept,
    unsafe fn(*mut Value, *mut DomainModel<MapImplStringMap, Value>, BitGenRef),
    unsafe fn(*mut Value, *const DomainModel<MapImplStringMap, Value>, *const CopyableAny),
    Value,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableFnValueVector = DomainModelVtable<
    MapImplValueVector,
    DomainModel<MapImplValueVector, Value>,
    UniquePtrValueTypedDomainConcept,
    unsafe fn(*mut Value, *mut DomainModel<MapImplValueVector, Value>, BitGenRef),
    unsafe fn(*mut Value, *const DomainModel<MapImplValueVector, Value>, *const CopyableAny),
    Value,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableFnValueDomain = DomainModelVtable<
    MapImplValue,
    DomainModel<MapImplValue, string>,
    UniquePtrStringTypedDomainConcept,
    unsafe fn(*mut string, *mut DomainModel<MapImplValue, string>, BitGenRef),
    unsafe fn(*mut string, *const DomainModel<MapImplValue, string>, *const CopyableAny),
    string,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableValueDomainValue = DomainModelVtable<
    OneOfImplValue,
    DomainModel<OneOfImplValue, Value>,
    UniquePtrValueTypedDomainConcept,
    unsafe fn(*mut Value, *mut DomainModel<OneOfImplValue, Value>, BitGenRef),
    unsafe fn(*mut Value, *const DomainModel<OneOfImplValue, Value>, *const CopyableAny),
    Value,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableValueDomainFn = DomainModelVtable<
    OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>,
    DomainModelValueDomain,
    UniquePtrValueTypedDomainConcept,
    unsafe fn(*mut Value, *mut DomainModelValueDomain, BitGenRef),
    unsafe fn(*mut Value, *const DomainModelValueDomain, *const CopyableAny),
    Value,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableRecursionGroupOneOfImpl = DomainModelVtable<
    OneOfImplRecursionGroup,
    DomainModel<OneOfImplRecursionGroup, RecursionGroup>,
    UniquePtrRecursionGroupDefaultDelete,
    unsafe fn(*mut RecursionGroup, *mut DomainModel<OneOfImplRecursionGroup, RecursionGroup>, BitGenRef),
    unsafe fn(*mut RecursionGroup, *const DomainModel<OneOfImplRecursionGroup, RecursionGroup>, *const CopyableAny),
    RecursionGroup,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableFlagOneOfImpl = DomainModelVtable<
    OneOfImplFlag,
    DomainModel<OneOfImplFlag, Flag>,
    UniquePtrFlagDefaultDelete,
    unsafe fn(*mut DomainModel<OneOfImplFlag, Flag>, BitGenRef) -> Flag,
    unsafe fn(*const DomainModel<OneOfImplFlag, Flag>, *const CopyableAny) -> Flag,
    Flag,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableI32ElementOfImplOneOfImpl = DomainModelVtable<
    OneOfImplI32,
    DomainModel<OneOfImplI32, i32>,
    UniquePtrI32TypedDomainConcept,
    unsafe fn(*mut DomainModel<OneOfImplI32, i32>, BitGenRef) -> i32,
    unsafe fn(*const DomainModel<OneOfImplI32, i32>, *const CopyableAny) -> i32,
    i32,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableU8OneOfImpl = DomainModelVtable<
    OneOfImplU8,
    DomainModelU8OneOfImpl,
    UniquePtrU8VectorTypedDomainConcept,
    unsafe fn(*mut vector<u8, allocator<u8>>, *mut DomainModelU8OneOfImpl, BitGenRef),
    unsafe fn(*mut vector<u8, allocator<u8>>, *const DomainModelU8OneOfImpl, *const CopyableAny),
    vector<u8, allocator<u8>>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableU16OneOfImpl = DomainModelVtable<
    OneOfImplU16,
    DomainModelU16OneOfImpl,
    UniquePtrU16TypedDomainConcept,
    unsafe fn(*mut vector<u16, allocator<u16>>, *mut DomainModelU16OneOfImpl, BitGenRef),
    unsafe fn(*mut vector<u16, allocator<u16>>, *const DomainModelU16OneOfImpl, *const CopyableAny),
    vector<u16, allocator<u16>>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableU32OneOfImpl = DomainModelVtable<
    OneOfImplU32,
    DomainModel<OneOfImplU32, u32>,
    UniquePtrU32TypedDomainConcept,
    unsafe fn(*mut DomainModel<OneOfImplU32, u32>, BitGenRef) -> u32,
    unsafe fn(*const DomainModel<OneOfImplU32, u32>, *const CopyableAny) -> u32,
    u32,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableFuzzExtMulPairwiseTreeOneOfImpl = DomainModelVtable<
    OneOfImplExtMulPairwiseTreeClosure,
    DomainModel<OneOfImplExtMulPairwiseTreeClosure, FuzzExtMulPairwiseTree>,
    UniquePtrFuzzExtMulPairwiseTreeDefaultDelete,
    unsafe fn(
        *mut DomainModel<OneOfImplExtMulPairwiseTreeClosure, FuzzExtMulPairwiseTree>,
        BitGenRef,
    ) -> FuzzExtMulPairwiseTree,
    unsafe fn(
        *const DomainModel<OneOfImplExtMulPairwiseTreeClosure, FuzzExtMulPairwiseTree>,
        *const CopyableAny,
    ) -> FuzzExtMulPairwiseTree,
    FuzzExtMulPairwiseTree,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableI8OneOfImpl = DomainModelVtable<
    OneOfImplI8,
    DomainModel<OneOfImplI8, i8>,
    UniquePtrI8,
    unsafe fn(*mut DomainModel<OneOfImplI8, i8>, BitGenRef) -> i8,
    unsafe fn(*const DomainModel<OneOfImplI8, i8>, *const CopyableAny) -> i8,
    i8,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableConstructorOfClosureOneOfImpl = DomainModelVtable<
    OneOfImplConstructorOfClosure,
    DomainModel<OneOfImplConstructorOfClosure, ValType>,
    UniquePtrValTypeTypedDomainConcept,
    unsafe fn(*mut DomainModel<OneOfImplConstructorOfClosure, ValType>, BitGenRef) -> ValType,
    unsafe fn(*const DomainModel<OneOfImplConstructorOfClosure, ValType>, *const CopyableAny) -> ValType,
    ValType,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableArbitraryFloat32Closure = DomainModelVtable<
    ReversibleMapImplArbitraryFloat32Closure,
    DomainModel<ReversibleMapImplArbitraryFloat32Closure, Float32>,
    UniquePtrFloat32,
    unsafe fn(*mut DomainModel<ReversibleMapImplArbitraryFloat32Closure, Float32>, BitGenRef) -> Float32,
    unsafe fn(*const DomainModel<ReversibleMapImplArbitraryFloat32Closure, Float32>, *const CopyableAny) -> Float32,
    Float32,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableArbitrarySimdClosure = DomainModelVtable<
    ReversibleMapImplArbitrarySimdClosure,
    DomainModel<ReversibleMapImplArbitrarySimdClosure, Simd128>,
    UniquePtrSimd128,
    unsafe fn(*mut DomainModel<ReversibleMapImplArbitrarySimdClosure, Simd128>, BitGenRef) -> Simd128,
    unsafe fn(*const DomainModel<ReversibleMapImplArbitrarySimdClosure, Simd128>, *const CopyableAny) -> Simd128,
    Simd128,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableStringSequenceContainerOfImplArbitraryImpl = DomainModelVtable<
    SequenceContainerOfImplI8ArbitraryImpl,
    DomainModel<SequenceContainerOfImplI8ArbitraryImpl, string>,
    UniquePtrStringTypedDomainConcept,
    unsafe fn(*mut string, *mut DomainModel<SequenceContainerOfImplI8ArbitraryImpl, string>, BitGenRef),
    unsafe fn(*mut string, *const DomainModel<SequenceContainerOfImplI8ArbitraryImpl, string>, *const CopyableAny),
    string,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableStringSequenceContainerOfImplInRangeImpl = DomainModelVtable<
    SequenceContainerOfImplI8InRangeImpl,
    DomainModel<SequenceContainerOfImplI8InRangeImpl, string>,
    UniquePtrStringTypedDomainConcept,
    unsafe fn(*mut string, *mut DomainModel<SequenceContainerOfImplI8InRangeImpl, string>, BitGenRef),
    unsafe fn(*mut string, *const DomainModel<SequenceContainerOfImplI8InRangeImpl, string>, *const CopyableAny),
    string,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableValueVector = DomainModelVtable<
    SequenceContainerOfImplValue,
    DomainModelValueVector,
    UniquePtrValueVector,
    unsafe fn(*mut vector<Value, allocator<Value>>, *mut DomainModelValueVector, BitGenRef),
    unsafe fn(*mut vector<Value, allocator<Value>>, *const DomainModelValueVector, *const CopyableAny),
    vector<Value, allocator<Value>>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableI32VectorSequenceContainerOfImpl = DomainModelVtable<
    SequenceContainerOfImplI32,
    DomainModelI32Vector,
    UniquePtrI32VectorTypedDomainConcept,
    unsafe fn(*mut vector<i32, allocator<i32>>, *mut DomainModelI32Vector, BitGenRef),
    unsafe fn(*mut vector<i32, allocator<i32>>, *const DomainModelI32Vector, *const CopyableAny),
    vector<i32, allocator<i32>>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableU8SequenceContainerOfImplVoid = DomainModelVtable<
    SequenceContainerOfImplU8,
    DomainModelU8SequenceContainerOfImplVoid,
    UniquePtrU8VectorTypedDomainConcept,
    unsafe fn(*mut vector<u8, allocator<u8>>, *mut DomainModelU8SequenceContainerOfImplVoid, BitGenRef),
    unsafe fn(*mut vector<u8, allocator<u8>>, *const DomainModelU8SequenceContainerOfImplVoid, *const CopyableAny),
    vector<u8, allocator<u8>>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableU8SequenceContainerOfImplI8 = DomainModelVtable<
    SequenceContainerOfImplArbitraryBytesClosureU8,
    DomainModelU8SequenceContainerOfImplI8,
    UniquePtrU8VectorTypedDomainConcept,
    unsafe fn(*mut vector<u8, allocator<u8>>, *mut DomainModelU8SequenceContainerOfImplI8, BitGenRef),
    unsafe fn(*mut vector<u8, allocator<u8>>, *const DomainModelU8SequenceContainerOfImplI8, *const CopyableAny),
    vector<u8, allocator<u8>>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableU8SequenceContainerOfImplI8OneOfImpl = DomainModelVtable<
    SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl,
    DomainModelU8SequenceContainerOfImplI8OneOfImpl,
    UniquePtrU8VectorTypedDomainConcept,
    unsafe fn(*mut vector<u8, allocator<u8>>, *mut DomainModelU8SequenceContainerOfImplI8OneOfImpl, BitGenRef),
    unsafe fn(
        *mut vector<u8, allocator<u8>>,
        *const DomainModelU8SequenceContainerOfImplI8OneOfImpl,
        *const CopyableAny,
    ),
    vector<u8, allocator<u8>>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableU16SequenceContainerOfImplVoid = DomainModelVtable<
    SequenceContainerOfImplU16,
    DomainModelU16SequenceContainerOfImplVoid,
    UniquePtrU16TypedDomainConcept,
    unsafe fn(*mut vector<u16, allocator<u16>>, *mut DomainModelU16SequenceContainerOfImplVoid, BitGenRef),
    unsafe fn(*mut vector<u16, allocator<u16>>, *const DomainModelU16SequenceContainerOfImplVoid, *const CopyableAny),
    vector<u16, allocator<u16>>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableU16SequenceContainerOfImplI8 = DomainModelVtable<
    SequenceContainerOfImplArbitraryBytesClosureU16,
    DomainModelU16SequenceContainerOfImplI8,
    UniquePtrU16TypedDomainConcept,
    unsafe fn(*mut vector<u16, allocator<u16>>, *mut DomainModelU16SequenceContainerOfImplI8, BitGenRef),
    unsafe fn(*mut vector<u16, allocator<u16>>, *const DomainModelU16SequenceContainerOfImplI8, *const CopyableAny),
    vector<u16, allocator<u16>>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableU16SequenceContainerOfImplI8OneOfImpl = DomainModelVtable<
    SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl,
    DomainModelU16SequenceContainerOfImplI8OneOfImpl,
    UniquePtrU16TypedDomainConcept,
    unsafe fn(*mut vector<u16, allocator<u16>>, *mut DomainModelU16SequenceContainerOfImplI8OneOfImpl, BitGenRef),
    unsafe fn(
        *mut vector<u16, allocator<u16>>,
        *const DomainModelU16SequenceContainerOfImplI8OneOfImpl,
        *const CopyableAny,
    ),
    vector<u16, allocator<u16>>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableDriverActionSpecVector = DomainModelVtable<
    SequenceContainerOfImplDriverActionSpec,
    DomainModelDriverActionSpec,
    UniquePtrDriverActionSpecVector,
    unsafe fn(*mut vector<DriverActionSpec, allocator<DriverActionSpec>>, *mut DomainModelDriverActionSpec, BitGenRef),
    unsafe fn(
        *mut vector<DriverActionSpec, allocator<DriverActionSpec>>,
        *const DomainModelDriverActionSpec,
        *const CopyableAny,
    ),
    vector<DriverActionSpec, allocator<DriverActionSpec>>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableEdgeSpecVector = DomainModelVtable<
    SequenceContainerOfImplEdgeSpec,
    DomainModelEdgeSpec,
    UniquePtrEdgeSpecVector,
    unsafe fn(*mut vector<EdgeSpec, allocator<EdgeSpec>>, *mut DomainModelEdgeSpec, BitGenRef),
    unsafe fn(*mut vector<EdgeSpec, allocator<EdgeSpec>>, *const DomainModelEdgeSpec, *const CopyableAny),
    vector<EdgeSpec, allocator<EdgeSpec>>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableSourceModuleSpecVector = DomainModelVtable<
    SequenceContainerOfImplSourceModuleSpec,
    DomainModelSourceModuleSpec,
    UniquePtrSourceModuleSpecVector,
    unsafe fn(*mut vector<SourceModuleSpec, allocator<SourceModuleSpec>>, *mut DomainModelSourceModuleSpec, BitGenRef),
    unsafe fn(
        *mut vector<SourceModuleSpec, allocator<SourceModuleSpec>>,
        *const DomainModelSourceModuleSpec,
        *const CopyableAny,
    ),
    vector<SourceModuleSpec, allocator<SourceModuleSpec>>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableStmtSpecVector = DomainModelVtable<
    SequenceContainerOfImplStmtSpec,
    DomainModelStmtSpec,
    UniquePtrStmtSpecVector,
    unsafe fn(*mut vector<StmtSpec, allocator<StmtSpec>>, *mut DomainModelStmtSpec, BitGenRef),
    unsafe fn(*mut vector<StmtSpec, allocator<StmtSpec>>, *const DomainModelStmtSpec, *const CopyableAny),
    vector<StmtSpec, allocator<StmtSpec>>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableSyntheticModuleKindVector = DomainModelVtable<
    SequenceContainerOfImplSyntheticModuleKind,
    DomainModelSyntheticModuleKind,
    UniquePtrSyntheticModuleKindVector,
    unsafe fn(
        *mut vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
        *mut DomainModelSyntheticModuleKind,
        BitGenRef,
    ),
    unsafe fn(
        *mut vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
        *const DomainModelSyntheticModuleKind,
        *const CopyableAny,
    ),
    vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableFuzzBinopOpSequenceContainerOfImpl = DomainModelVtable<
    SequenceContainerOfImplFuzzBinopOp,
    DomainModelFuzzBinopOpSequenceContainerOfImpl,
    UniquePtrFuzzBinopOpVector,
    unsafe fn(
        *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
        *mut DomainModelFuzzBinopOpSequenceContainerOfImpl,
        BitGenRef,
    ),
    unsafe fn(
        *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
        *const DomainModelFuzzBinopOpSequenceContainerOfImpl,
        *const CopyableAny,
    ),
    vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableFieldTypeVector = DomainModelVtable<
    SequenceContainerOfImplFieldType,
    DomainModelFieldType,
    UniquePtrFieldTypeVector,
    unsafe fn(*mut vector<FieldType, allocator<FieldType>>, *mut DomainModelFieldType, BitGenRef),
    unsafe fn(*mut vector<FieldType, allocator<FieldType>>, *const DomainModelFieldType, *const CopyableAny),
    vector<FieldType, allocator<FieldType>>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableModuleSequenceContainerOfImpl = DomainModelVtable<
    SequenceContainerOfImplModule,
    DomainModelModule,
    UniquePtrModuleDefaultDeleteVector,
    unsafe fn(*mut vector<Module, allocator<Module>>, *mut DomainModelModule, BitGenRef),
    unsafe fn(*mut vector<Module, allocator<Module>>, *const DomainModelModule, *const CopyableAny),
    vector<Module, allocator<Module>>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableRecursionGroupSequenceContainerOfImpl = DomainModelVtable<
    SequenceContainerOfImplRecursionGroup,
    DomainModelRecursionGroup,
    UniquePtrRecursionGroupTypedDomainConcept,
    unsafe fn(*mut vector<RecursionGroup, allocator<RecursionGroup>>, *mut DomainModelRecursionGroup, BitGenRef),
    unsafe fn(
        *mut vector<RecursionGroup, allocator<RecursionGroup>>,
        *const DomainModelRecursionGroup,
        *const CopyableAny,
    ),
    vector<RecursionGroup, allocator<RecursionGroup>>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableSubType = DomainModelVtable<
    SequenceContainerOfImplConstructorOfClosureSubType,
    DomainModelSubType,
    UniquePtrSubTypeVector,
    unsafe fn(*mut vector<SubType, allocator<SubType>>, *mut DomainModelSubType, BitGenRef),
    unsafe fn(*mut vector<SubType, allocator<SubType>>, *const DomainModelSubType, *const CopyableAny),
    vector<SubType, allocator<SubType>>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableValType = DomainModelVtable<
    SequenceContainerOfImplConstructorOfClosureValType,
    DomainModelValType,
    UniquePtrValTypeVector,
    unsafe fn(*mut vector<ValType, allocator<ValType>>, *mut DomainModelValType, BitGenRef),
    unsafe fn(*mut vector<ValType, allocator<ValType>>, *const DomainModelValType, *const CopyableAny),
    vector<ValType, allocator<ValType>>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableGenericKindVariant = DomainModelVtable<
    VariantOfImplGenericKind,
    DomainModelGenericKindVariant,
    unique_ptr<TypedDomainConceptGenericKind, default_delete<TypedDomainConceptGenericKind>>,
    unsafe fn(
        *mut DomainModelGenericKindVariant,
        BitGenRef,
    ) -> variant_3<__traits_2<GenericKind, u32>, UnionGenericKind>,
    unsafe fn(
        *const DomainModelGenericKindVariant,
        *const CopyableAny,
    ) -> variant_3<__traits_2<GenericKind, u32>, UnionGenericKind>,
    variant_3<__traits_2<GenericKind, u32>, UnionGenericKind>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableFunctionTypeVariant = DomainModelVtable<
    VariantOfImplFunctionType,
    DomainModel<VariantOfImplFunctionType, variant_2<8, CopyAssignmentArrayType>>,
    UniquePtrFunctionTypeTypedDomainConcept,
    unsafe fn(
        *mut variant_2<8, CopyAssignmentArrayType>,
        *mut DomainModel<VariantOfImplFunctionType, variant_2<8, CopyAssignmentArrayType>>,
        BitGenRef,
    ),
    unsafe fn(
        *mut variant_2<8, CopyAssignmentArrayType>,
        *const DomainModel<VariantOfImplFunctionType, variant_2<8, CopyAssignmentArrayType>>,
        *const CopyableAny,
    ),
    variant_2<8, CopyAssignmentArrayType>,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtableNumTypeVariant = DomainModelVtable<
    VariantOfImplNumType,
    DomainModel<VariantOfImplNumType, VariantNumType>,
    UniquePtrNumTypeTypedDomainConcept,
    unsafe fn(*mut DomainModel<VariantOfImplNumType, VariantNumType>, BitGenRef) -> VariantNumType,
    unsafe fn(*const DomainModel<VariantOfImplNumType, VariantNumType>, *const CopyableAny) -> VariantNumType,
    VariantNumType,
>;

#[cfg(feature = "unittests")]
pub type DomainModelVtablePatternNode = DomainModelVtable<
    InGrammarImpl,
    DomainModel<InGrammarImpl, string>,
    UniquePtrStringTypedDomainConcept,
    unsafe fn(*mut string, *mut DomainModel<InGrammarImpl, string>, BitGenRef),
    unsafe fn(*mut string, *const DomainModel<InGrammarImpl, string>, *const CopyableAny),
    string,
>;

#[cfg(feature = "unittests")]
rt::forward!(DomainModel<IndirectDomain, Value> as domain_base::New<IndirectDomain>: new(domain: Ptr<IndirectDomain>) -> Self = Self::from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<OwningDomain, Value> as Construct<OwningDomain>: construct(&self, domain: Ptr<OwningDomain>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplI32ArbitraryImpl, array<i32, 4>> as Construct<AggregateOfImplI32ArbitraryImpl>: construct(&self, domain: Ptr<AggregateOfImplI32ArbitraryImpl>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplU8InRangeImplU8, array<u8, 16>> as Construct<AggregateOfImplU8InRangeImplU8>: construct(&self, domain: Ptr<AggregateOfImplU8InRangeImplU8>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplSimd128, array<Simd128, 2>> as Construct<AggregateOfImplSimd128>: construct(&self, domain: Ptr<AggregateOfImplSimd128>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplSimd128DomainSimd128, array<Simd128, 3>> as Construct<AggregateOfImplSimd128DomainSimd128>: construct(&self, domain: Ptr<AggregateOfImplSimd128DomainSimd128>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplSimd128DomainSimd128Domain, array<Simd128, 4>> as Construct<AggregateOfImplSimd128DomainSimd128Domain>: construct(&self, domain: Ptr<AggregateOfImplSimd128DomainSimd128Domain>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplStringValue, pair<string, Value>> as Construct<AggregateOfImplStringValue>: construct(&self, domain: Ptr<AggregateOfImplStringValue>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplU8SequenceContainerOfImplBool, TupleI32I32U8Allocator> as Construct<AggregateOfImplU8SequenceContainerOfImplBool>: construct(&self, domain: Ptr<AggregateOfImplU8SequenceContainerOfImplBool>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplU8SequenceContainerOfImplI32, TupleI32I32U8> as Construct<AggregateOfImplU8SequenceContainerOfImplI32>: construct(&self, domain: Ptr<AggregateOfImplU8SequenceContainerOfImplI32>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplI32, tuple_1_2> as Construct<AggregateOfImplI32>: construct(&self, domain: Ptr<AggregateOfImplI32>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplI32InRangeImplSimd128, TupleSimd128ArraySimd128> as Construct<AggregateOfImplI32InRangeImplSimd128>: construct(&self, domain: Ptr<AggregateOfImplI32InRangeImplSimd128>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplI32Set, TupleI32Set> as Construct<AggregateOfImplI32Set>: construct(&self, domain: Ptr<AggregateOfImplI32Set>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplStringStringSequenceContainerOfImpl, TupleStringBasicStringString> as Construct<AggregateOfImplStringStringSequenceContainerOfImpl>: construct(&self, domain: Ptr<AggregateOfImplStringStringSequenceContainerOfImpl>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplU8Domain, TupleStringBasicStringFlagsU8> as Construct<AggregateOfImplU8Domain>: construct(&self, domain: Ptr<AggregateOfImplU8Domain>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplU16, TupleStringBasicStringFlagsU16> as Construct<AggregateOfImplU16>: construct(&self, domain: Ptr<AggregateOfImplU16>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplStringStringBasicString, TupleStringBasicStringI8> as Construct<AggregateOfImplStringStringBasicString>: construct(&self, domain: Ptr<AggregateOfImplStringStringBasicString>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplFn, TupleStringBasicStringI8> as Construct<AggregateOfImplFn>: construct(&self, domain: Ptr<AggregateOfImplFn>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplI32Vector, TupleI32VectorI32> as Construct<AggregateOfImplI32Vector>: construct(&self, domain: Ptr<AggregateOfImplI32Vector>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplModule, TupleModule> as Construct<AggregateOfImplModule>: construct(&self, domain: Ptr<AggregateOfImplModule>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplModuleGraphSpec, TupleModuleGraphSpec> as Construct<AggregateOfImplModuleGraphSpec>: construct(&self, domain: Ptr<AggregateOfImplModuleGraphSpec>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplI32InRangeImplWasmOpcode, TupleWasmOpcodeBoolSimd128> as Construct<AggregateOfImplI32InRangeImplWasmOpcode>: construct(&self, domain: Ptr<AggregateOfImplI32InRangeImplWasmOpcode>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelWasmOpcodeTuple as Construct<AggregateOfImplFloat32>: construct(&self, domain: Ptr<AggregateOfImplFloat32>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplWasmOpcode, TupleWasmOpcode> as Construct<AggregateOfImplWasmOpcode>: construct(&self, domain: Ptr<AggregateOfImplWasmOpcode>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplSimd128DomainFuzzBinopOp, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> as Construct<AggregateOfImplSimd128DomainFuzzBinopOp>: construct(&self, domain: Ptr<AggregateOfImplSimd128DomainFuzzBinopOp>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeSimd128Simd128> as Construct<AggregateOfImplWasmOpcodeElementOfImplSimd128>: construct(&self, domain: Ptr<AggregateOfImplWasmOpcodeElementOfImplSimd128>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeWasmOpcodeSimd128> as Construct<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode>: construct(&self, domain: Ptr<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplDriverActionKind, DriverActionSpec> as Construct<AggregateOfImplDriverActionKind>: construct(&self, domain: Ptr<AggregateOfImplDriverActionKind>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplU8, EdgeSpec> as Construct<AggregateOfImplU8>: construct(&self, domain: Ptr<AggregateOfImplU8>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplDriverActionSpec, ModuleGraphSpec> as Construct<AggregateOfImplDriverActionSpec>: construct(&self, domain: Ptr<AggregateOfImplDriverActionSpec>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplU8InRangeImplSourceModuleSpec, SourceModuleSpec> as Construct<AggregateOfImplU8InRangeImplSourceModuleSpec>: construct(&self, domain: Ptr<AggregateOfImplU8InRangeImplSourceModuleSpec>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplOpKind, StmtSpec> as Construct<AggregateOfImplOpKind>: construct(&self, domain: Ptr<AggregateOfImplOpKind>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplU8ArbitraryImpl, ThenExportSpec> as Construct<AggregateOfImplU8ArbitraryImpl>: construct(&self, domain: Ptr<AggregateOfImplU8ArbitraryImpl>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplYes, ArrayType> as Construct<AggregateOfImplYes>: construct(&self, domain: Ptr<AggregateOfImplYes>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplConstructorOfClosure, FieldType> as Construct<AggregateOfImplConstructorOfClosure>: construct(&self, domain: Ptr<AggregateOfImplConstructorOfClosure>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplValType, FunctionType> as Construct<AggregateOfImplValType>: construct(&self, domain: Ptr<AggregateOfImplValType>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplRecursionGroup, Module> as Construct<AggregateOfImplRecursionGroup>: construct(&self, domain: Ptr<AggregateOfImplRecursionGroup>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImpl_2, NumType> as Construct<AggregateOfImpl_2>: construct(&self, domain: Ptr<AggregateOfImpl_2>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplSubType, RecursionGroup> as Construct<AggregateOfImplSubType>: construct(&self, domain: Ptr<AggregateOfImplSubType>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplFieldType, StructType> as Construct<AggregateOfImplFieldType>: construct(&self, domain: Ptr<AggregateOfImplFieldType>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ArbitraryImplBool, bool> as Construct<ArbitraryImplBool>: construct(&self, domain: Ptr<ArbitraryImplBool>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ArbitraryImpl<i8>, i8> as domain_base::New<ArbitraryImpl<i8>>: new(domain: Ptr<ArbitraryImpl<i8>>) -> Self = Self::from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ArbitraryImplF64, f64> as domain_base::New<ArbitraryImplF64>: new(domain: Ptr<ArbitraryImplF64>) -> Self = Self::from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ArbitraryImpl<i32>, i32> as domain_base::New<ArbitraryImpl<i32>>: new(domain: Ptr<ArbitraryImpl<i32>>) -> Self = Self::from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ArbitraryImpl<u8>, u8> as domain_base::New<ArbitraryImpl<u8>>: new(domain: Ptr<ArbitraryImpl<u8>>) -> Self = Self::from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ArbitraryImpl<u32>, u32> as domain_base::New<ArbitraryImpl<u32>>: new(domain: Ptr<ArbitraryImpl<u32>>) -> Self = Self::from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ArbitraryImpl<u16>, u16> as domain_base::New<ArbitraryImpl<u16>>: new(domain: Ptr<ArbitraryImpl<u16>>) -> Self = Self::from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>, MapValueString> as Construct<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>: construct(&self, domain: Ptr<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelI32Set as Construct<AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>>: construct(&self, domain: Ptr<AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<Value>, Value> as domain_base::New<ElementOfImpl<Value>>: new(domain: Ptr<ElementOfImpl<Value>>) -> Self = Self::from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<bool, VectorBool>, bool> as Construct<ElementOfImpl<bool, VectorBool>>: construct(&self, domain: Ptr<ElementOfImpl<bool, VectorBool>>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<i8>, i8> as domain_base::New<ElementOfImpl<i8>>: new(domain: Ptr<ElementOfImpl<i8>>) -> Self = Self::from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<i32>, i32> as domain_base::New<ElementOfImpl<i32>>: new(domain: Ptr<ElementOfImpl<i32>>) -> Self = Self::from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelU8ElementOfImpl as domain_base::New<ElementOfImpl<vector<u8, allocator<u8>>>>: new(domain: Ptr<ElementOfImpl<vector<u8, allocator<u8>>>>) -> Self = Self::from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelU16ElementOfImpl as domain_base::New<ElementOfImpl<vector<u16, allocator<u16>>>>: new(domain: Ptr<ElementOfImpl<vector<u16, allocator<u16>>>>) -> Self = Self::from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<u32>, u32> as domain_base::New<ElementOfImpl<u32>>: new(domain: Ptr<ElementOfImpl<u32>>) -> Self = Self::from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<DefaultExportKind>, DefaultExportKind> as domain_base::New<ElementOfImpl<DefaultExportKind>>: new(domain: Ptr<ElementOfImpl<DefaultExportKind>>) -> Self = Self::from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<DriverActionKind>, DriverActionKind> as domain_base::New<ElementOfImpl<DriverActionKind>>: new(domain: Ptr<ElementOfImpl<DriverActionKind>>) -> Self = Self::from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<EdgeKind>, EdgeKind> as domain_base::New<ElementOfImpl<EdgeKind>>: new(domain: Ptr<ElementOfImpl<EdgeKind>>) -> Self = Self::from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<OpKind>, OpKind> as domain_base::New<ElementOfImpl<OpKind>>: new(domain: Ptr<ElementOfImpl<OpKind>>) -> Self = Self::from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<SyntheticModuleKind>, SyntheticModuleKind> as domain_base::New<ElementOfImpl<SyntheticModuleKind>>: new(domain: Ptr<ElementOfImpl<SyntheticModuleKind>>) -> Self = Self::from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<ThenSettleKind>, ThenSettleKind> as domain_base::New<ElementOfImpl<ThenSettleKind>>: new(domain: Ptr<ElementOfImpl<ThenSettleKind>>) -> Self = Self::from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<WrapperKind>, WrapperKind> as domain_base::New<ElementOfImpl<WrapperKind>>: new(domain: Ptr<ElementOfImpl<WrapperKind>>) -> Self = Self::from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<SharedFlag>, SharedFlag> as domain_base::New<ElementOfImpl<SharedFlag>>: new(domain: Ptr<ElementOfImpl<SharedFlag>>) -> Self = Self::from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<FuzzExtMulPairwiseTree>, FuzzExtMulPairwiseTree> as domain_base::New<ElementOfImpl<FuzzExtMulPairwiseTree>>: new(domain: Ptr<ElementOfImpl<FuzzExtMulPairwiseTree>>) -> Self = Self::from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<Nullability>, Nullability> as domain_base::New<ElementOfImpl<Nullability>>: new(domain: Ptr<ElementOfImpl<Nullability>>) -> Self = Self::from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<ValueType>, ValueType> as domain_base::New<ElementOfImpl<ValueType>>: new(domain: Ptr<ElementOfImpl<ValueType>>) -> Self = Self::from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelFuzzBinopOpFilterImpl as Construct<FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>>: construct(&self, domain: Ptr<FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<FilterImpl<Flags<i32, i32, i32>>, Flags<i32, i32, i32>> as Construct<FilterImpl<Flags<i32, i32, i32>>>: construct(&self, domain: Ptr<FilterImpl<Flags<i32, i32, i32>>>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<InRangeImpl<i8>, i8> as Construct<InRangeImpl<i8>>: construct(&self, domain: Ptr<InRangeImpl<i8>>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<InRangeImpl<i32>, i32> as Construct<InRangeImpl<i32>>: construct(&self, domain: Ptr<InRangeImpl<i32>>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<InRangeImpl<u8>, u8> as Construct<InRangeImpl<u8>>: construct(&self, domain: Ptr<InRangeImpl<u8>>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<InRangeImpl<u32>, u32> as Construct<InRangeImpl<u32>>: construct(&self, domain: Ptr<InRangeImpl<u32>>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<InRegexpImpl, string> as domain_base::New<InRegexpImpl>: new(domain: Ptr<InRegexpImpl>) -> Self = Self::from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplBool, Value> as Construct<MapImplBool>: construct(&self, domain: Ptr<MapImplBool>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplF64, Value> as Construct<MapImplF64>: construct(&self, domain: Ptr<MapImplF64>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplStringBasicString, Value> as Construct<MapImplStringBasicString>: construct(&self, domain: Ptr<MapImplStringBasicString>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplFlag, Flags<i32, i32, i32>> as Construct<MapImplFlag>: construct(&self, domain: Ptr<MapImplFlag>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplI8, u8> as Construct<MapImplI8>: construct(&self, domain: Ptr<MapImplI8>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplI8_2, u16> as Construct<MapImplI8_2>: construct(&self, domain: Ptr<MapImplI8_2>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplI8InRangeImpl, u8> as Construct<MapImplI8InRangeImpl>: construct(&self, domain: Ptr<MapImplI8InRangeImpl>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplI8InRangeImpl_2, u16> as Construct<MapImplI8InRangeImpl_2>: construct(&self, domain: Ptr<MapImplI8InRangeImpl_2>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplI32, bool> as Construct<MapImplI32>: construct(&self, domain: Ptr<MapImplI32>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplWasmOpcode, FuzzExtMulPairwiseTree> as Construct<MapImplWasmOpcode>: construct(&self, domain: Ptr<MapImplWasmOpcode>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplNumType, ValType> as Construct<MapImplNumType>: construct(&self, domain: Ptr<MapImplNumType>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplI32InRangeImpl, FuzzBinopOp> as Construct<MapImplI32InRangeImpl>: construct(&self, domain: Ptr<MapImplI32InRangeImpl>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplSharedFlag, RefType> as Construct<MapImplSharedFlag>: construct(&self, domain: Ptr<MapImplSharedFlag>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplBoolArbitraryImpl, SubType> as Construct<MapImplBoolArbitraryImpl>: construct(&self, domain: Ptr<MapImplBoolArbitraryImpl>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplNumTypeVariant, ValType> as Construct<MapImplNumTypeVariant>: construct(&self, domain: Ptr<MapImplNumTypeVariant>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplStringMap, Value> as Construct<MapImplStringMap>: construct(&self, domain: Ptr<MapImplStringMap>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplValueVector, Value> as Construct<MapImplValueVector>: construct(&self, domain: Ptr<MapImplValueVector>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplValue, string> as Construct<MapImplValue>: construct(&self, domain: Ptr<MapImplValue>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<OneOfImplValue, Value> as Construct<OneOfImplValue>: construct(&self, domain: Ptr<OneOfImplValue>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelValueDomain as Construct<OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>>: construct(&self, domain: Ptr<OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<OneOfImplRecursionGroup, RecursionGroup> as Construct<OneOfImplRecursionGroup>: construct(&self, domain: Ptr<OneOfImplRecursionGroup>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<OneOfImplI32, i32> as Construct<OneOfImplI32>: construct(&self, domain: Ptr<OneOfImplI32>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelU8OneOfImpl as Construct<OneOfImplU8>: construct(&self, domain: Ptr<OneOfImplU8>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelU16OneOfImpl as Construct<OneOfImplU16>: construct(&self, domain: Ptr<OneOfImplU16>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<OneOfImplU32, u32> as Construct<OneOfImplU32>: construct(&self, domain: Ptr<OneOfImplU32>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<OneOfImplExtMulPairwiseTreeClosure, FuzzExtMulPairwiseTree> as Construct<OneOfImplExtMulPairwiseTreeClosure>: construct(&self, domain: Ptr<OneOfImplExtMulPairwiseTreeClosure>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<OneOfImplI8, i8> as Construct<OneOfImplI8>: construct(&self, domain: Ptr<OneOfImplI8>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<OneOfImplConstructorOfClosure, ValType> as Construct<OneOfImplConstructorOfClosure>: construct(&self, domain: Ptr<OneOfImplConstructorOfClosure>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ReversibleMapImplArbitraryFloat32Closure, Float32> as Construct<ReversibleMapImplArbitraryFloat32Closure>: construct(&self, domain: Ptr<ReversibleMapImplArbitraryFloat32Closure>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ReversibleMapImplArbitrarySimdClosure, Simd128> as Construct<ReversibleMapImplArbitrarySimdClosure>: construct(&self, domain: Ptr<ReversibleMapImplArbitrarySimdClosure>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<SequenceContainerOfImplI8ArbitraryImpl, string> as Construct<SequenceContainerOfImplI8ArbitraryImpl>: construct(&self, domain: Ptr<SequenceContainerOfImplI8ArbitraryImpl>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<SequenceContainerOfImplI8InRangeImpl, string> as Construct<SequenceContainerOfImplI8InRangeImpl>: construct(&self, domain: Ptr<SequenceContainerOfImplI8InRangeImpl>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelValueVector as Construct<SequenceContainerOfImplValue>: construct(&self, domain: Ptr<SequenceContainerOfImplValue>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelI32Vector as Construct<SequenceContainerOfImplI32>: construct(&self, domain: Ptr<SequenceContainerOfImplI32>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelU8SequenceContainerOfImplVoid as Construct<SequenceContainerOfImplU8>: construct(&self, domain: Ptr<SequenceContainerOfImplU8>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelU8SequenceContainerOfImplI8 as Construct<SequenceContainerOfImplArbitraryBytesClosureU8>: construct(&self, domain: Ptr<SequenceContainerOfImplArbitraryBytesClosureU8>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelU8SequenceContainerOfImplI8OneOfImpl as Construct<SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl>: construct(&self, domain: Ptr<SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelU16SequenceContainerOfImplVoid as Construct<SequenceContainerOfImplU16>: construct(&self, domain: Ptr<SequenceContainerOfImplU16>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelU16SequenceContainerOfImplI8 as Construct<SequenceContainerOfImplArbitraryBytesClosureU16>: construct(&self, domain: Ptr<SequenceContainerOfImplArbitraryBytesClosureU16>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelU16SequenceContainerOfImplI8OneOfImpl as Construct<SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl>: construct(&self, domain: Ptr<SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelDriverActionSpec as Construct<SequenceContainerOfImplDriverActionSpec>: construct(&self, domain: Ptr<SequenceContainerOfImplDriverActionSpec>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelEdgeSpec as Construct<SequenceContainerOfImplEdgeSpec>: construct(&self, domain: Ptr<SequenceContainerOfImplEdgeSpec>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelSourceModuleSpec as Construct<SequenceContainerOfImplSourceModuleSpec>: construct(&self, domain: Ptr<SequenceContainerOfImplSourceModuleSpec>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelStmtSpec as Construct<SequenceContainerOfImplStmtSpec>: construct(&self, domain: Ptr<SequenceContainerOfImplStmtSpec>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelSyntheticModuleKind as Construct<SequenceContainerOfImplSyntheticModuleKind>: construct(&self, domain: Ptr<SequenceContainerOfImplSyntheticModuleKind>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelFuzzBinopOpSequenceContainerOfImpl as Construct<SequenceContainerOfImplFuzzBinopOp>: construct(&self, domain: Ptr<SequenceContainerOfImplFuzzBinopOp>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelFieldType as Construct<SequenceContainerOfImplFieldType>: construct(&self, domain: Ptr<SequenceContainerOfImplFieldType>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelModule as Construct<SequenceContainerOfImplModule>: construct(&self, domain: Ptr<SequenceContainerOfImplModule>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelRecursionGroup as Construct<SequenceContainerOfImplRecursionGroup>: construct(&self, domain: Ptr<SequenceContainerOfImplRecursionGroup>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelSubType as Construct<SequenceContainerOfImplConstructorOfClosureSubType>: construct(&self, domain: Ptr<SequenceContainerOfImplConstructorOfClosureSubType>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelValType as Construct<SequenceContainerOfImplConstructorOfClosureValType>: construct(&self, domain: Ptr<SequenceContainerOfImplConstructorOfClosureValType>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelGenericKindVariant as Construct<VariantOfImplGenericKind>: construct(&self, domain: Ptr<VariantOfImplGenericKind>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<VariantOfImplFunctionType, variant_2<8, CopyAssignmentArrayType>> as Construct<VariantOfImplFunctionType>: construct(&self, domain: Ptr<VariantOfImplFunctionType>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<VariantOfImplNumType, VariantNumType> as Construct<VariantOfImplNumType>: construct(&self, domain: Ptr<VariantOfImplNumType>) = Self::construct_from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<InGrammarImpl, string> as domain_base::New<InGrammarImpl>: new(domain: Ptr<InGrammarImpl>) -> Self = Self::from_copy);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<IndirectDomain, Value> as domain::New<IndirectDomain>: new(domain: Ptr<IndirectDomain>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<OwningDomain, Value> as memory::Construct<OwningDomain>: construct(&self, domain: Ptr<OwningDomain>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplU8SequenceContainerOfImplBool, TupleI32I32U8Allocator> as memory::Construct<AggregateOfImplU8SequenceContainerOfImplBool>: construct(&self, domain: Ptr<AggregateOfImplU8SequenceContainerOfImplBool>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplU8SequenceContainerOfImplI32, TupleI32I32U8> as memory::Construct<AggregateOfImplU8SequenceContainerOfImplI32>: construct(&self, domain: Ptr<AggregateOfImplU8SequenceContainerOfImplI32>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplI32, tuple_1_2> as memory::Construct<AggregateOfImplI32>: construct(&self, domain: Ptr<AggregateOfImplI32>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplI32InRangeImplSimd128, TupleSimd128ArraySimd128> as memory::Construct<AggregateOfImplI32InRangeImplSimd128>: construct(&self, domain: Ptr<AggregateOfImplI32InRangeImplSimd128>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplI32Set, TupleI32Set> as memory::Construct<AggregateOfImplI32Set>: construct(&self, domain: Ptr<AggregateOfImplI32Set>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplStringStringSequenceContainerOfImpl, TupleStringBasicStringString> as memory::Construct<AggregateOfImplStringStringSequenceContainerOfImpl>: construct(&self, domain: Ptr<AggregateOfImplStringStringSequenceContainerOfImpl>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplU8Domain, TupleStringBasicStringFlagsU8> as memory::Construct<AggregateOfImplU8Domain>: construct(&self, domain: Ptr<AggregateOfImplU8Domain>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplU16, TupleStringBasicStringFlagsU16> as memory::Construct<AggregateOfImplU16>: construct(&self, domain: Ptr<AggregateOfImplU16>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplStringStringBasicString, TupleStringBasicStringI8> as memory::Construct<AggregateOfImplStringStringBasicString>: construct(&self, domain: Ptr<AggregateOfImplStringStringBasicString>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplFn, TupleStringBasicStringI8> as memory::Construct<AggregateOfImplFn>: construct(&self, domain: Ptr<AggregateOfImplFn>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplI32Vector, TupleI32VectorI32> as memory::Construct<AggregateOfImplI32Vector>: construct(&self, domain: Ptr<AggregateOfImplI32Vector>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplModule, TupleModule> as memory::Construct<AggregateOfImplModule>: construct(&self, domain: Ptr<AggregateOfImplModule>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplModuleGraphSpec, TupleModuleGraphSpec> as memory::Construct<AggregateOfImplModuleGraphSpec>: construct(&self, domain: Ptr<AggregateOfImplModuleGraphSpec>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplI32InRangeImplWasmOpcode, TupleWasmOpcodeBoolSimd128> as memory::Construct<AggregateOfImplI32InRangeImplWasmOpcode>: construct(&self, domain: Ptr<AggregateOfImplI32InRangeImplWasmOpcode>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelWasmOpcodeTuple as memory::Construct<AggregateOfImplFloat32>: construct(&self, domain: Ptr<AggregateOfImplFloat32>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplWasmOpcode, TupleWasmOpcode> as memory::Construct<AggregateOfImplWasmOpcode>: construct(&self, domain: Ptr<AggregateOfImplWasmOpcode>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplSimd128DomainFuzzBinopOp, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> as memory::Construct<AggregateOfImplSimd128DomainFuzzBinopOp>: construct(&self, domain: Ptr<AggregateOfImplSimd128DomainFuzzBinopOp>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeSimd128Simd128> as memory::Construct<AggregateOfImplWasmOpcodeElementOfImplSimd128>: construct(&self, domain: Ptr<AggregateOfImplWasmOpcodeElementOfImplSimd128>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeWasmOpcodeSimd128> as memory::Construct<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode>: construct(&self, domain: Ptr<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplRecursionGroup, Module> as memory::Construct<AggregateOfImplRecursionGroup>: construct(&self, domain: Ptr<AggregateOfImplRecursionGroup>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ElementOfImpl<Value>, Value> as domain::New<ElementOfImpl<Value>>: new(domain: Ptr<ElementOfImpl<Value>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<FilterImpl<Flags<i32, i32, i32>>, Flags<i32, i32, i32>> as memory::Construct<FilterImpl<Flags<i32, i32, i32>>>: construct(&self, domain: Ptr<FilterImpl<Flags<i32, i32, i32>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplBool, Value> as memory::Construct<MapImplBool>: construct(&self, domain: Ptr<MapImplBool>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplF64, Value> as memory::Construct<MapImplF64>: construct(&self, domain: Ptr<MapImplF64>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplStringBasicString, Value> as memory::Construct<MapImplStringBasicString>: construct(&self, domain: Ptr<MapImplStringBasicString>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplFlag, Flags<i32, i32, i32>> as memory::Construct<MapImplFlag>: construct(&self, domain: Ptr<MapImplFlag>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplI32InRangeImpl, FuzzBinopOp> as memory::Construct<MapImplI32InRangeImpl>: construct(&self, domain: Ptr<MapImplI32InRangeImpl>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<OneOfImplValue, Value> as memory::Construct<OneOfImplValue>: construct(&self, domain: Ptr<OneOfImplValue>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelValueDomain as memory::Construct<OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>>: construct(&self, domain: Ptr<OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelU8OneOfImpl as memory::Construct<OneOfImplU8>: construct(&self, domain: Ptr<OneOfImplU8>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelU16OneOfImpl as memory::Construct<OneOfImplU16>: construct(&self, domain: Ptr<OneOfImplU16>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<OneOfImplExtMulPairwiseTreeClosure, FuzzExtMulPairwiseTree> as memory::Construct<OneOfImplExtMulPairwiseTreeClosure>: construct(&self, domain: Ptr<OneOfImplExtMulPairwiseTreeClosure>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ReversibleMapImplArbitraryFloat32Closure, Float32> as memory::Construct<ReversibleMapImplArbitraryFloat32Closure>: construct(&self, domain: Ptr<ReversibleMapImplArbitraryFloat32Closure>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ReversibleMapImplArbitrarySimdClosure, Simd128> as memory::Construct<ReversibleMapImplArbitrarySimdClosure>: construct(&self, domain: Ptr<ReversibleMapImplArbitrarySimdClosure>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelFuzzBinopOpSequenceContainerOfImpl as memory::Construct<SequenceContainerOfImplFuzzBinopOp>: construct(&self, domain: Ptr<SequenceContainerOfImplFuzzBinopOp>) = Self::construct);

pub trait NewCopy: Sized {
    unsafe fn new_copy(other: Ptr<Self>) -> Self;
}

#[cfg(feature = "unittests")]
impl<T: Copy, D: Copy> TypedClone<unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>>
    for DomainModel<D, T>
where
    unique_ptr<Self, default_delete<Self>>: rt::Destroy,
    Self: ConstructCopy,
{
    #[inline(always)]
    unsafe fn typed_clone(&self) -> unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>> {
        DomainModel::<D, T>::typed_clone(self)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainModelGenericKindElementOfImpl as TypedClone<UniquePtrGenericKindTypedDomainConcept>: typed_clone(&self) -> UniquePtrGenericKindTypedDomainConcept = Self::typed_clone);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelWasmOpcodeElementOfImpl as TypedClone<UniquePtrWasmOpcodeDefaultDelete>: typed_clone(&self) -> UniquePtrWasmOpcodeDefaultDelete = Self::typed_clone);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplRecursionGroup, Module> as UntypedInit: untyped_init(&self, ret: Ptr<CopyableAny>, prng: BitGenRef) = Self::untyped_init);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplI32InRangeImpl, FuzzBinopOp> as UntypedInit: untyped_init(&self, ret: Ptr<CopyableAny>, prng: BitGenRef) = Self::untyped_init);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ReversibleMapImplArbitraryFloat32Closure, Float32> as UntypedInit: untyped_init(&self, ret: Ptr<CopyableAny>, prng: BitGenRef) = Self::untyped_init);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ReversibleMapImplArbitrarySimdClosure, Simd128> as UntypedInit: untyped_init(&self, ret: Ptr<CopyableAny>, prng: BitGenRef) = Self::untyped_init);

#[cfg(feature = "unittests")]
pub trait InitWithTraversalCtx<Derived>: Sized {
    unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOrElementOfImplCorpusTypeVariantU32>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<Derived>>,
    );
}

#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplRecursionGroup, Module> as UntypedInitWithTraversalCtx: untyped_init_with_traversal_ctx(&self, ret: Ptr<StatusOr<CopyableAny>>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<UntypedDomainConcept>>) = Self::untyped_init_with_traversal_ctx);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplI32InRangeImpl, FuzzBinopOp> as UntypedInitWithTraversalCtx: untyped_init_with_traversal_ctx(&self, ret: Ptr<StatusOr<CopyableAny>>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<UntypedDomainConcept>>) = Self::untyped_init_with_traversal_ctx);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ReversibleMapImplArbitraryFloat32Closure, Float32> as UntypedInitWithTraversalCtx: untyped_init_with_traversal_ctx(&self, ret: Ptr<StatusOr<CopyableAny>>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<UntypedDomainConcept>>) = Self::untyped_init_with_traversal_ctx);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ReversibleMapImplArbitrarySimdClosure, Simd128> as UntypedInitWithTraversalCtx: untyped_init_with_traversal_ctx(&self, ret: Ptr<StatusOr<CopyableAny>>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<UntypedDomainConcept>>) = Self::untyped_init_with_traversal_ctx);

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy, X: Copy> UntypedMutate<X>
    for DomainModel<AggregateOfImpl1<T, N, U, V, W>, T>
where
    Ptr<V>: BindAggregate<tuple_1<Ptr<X>>>,
    SwitchClosure<1, AggregateOfImplMutateClosure<AggregateOfImpl1<T, N, U, V, W>, tuple_1<Ptr<X>>>>:
        Call<T, N, U, V, W, X>,
    V: TypeId,
{
    #[inline(always)]
    unsafe fn untyped_mutate(
        &self,
        val: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) {
        DomainModel::<AggregateOfImpl1<T, N, U, V, W>, T>::untyped_mutate_copyable_any::<X>(
            self,
            val,
            prng,
            metadata,
            only_shrink,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy> UntypedMutate<()>
    for DomainModel<MapImplConstructorOfClosure<T, U, V, W, X, Y, Z>, W>
where
    tuple<X, Y, Z>: TypeId,
    MapImplMutateClosure<MapImplConstructorOfClosure<T, U, V, W, X, Y, Z>, tuple<X, Y, Z>>: CallWith2Values_5,
{
    #[inline(always)]
    unsafe fn untyped_mutate(
        &self,
        val: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) {
        DomainModel::<MapImplConstructorOfClosure<T, U, V, W, X, Y, Z>, W>::untyped_mutate_copyable_any(
            self,
            val,
            prng,
            metadata,
            only_shrink,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> UntypedMutate<()>
    for DomainModel<ReversibleMapImpl<T, U, V, W, X, Y>, W>
where
    ReversibleMapImpl<T, U, V, W, X, Y>: domain_base::Mutate<X>,
    X: TypeId,
{
    #[inline(always)]
    unsafe fn untyped_mutate(
        &self,
        val: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) {
        DomainModel::<ReversibleMapImpl<T, U, V, W, X, Y>, W>::untyped_mutate_copyable_any(
            self,
            val,
            prng,
            metadata,
            only_shrink,
        )
    }
}

#[cfg(feature = "unittests")]
pub trait UpdateMemoryDictionary<T>: Sized {
    unsafe fn update_memory_dictionary(&self, val: Ptr<T>, cmp_tables: Ptr<TablesOfRecentCompares>);
}

#[cfg(feature = "unittests")]
pub trait UpdateMemoryDictionaryI8<T>: Sized {
    unsafe fn update_memory_dictionary(&self, val: Ptr<T>, cmp_tables: Ptr<TablesOfRecentCompares>);
}

#[cfg(feature = "unittests")]
pub trait UpdateMemoryDictionaryString<T>: Sized {
    unsafe fn update_memory_dictionary(&self, val: Ptr<T>, cmp_tables: Ptr<TablesOfRecentCompares>);
}

#[cfg(feature = "unittests")]
pub trait GetRandomValue_2<ValueType, const N: bool, T, U, V, const M: usize>: Sized {
    unsafe fn get_random_value(&self, ret: Ptr<ValueType>, prng: BitGenRef);
}

#[cfg(feature = "unittests")]
pub trait GetRandomValue<ValueType, const N: usize, const M: usize, T, U>: Sized {
    unsafe fn get_random_value(&self, prng: BitGenRef) -> ValueType;
}

#[cfg(feature = "unittests")]
impl<W: Copy, T: Copy, U: Copy, V: Copy, X: Copy, Y: Copy, Z: Copy> TypedGetValue<W>
    for DomainModel<MapImplConstructorOfClosure<T, U, V, W, X, Y, Z>, W>
where
    MapImplGetValueClosure<MapImplConstructorOfClosure<T, U, V, W, X, Y, Z>, tuple<X, Y, Z>>: CallWith2Values_8<W>,
    tuple<X, Y, Z>: TypeId,
{
    #[inline(always)]
    unsafe fn typed_get_value(&self, v: Ptr<CopyableAny>) -> W {
        DomainModel::<MapImplConstructorOfClosure<T, U, V, W, X, Y, Z>, W>::typed_get_value_copyable_any(self, v)
    }
}

#[cfg(feature = "unittests")]
impl<W: Copy, T: Copy, U: Copy, V: Copy, X: Copy, Y: Copy> TypedGetValue<W>
    for DomainModel<ReversibleMapImpl<T, U, V, W, X, Y>, W>
where
    X: TypeId,
    ReversibleMapImplGetValueClosure<T, U, V, W, X, Y>: Call_11<W>,
{
    #[inline(always)]
    unsafe fn typed_get_value(&self, v: Ptr<CopyableAny>) -> W {
        DomainModel::<ReversibleMapImpl<T, U, V, W, X, Y>, W>::typed_get_value_copyable_any(self, v)
    }
}

pub trait FromValue<T>: Sized {
    unsafe fn from_value(&self, v: T) -> optional_2<usize>;
}

#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplU8SequenceContainerOfImplBool, TupleI32I32U8Allocator> as TypedFromValue<TupleI32I32U8Allocator>: typed_from_value(&self, ret: Ptr<OptionalCopyableAny>, v: Ptr<TupleI32I32U8Allocator>) = Self::typed_from_value);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplI32InRangeImplWasmOpcode, TupleWasmOpcodeBoolSimd128> as TypedFromValue<TupleWasmOpcodeBoolSimd128>: typed_from_value(&self, ret: Ptr<OptionalCopyableAny>, v: Ptr<TupleWasmOpcodeBoolSimd128>) = Self::typed_from_value);
#[cfg(feature = "unittests")]
rt::forward!(DomainModelWasmOpcodeTuple as TypedFromValue<tuple<WasmOpcode, Float32, Float32>>: typed_from_value(&self, ret: Ptr<OptionalCopyableAny>, v: Ptr<tuple<WasmOpcode, Float32, Float32>>) = Self::typed_from_value);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplWasmOpcode, TupleWasmOpcode> as TypedFromValue<TupleWasmOpcode>: typed_from_value(&self, ret: Ptr<OptionalCopyableAny>, v: Ptr<TupleWasmOpcode>) = Self::typed_from_value);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeWasmOpcodeSimd128> as TypedFromValue<TupleWasmOpcodeWasmOpcodeSimd128>: typed_from_value(&self, ret: Ptr<OptionalCopyableAny>, v: Ptr<TupleWasmOpcodeWasmOpcodeSimd128>) = Self::typed_from_value);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplRecursionGroup, Module> as TypedFromValue<Module>: typed_from_value(&self, ret: Ptr<OptionalCopyableAny>, v: Ptr<Module>) = Self::typed_from_value);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplI32InRangeImpl, FuzzBinopOp> as TypedFromValue<FuzzBinopOp>: typed_from_value(&self, ret: Ptr<OptionalCopyableAny>, v: Ptr<FuzzBinopOp>) = Self::typed_from_value);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ReversibleMapImplArbitraryFloat32Closure, Float32> as TypedFromValue<Float32>: typed_from_value(&self, ret: Ptr<OptionalCopyableAny>, v: Ptr<Float32>) = Self::typed_from_value);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ReversibleMapImplArbitrarySimdClosure, Simd128> as TypedFromValue<Simd128>: typed_from_value(&self, ret: Ptr<OptionalCopyableAny>, v: Ptr<Simd128>) = Self::typed_from_value);

#[cfg(feature = "unittests")]
pub trait GetRandomCorpusValue_2<T, U>: Sized {
    unsafe fn get_random_corpus_value(&self, ret: Ptr<CopyableAny>, prng: BitGenRef);
}

#[cfg(feature = "unittests")]
pub trait GetRandomCorpusValue_3<CorpusType, T>: Sized {
    unsafe fn get_random_corpus_value(&self, prng: BitGenRef) -> CorpusType;
}

#[cfg(feature = "unittests")]
pub trait GetRandomCorpusValue<CorpusType, T>: Sized {
    unsafe fn get_random_corpus_value(&self, ret: Ptr<CorpusType>, prng: BitGenRef);
}

#[cfg(feature = "unittests")]
pub trait GetRandomCorpusValue_4: Sized {
    unsafe fn get_random_corpus_value(
        &self,
        prng: BitGenRef,
    ) -> variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>;
}

#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplRecursionGroup, Module> as UntypedParseCorpus: untyped_parse_corpus(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) = Self::untyped_parse_corpus);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<MapImplI32InRangeImpl, FuzzBinopOp> as UntypedParseCorpus: untyped_parse_corpus(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) = Self::untyped_parse_corpus);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ReversibleMapImplArbitraryFloat32Closure, Float32> as UntypedParseCorpus: untyped_parse_corpus(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) = Self::untyped_parse_corpus);
#[cfg(feature = "unittests")]
rt::forward!(DomainModel<ReversibleMapImplArbitrarySimdClosure, Simd128> as UntypedParseCorpus: untyped_parse_corpus(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>) = Self::untyped_parse_corpus);

#[cfg(feature = "unittests")]
pub trait SerializeCorpus<T>: Sized {
    unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<T>);
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy> UntypedSerializeCorpus
    for DomainModel<AggregateOfImpl1<T, N, U, V, W>, T>
where
    Ptr<IRObject>: SerializeWithDomainTupleModuleGraphSpec<W, V>,
    V: TypeId,
{
    #[inline(always)]
    unsafe fn untyped_serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<CopyableAny>) {
        DomainModel::<AggregateOfImpl1<T, N, U, V, W>, T>::untyped_serialize_corpus_copyable_any(self, ret, v)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy> UntypedSerializeCorpus
    for DomainModel<MapImplConstructorOfClosure<T, U, V, W, X, Y, Z>, W>
where
    tuple<X, Y, Z>: TypeId,
    SerializeWithDomainTupleClosure<tuple<T, U, V>, tuple<X, Y, Z>>: CallWith2Values_3,
{
    #[inline(always)]
    unsafe fn untyped_serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<CopyableAny>) {
        DomainModel::<MapImplConstructorOfClosure<T, U, V, W, X, Y, Z>, W>::untyped_serialize_corpus_copyable_any(
            self, ret, v,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> UntypedSerializeCorpus
    for DomainModel<ReversibleMapImpl<T, U, V, W, X, Y>, W>
where
    Ptr<IRObject>: SerializeWithDomainTupleI32<Y, X>,
    X: TypeId,
{
    #[inline(always)]
    unsafe fn untyped_serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<CopyableAny>) {
        DomainModel::<ReversibleMapImpl<T, U, V, W, X, Y>, W>::untyped_serialize_corpus_copyable_any(self, ret, v)
    }
}

pub trait ValidateCorpusValueElementOfImplCorpusType: Sized {
    unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: ElementOfImplCorpusType);
}

pub trait ValidateCorpusValue<T>: Sized {
    unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<T>);
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> UntypedValidateCorpusValue
    for DomainModel<AggregateOfImpl4<T, N, U, V, W, X, Y>, T>
where
    AggregateOfImplValidateCorpusValueClosure<AggregateOfImpl4<T, N, U, V, W, X, Y>, Y>: CallWith3Values_2,
    Y: TypeId,
{
    #[inline(always)]
    unsafe fn untyped_validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>) {
        DomainModel::<AggregateOfImpl4<T, N, U, V, W, X, Y>, T>::untyped_validate_corpus_value_copyable_any(
            self,
            ret,
            corpus_value,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy, X: Copy> UntypedValidateCorpusValue
    for DomainModel<AggregateOfImpl<T, N, U, V, W, X>, T>
where
    AggregateOfImpl<T, N, U, V, W, X>: ValidateCorpusValueCopyableAny<W>,
    W: TypeId,
{
    #[inline(always)]
    unsafe fn untyped_validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>) {
        DomainModel::<AggregateOfImpl<T, N, U, V, W, X>, T>::untyped_validate_corpus_value_copyable_any(
            self,
            ret,
            corpus_value,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy> UntypedValidateCorpusValue
    for DomainModel<AggregateOfImpl3<T, N, U, V, W, X, Y, Z>, T>
where
    tuple<X, Y, Z>: TypeId,
    AggregateOfImplValidateCorpusValueClosure<AggregateOfImpl3<T, N, U, V, W, X, Y, Z>, tuple<X, Y, Z>>:
        CallWith2Values_2,
{
    #[inline(always)]
    unsafe fn untyped_validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>) {
        DomainModel::<AggregateOfImpl3<T, N, U, V, W, X, Y, Z>, T>::untyped_validate_corpus_value_copyable_any(
            self,
            ret,
            corpus_value,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy> UntypedValidateCorpusValue
    for DomainModel<AggregateOfImpl1<T, N, U, V, W>, T>
where
    AggregateOfImpl1<T, N, U, V, W>: domain_base::ValidateCorpusValue<V>,
    V: TypeId,
{
    #[inline(always)]
    unsafe fn untyped_validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>) {
        DomainModel::<AggregateOfImpl1<T, N, U, V, W>, T>::untyped_validate_corpus_value_copyable_any(
            self,
            ret,
            corpus_value,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DomainModel<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeWasmOpcodeSimd128> as UntypedValidateCorpusValue: untyped_validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>) = Self::untyped_validate_corpus_value_wasm_opcode);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy> UntypedValidateCorpusValue
    for DomainModel<MapImplConstructorOfClosure<T, U, V, W, X, Y, Z>, W>
where
    tuple<X, Y, Z>: TypeId,
    MapImplValidateCorpusValueClosure<MapImplConstructorOfClosure<T, U, V, W, X, Y, Z>, tuple<X, Y, Z>>:
        CallWith2Values_9,
{
    #[inline(always)]
    unsafe fn untyped_validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>) {
        DomainModel::<MapImplConstructorOfClosure<T, U, V, W, X, Y, Z>, W>::untyped_validate_corpus_value_copyable_any(
            self,
            ret,
            corpus_value,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> UntypedValidateCorpusValue
    for DomainModel<ReversibleMapImpl<T, U, V, W, X, Y>, W>
where
    ReversibleMapImpl<T, U, V, W, X, Y>: ValidateCorpusValue<X>,
    X: TypeId,
{
    #[inline(always)]
    unsafe fn untyped_validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>) {
        DomainModel::<ReversibleMapImpl<T, U, V, W, X, Y>, W>::untyped_validate_corpus_value_copyable_any(
            self,
            ret,
            corpus_value,
        )
    }
}

pub trait CountNumberOfFields<T>: Sized {
    unsafe fn count_number_of_fields(&self, val: Ptr<T>) -> usize;
}

#[cfg(feature = "unittests")]
pub trait MutateSelectedField<T>: Sized {
    unsafe fn mutate_selected_field(
        &self,
        val: Ptr<T>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize;
}

#[cfg(feature = "unittests")]
pub trait PrintValue<T, U, V, W, X, const N: usize, const M: usize>: Sized {
    unsafe fn print_value(domain: Self, corpus_value: Ptr<T>, out: FormatRawSink, mode: PrintMode);
}

#[cfg(feature = "unittests")]
pub trait PrintValueI32<T>: Sized {
    unsafe fn print_value(domain: Self, corpus_value: T, out: FormatRawSink, mode: PrintMode);
}

pub trait GetPrinter_3<Inner0, Inner1, Inner2, Inner3>: Sized {
    unsafe fn get_printer(&self) -> AggregatePrinter<Self, tuple_4<Inner0, Inner1, Inner2, Inner3>>;
}

pub trait GetPrinter<T>: Sized {
    unsafe fn get_printer(&self) -> AggregatePrinter<Self, T>;
}

pub trait GetPrinter_4<Inner0, Inner1, Inner2>: Sized {
    unsafe fn get_printer(&self) -> AggregatePrinter<Self, tuple<Inner0, Inner1, Inner2>>;
}

pub trait GetPrinter_2<T>: Sized {
    unsafe fn get_printer(&self) -> AggregatePrinter<Self, T>;
}

#[cfg(feature = "unittests")]
pub trait PrintFormattedAggregateValue<T>: Sized {
    unsafe fn print_formatted_aggregate_value(
        &self,
        v: Ptr<T>,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    );
}

#[cfg(feature = "unittests")]
pub trait PrintFormattedAggregateValueI32<T>: Sized {
    unsafe fn print_formatted_aggregate_value(
        &self,
        v: Ptr<T>,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        element_formatter: FunctionRef<unsafe fn(usize, FormatRawSink, usize, string_view)>,
    );
}
