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
// From third_party/fuzztest/src/fuzztest/internal/domains/aggregate_of_impl.h

use crate::include::v8_maybe;
use crate::lib::functional;
use crate::lib::functional::{NewMove, __policy_func, __policy_storage};
use crate::lib::list::list;
use crate::lib::memory::allocator;
use crate::lib::optional::{
    NULLOPT, OptionalMoveBaseTrue, __optional_copy_base, __optional_destruct_base, __optional_move_base, optional,
    optional_2,
};
use crate::lib::tuple::{TupleImplUsize_2, tuple_1_2, tuple_2, tuple_4};
use crate::lib::type_traits::integral_constant;
use crate::lib::vector::vector;
use crate::src::heap::memory_pool;
use crate::third_party::abseil_cpp::absl::status::status;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::DomainBase;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(feature = "unittests")]
use crate::experimental::fuzztests::modules_fuzztest::{
    DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, ModuleGraphSpec, OpKind, SourceModuleSpec, StmtSpec,
    ThenExportSpec, ThenSettleKind, WrapperKind,
};
#[cfg(feature = "unittests")]
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
#[cfg(feature = "unittests")]
use crate::lib::absl::random::distributions::uniform_bit_gen_ref;
#[cfg(feature = "unittests")]
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
#[cfg(feature = "unittests")]
use crate::lib::json::value::Value;
#[cfg(feature = "unittests")]
use crate::lib::optional::{
    OptionalASTNode, OptionalASTNodeTuple, OptionalCopyableAny, OptionalCopyableAnyListTuple, OptionalCopyableAnyTuple,
    OptionalCopyableAnyTupleCopyableAny, OptionalCopyableAnyTupleCopyableAnyCopyableAny,
    OptionalCopyableAnyTupleCopyableAnyCopyableAny_2, OptionalCopyableAnyTupleTuple,
    OptionalElementOfImplCorpusTypeListU8, OptionalElementOfImplCorpusTypeTupleBool,
    OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple, OptionalElementOfImplCorpusTypeTupleCopyableAny_2,
    OptionalElementOfImplCorpusTypeTupleCopyableAny_3, OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType,
    OptionalElementOfImplCorpusTypeTupleU8, OptionalElementOfImplCorpusTypeVariantTuple,
    OptionalElementOfImplCorpusTypeVariant_2, OptionalElementOfImplCorpusTypeVariant_4, OptionalI32VectorTuple,
    OptionalMoveBaseCopyableAnyTupleTuple, OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
    OptionalMoveBaseStringDictionaryEntry, OptionalStringTupleCopyableAny, OptionalStringTupleI8,
    OptionalStringTupleString, OptionalTupleList, OptionalTupleVariantVariant, OptionalU8ListTuple, OptionalU8Tuple,
    OptionalU8TupleList, OptionalU8TupleList_2, OptionalU8TupleTuple, OptionalVariantList, OptionalVariantTuple,
};
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    TupleCopyableAnyTuple, TupleCopyableAnyTupleCopyableAny, TupleEdgeSpecSequenceContainerOfImpl,
    TupleElementOfImplCorpusTypeCopyableAnyTuple, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusType,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
    TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple,
    TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusTypeOptional,
    TupleElementOfImplCorpusTypeRefRefCopyableAny, TupleElementOfImplCorpusTypeRefRefElementOfImplCorpusType,
    TupleI32ArbitraryImplBool, TupleI32ArbitraryImplI32, TupleI32ArbitraryImplI32ArbitraryImpl, TuplePatternNodeU16,
    TuplePatternNodeU8, TupleSimd128AggregateOfImpl, TupleSimd128ArraySimd128, TupleSimd128DomainDomain,
    TupleSimd128DomainDomainDomain, TupleThenSettleKind, TupleU8List, TupleU8ListTupleU8, TupleU8ListU8,
    TupleU8Optional, TupleU8RefRef, TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeElementOfImplBool,
    TupleWasmOpcodeElementOfImplFuzzBinopOp, TupleWasmOpcodeElementOfImplSimd128,
    TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
    TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128, TupleWrapperKind, get_copy_vector,
    get_mut_u8_in_range_impl,
};
#[cfg(feature = "unittests")]
use crate::lib::variant::{CopyAssignmentElementOfImplCorpusTypeTuple, VariantVariant};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleConstructorOfClosureOneOfImpl, TupleCopyableAny, TupleCopyableAnyCopyableAny,
    TupleElementOfImplCorpusTypeCopyableAny, TupleElementOfImplCorpusTypeTuple, TupleElementOfImplCorpusTypeU8,
    TupleElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeVariantVariant, TupleFnMapImpl, TupleI32Set,
    TupleI32SetAssociativeContainerOfImpl, TupleI32VectorI32, TupleI32VectorSequenceContainerOfImpl, TupleModule,
    TupleModuleGraphSpec, TupleSimd128Domain, TupleStringArbitraryImplString, TupleStringArbitraryImplValue,
    TupleStringBasicStringCopyableAny, TupleStringBasicStringI8, TupleStringBasicStringString,
    TupleSubTypeSequenceContainerOfImpl, TupleU8ArbitraryImpl, TupleU8ElementOfImplCorpusType, TupleU8Tuple,
    TupleValueTypeElementOfImpl, TupleVariant, TupleWasmOpcode, TupleWasmOpcodeElementOfImplFloat32,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    ACTUAL_SIZE, ACTUAL_SIZE_2, ACTUAL_SIZE_3, ACTUAL_SIZE_4, AggregateOfImplInitClosureU8InRangeImpl,
    AggregateOfImplU8InRangeImplSourceModuleSpec, AggregateOfImplU8InRangeImplU8,
    AggregateOfImplWasmOpcodeElementOfImplSimd128, AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplWasmOpcode;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::OneOfImplConstructorOfClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::type_support::get_type_name_if_user_defined_string_tuple_4;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, Module, NumType, RecursionGroup, StructType, ValType,
};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::FindOrPrepareInsertSmallString;
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOrCopyableAnyTuple;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::meta;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{domain_type_erasure, serialization_helpers};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplString,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, GrowOne, MutateElement, ParseCorpus, ParseCorpus_2,
    SequenceContainerOfImplConstructorOfClosureSubType, SequenceContainerOfImplConstructorOfClosureValType,
    SequenceContainerOfImplDriverActionSpec, SequenceContainerOfImplFieldType, SequenceContainerOfImplI32,
    SequenceContainerOfImplI8InRangeImpl, SequenceContainerOfImplModule, SequenceContainerOfImplRecursionGroup,
    SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplU8,
    SerializeCorpus,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{Domain, UntypedMutate};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBaseU8InRangeImpl, PrintUserValue, ToCorpus,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    DomainModel, GetPrinter, GetPrinter_2, GetPrinter_3, ParseCorpus_3, ParseCorpus_4, TypedDomainConcept,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImplNumTypeVariant, MapImplValue, ReversibleMapImpl, ReversibleMapImplArbitrarySimdClosure,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers::{
    CallBool, CallU8, ParseWithDomainTupleClosure, ParseWithDomainTupleClosure0, ParseWithDomainTupleClosureUsize,
    SerializeCorpusCopyableAny, SerializeWithDomainTupleClosure, parse_with_domain_tuple,
    parse_with_domain_tuple_tuple, parse_with_domain_tuple_tuple_3, serialize_with_domain_tuple,
    serialize_with_domain_tuple_tuple_2,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::{
    InitTraversalContext, TraversalContext,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    CallWith11I, CallWith11I_2, CallWith15I, CallWith15I_3, CallWith2I, CallWith3I, CallWith3I_2, CallWith3I_3,
    CallWith4I, CallWith8I, CallWith8I_2, CallWithI, CallWithI_2, CallWithIs, CallWithIsAnd10Is, CallWithIsAnd3Is,
    CallWithIsAnd7Is, CallWithIsAndIs, Call_2, Call_4, Call_6, Call_7, SwitchClosure, apply_index, apply_index_1,
    apply_index_1_2, apply_index_2, apply_index_2_2, apply_index_2_3, apply_index_3, apply_index_3_2, apply_index_4,
    apply_index_4_2, apply_index_4_3, apply_index_from_value_closure_1,
    apply_index_init_with_traversal_ctx_closure_1_2, apply_index_init_with_traversal_ctx_closure_2,
    apply_index_update_memory_dictionary_closure_2, apply_index_update_memory_dictionary_closure_4,
    apply_index_validate_corpus_value_closure_1, apply_index_validate_corpus_value_closure_2,
    apply_index_validate_corpus_value_closure_2_2, apply_index_validate_corpus_value_closure_2_3,
    bind_aggregate_value_3, bind_aggregate_value_4, bind_aggregate_value_tuple_2, switch,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::{
    FromCorpusClosure, IRObject, IRObjectToCorpusClosure, IRObjectToCorpusClosure_2,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::status::prefix;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    TableOfRecentlyComparedBuffers, TablesOfRecentCompares,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AggregatePrinterDriverActionSpec, AggregatePrinterModuleGraphSpec,
};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::NewWithZone;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::functional::function_ref;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::functional::function_ref::FunctionRef;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::algorithm::CallWithOps;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::array::array;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::{Assign, equal_to};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::iterator::__wrap_iter;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::list::{CreateNode, DeleteNode, __list_imp};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::{
    OptionalElementOfImplCorpusTypeList, OptionalElementOfImplCorpusTypeTuple,
    OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
    OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType, OptionalI32ListTuple, OptionalI32Tuple,
    OptionalI32TupleBool, OptionalI32TupleU8, OptionalI32Vector, __optional_storage_base,
};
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
    NewMove_2, TupleAggregateOfImpl, TupleElementOfImplArbitraryImpl, TupleI32I32, TupleI32I32U8,
    TupleI32I32U8Allocator, TupleInRangeImpl, TupleList, TupleListList, TupleOptional, TupleOptionalOptional_2,
    TupleOptionalOptional_3, TupleOptional_2, TupleSequenceContainerOfImpl, TupleStringBasicStringFlagsU16,
    TupleStringBasicStringFlagsU8, TupleTuple, TupleVector, __tuple_impl_3, __tuple_leaf, apply_init_closure,
    apply_move_4, apply_move_5, apply_move_6, apply_move_9, get_copy_0_tuple_2, get_copy_1_tuple_2, get_copy_2_3,
    get_mut, get_mut_0, get_mut_0_2, get_mut_0_3, get_mut_0_4, get_mut_0_tuple_3, get_mut_1, get_mut_1_2, get_mut_1_3,
    get_mut_1_4, get_mut_1_tuple_3, get_mut_2, get_mut_2_2, get_mut_2_3, get_mut_2_tuple_2, get_mut_3_tuple_2,
    get_mut_5, get_mut_7, get_mut_optional_0_2, get_mut_optional_1_2, get_mut_optional_tuple, get_mut_optional_tuple_2,
    get_mut_tuple_ref, get_mut_tuple_ref_2, get_mut_tuple_ref_3, tuple_1, tuple_16, tuple_1_3, tuple_1_4, tuple_2_2,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::type_traits::{
    CallWith16Inner, CallWith2Ops, CallWith3Args, CallWith3Inner, CallWith4Inner, CallWith4Ops, CallWithArgsAndArgs,
    CallWithAs,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::{in_place_t, pair};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::VectorConstructTransaction;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::template_utils;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::flags::Flags;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::template_utils::GetOperation;
#[cfg(not(feature = "libv8.so"))]
use crate::src::maglev::maglev_known_node_aspects::{Begin, End};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, flat_hash_set};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::container::internal::{container_memory, raw_hash_set};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{HashElement, HashKey};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    EqualTo, raw_hash_set_2, raw_hash_set_iterator,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::{
    OperatorBase, StatusOrData, StatusOrData_2,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::status::status::ok_status;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::status::statusor::{
    StatusOr, StatusOrElementOfImplCorpusTypeTupleElementOfImplCorpusType,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::Size;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    FromValueWithValueI32, FromValueWithValueI32Tuple, FromValueWithValueWasmOpcode, GetValueElementOfImplCorpusType,
    NewWithV, ReportBadSeedAndExit, WithSeeds,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{AggregatePrinter, AutodetectAggregatePrinter};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::variant::variant_3;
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
use crate::src::utils::boxed_float::Float32;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::value_type::ValueType;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_opcodes::WasmOpcode;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares;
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
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry, GetMatchingContainerDictionaryEntries, Insert,
};
#[cfg(feature = "libv8.so")]
use crate::lib::tuple::ConstructMove;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RequireCustomCorpusType {
    No,
    Yes,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImpl4<T, const REQUIRE_CUSTOM: i32, Inner0, Inner1, Inner2, Inner3, U = T> {
    pub base: DomainBase<
        AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>,
        T,
        U,
        vector<U, allocator<U>>,
        vector<T, allocator<T>>,
    >,
    pub inner: tuple_4<Inner0, Inner1, Inner2, Inner3>,
}

#[cfg(feature = "unittests")]
pub type AggregateOfImplI32ArbitraryImpl = AggregateOfImpl4<
    array<i32, 4>,
    { RequireCustomCorpusType::No as i32 },
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
>;

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, U: Copy>
    AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>
{
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        TupleImplUsize_2<Inner0, Inner1, Inner2, Inner3>: tuple::ConstructMove,
    {
        *(this as *mut DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>) = DomainBase::<
            AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>,
            T,
            U,
            vector<U, allocator<U>>,
            vector<T, allocator<T>>,
        >::new_move(
            other as *mut DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>,
        );
        tuple_4::<Inner0, Inner1, Inner2, Inner3>::construct_move(&raw mut (*this).inner, &raw mut (*other).inner);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: in_place_t,
        inner: *mut Inner0,
        inner_2: *mut Inner1,
        inner_3: *mut Inner2,
        inner_4: *mut Inner3,
    ) where
        DomainModel<Self, T>: rt::Destroy + domain_base::Construct<Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
        tuple_4<Inner0, Inner1, Inner2, Inner3>: ConstructI32ArbitraryImpl<*mut Inner0, *mut Inner1, Inner2, Inner3>,
    {
        *(this as *mut DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>) = DomainBase::<
            AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>,
            T,
            U,
            vector<U, allocator<U>>,
            vector<T, allocator<T>>,
        >::new();
        <tuple_4<Inner0, Inner1, Inner2, Inner3> as ConstructI32ArbitraryImpl<
            *mut Inner0,
            *mut Inner1,
            Inner2,
            Inner3,
        >>::construct(&raw mut (*this).inner, inner, inner_2, inner_3, inner_4);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn mutate<V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        val: *mut U,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) where
        *mut U: BindAggregateMut<V, W, X, Y>,
        SwitchClosure<4, AggregateOfImplMutateClosure<Self, tuple_4<*mut V, *mut W, *mut X, *mut Y>>>: CallWith3I<
            *const Option<unsafe fn(*mut AggregateOfImplMutateClosure<Self, tuple_4<*mut V, *mut W, *mut X, *mut Y>>)>,
        >,
    {
        let size = rt::room!(integral_constant<i32>);
        let mut bound = <*mut U as BindAggregateMut<V, W, X, Y>>::bind_aggregate(val, size);
        // Filter the tuple to only the mutable fields.
        // The const ones can't be mutated.
        // Eg in `std::pair<const int, int>` for maps.
        let offset =
            uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(&raw mut prng, 0, ACTUAL_SIZE_4 as i32);
        switch::<
            AggregateOfImplMutateClosure<
                AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>,
                tuple_4<*mut V, *mut W, *mut X, *mut Y>,
            >,
            4,
        >(
            offset as usize,
            AggregateOfImplMutateClosure::<
                AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>,
                tuple_4<*mut V, *mut W, *mut X, *mut Y>,
            > {
                this_: this,
                bound: &raw mut bound,
                prng: &raw mut prng,
                metadata,
                only_shrink: &raw mut only_shrink,
            },
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: *const U)
    where
        AggregateOfImplValidateCorpusValueClosure<Self, U>: CallWith3I_2<
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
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
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_4::<
            AggregateOfImplValidateCorpusValueClosure<
                AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>,
                U,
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
        >(AggregateOfImplValidateCorpusValueClosure::<
            AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>,
            U,
        > {
            result: ret,
            this_: this,
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner1, ArbitraryImpl<U>, V>
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: functional::Destroy,
        Inner1: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
        Inner0: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    {
        tuple_4::<Inner0, Inner1, Inner1, ArbitraryImpl<U>>::destroy_4(&raw mut (*this).inner);
        DomainBase::<
            AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner1, ArbitraryImpl<U>, V>,
            T,
            V,
            vector<V, allocator<V>>,
            vector<T, allocator<T>>,
        >::destroy(this as *mut DomainBase<Self, T, V, vector<V, allocator<V>>, vector<T, allocator<T>>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImpl<T, const REQUIRE_CUSTOM: i32, Inner0, Inner1, U, V> {
    pub base: DomainBase<
        AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>,
        T,
        U,
        vector<U, allocator<U>>,
        vector<T, allocator<T>>,
    >,
    pub inner: V,
    pub _of: std::marker::PhantomData<(Inner0, Inner1)>,
}

#[cfg(feature = "unittests")]
pub type AggregateOfImplSimd128 = AggregateOfImpl<
    array<Simd128, 2>,
    { RequireCustomCorpusType::No as i32 },
    Domain<Simd128>,
    Domain<Simd128>,
    TupleCopyableAnyCopyableAny,
    TupleSimd128Domain,
>;

impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>
{
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>: NewCopy,
        V: ConstructCopyString,
    {
        *(this as *mut DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>) =
            <DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>> as NewCopy>::new_copy(
                other as *const DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>,
            );
        <V as ConstructCopyString>::construct_copy(&raw mut (*this).inner, &raw const (*other).inner);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        V: ConstructMoveI32,
    {
        *(this as *mut DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>) = DomainBase::<
            AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>,
            T,
            U,
            vector<U, allocator<U>>,
            vector<T, allocator<T>>,
        >::new_move(
            other as *mut DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>,
        );
        <V as ConstructMoveI32>::construct_move(&raw mut (*this).inner, &raw mut (*other).inner);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        V: Destroy_3,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
        U: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    {
        <V as Destroy_3>::destroy(&raw mut (*this).inner);
        DomainBase::<
            AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>,
            T,
            U,
            vector<U, allocator<U>>,
            vector<T, allocator<T>>,
        >::destroy_2(this as *mut DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: in_place_t, inner: *mut Inner0, inner_2: *mut Inner1)
    where
        DomainModel<Self, T>: rt::Destroy + domain_base::Construct<Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
        V: ConstructI32<Inner0, Inner1>,
    {
        *(this as *mut DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>) = DomainBase::<
            AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>,
            T,
            U,
            vector<U, allocator<U>>,
            vector<T, allocator<T>>,
        >::new();
        <V as ConstructI32<Inner0, Inner1>>::construct(&raw mut (*this).inner, inner, inner_2);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init_bit_gen_ref(ret: *mut U, this: *mut Self, mut prng: BitGenRef)
    where
        __split_buffer<U>: rt::Destroy,
        optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        U: v8_maybe::Destroy<(), (), (), 0, 0, 0>
            + memory_pool::ConstructMove<*const U, 0, (), (), (), (), (), (), (), (), (), ()>
            + memory_pool::ConstructMove<*mut U, 0, (), (), (), (), (), (), (), (), (), ()>,
        Self: FromValue<U, T, (), (), (), (), ()> + ValidateCorpusValue<U, (), (), (), (), ()>,
        DomainBase<Self, T, U>: ReportBadSeedAndExit<T>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        AggregateOfImplInitClosure_2<T, REQUIRE_CUSTOM, Inner0, Inner1>:
            CallWith2Ops<U, *mut Inner0, *mut Inner1, Inner0, Inner1>,
        *mut V: Get<*mut Inner0, 0, Inner0, Inner1> + Get<*mut Inner1, 1, Inner0, Inner1>,
    {
        {
            let mut seed = rt::room::<optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>>();
            <DomainBase<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>, T, U>>::maybe_get_random_seed_bit_gen_ref::<()>(&raw mut seed, this as *mut DomainBase<Self, T, U>, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::to_bool(&raw const seed) {
                <U as memory_pool::ConstructMove<*const U, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(
                    ret,
                    optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::deref_mut(&raw mut seed),
                );
                return;
            }
        }
        apply_move_5::<
            U,
            AggregateOfImplInitClosure_2<T, REQUIRE_CUSTOM, Inner0, Inner1>,
            *mut V,
            *mut Inner0,
            *mut Inner1,
            Inner0,
            Inner1,
        >(
            ret,
            &mut AggregateOfImplInitClosure_2::<T, REQUIRE_CUSTOM, Inner0, Inner1> {
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
            &raw mut (*this).inner,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init_with_traversal_ctx_bit_gen_ref_2<W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        ret: *mut StatusOr<U>,
        this: *mut Self,
        mut prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    ) where
        __split_buffer<U>: rt::Destroy,
        optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        InitTraversalContext<Inner0>: rt::Destroy,
        StatusOr<list<X, allocator<X>>>: rt::Destroy,
        InitTraversalContext<Inner1>: rt::Destroy,
        StatusOr<T2>: rt::Destroy,
        W: rt::Destroy + New,
        U: rt::Destroy
            + v8_maybe::Destroy<(), (), (), 0, 0, 0>
            + memory_pool::ConstructMove<*const U, 0, (), (), (), (), (), (), (), (), (), ()>
            + memory_pool::ConstructMove<*mut U, 0, (), (), (), (), (), (), (), (), (), ()>
            + ConstructI32List<X, T2, list<X, allocator<X>>>,
        Self: FromValue<U, T, (), (), (), (), ()> + ValidateCorpusValue<U, (), (), (), (), ()>,
        DomainBase<Self, T, U>: ReportBadSeedAndExit<T>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        Y: InitWithTraversalCtx<
                list<X, allocator<X>>,
                StatusOrData<list<X, allocator<X>>>,
                InitTraversalContext<Inner0>,
                (),
            >,
        *mut V: Get<*mut Inner0, 0, Inner0, Inner1> + Get<*mut Inner1, 1, Inner0, Inner1>,
        optional_2<
            list<X, allocator<X>>,
            __optional_move_base<list<X, allocator<X>>, __optional_destruct_base<list<X, allocator<X>>>>,
        >: Emplace<list<X, allocator<X>>, list<X, allocator<X>>>,
        *mut W: Get<
                *mut optional_2<
                    list<X, allocator<X>>,
                    __optional_move_base<list<X, allocator<X>>, __optional_destruct_base<list<X, allocator<X>>>>,
                >,
                0,
                optional_2<
                    list<X, allocator<X>>,
                    __optional_move_base<list<X, allocator<X>>, __optional_destruct_base<list<X, allocator<X>>>>,
                >,
                Z,
            > + Get<
                *mut Z,
                1,
                optional_2<
                    list<X, allocator<X>>,
                    __optional_move_base<list<X, allocator<X>>, __optional_destruct_base<list<X, allocator<X>>>>,
                >,
                Z,
            >,
        T2_2: InitWithTraversalCtx<T2, StatusOrData<T2>, InitTraversalContext<Inner1>, ()>,
        Z: Emplace<T2, T2> + Deref_2<T2>,
        OperatorBase<T2>: Deref<T2>,
    {
        {
            let mut status_value = rt::room!(status::Status);
            TraversalContext::<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>>::status(
                &raw mut status_value,
                ctx as *const TraversalContext<Self>,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !status::Status::ok(&raw const status_value) {
                <StatusOr<U>>::construct_from_status_status(ret, &raw const status_value);
                return;
            }
        }
        {
            let mut seed = rt::room::<optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>>();
            <DomainBase<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>, T, U>>::maybe_get_random_seed_bit_gen_ref::<()>(&raw mut seed, this as *mut DomainBase<Self, T, U>, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::to_bool(&raw const seed) {
                <StatusOr<U>>::construct_from_u_2::<*mut U, U>(
                    ret,
                    optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::deref_move(&raw mut seed),
                );
                return;
            }
        }
        apply_index_init_with_traversal_ctx_closure_2::<U, T, REQUIRE_CUSTOM, Inner0, Inner1, V, W, X, Y, Z, T2, T2_2>(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure_2::<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>> {
                this_: this,
                prng: &raw mut prng,
                ctx,
            },
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn mutate<W: Copy, X: Copy>(
        this: *mut Self,
        val: *mut U,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) where
        *mut U: BindAggregateI32<W, X>,
        SwitchClosure<2, AggregateOfImplMutateClosure<Self, tuple_2<*mut W, *mut X>>>: CallWithI<
                *const Option<unsafe fn(*mut AggregateOfImplMutateClosure<Self, tuple_2<*mut W, *mut X>>)>,
                (),
                (),
                (),
                (),
                (),
            >,
    {
        let size = rt::room!(integral_constant<i32>);
        let mut bound = <*mut U as BindAggregateI32<W, X>>::bind_aggregate(val, size);
        // Filter the tuple to only the mutable fields.
        // The const ones can't be mutated.
        // Eg in `std::pair<const int, int>` for maps.
        let offset =
            uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(&raw mut prng, 0, ACTUAL_SIZE_2 as i32);
        switch::<
            AggregateOfImplMutateClosure<
                AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>,
                tuple_2<*mut W, *mut X>,
            >,
            2,
        >(
            offset as usize,
            AggregateOfImplMutateClosure::<
                AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>,
                tuple_2<*mut W, *mut X>,
            > {
                this_: this,
                bound: &raw mut bound,
                prng: &raw mut prng,
                metadata,
                only_shrink: &raw mut only_shrink,
            },
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn update_memory_dictionary<W: Copy, X: Copy>(
        this: *mut Self,
        val: *const U,
        mut cmp_tables: *const TablesOfRecentCompares,
    ) where
        *const U: BindAggregate<tuple_2_2<*const W, *const X>>,
    {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = <*const U as BindAggregate<tuple_2_2<*const W, *const X>>>::bind_aggregate(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_2::<
            UpdateMemoryDictionaryClosure<
                AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>,
                tuple_2_2<*const W, *const X>,
            >,
        >(UpdateMemoryDictionaryClosure::<
            AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>,
            tuple_2_2<*const W, *const X>,
        > {
            this_: this,
            bound: &raw mut bound,
            cmp_tables: &raw mut cmp_tables,
        });
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn update_memory_dictionary_tuple<W: Copy, X: Copy, Y: Copy, Z: Copy, const N: usize>(
        this: *mut Self,
        val: *const U,
        mut cmp_tables: *const TablesOfRecentCompares,
    ) where
        *const U: BindAggregateElementOfImplCorpusType<W, X>,
        Y: UpdateMemoryDictionary<Z, (), ()>,
        *mut V: Get<*mut Y, N, Inner0, Inner1>,
        *mut tuple_2_2<*const W, *const X>: GetTupleMut_2<Z, N>,
    {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = <*const U as BindAggregateElementOfImplCorpusType<W, X>>::bind_aggregate(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index::<
            UpdateMemoryDictionaryClosure<
                AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>,
                tuple_2_2<*const W, *const X>,
            >,
            Y,
            Z,
            N,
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
        >(UpdateMemoryDictionaryClosure::<
            AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>,
            tuple_2_2<*const W, *const X>,
        > {
            this_: this,
            bound: &raw mut bound,
            cmp_tables: &raw mut cmp_tables,
        });
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_value_2(this: *const Self, value: *const U) -> T
    where
        AggregateOfImplGetValueClosure<Self, U>: CallWithI<T, (), (), (), (), ()>,
    {
        apply_index_2_3::<
            AggregateOfImplGetValueClosure<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>, U>,
            T,
            (),
            (),
            (),
            (),
            (),
        >(AggregateOfImplGetValueClosure::<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>, U> {
            this_: this,
            value,
        })
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_value(ret: *mut T, this: *const Self, value: *const U)
    where
        AggregateOfImplGetValueClosure<Self, U>: CallWithIs<T, (), (), (), (), (), ()>,
    {
        apply_index_2_2::<
            T,
            AggregateOfImplGetValueClosure<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>, U>,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            ret,
            AggregateOfImplGetValueClosure::<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>, U> {
                this_: this,
                value,
            },
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn from_value<W: Copy, X: Copy>(
        ret: *mut optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
        this: *const Self,
        value: *const T,
    ) where
        AggregateOfImplFromValueClosure<T, Self>:
            CallWithIs<optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>, W, X, (), (), (), ()>,
    {
        apply_index_2_2::<
            optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
            AggregateOfImplFromValueClosure<T, AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>>,
            W,
            X,
            (),
            (),
            (),
            (),
            (),
        >(
            ret,
            AggregateOfImplFromValueClosure::<T, AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>> {
                value,
                this_: this,
            },
        );
    }

    /// Use the generic serializer when no custom corpus type is used, since it is
    /// more efficient. Eg a string value can be serialized as a string instead of
    /// as a sequence of char values.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn parse_corpus<W: Copy, X: Copy, Y: Copy>(
        ret: *mut optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
        this: *const Self,
        obj: *const IRObject,
    ) where
        ParseWithDomainTupleClosure<V>:
            CallWithIs<optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>, W, X, Y, (), (), ()>,
    {
        parse_with_domain_tuple::<U, V, 2, W, X, Y>(ret, &raw const (*this).inner, obj, 0);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const U)
    where
        SerializeWithDomainTupleClosure<V, U>: CallWithI_2<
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
            >,
    {
        serialize_with_domain_tuple::<V, U, 2>(ret, &raw const (*this).inner, v);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn validate_corpus_value_tuple<W: Copy, X: Copy>(
        ret: *mut status::Status,
        this: *const Self,
        corpus_value: *const U,
    ) where
        Inner0: ValidateCorpusValue<W, (), (), (), (), ()>,
        *const V: GetI32<Inner0, 0, Inner0, Inner1> + GetI32<Inner1, 1, Inner0, Inner1>,
        *const U: GetTuple<W, X> + GetTuple_2<X, W>,
        Inner1: ValidateCorpusValue<X, (), (), (), (), ()>,
    {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_2::<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V, W, X>(
            AggregateOfImplValidateCorpusValueClosure::<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>, U> {
                result: ret,
                this_: this,
                corpus_value,
            },
        );
        core::mem::forget(_result);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn validate_corpus_value_element_of_impl_corpus_type<W: Copy>(
        ret: *mut status::Status,
        this: *const Self,
        corpus_value: *const U,
    ) where
        Inner0: ValidateCorpusValueElementOfImplCorpusType,
        *const V: GetI32<Inner0, 0, Inner0, Inner1> + GetI32<Inner1, 1, Inner0, Inner1>,
        *const U: GetElementOfImplCorpusType<W> + GetElementOfImplCorpusType_2<W>,
        Inner1: ValidateCorpusValue<W, (), (), (), (), ()>,
    {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_2_3::<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V, W>(
            AggregateOfImplValidateCorpusValueClosure::<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>, U> {
                result: ret,
                this_: this,
                corpus_value,
            },
        );
        core::mem::forget(_result);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImpl3<
    T,
    const REQUIRE_CUSTOM: i32,
    Inner0,
    Inner1,
    Inner2,
    U = ElementOfImplCorpusType,
    V = CopyableAny,
    W = V,
> {
    pub base: DomainBase<
        AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
        T,
        tuple::tuple<U, V, W>,
        vector<tuple::tuple<U, V, W>, allocator<tuple::tuple<U, V, W>>>,
        vector<T, allocator<T>>,
    >,
    pub inner: tuple::tuple<Inner0, Inner1, Inner2>,
}

#[cfg(feature = "unittests")]
pub type AggregateOfImplSimd128DomainSimd128 = AggregateOfImpl3<
    array<Simd128, 3>,
    { RequireCustomCorpusType::No as i32 },
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
    CopyableAny,
    CopyableAny,
    CopyableAny,
>;

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy>
    AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>
{
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        DomainBase<
            Self,
            T,
            tuple::tuple<U, V, W>,
            vector<tuple::tuple<U, V, W>, allocator<tuple::tuple<U, V, W>>>,
            vector<T, allocator<T>>,
        >: NewCopy,
        tuple::tuple<Inner0, Inner1, Inner2>: memory_pool::ConstructMove<
                *const tuple::tuple<Inner0, Inner1, Inner2>,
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
            >,
    {
        *(this as *mut DomainBase<
            Self,
            T,
            tuple::tuple<U, V, W>,
            vector<tuple::tuple<U, V, W>, allocator<tuple::tuple<U, V, W>>>,
            vector<T, allocator<T>>,
        >) = <DomainBase<
            Self,
            T,
            tuple::tuple<U, V, W>,
            vector<tuple::tuple<U, V, W>, allocator<tuple::tuple<U, V, W>>>,
            vector<T, allocator<T>>,
        > as NewCopy>::new_copy(
            other
                as *const DomainBase<
                    Self,
                    T,
                    tuple::tuple<U, V, W>,
                    vector<tuple::tuple<U, V, W>, allocator<tuple::tuple<U, V, W>>>,
                    vector<T, allocator<T>>,
                >,
        );
        <tuple::tuple<Inner0, Inner1, Inner2> as memory_pool::ConstructMove<
            *const tuple::tuple<Inner0, Inner1, Inner2>,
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
        >>::construct_move(&raw mut (*this).inner, &raw const (*other).inner);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        tuple::tuple<Inner0, Inner1, Inner2>: memory_pool::ConstructMove<
                *mut tuple::tuple<Inner0, Inner1, Inner2>,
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
            >,
    {
        *(this as *mut DomainBase<
            Self,
            T,
            tuple::tuple<U, V, W>,
            vector<tuple::tuple<U, V, W>, allocator<tuple::tuple<U, V, W>>>,
            vector<T, allocator<T>>,
        >) = DomainBase::<
            AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
            T,
            tuple::tuple<U, V, W>,
            vector<tuple::tuple<U, V, W>, allocator<tuple::tuple<U, V, W>>>,
            vector<T, allocator<T>>,
        >::new_move(
            other
                as *mut DomainBase<
                    Self,
                    T,
                    tuple::tuple<U, V, W>,
                    vector<tuple::tuple<U, V, W>, allocator<tuple::tuple<U, V, W>>>,
                    vector<T, allocator<T>>,
                >,
        );
        <tuple::tuple<Inner0, Inner1, Inner2> as memory_pool::ConstructMove<
            *mut tuple::tuple<Inner0, Inner1, Inner2>,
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
        >>::construct_move(&raw mut (*this).inner, &raw mut (*other).inner);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: in_place_t,
        inner: *mut Inner0,
        inner_2: *mut Inner1,
        inner_3: *mut Inner2,
    ) where
        DomainModel<Self, T>: rt::Destroy + domain_base::Construct<Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
        tuple::tuple<Inner0, Inner1, Inner2>: ConstructBool<*mut Inner0, *mut Inner1, Inner2, Inner0>,
    {
        *(this as *mut DomainBase<
            Self,
            T,
            tuple::tuple<U, V, W>,
            vector<tuple::tuple<U, V, W>, allocator<tuple::tuple<U, V, W>>>,
            vector<T, allocator<T>>,
        >) = DomainBase::<
            AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
            T,
            tuple::tuple<U, V, W>,
            vector<tuple::tuple<U, V, W>, allocator<tuple::tuple<U, V, W>>>,
            vector<T, allocator<T>>,
        >::new();
        <tuple::tuple<Inner0, Inner1, Inner2> as ConstructBool<*mut Inner0, *mut Inner1, Inner2, Inner0>>::construct(
            &raw mut (*this).inner,
            inner,
            inner_2,
            inner_3,
        );
    }

    #[inline]
    pub unsafe fn init<const N: usize>(ret: *mut tuple::tuple<U, V, W>, this: *mut Self, mut prng: BitGenRef)
    where
        optional_2<
            tuple::tuple<U, V, W>,
            __optional_move_base<tuple::tuple<U, V, W>, __optional_destruct_base<tuple::tuple<U, V, W>>>,
        >: rt::Destroy,
        DomainBase<Self, T, tuple::tuple<U, V, W>>: MaybeGetRandomSeed_2<tuple::tuple<U, V, W>>,
        tuple::tuple<U, V, W>:
            memory_pool::ConstructMove<*const tuple::tuple<U, V, W>, 0, (), (), (), (), (), (), (), (), (), ()>,
        AggregateOfImplInitClosure_4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2>:
            CallWith3Inner<tuple::tuple<U, V, W>, *mut Inner0, *mut Inner1, *mut Inner2, Inner0, Inner1, Inner2>,
    {
        {
            let mut seed = rt::room::<
                optional_2<
                    tuple::tuple<U, V, W>,
                    __optional_move_base<tuple::tuple<U, V, W>, __optional_destruct_base<tuple::tuple<U, V, W>>>,
                >,
            >();
            <DomainBase<Self, T, tuple::tuple<U, V, W>> as MaybeGetRandomSeed_2<tuple::tuple<U, V, W>>>::maybe_get_random_seed(&raw mut seed, this as *mut DomainBase<Self, T, tuple::tuple<U, V, W>>, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<
                tuple::tuple<U, V, W>,
                __optional_move_base<tuple::tuple<U, V, W>, __optional_destruct_base<tuple::tuple<U, V, W>>>,
            >::to_bool_2(&raw const seed)
            {
                <tuple::tuple<U, V, W> as memory_pool::ConstructMove<
                    *const tuple::tuple<U, V, W>,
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
                >>::construct_move(
                    ret,
                    optional_2::<
                        tuple::tuple<U, V, W>,
                        __optional_move_base<tuple::tuple<U, V, W>, __optional_destruct_base<tuple::tuple<U, V, W>>>,
                    >::deref_mut_2(&raw mut seed),
                );
                return;
            }
        }
        apply_init_closure::<
            U,
            V,
            W,
            AggregateOfImplInitClosure_4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2>,
            Inner0,
            Inner1,
            Inner2,
            N,
        >(
            ret,
            &mut AggregateOfImplInitClosure_4::<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2> {
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
            &raw mut (*this).inner,
        );
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<tuple::tuple<U, V, W>>,
        this: *mut Self,
        mut prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    ) where
        optional_2<
            tuple::tuple<U, V, W>,
            __optional_move_base<tuple::tuple<U, V, W>, __optional_destruct_base<tuple::tuple<U, V, W>>>,
        >: rt::Destroy,
        DomainBase<Self, T, tuple::tuple<U, V, W>>: MaybeGetRandomSeed_2<tuple::tuple<U, V, W>>,
        tuple::tuple<U, V, W>:
            memory_pool::ConstructMove<*mut tuple::tuple<U, V, W>, 0, (), (), (), (), (), (), (), (), (), ()>,
        AggregateOfImplInitWithTraversalCtxClosure_2<Self>: CallWithIsAndIs<StatusOr<tuple::tuple<U, V, W>>>,
    {
        {
            let mut status_value = rt::room!(status::Status);
            TraversalContext::<AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>>::status(
                &raw mut status_value,
                ctx as *const TraversalContext<Self>,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !status::Status::ok(&raw const status_value) {
                <StatusOr<tuple::tuple<U, V, W>>>::construct_from_status_status(ret, &raw const status_value);
                return;
            }
        }
        {
            let mut seed = rt::room::<
                optional_2<
                    tuple::tuple<U, V, W>,
                    __optional_move_base<tuple::tuple<U, V, W>, __optional_destruct_base<tuple::tuple<U, V, W>>>,
                >,
            >();
            <DomainBase<Self, T, tuple::tuple<U, V, W>> as MaybeGetRandomSeed_2<tuple::tuple<U, V, W>>>::maybe_get_random_seed(&raw mut seed, this as *mut DomainBase<Self, T, tuple::tuple<U, V, W>>, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<
                tuple::tuple<U, V, W>,
                __optional_move_base<tuple::tuple<U, V, W>, __optional_destruct_base<tuple::tuple<U, V, W>>>,
            >::to_bool_2(&raw const seed)
            {
                <StatusOr<tuple::tuple<U, V, W>>>::construct_from_u_2::<
                    *mut tuple::tuple<U, V, W>,
                    tuple::tuple<U, V, W>,
                >(
                    ret,
                    optional_2::<
                        tuple::tuple<U, V, W>,
                        __optional_move_base<tuple::tuple<U, V, W>, __optional_destruct_base<tuple::tuple<U, V, W>>>,
                    >::deref_move_2(&raw mut seed),
                );
                return;
            }
        }
        apply_index_3::<
            StatusOr<tuple::tuple<U, V, W>>,
            AggregateOfImplInitWithTraversalCtxClosure_2<
                AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
            >,
        >(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure_2::<
                AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
            > {
                this_: this,
                prng: &raw mut prng,
                ctx,
            },
        );
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut tuple::tuple<U, V, W>,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) where
        SwitchClosure<3, AggregateOfImplMutateClosure<Self, tuple::tuple<*mut U, *mut V, *mut W>>>: CallWith2I<
            *const Option<unsafe fn(*mut AggregateOfImplMutateClosure<Self, tuple::tuple<*mut U, *mut V, *mut W>>)>,
        >,
    {
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_tuple_2::<U, V, W>(val, size);
        // Filter the tuple to only the mutable fields.
        // The const ones can't be mutated.
        // Eg in `std::pair<const int, int>` for maps.
        let offset =
            uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(&raw mut prng, 0, ACTUAL_SIZE_3 as i32);
        switch::<
            AggregateOfImplMutateClosure<
                AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
                tuple::tuple<*mut U, *mut V, *mut W>,
            >,
            3,
        >(
            offset as usize,
            AggregateOfImplMutateClosure::<
                AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
                tuple::tuple<*mut U, *mut V, *mut W>,
            > {
                this_: this,
                bound: &raw mut bound,
                prng: &raw mut prng,
                metadata,
                only_shrink: &raw mut only_shrink,
            },
        );
    }

    #[inline]
    pub unsafe fn get_value(this: *const Self, value: *const tuple::tuple<U, V, W>) -> T
    where
        AggregateOfImplGetValueClosure<Self, tuple::tuple<U, V, W>>: CallWith2I<T>,
    {
        apply_index_3_2::<
            AggregateOfImplGetValueClosure<
                AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
                tuple::tuple<U, V, W>,
            >,
            T,
        >(AggregateOfImplGetValueClosure::<
            AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
            tuple::tuple<U, V, W>,
        > {
            this_: this,
            value,
        })
    }

    #[inline]
    pub unsafe fn get_value_tuple(ret: *mut T, this: *const Self, value: *const tuple::tuple<U, V, W>)
    where
        AggregateOfImplGetValueClosure<Self, tuple::tuple<U, V, W>>: CallWithIsAndIs<T>,
    {
        apply_index_3::<
            T,
            AggregateOfImplGetValueClosure<
                AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
                tuple::tuple<U, V, W>,
            >,
        >(
            ret,
            AggregateOfImplGetValueClosure::<
                AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
                tuple::tuple<U, V, W>,
            > {
                this_: this,
                value,
            },
        );
    }

    #[inline]
    pub unsafe fn from_value(
        ret: *mut optional_2<
            tuple::tuple<U, V, W>,
            __optional_move_base<tuple::tuple<U, V, W>, __optional_destruct_base<tuple::tuple<U, V, W>>>,
        >,
        this: *const Self,
        value: *const T,
    ) where
        AggregateOfImplFromValueClosure<T, Self>: CallWithIsAndIs<
            optional_2<
                tuple::tuple<U, V, W>,
                __optional_move_base<tuple::tuple<U, V, W>, __optional_destruct_base<tuple::tuple<U, V, W>>>,
            >,
        >,
    {
        apply_index_3::<
            optional_2<
                tuple::tuple<U, V, W>,
                __optional_move_base<tuple::tuple<U, V, W>, __optional_destruct_base<tuple::tuple<U, V, W>>>,
            >,
            AggregateOfImplFromValueClosure<T, AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>>,
        >(
            ret,
            AggregateOfImplFromValueClosure::<T, AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>> {
                value,
                this_: this,
            },
        );
    }

    #[inline]
    pub unsafe fn parse_corpus(
        ret: *mut optional_2<
            tuple::tuple<U, V, W>,
            __optional_move_base<tuple::tuple<U, V, W>, __optional_destruct_base<tuple::tuple<U, V, W>>>,
        >,
        this: *const Self,
        obj: *const IRObject,
    ) where
        ParseWithDomainTupleClosure<tuple::tuple<Inner0, Inner1, Inner2>>: CallWithIsAndIs<
            optional_2<
                tuple::tuple<U, V, W>,
                __optional_move_base<tuple::tuple<U, V, W>, __optional_destruct_base<tuple::tuple<U, V, W>>>,
            >,
        >,
    {
        parse_with_domain_tuple::<tuple::tuple<U, V, W>, tuple::tuple<Inner0, Inner1, Inner2>, 3, (), (), ()>(
            ret,
            &raw const (*this).inner,
            obj,
            0,
        );
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const tuple::tuple<U, V, W>)
    where
        *mut IRObject: SerializeWithDomainTuple<Inner0, Inner1, Inner2, U, V, W>,
    {
        <*mut IRObject as SerializeWithDomainTuple<Inner0, Inner1, Inner2, U, V, W>>::serialize_with_domain_tuple(
            ret,
            &raw const (*this).inner,
            v,
        );
    }
}

#[cfg(feature = "unittests")]
pub type AggregateOfImplSimd128DomainSimd128Domain = AggregateOfImpl4<
    array<Simd128, 4>,
    { RequireCustomCorpusType::No as i32 },
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
>;

#[cfg(not(feature = "libv8.so"))]
impl<
    T: Copy,
    const REQUIRE_CUSTOM: i32,
    Inner0: Copy,
    Inner1: Copy,
    Inner2: Copy,
    Inner3: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
> AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, tuple_4<U, V, W, X>>
{
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        DomainBase<Self, T, tuple_4<U, V, W, X>>: NewCopy,
        TupleImplUsize_2<Inner0, Inner1, Inner2, Inner3>: tuple::ConstructCopy,
    {
        *(this as *mut DomainBase<Self, T, tuple_4<U, V, W, X>>) =
            <DomainBase<Self, T, tuple_4<U, V, W, X>> as NewCopy>::new_copy(
                other as *const DomainBase<Self, T, tuple_4<U, V, W, X>>,
            );
        tuple_4::<Inner0, Inner1, Inner2, Inner3>::construct_copy(&raw mut (*this).inner, &raw const (*other).inner);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_value(this: *const Self, value: *const tuple_4<U, V, W, X>) -> T
    where
        AggregateOfImplGetValueClosure<Self, tuple_4<U, V, W, X>>: CallWith3I<T>,
    {
        apply_index_4_3::<
            AggregateOfImplGetValueClosure<
                AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, tuple_4<U, V, W, X>>,
                tuple_4<U, V, W, X>,
            >,
            T,
        >(AggregateOfImplGetValueClosure::<
            AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, tuple_4<U, V, W, X>>,
            tuple_4<U, V, W, X>,
        > {
            this_: this,
            value,
        })
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const tuple_4<U, V, W, X>)
    where
        SerializeWithDomainTupleClosure<tuple_4<Inner0, Inner1, Inner2, Inner3>, tuple_4<U, V, W, X>>: CallWith3I_2<
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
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
        serialize_with_domain_tuple::<tuple_4<Inner0, Inner1, Inner2, Inner3>, tuple_4<U, V, W, X>, 4>(
            ret,
            &raw const (*this).inner,
            v,
        );
    }
}

#[cfg(feature = "unittests")]
pub type AggregateOfImplStringValue = AggregateOfImpl<
    pair<string, Value>,
    { RequireCustomCorpusType::No as i32 },
    ArbitraryImplString,
    Domain<Value>,
    TupleStringBasicStringCopyableAny,
    TupleStringArbitraryImplValue,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplU8SequenceContainerOfImplBool = AggregateOfImpl4<
    TupleI32I32U8Allocator,
    { RequireCustomCorpusType::No as i32 },
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    SequenceContainerOfImplU8,
    ArbitraryImplBool,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplU8SequenceContainerOfImplI32 = AggregateOfImpl3<
    TupleI32I32U8,
    { RequireCustomCorpusType::No as i32 },
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    SequenceContainerOfImplU8,
    i32,
    i32,
    vector<u8, allocator<u8>>,
>;

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImpl1<T, const REQUIRE_CUSTOM: i32, Inner0, U, V = TupleVector<Inner0>> {
    pub base: DomainBase<
        AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>,
        T,
        U,
        vector<U, allocator<U>>,
        vector<T, allocator<T>>,
    >,
    pub inner: V,
    pub _of: std::marker::PhantomData<Inner0>,
}

#[cfg(feature = "unittests")]
pub type AggregateOfImplI32 = AggregateOfImpl1<
    tuple_1_3,
    { RequireCustomCorpusType::No as i32 },
    InRangeImpl<i32>,
    tuple_1_3,
    TupleInRangeImpl<InRangeImpl<i32>>,
>;

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, U: Copy, V: Copy>
    AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>
{
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        V: ConstructMove,
    {
        *(this as *mut DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>) = DomainBase::<
            AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>,
            T,
            U,
            vector<U, allocator<U>>,
            vector<T, allocator<T>>,
        >::new_move(
            other as *mut DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>,
        );
        <V as ConstructMove>::construct_move(&raw mut (*this).inner, &raw mut (*other).inner);
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        V: Destroy_2,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    {
        <V as Destroy_2>::destroy(&raw mut (*this).inner);
        DomainBase::<
            AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>,
            T,
            U,
            vector<U, allocator<U>>,
            vector<T, allocator<T>>,
        >::destroy(this as *mut DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>: NewCopy,
        V: ConstructCopy,
    {
        *(this as *mut DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>) =
            <DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>> as NewCopy>::new_copy(
                other as *const DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>,
            );
        <V as ConstructCopy>::construct_copy(&raw mut (*this).inner, &raw const (*other).inner);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        V: Destroy,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
        U: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    {
        <V as Destroy>::destroy(&raw mut (*this).inner);
        DomainBase::<
            AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>,
            T,
            U,
            vector<U, allocator<U>>,
            vector<T, allocator<T>>,
        >::destroy_2(this as *mut DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: in_place_t, inner: *mut Inner0)
    where
        DomainModel<Self, T>: rt::Destroy + domain_base::Construct<Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
        V: Construct<Inner0>,
    {
        *(this as *mut DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>) = DomainBase::<
            AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>,
            T,
            U,
            vector<U, allocator<U>>,
            vector<T, allocator<T>>,
        >::new();
        <V as Construct<Inner0>>::construct(&raw mut (*this).inner, inner);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn mutate<W: Copy>(
        this: *mut Self,
        val: *mut U,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) where
        *mut U: BindAggregateList<W>,
        SwitchClosure<1, AggregateOfImplMutateClosure<Self, tuple_1_2<*mut W>>>:
            meta::Call<*const Option<unsafe fn(*mut AggregateOfImplMutateClosure<Self, tuple_1_2<*mut W>>)>, (), ()>,
    {
        let size = rt::room!(integral_constant<i32>);
        let mut bound = <*mut U as BindAggregateList<W>>::bind_aggregate(val, size);
        // Filter the tuple to only the mutable fields.
        // The const ones can't be mutated.
        // Eg in `std::pair<const int, int>` for maps.
        let offset =
            uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(&raw mut prng, 0, ACTUAL_SIZE as i32);
        switch::<AggregateOfImplMutateClosure<AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>, tuple_1_2<*mut W>>, 1>(
            offset as usize,
            AggregateOfImplMutateClosure::<AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>, tuple_1_2<*mut W>> {
                this_: this,
                bound: &raw mut bound,
                prng: &raw mut prng,
                metadata,
                only_shrink: &raw mut only_shrink,
            },
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn update_memory_dictionary<W: Copy>(
        this: *mut Self,
        val: *const U,
        mut cmp_tables: *const TablesOfRecentCompares,
    ) where
        *const U: BindAggregate<tuple_1<*const W>>,
    {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = <*const U as BindAggregate<tuple_1<*const W>>>::bind_aggregate(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_2::<
            UpdateMemoryDictionaryClosure<AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>, tuple_1<*const W>>,
        >(UpdateMemoryDictionaryClosure::<
            AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>,
            tuple_1<*const W>,
        > {
            this_: this,
            bound: &raw mut bound,
            cmp_tables: &raw mut cmp_tables,
        });
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_value<W: Copy, X: Copy>(ret: *mut T, this: *const Self, value: *const U)
    where
        AggregateOfImplGetValueClosure<Self, U>: Call_2<T, W, X, ()>,
    {
        apply_index_1_2::<
            T,
            AggregateOfImplGetValueClosure<AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>, U>,
            W,
            X,
            (),
        >(
            ret,
            AggregateOfImplGetValueClosure::<AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>, U> {
                this_: this,
                value,
            },
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const U)
    where
        *mut IRObject: SerializeWithDomainTupleModuleGraphSpec<V, U>,
    {
        <*mut IRObject as SerializeWithDomainTupleModuleGraphSpec<V, U>>::serialize_with_domain_tuple(
            ret,
            &raw const (*this).inner,
            v,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn validate_corpus_value<W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        ret: *mut status::Status,
        this: *const Self,
        corpus_value: *const U,
    ) where
        ContainerOfImplBase<SequenceContainerOfImpl<W, X, Y, Z, T2>, W, X, Y, Z, T2>:
            ValidateCorpusValueString<Y, T2_2>,
        *const V: GetI32Array<Inner0>,
        *const U: GetOperation<*const Y, Y>,
    {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1::<T, REQUIRE_CUSTOM, Inner0, U, V, W, X, Y, Z, T2, T2_2>(
            AggregateOfImplValidateCorpusValueClosure::<AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>, U> {
                result: ret,
                this_: this,
                corpus_value,
            },
        );
        core::mem::forget(_result);
    }
}

#[cfg(feature = "unittests")]
pub type AggregateOfImplI32InRangeImplSimd128 = AggregateOfImpl4<
    TupleSimd128ArraySimd128,
    { RequireCustomCorpusType::No as i32 },
    AggregateOfImplSimd128DomainSimd128Domain,
    Domain<FuzzExtMulPairwiseTree>,
    InRangeImpl<i32>,
    ArbitraryImplBool,
    TupleCopyableAnyTupleCopyableAny,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplI32Set = AggregateOfImpl<
    TupleI32Set,
    { RequireCustomCorpusType::No as i32 },
    AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>,
    AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>,
    TupleListList<list<i32, allocator<i32>>>,
    TupleI32SetAssociativeContainerOfImpl,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplStringStringSequenceContainerOfImpl = AggregateOfImpl<
    TupleStringBasicStringString,
    { RequireCustomCorpusType::No as i32 },
    SequenceContainerOfImplI8InRangeImpl,
    SequenceContainerOfImplI8InRangeImpl,
    TupleStringBasicStringString,
    TupleSequenceContainerOfImpl<SequenceContainerOfImplI8InRangeImpl>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplU8Domain = AggregateOfImpl3<
    TupleStringBasicStringFlagsU8,
    { RequireCustomCorpusType::No as i32 },
    InGrammarImpl,
    Domain<Flags<i32, i32, i32>>,
    Domain<vector<u8, allocator<u8>>>,
    ASTNode,
>;

#[cfg(feature = "unittests")]
impl<T: Copy>
    AggregateOfImpl3<
        tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        { RequireCustomCorpusType::No as i32 },
        InGrammarImpl,
        Domain<Flags<i32, i32, i32>>,
        Domain<vector<T, allocator<T>>>,
        ASTNode,
    >
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        __policy_func<
            unsafe fn(
                *mut vector<
                    tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                    allocator<tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
                >,
                *const __policy_storage,
            ),
        >: functional::Destroy,
    {
        tuple::tuple::<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>::destroy_6(
            &raw mut (*this).inner,
        );
        <DomainBase<
            AggregateOfImpl3<
                tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                { RequireCustomCorpusType::No as i32 },
                InGrammarImpl,
                Domain<Flags<i32, i32, i32>>,
                Domain<vector<T, allocator<T>>>,
                ASTNode,
            >,
            tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            tuple::tuple<ASTNode, CopyableAny, CopyableAny>,
        >>::destroy_2(
            this as *mut DomainBase<
                Self,
                tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                tuple::tuple<ASTNode, CopyableAny, CopyableAny>,
            >,
        );
    }
}

#[cfg(feature = "unittests")]
pub type AggregateOfImplU16 = AggregateOfImpl3<
    TupleStringBasicStringFlagsU16,
    { RequireCustomCorpusType::No as i32 },
    InGrammarImpl,
    Domain<Flags<i32, i32, i32>>,
    Domain<vector<u16, allocator<u16>>>,
    ASTNode,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplStringStringBasicString = AggregateOfImpl1<
    TupleStringBasicStringI8,
    { RequireCustomCorpusType::No as i32 },
    ArbitraryImplString,
    TupleStringBasicStringI8,
    TupleStringArbitraryImplString,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplFn = AggregateOfImpl1<
    TupleStringBasicStringI8,
    { RequireCustomCorpusType::No as i32 },
    MapImplValue,
    TupleTuple<TupleCopyableAny>,
    TupleFnMapImpl,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplI32Vector = AggregateOfImpl<
    TupleI32VectorI32,
    { RequireCustomCorpusType::No as i32 },
    SequenceContainerOfImplI32,
    InRangeImpl<i32>,
    TupleI32VectorI32,
    TupleI32VectorSequenceContainerOfImpl,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplModule = AggregateOfImpl1<
    TupleModule,
    { RequireCustomCorpusType::No as i32 },
    SequenceContainerOfImplModule,
    TupleList<list<CopyableAny, allocator<CopyableAny>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplModuleGraphSpec = AggregateOfImpl1<
    TupleModuleGraphSpec,
    { RequireCustomCorpusType::No as i32 },
    AggregateOfImplDriverActionSpec,
    TupleU8Tuple,
    TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplI32InRangeImplWasmOpcode = AggregateOfImpl4<
    TupleWasmOpcodeBoolSimd128,
    { RequireCustomCorpusType::No as i32 },
    ElementOfImplWasmOpcode,
    AggregateOfImplSimd128DomainSimd128,
    InRangeImpl<i32>,
    ArbitraryImplBool,
    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplFloat32 = AggregateOfImpl3<
    tuple::tuple<WasmOpcode, Float32, Float32>,
    { RequireCustomCorpusType::No as i32 },
    ElementOfImplWasmOpcode,
    Domain<Float32>,
    Domain<Float32>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplWasmOpcode = AggregateOfImpl<
    TupleWasmOpcode,
    { RequireCustomCorpusType::No as i32 },
    ElementOfImplWasmOpcode,
    Domain<Float32>,
    TupleElementOfImplCorpusTypeCopyableAny,
    TupleWasmOpcodeElementOfImplFloat32,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplSimd128DomainFuzzBinopOp = AggregateOfImpl4<
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
    { RequireCustomCorpusType::No as i32 },
    ElementOfImplWasmOpcode,
    ElementOfImplWasmOpcode,
    Domain<Simd128>,
    FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplDriverActionKind = AggregateOfImpl<
    DriverActionSpec,
    { RequireCustomCorpusType::Yes as i32 },
    ElementOfImpl<DriverActionKind>,
    ArbitraryImpl<u8>,
    TupleElementOfImplCorpusTypeU8,
    TupleElementOfImplArbitraryImpl<ElementOfImpl<DriverActionKind>, ArbitraryImpl<u8>>,
>;

impl<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_copy_2(this: *mut Self, other: *const Self)
    where
        VectorConstructTransaction<U, allocator<U>, vector<U, allocator<U>>>: rt::Destroy,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::NewCopy,
        V: ConstructCopyI32,
    {
        *(this as *mut DomainBase<Self, T, U>) = <DomainBase<
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
            T,
            U,
        >>::new_copy_domain_base_4(
            other as *const DomainBase<Self, T, U>
        );
        <V as ConstructCopyI32>::construct_copy(&raw mut (*this).inner, &raw const (*other).inner);
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        V: Destroy_4,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    {
        <V as Destroy_4>::destroy(&raw mut (*this).inner);
        <DomainBase<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>, T, U>>::destroy(
            this as *mut DomainBase<Self, T, U>,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init_bit_gen_ref_2<W: Copy, X: Copy>(this: *mut Self, mut prng: BitGenRef) -> U
    where
        __split_buffer<U>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        AggregateOfImplFromValueClosure<T, Self>:
            CallWithI<optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>, (), (), (), (), ()>,
        DomainBase<Self, T, U>: ReportBadSeedAndExit<T>,
        Self: ValidateCorpusValue<U, (), (), (), (), ()>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        *mut V: Get<*mut Inner0, 0, Inner0, Inner1> + Get<*mut Inner1, 1, Inner0, Inner1>,
        U: NewWith2U<W, X>,
        Inner0: Init<W>,
        Inner1: Init<X>,
    {
        let mut seed = <DomainBase<
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
            T,
            U,
        >>::maybe_get_random_seed_bit_gen_ref_10(this as *mut DomainBase<Self, T, U>, prng);
        if optional_2::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::to_bool(&raw const seed) {
            return *optional_2::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::deref_mut_2(&raw mut seed);
        }
        apply_move_9::<
            AggregateOfImplInitClosure_2<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1>,
            *mut V,
            U,
            *mut Inner0,
            Inner0,
            Inner1,
            *mut Inner1,
            W,
            X,
        >(
            &mut AggregateOfImplInitClosure_2::<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1> {
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
            &raw mut (*this).inner,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init_with_traversal_ctx_bit_gen_ref<W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        ret: *mut StatusOr<U>,
        this: *mut Self,
        mut prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    ) where
        __split_buffer<U>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        InitTraversalContext<Inner0>: rt::Destroy,
        StatusOr<W, Y>: rt::Destroy + Ok + Status,
        InitTraversalContext<Inner1>: rt::Destroy,
        StatusOr<X, T2>: rt::Destroy + Ok + Status,
        DomainBase<Self, T, U>: ReportBadSeedAndExit<T>,
        Self: ValidateCorpusValue<U, (), (), (), (), ()>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        __tuple_leaf<0, optional<W>>: tuple::New,
        __tuple_leaf<1, optional<X>>: tuple::New,
        DomainBase<Inner0, Z, W, vector<W, allocator<W>>, vector<Z, allocator<Z>>>:
            InitWithTraversalCtx<W, Y, InitTraversalContext<Inner0>, ()>,
        *mut V: Get<*mut Inner0, 0, Inner0, Inner1> + Get<*mut Inner1, 1, Inner0, Inner1>,
        OperatorBase<W>: Deref<W>,
        DomainBase<Inner1, T2_2, X, vector<X, allocator<X>>, vector<T2_2, allocator<T2_2>>>:
            InitWithTraversalCtx<X, T2, InitTraversalContext<Inner1>, ()>,
        OperatorBase<X>: Deref<X>,
        U: NewWith2U<W, X>,
        AggregateOfImplFromValueClosure<T, Self>:
            CallWithI<optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>, (), (), (), (), ()>,
    {
        {
            let mut status_value = rt::room!(status::Status);
            TraversalContext::<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>>::status(&raw mut status_value, ctx as *const TraversalContext<Self>);
            let _status_value = rt::guard(&raw mut status_value);
            if !status::Status::ok(&raw const status_value) {
                <StatusOr<U>>::construct_from_status_status(ret, &raw const status_value);
                return;
            }
        }
        let mut seed = <DomainBase<
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
            T,
            U,
        >>::maybe_get_random_seed_bit_gen_ref_10(this as *mut DomainBase<Self, T, U>, prng);
        if optional_2::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::to_bool(&raw const seed) {
            <StatusOr<U>>::construct_from_u_3(
                ret,
                *optional_2::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::deref_move(&raw mut seed),
            );
            return;
        }
        apply_index_2_2::<
            StatusOr<U>,
            AggregateOfImplInitWithTraversalCtxClosure_2<
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
            >,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2,
        >(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure_2::<
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
            > {
                this_: this,
                prng: &raw mut prng,
                ctx,
            },
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn from_value_2(
        this: *const Self,
        value: *const T,
    ) -> optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>
    where
        AggregateOfImplFromValueClosure<T, Self>:
            CallWithI<optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>, (), (), (), (), ()>,
    {
        apply_index_2_3::<
            AggregateOfImplFromValueClosure<
                T,
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
            >,
            optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>,
            (),
            (),
            (),
            (),
            (),
        >(AggregateOfImplFromValueClosure::<
            T,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
        > {
            value,
            this_: this,
        })
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn parse_corpus_ir_object<W: Copy, X: Copy, Y: Copy>(
        this: *const Self,
        obj: *const IRObject,
    ) -> optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>
    where
        ParseWithDomainTupleClosure0<Inner0, Inner1>: CallU8<W, X, U, optional<X>>,
        Inner0: ParseCorpus<W>,
        *const V: GetI32<Inner0, 0, Inner0, Inner1> + GetI32<Inner1, 1, Inner0, Inner1>,
        IRObject: ToCorpus<X>,
    {
        parse_with_domain_tuple_tuple::<V, U, 2, Inner0, Inner1, W, X, Y>(&raw const (*this).inner, obj, 0)
    }
}

#[cfg(feature = "unittests")]
pub type AggregateOfImplU8 = AggregateOfImpl<
    EdgeSpec,
    { RequireCustomCorpusType::Yes as i32 },
    ArbitraryImpl<u8>,
    ElementOfImpl<EdgeKind>,
    TupleU8ElementOfImplCorpusType,
    TupleU8ArbitraryImpl,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplDriverActionSpec = AggregateOfImpl3<
    ModuleGraphSpec,
    { RequireCustomCorpusType::Yes as i32 },
    SequenceContainerOfImplSourceModuleSpec,
    SequenceContainerOfImplSyntheticModuleKind,
    SequenceContainerOfImplDriverActionSpec,
    list<TupleU8ListU8, allocator<TupleU8ListU8>>,
    list<ElementOfImplCorpusType, allocator<usize>>,
    list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplOpKind = AggregateOfImpl4<
    StmtSpec,
    { RequireCustomCorpusType::Yes as i32 },
    ElementOfImpl<WrapperKind>,
    ElementOfImpl<OpKind>,
    ElementOfImpl<OpKind>,
    ArbitraryImpl<u8>,
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplU8ArbitraryImpl = AggregateOfImpl3<
    ThenExportSpec,
    { RequireCustomCorpusType::Yes as i32 },
    ElementOfImpl<ThenSettleKind>,
    ElementOfImpl<OpKind>,
    ArbitraryImpl<u8>,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    u8,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplYes = AggregateOfImpl1<
    ArrayType,
    { RequireCustomCorpusType::Yes as i32 },
    AggregateOfImplConstructorOfClosure,
    TupleElementOfImplCorpusTypeTuple,
    TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplConstructorOfClosure = AggregateOfImpl<
    FieldType,
    { RequireCustomCorpusType::Yes as i32 },
    OneOfImplConstructorOfClosure,
    ArbitraryImplBool,
    TupleElementOfImplCorpusTypeVariantVariant,
    TupleConstructorOfClosureOneOfImpl,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplValType = AggregateOfImpl<
    FunctionType,
    { RequireCustomCorpusType::Yes as i32 },
    SequenceContainerOfImplConstructorOfClosureValType,
    SequenceContainerOfImplConstructorOfClosureValType,
    TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
    TupleSequenceContainerOfImpl<SequenceContainerOfImplConstructorOfClosureValType>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplRecursionGroup = AggregateOfImpl1<
    Module,
    { RequireCustomCorpusType::Yes as i32 },
    SequenceContainerOfImplRecursionGroup,
    TupleList<list<VariantVariant, allocator<VariantVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImpl_2 = AggregateOfImpl1<
    NumType,
    { RequireCustomCorpusType::Yes as i32 },
    ElementOfImpl<ValueType>,
    tuple_1_4,
    TupleValueTypeElementOfImpl,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplSubType = AggregateOfImpl<
    RecursionGroup,
    { RequireCustomCorpusType::Yes as i32 },
    SequenceContainerOfImplConstructorOfClosureSubType,
    ElementOfImpl<bool, VectorBool>,
    TupleVariant,
    TupleSubTypeSequenceContainerOfImpl,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplFieldType = AggregateOfImpl1<
    StructType,
    { RequireCustomCorpusType::Yes as i32 },
    SequenceContainerOfImplFieldType,
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
>;

pub trait NewCopy: Sized {
    unsafe fn new_copy(other: *const Self) -> Self;
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

pub trait Destroy_3: Sized {
    unsafe fn destroy(this: *mut Self);
}

#[cfg(not(feature = "libv8.so"))]
pub trait Destroy_2: Sized {
    unsafe fn destroy(this: *mut Self);
}

pub trait Destroy_4: Sized {
    unsafe fn destroy(this: *mut Self);
}

#[cfg(not(feature = "libv8.so"))]
pub trait ConstructCopy: Sized {
    unsafe fn construct_copy(this: *mut Self, other: *const Self);
}

pub trait ConstructCopyString: Sized {
    unsafe fn construct_copy(this: *mut Self, other: *const Self);
}

pub trait ConstructCopyI32: Sized {
    unsafe fn construct_copy(this: *mut Self, other: *const Self);
}

#[cfg(not(feature = "libv8.so"))]
pub trait ConstructMove: Sized {
    unsafe fn construct_move(this: *mut Self, other: *mut Self);
}

pub trait ConstructMoveI32: Sized {
    unsafe fn construct_move(this: *mut Self, other: *mut Self);
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32ArbitraryImpl as memory_pool::ConstructMove<*const AggregateOfImplI32ArbitraryImpl, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy_i32_array);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, U: Copy>
    memory_pool::ConstructMove<
        *mut AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>,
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
    > for AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    TupleImplUsize_2<Inner0, Inner1, Inner2, Inner3>: tuple::ConstructMove,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        AggregateOfImpl4::<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>::construct_move(this, other)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    v8_maybe::Destroy<(), (), (), 0, 0, 0>
    for AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner1, ArbitraryImpl<U>, V>
where
    __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: functional::Destroy,
    Inner1: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    Inner0: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        AggregateOfImpl4::<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner1, ArbitraryImpl<U>, V>::destroy(this)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8InRangeImplU8 as memory_pool::ConstructMove<*const AggregateOfImplU8InRangeImplU8, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8InRangeImplU8 as memory_pool::ConstructMove<*mut AggregateOfImplU8InRangeImplU8, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8InRangeImplU8 as v8_maybe::Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    memory_pool::ConstructMove<
        *const AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, U, V, W, X>,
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
    > for AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, U, V, W, X>
where
    DomainBase<Self, T, W, vector<W, allocator<W>>, vector<T, allocator<T>>>: NewCopy,
    X: ConstructCopyString,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *const Self) {
        AggregateOfImpl::<T, { RequireCustomCorpusType::No as i32 }, U, V, W, X>::construct_copy(this, other)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplConstructorOfClosure as memory_pool::ConstructMove<*const AggregateOfImplConstructorOfClosure, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    memory_pool::ConstructMove<
        *const AggregateOfImpl<
            T,
            { RequireCustomCorpusType::Yes as i32 },
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            X,
            Y,
            Z,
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
    >
    for AggregateOfImpl<
        T,
        { RequireCustomCorpusType::Yes as i32 },
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
        X,
        Y,
        Z,
    >
where
    DomainBase<Self, T, Y>: NewCopy,
    Z: ConstructCopyString,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *const Self) {
        AggregateOfImpl::<
            T,
            { RequireCustomCorpusType::Yes as i32 },
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            X,
            Y,
            Z,
        >::construct_copy(this, other)
    }
}

impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    memory_pool::ConstructMove<
        *mut AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>,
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
    > for AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    V: ConstructMoveI32,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        AggregateOfImpl::<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>::construct_move(this, other)
    }
}

impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    v8_maybe::Destroy<(), (), (), 0, 0, 0> for AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>
where
    V: Destroy_3,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    U: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { AggregateOfImpl::<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>::destroy(this) }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy>
    memory_pool::ConstructMove<
        *const AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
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
    > for AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>
where
    DomainBase<
        Self,
        T,
        tuple::tuple<U, V, W>,
        vector<tuple::tuple<U, V, W>, allocator<tuple::tuple<U, V, W>>>,
        vector<T, allocator<T>>,
    >: NewCopy,
    tuple::tuple<Inner0, Inner1, Inner2>: memory_pool::ConstructMove<
            *const tuple::tuple<Inner0, Inner1, Inner2>,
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
        >,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *const Self) {
        AggregateOfImpl3::<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>::construct_copy(this, other)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy>
    memory_pool::ConstructMove<
        *mut AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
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
    > for AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    tuple::tuple<Inner0, Inner1, Inner2>: memory_pool::ConstructMove<*mut tuple::tuple<Inner0, Inner1, Inner2>, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        AggregateOfImpl3::<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>::construct_move(this, other)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<
    T: Copy,
    const REQUIRE_CUSTOM: i32,
    Inner0: Copy,
    Inner1: Copy,
    Inner2: Copy,
    Inner3: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
>
    memory_pool::ConstructMove<
        *const AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, tuple_4<U, V, W, X>>,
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
    > for AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, tuple_4<U, V, W, X>>
where
    DomainBase<Self, T, tuple_4<U, V, W, X>>: NewCopy,
    TupleImplUsize_2<Inner0, Inner1, Inner2, Inner3>: tuple::ConstructCopy,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *const Self) {
        AggregateOfImpl4::<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, tuple_4<U, V, W, X>>::construct_copy(
            this, other,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, U: Copy, V: Copy>
    memory_pool::ConstructMove<
        *mut AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>,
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
    > for AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    V: ConstructMove,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        AggregateOfImpl1::<T, REQUIRE_CUSTOM, Inner0, U, V>::construct_move(this, other)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, U: Copy, V: Copy>
    memory_pool::ConstructMove<
        *const AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>,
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
    > for AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>
where
    DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>: NewCopy,
    V: ConstructCopy,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *const Self) {
        AggregateOfImpl1::<T, REQUIRE_CUSTOM, Inner0, U, V>::construct_copy(this, other)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplDriverActionKind as memory_pool::ConstructMove<*const AggregateOfImplDriverActionKind, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy_2);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8 as memory_pool::ConstructMove<*const AggregateOfImplU8, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy_2);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplDriverActionSpec as v8_maybe::Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8InRangeImplSourceModuleSpec as memory_pool::ConstructMove<*const AggregateOfImplU8InRangeImplSourceModuleSpec, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8InRangeImplSourceModuleSpec as memory_pool::ConstructMove<*mut AggregateOfImplU8InRangeImplSourceModuleSpec, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8InRangeImplSourceModuleSpec as v8_maybe::Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFieldType as v8_maybe::Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy_struct_type);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, U, V>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init(ret: *mut U, this: *mut Self, mut prng: BitGenRef)
    where
        optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        U: NewWithZone<*const U, (), false, (), (), false>,
        AggregateOfImplInitClosure_2<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1>:
            CallWith2Ops<U, *mut Inner0, *mut Inner1, Inner0, Inner1>,
        *mut V: Get<*mut Inner0, 0, Inner0, Inner1> + Get<*mut Inner1, 1, Inner0, Inner1>,
        DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>: WithSeeds<T, Self, (), ()>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
    {
        {
            let mut seed = rt::room::<optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>>();
            DomainBase::<
                AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, U, V>,
                T,
                U,
                vector<U, allocator<U>>,
                vector<T, allocator<T>>,
            >::maybe_get_random_seed::<(), ()>(
                &raw mut seed,
                this as *mut DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::to_bool(&raw const seed) {
                *ret = <U as NewWithZone<*const U, (), false, (), (), false>>::new(optional_2::<
                    U,
                    __optional_move_base<U, __optional_destruct_base<U>>,
                >::deref_mut(
                    &raw mut seed
                ));
                return;
            }
        }
        apply_move_5::<
            U,
            AggregateOfImplInitClosure_2<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1>,
            *mut V,
            *mut Inner0,
            *mut Inner1,
            Inner0,
            Inner1,
        >(
            ret,
            &mut AggregateOfImplInitClosure_2::<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1> {
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
            &raw mut (*this).inner,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init_with_traversal_ctx<W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        ret: *mut StatusOr<U>,
        this: *mut Self,
        mut prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    ) where
        optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        U: NewWithZone<*mut U, (), false, (), (), false> + NewWithZone<*const U, (), false, (), (), false>,
        AggregateOfImplInitWithTraversalCtxClosure_2<Self>: CallWithIs<StatusOr<U>, W, X, Y, Z, T2, ()>,
        DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>: WithSeeds<T, Self, (), ()>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
    {
        {
            let mut status_value = rt::room!(status::Status);
            TraversalContext::<AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, U, V>>::status(&raw mut status_value, ctx as *const TraversalContext<Self>);
            let _status_value = rt::guard(&raw mut status_value);
            if !status::Status::ok(&raw const status_value) {
                <StatusOr<U>>::construct_from_status_status(ret, &raw const status_value);
                return;
            }
        }
        {
            let mut seed = rt::room::<optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>>();
            DomainBase::<
                AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, U, V>,
                T,
                U,
                vector<U, allocator<U>>,
                vector<T, allocator<T>>,
            >::maybe_get_random_seed::<(), ()>(
                &raw mut seed,
                this as *mut DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::to_bool(&raw const seed) {
                <StatusOr<U>>::construct_from_u(
                    ret,
                    optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::deref_move(&raw mut seed),
                );
                return;
            }
        }
        apply_index_2_2::<
            StatusOr<U>,
            AggregateOfImplInitWithTraversalCtxClosure_2<
                AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, U, V>,
            >,
            W,
            X,
            Y,
            Z,
            (),
            (),
            T2,
        >(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure_2::<
                AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, U, V>,
            > {
                this_: this,
                prng: &raw mut prng,
                ctx,
            },
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn update_memory_dictionary_tuple_2<W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        val: *const U,
        mut cmp_tables: *const TablesOfRecentCompares,
    ) where
        flat_hash_set<
            DictionaryEntry<W>,
            Hash<DictionaryEntry<W>>,
            equal_to<DictionaryEntry<W>>,
            allocator<DictionaryEntry<W>>,
            raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<W>>>,
        >: rt::Destroy,
        vector<DictionaryEntry<W>, allocator<DictionaryEntry<W>>>: rt::Destroy
            + table_of_recent_compares::New<
                W,
                raw_hash_set_iterator<FlatHashSetPolicy<DictionaryEntry<W>>, DictionaryEntry<W>>,
            > + Insert<DictionaryEntry<W>, __wrap_iter<*const DictionaryEntry<W>>>,
        __split_buffer<DictionaryEntry<W>>: rt::Destroy,
        *const U: BindAggregate<tuple_2_2<*const W, *const X>>,
        TableOfRecentlyComparedBuffers: GetMatchingContainerDictionaryEntries<W>,
        raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<W>>>: FindOrPrepareInsertSmallString<W>
            + EqualTo<*const DictionaryEntry<W>, DictionaryEntry<W>, DictionaryEntry<W>, (), ()>
            + raw_hash_set::Construct<DictionaryEntry<W>, *const DictionaryEntry<W>, *const DictionaryEntry<W>>,
        HashElement<Hash<DictionaryEntry<W>>, true, 0>:
            container_memory::Call<*const DictionaryEntry<W>, DictionaryEntry<W>>,
        FlatHashSetPolicy<DictionaryEntry<W>>: raw_hash_set::Value,
        FunctionRef<unsafe fn(usize, usize) -> usize>: function_ref::New<
                *mut HashKey<Hash<DictionaryEntry<W>>, DictionaryEntry<W>, true, 0, *const DictionaryEntry<W>>,
                HashKey<Hash<DictionaryEntry<W>>, DictionaryEntry<W>, true, 0, *const DictionaryEntry<W>>,
            >,
        W: Size + v8_maybe::Destroy<(), (), (), 0, 0, 0> + NewWithZone<*mut W, (), false, (), (), false>,
        *mut V: Get<*mut Inner0, 0, Inner0, Inner1> + Get<*mut Inner1, 1, Inner0, Inner1>,
        Inner1: UpdateMemoryDictionary<X, (), ()>,
    {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = <*const U as BindAggregate<tuple_2_2<*const W, *const X>>>::bind_aggregate(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_update_memory_dictionary_closure_2::<T, Inner0, Inner1, U, V, W, X, Y>(
            UpdateMemoryDictionaryClosure::<
                AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, U, V>,
                tuple_2_2<*const W, *const X>,
            > {
                this_: this,
                bound: &raw mut bound,
                cmp_tables: &raw mut cmp_tables,
            },
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn validate_corpus_value_tuple_2<W: Copy, X: Copy, Y: Copy, Z: Copy>(
        ret: *mut status::Status,
        this: *const Self,
        corpus_value: *const U,
    ) where
        W: Size + Begin<*const W, __wrap_iter<*const Y>> + End<*const W, __wrap_iter<*const Y>>,
        X: ValidateCorpusValue<Y, (), (), (), (), ()>,
        *const V: GetI32<Inner0, 0, Inner0, Inner1> + GetI32<Inner1, 1, Inner0, Inner1>,
        *const U: Get<*const W, 0, W, Z> + Get<*const Z, 1, W, Z>,
        Inner1: ValidateCorpusValue<Z, (), (), (), (), ()>,
    {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_2_2::<T, Inner0, Inner1, U, V, W, X, Y, Z>(
            AggregateOfImplValidateCorpusValueClosure::<
                AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, U, V>,
                U,
            > {
                result: ret,
                this_: this,
                corpus_value,
            },
        );
        core::mem::forget(_result);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, tuple_4<U, V, W, X>>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init<const N: usize>(ret: *mut tuple_4<U, V, W, X>, this: *mut Self, mut prng: BitGenRef)
    where
        optional_2<
            tuple_4<U, V, W, X>,
            __optional_move_base<tuple_4<U, V, W, X>, __optional_destruct_base<tuple_4<U, V, W, X>>>,
        >: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        TupleImplUsize_2<U, V, W, X>: tuple::NewCopy,
        *mut tuple_4<Inner0, Inner1, Inner2, Inner3>: template_utils::Get<*mut Inner0, 0, Inner0, Inner1, Inner2, Inner3, 0>
            + template_utils::Get<*mut Inner1, 1, Inner0, Inner1, Inner2, Inner3, 0>
            + template_utils::Get<*mut Inner2, 2, Inner0, Inner1, Inner2, Inner3, 0>
            + template_utils::Get<*mut Inner3, 3, Inner0, Inner1, Inner2, Inner3, N>,
        AggregateOfImplInitClosure_3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3>:
            CallWith4Inner<
                    tuple_4<U, V, W, X>,
                    *mut Inner0,
                    *mut Inner1,
                    *mut Inner2,
                    *mut Inner3,
                    Inner0,
                    Inner1,
                    Inner2,
                    Inner3,
                >,
        DomainBase<Self, T, tuple_4<U, V, W, X>>: WithSeeds<T, Self, (), ()>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
    {
        {
            let mut seed = rt::room::<
                optional_2<
                    tuple_4<U, V, W, X>,
                    __optional_move_base<tuple_4<U, V, W, X>, __optional_destruct_base<tuple_4<U, V, W, X>>>,
                >,
            >();
            <DomainBase<
                AggregateOfImpl4<
                    T,
                    { RequireCustomCorpusType::No as i32 },
                    Inner0,
                    Inner1,
                    Inner2,
                    Inner3,
                    tuple_4<U, V, W, X>,
                >,
                T,
                tuple_4<U, V, W, X>,
            >>::maybe_get_random_seed::<(), ()>(
                &raw mut seed,
                this as *mut DomainBase<Self, T, tuple_4<U, V, W, X>>,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<
                tuple_4<U, V, W, X>,
                __optional_move_base<tuple_4<U, V, W, X>, __optional_destruct_base<tuple_4<U, V, W, X>>>,
            >::to_bool_2(&raw const seed)
            {
                *ret = tuple_4::<U, V, W, X>::new_copy(optional_2::<
                    tuple_4<U, V, W, X>,
                    __optional_move_base<tuple_4<U, V, W, X>, __optional_destruct_base<tuple_4<U, V, W, X>>>,
                >::deref_mut_2(&raw mut seed));
                return;
            }
        }
        apply_move_6::<
            tuple_4<U, V, W, X>,
            AggregateOfImplInitClosure_3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3>,
            *mut tuple_4<Inner0, Inner1, Inner2, Inner3>,
            *mut Inner0,
            Inner0,
            Inner1,
            Inner2,
            Inner3,
            *mut Inner1,
            *mut Inner2,
            *mut Inner3,
            N,
        >(
            ret,
            &mut AggregateOfImplInitClosure_3::<
                T,
                { RequireCustomCorpusType::No as i32 },
                Inner0,
                Inner1,
                Inner2,
                Inner3,
            > {
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
            &raw mut (*this).inner,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<tuple_4<U, V, W, X>>,
        this: *mut Self,
        mut prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    ) where
        optional_2<
            tuple_4<U, V, W, X>,
            __optional_move_base<tuple_4<U, V, W, X>, __optional_destruct_base<tuple_4<U, V, W, X>>>,
        >: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        AggregateOfImplInitWithTraversalCtxClosure_2<Self>: CallWith3I_3<StatusOr<tuple_4<U, V, W, X>>>,
        DomainBase<Self, T, tuple_4<U, V, W, X>>: WithSeeds<T, Self, (), ()>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        TupleImplUsize_2<U, V, W, X>: tuple::NewCopy + tuple::NewMove,
    {
        {
            let mut status_value = rt::room!(status::Status);
            TraversalContext::<
                AggregateOfImpl4<
                    T,
                    { RequireCustomCorpusType::No as i32 },
                    Inner0,
                    Inner1,
                    Inner2,
                    Inner3,
                    tuple_4<U, V, W, X>,
                >,
            >::status(&raw mut status_value, ctx as *const TraversalContext<Self>);
            let _status_value = rt::guard(&raw mut status_value);
            if !status::Status::ok(&raw const status_value) {
                <StatusOr<tuple_4<U, V, W, X>>>::construct_from_status_status(ret, &raw const status_value);
                return;
            }
        }
        {
            let mut seed = rt::room::<
                optional_2<
                    tuple_4<U, V, W, X>,
                    __optional_move_base<tuple_4<U, V, W, X>, __optional_destruct_base<tuple_4<U, V, W, X>>>,
                >,
            >();
            <DomainBase<
                AggregateOfImpl4<
                    T,
                    { RequireCustomCorpusType::No as i32 },
                    Inner0,
                    Inner1,
                    Inner2,
                    Inner3,
                    tuple_4<U, V, W, X>,
                >,
                T,
                tuple_4<U, V, W, X>,
            >>::maybe_get_random_seed::<(), ()>(
                &raw mut seed,
                this as *mut DomainBase<Self, T, tuple_4<U, V, W, X>>,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<
                tuple_4<U, V, W, X>,
                __optional_move_base<tuple_4<U, V, W, X>, __optional_destruct_base<tuple_4<U, V, W, X>>>,
            >::to_bool_2(&raw const seed)
            {
                <StatusOr<tuple_4<U, V, W, X>>>::construct_from_u(
                    ret,
                    optional_2::<
                        tuple_4<U, V, W, X>,
                        __optional_move_base<tuple_4<U, V, W, X>, __optional_destruct_base<tuple_4<U, V, W, X>>>,
                    >::deref_move_2(&raw mut seed),
                );
                return;
            }
        }
        apply_index_4_2::<
            StatusOr<tuple_4<U, V, W, X>>,
            AggregateOfImplInitWithTraversalCtxClosure_2<
                AggregateOfImpl4<
                    T,
                    { RequireCustomCorpusType::No as i32 },
                    Inner0,
                    Inner1,
                    Inner2,
                    Inner3,
                    tuple_4<U, V, W, X>,
                >,
            >,
        >(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure_2::<
                AggregateOfImpl4<
                    T,
                    { RequireCustomCorpusType::No as i32 },
                    Inner0,
                    Inner1,
                    Inner2,
                    Inner3,
                    tuple_4<U, V, W, X>,
                >,
            > {
                this_: this,
                prng: &raw mut prng,
                ctx,
            },
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn from_value(
        ret: *mut optional_2<
            tuple_4<U, V, W, X>,
            __optional_move_base<tuple_4<U, V, W, X>, __optional_destruct_base<tuple_4<U, V, W, X>>>,
        >,
        this: *const Self,
        value: *const T,
    ) where
        AggregateOfImplFromValueClosure<T, Self>: CallWith3I_3<
            optional_2<
                tuple_4<U, V, W, X>,
                __optional_move_base<tuple_4<U, V, W, X>, __optional_destruct_base<tuple_4<U, V, W, X>>>,
            >,
        >,
    {
        apply_index_4_2::<
            optional_2<
                tuple_4<U, V, W, X>,
                __optional_move_base<tuple_4<U, V, W, X>, __optional_destruct_base<tuple_4<U, V, W, X>>>,
            >,
            AggregateOfImplFromValueClosure<
                T,
                AggregateOfImpl4<
                    T,
                    { RequireCustomCorpusType::No as i32 },
                    Inner0,
                    Inner1,
                    Inner2,
                    Inner3,
                    tuple_4<U, V, W, X>,
                >,
            >,
        >(
            ret,
            AggregateOfImplFromValueClosure::<
                T,
                AggregateOfImpl4<
                    T,
                    { RequireCustomCorpusType::No as i32 },
                    Inner0,
                    Inner1,
                    Inner2,
                    Inner3,
                    tuple_4<U, V, W, X>,
                >,
            > {
                value,
                this_: this,
            },
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn parse_corpus(
        ret: *mut optional_2<
            tuple_4<U, V, W, X>,
            __optional_move_base<tuple_4<U, V, W, X>, __optional_destruct_base<tuple_4<U, V, W, X>>>,
        >,
        this: *const Self,
        obj: *const IRObject,
    ) where
        ParseWithDomainTupleClosure<tuple_4<Inner0, Inner1, Inner2, Inner3>>: CallWith3I_3<
            optional_2<
                tuple_4<U, V, W, X>,
                __optional_move_base<tuple_4<U, V, W, X>, __optional_destruct_base<tuple_4<U, V, W, X>>>,
            >,
        >,
    {
        parse_with_domain_tuple::<tuple_4<U, V, W, X>, tuple_4<Inner0, Inner1, Inner2, Inner3>, 4, (), (), ()>(
            ret,
            &raw const (*this).inner,
            obj,
            0,
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy, V: Copy, Inner0: Copy, Inner2: Copy, Inner3: Copy, W: Copy, X: Copy, Y: Copy>
    AggregateOfImpl4<
        tuple_4<T, T, U, V>,
        { RequireCustomCorpusType::No as i32 },
        Inner0,
        Inner0,
        Inner2,
        Inner3,
        tuple_4<W, W, X, Y>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init_bit_gen_ref<const N: usize>(ret: *mut tuple_4<W, W, X, Y>, this: *mut Self, mut prng: BitGenRef)
    where
        vector<tuple_4<T, T, U, V>, allocator<tuple_4<T, T, U, V>>>: rt::Destroy,
        optional_2<
            tuple_4<W, W, X, Y>,
            __optional_move_base<tuple_4<W, W, X, Y>, __optional_destruct_base<tuple_4<W, W, X, Y>>>,
        >: rt::Destroy,
        DomainBase<
            Self,
            tuple_4<T, T, U, V>,
            tuple_4<W, W, X, Y>,
            vector<tuple_4<W, W, X, Y>, allocator<tuple_4<W, W, X, Y>>>,
            vector<tuple_4<T, T, U, V>, allocator<tuple_4<T, T, U, V>>>,
        >: WithSeeds<tuple_4<T, T, U, V>, Self, (), ()>,
        __policy_func<
            unsafe fn(*mut vector<tuple_4<T, T, U, V>, allocator<tuple_4<T, T, U, V>>>, *const __policy_storage),
        >: Assign,
        TupleImplUsize_2<W, W, X, Y>: tuple::NewCopy,
        *mut tuple_4<Inner0, Inner0, Inner2, Inner3>: template_utils::Get<*mut Inner0, 0, Inner0, Inner0, Inner2, Inner3, 0>
            + template_utils::Get<*mut Inner0, 1, Inner0, Inner0, Inner2, Inner3, 0>
            + template_utils::Get<*mut Inner2, 2, Inner0, Inner0, Inner2, Inner3, 0>
            + template_utils::Get<*mut Inner3, 3, Inner0, Inner0, Inner2, Inner3, N>,
        AggregateOfImplInitClosure_3<
            tuple_4<T, T, U, V>,
            { RequireCustomCorpusType::No as i32 },
            Inner0,
            Inner0,
            Inner2,
            Inner3,
        >: CallWith4Inner<
                tuple_4<W, W, X, Y>,
                *mut Inner0,
                *mut Inner0,
                *mut Inner2,
                *mut Inner3,
                Inner0,
                Inner0,
                Inner2,
                Inner3,
            >,
    {
        {
            let mut seed = rt::room::<
                optional_2<
                    tuple_4<W, W, X, Y>,
                    __optional_move_base<tuple_4<W, W, X, Y>, __optional_destruct_base<tuple_4<W, W, X, Y>>>,
                >,
            >();
            DomainBase::<
                AggregateOfImpl4<
                    tuple_4<T, T, U, V>,
                    { RequireCustomCorpusType::No as i32 },
                    Inner0,
                    Inner0,
                    Inner2,
                    Inner3,
                    tuple_4<W, W, X, Y>,
                >,
                tuple_4<T, T, U, V>,
                tuple_4<W, W, X, Y>,
                vector<tuple_4<W, W, X, Y>, allocator<tuple_4<W, W, X, Y>>>,
                vector<tuple_4<T, T, U, V>, allocator<tuple_4<T, T, U, V>>>,
            >::maybe_get_random_seed::<(), ()>(
                &raw mut seed,
                this as *mut DomainBase<
                    Self,
                    tuple_4<T, T, U, V>,
                    tuple_4<W, W, X, Y>,
                    vector<tuple_4<W, W, X, Y>, allocator<tuple_4<W, W, X, Y>>>,
                    vector<tuple_4<T, T, U, V>, allocator<tuple_4<T, T, U, V>>>,
                >,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<
                tuple_4<W, W, X, Y>,
                __optional_move_base<tuple_4<W, W, X, Y>, __optional_destruct_base<tuple_4<W, W, X, Y>>>,
            >::to_bool(&raw const seed)
            {
                *ret = tuple_4::<W, W, X, Y>::new_copy(optional_2::<
                    tuple_4<W, W, X, Y>,
                    __optional_move_base<tuple_4<W, W, X, Y>, __optional_destruct_base<tuple_4<W, W, X, Y>>>,
                >::deref_mut(&raw mut seed));
                return;
            }
        }
        apply_move_6::<
            tuple_4<W, W, X, Y>,
            AggregateOfImplInitClosure_3<
                tuple_4<T, T, U, V>,
                { RequireCustomCorpusType::No as i32 },
                Inner0,
                Inner0,
                Inner2,
                Inner3,
            >,
            *mut tuple_4<Inner0, Inner0, Inner2, Inner3>,
            *mut Inner0,
            Inner0,
            Inner0,
            Inner2,
            Inner3,
            *mut Inner0,
            *mut Inner2,
            *mut Inner3,
            N,
        >(
            ret,
            &mut AggregateOfImplInitClosure_3::<
                tuple_4<T, T, U, V>,
                { RequireCustomCorpusType::No as i32 },
                Inner0,
                Inner0,
                Inner2,
                Inner3,
            > {
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
            &raw mut (*this).inner,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init_with_traversal_ctx_tuple_aggregate_of_impl_init_traversal_context(
        ret: *mut StatusOr<tuple_4<W, W, X, Y>>,
        this: *mut Self,
        mut prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    ) where
        vector<tuple_4<T, T, U, V>, allocator<tuple_4<T, T, U, V>>>: rt::Destroy,
        optional_2<
            tuple_4<W, W, X, Y>,
            __optional_move_base<tuple_4<W, W, X, Y>, __optional_destruct_base<tuple_4<W, W, X, Y>>>,
        >: rt::Destroy,
        DomainBase<
            Self,
            tuple_4<T, T, U, V>,
            tuple_4<W, W, X, Y>,
            vector<tuple_4<W, W, X, Y>, allocator<tuple_4<W, W, X, Y>>>,
            vector<tuple_4<T, T, U, V>, allocator<tuple_4<T, T, U, V>>>,
        >: WithSeeds<tuple_4<T, T, U, V>, Self, (), ()>,
        __policy_func<
            unsafe fn(*mut vector<tuple_4<T, T, U, V>, allocator<tuple_4<T, T, U, V>>>, *const __policy_storage),
        >: Assign,
        TupleImplUsize_2<W, W, X, Y>: tuple::NewCopy + tuple::NewMove,
        *mut StatusOr<tuple_4<W, W, X, Y>>:
            ApplyIndex<T, U, V, Inner0, Inner2, Inner3, W, X, Y, AggregateOfImplInitWithTraversalCtxClosure_2<Self>>,
    {
        {
            let mut status_value = rt::room!(status::Status);
            TraversalContext::<
                AggregateOfImpl4<
                    tuple_4<T, T, U, V>,
                    { RequireCustomCorpusType::No as i32 },
                    Inner0,
                    Inner0,
                    Inner2,
                    Inner3,
                    tuple_4<W, W, X, Y>,
                >,
            >::status(&raw mut status_value, ctx as *const TraversalContext<Self>);
            let _status_value = rt::guard(&raw mut status_value);
            if !status::Status::ok(&raw const status_value) {
                <StatusOr<tuple_4<W, W, X, Y>>>::construct_from_status_status(ret, &raw const status_value);
                return;
            }
        }
        {
            let mut seed = rt::room::<
                optional_2<
                    tuple_4<W, W, X, Y>,
                    __optional_move_base<tuple_4<W, W, X, Y>, __optional_destruct_base<tuple_4<W, W, X, Y>>>,
                >,
            >();
            DomainBase::<
                AggregateOfImpl4<
                    tuple_4<T, T, U, V>,
                    { RequireCustomCorpusType::No as i32 },
                    Inner0,
                    Inner0,
                    Inner2,
                    Inner3,
                    tuple_4<W, W, X, Y>,
                >,
                tuple_4<T, T, U, V>,
                tuple_4<W, W, X, Y>,
                vector<tuple_4<W, W, X, Y>, allocator<tuple_4<W, W, X, Y>>>,
                vector<tuple_4<T, T, U, V>, allocator<tuple_4<T, T, U, V>>>,
            >::maybe_get_random_seed::<(), ()>(
                &raw mut seed,
                this as *mut DomainBase<
                    Self,
                    tuple_4<T, T, U, V>,
                    tuple_4<W, W, X, Y>,
                    vector<tuple_4<W, W, X, Y>, allocator<tuple_4<W, W, X, Y>>>,
                    vector<tuple_4<T, T, U, V>, allocator<tuple_4<T, T, U, V>>>,
                >,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<
                tuple_4<W, W, X, Y>,
                __optional_move_base<tuple_4<W, W, X, Y>, __optional_destruct_base<tuple_4<W, W, X, Y>>>,
            >::to_bool(&raw const seed)
            {
                <StatusOr<tuple_4<W, W, X, Y>>>::construct_from_u(
                    ret,
                    optional_2::<
                        tuple_4<W, W, X, Y>,
                        __optional_move_base<tuple_4<W, W, X, Y>, __optional_destruct_base<tuple_4<W, W, X, Y>>>,
                    >::deref_move(&raw mut seed),
                );
                return;
            }
        }
        <*mut StatusOr<tuple_4<W, W, X, Y>> as ApplyIndex<
            T,
            U,
            V,
            Inner0,
            Inner2,
            Inner3,
            W,
            X,
            Y,
            AggregateOfImplInitWithTraversalCtxClosure_2<Self>,
        >>::apply_index(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure_2::<
                AggregateOfImpl4<
                    tuple_4<T, T, U, V>,
                    { RequireCustomCorpusType::No as i32 },
                    Inner0,
                    Inner0,
                    Inner2,
                    Inner3,
                    tuple_4<W, W, X, Y>,
                >,
            > {
                this_: this,
                prng: &raw mut prng,
                ctx,
            },
        );
    }
}

#[cfg(feature = "unittests")]
impl<Inner0: Copy, T: Copy, U: Copy>
    AggregateOfImpl1<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, Inner0, T, U>
{
    #[inline]
    pub unsafe fn init_2(ret: *mut T, this: *mut Self, mut prng: BitGenRef)
    where
        optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>: rt::Destroy,
        DomainBase<
            Self,
            TupleStringBasicStringI8,
            T,
            vector<T, allocator<T>>,
            vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>,
        >: WithSeeds<TupleStringBasicStringI8, Self, (), ()>,
        T: NewWithZone<*const T, (), false, (), (), false>,
        *mut U: GetOperation<*mut Inner0, Inner0>,
        AggregateOfImplInitClosure<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, Inner0>:
            CallWithAs<T, *mut Inner0, Inner0>,
    {
        {
            let mut seed = rt::room::<optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>>();
            DomainBase::<
                AggregateOfImpl1<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, Inner0, T, U>,
                TupleStringBasicStringI8,
                T,
                vector<T, allocator<T>>,
                vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>,
            >::maybe_get_random_seed::<(), ()>(
                &raw mut seed,
                this as *mut DomainBase<
                    Self,
                    TupleStringBasicStringI8,
                    T,
                    vector<T, allocator<T>>,
                    vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>,
                >,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<T, __optional_move_base<T, __optional_destruct_base<T>>>::to_bool(&raw const seed) {
                *ret = <T as NewWithZone<*const T, (), false, (), (), false>>::new(optional_2::<
                    T,
                    __optional_move_base<T, __optional_destruct_base<T>>,
                >::deref_mut(
                    &raw mut seed
                ));
                return;
            }
        }
        apply_move_4::<
            T,
            AggregateOfImplInitClosure<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, Inner0>,
            *mut U,
            *mut Inner0,
            Inner0,
        >(
            ret,
            &mut AggregateOfImplInitClosure::<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, Inner0> {
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
            &raw mut (*this).inner,
        );
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx_string<V: Copy, W: Copy, X: Copy>(
        ret: *mut StatusOr<T>,
        this: *mut Self,
        mut prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    ) where
        InitTraversalContext<X>: rt::Destroy,
        StatusOr<V>: rt::Destroy,
        TupleOptional<optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>>: rt::Destroy,
        T: rt::Destroy
            + NewWithZone<*const T, (), false, (), (), false>
            + NewWithZone<*mut T, (), false, (), (), false>
            + NewWithP<*mut V, V, (), ()>,
        optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>: rt::Destroy,
        DomainBase<
            Self,
            TupleStringBasicStringI8,
            T,
            vector<T, allocator<T>>,
            vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>,
        >: WithSeeds<TupleStringBasicStringI8, Self, (), ()>,
        W: InitWithTraversalCtx<V, StatusOrData<V>, InitTraversalContext<X>, ()>,
        *mut U: GetOperation<*mut Inner0, Inner0>,
        optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>: Emplace<V, V>,
    {
        {
            let mut status_value = rt::room!(status::Status);
            TraversalContext::<
                AggregateOfImpl1<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, Inner0, T, U>,
            >::status(&raw mut status_value, ctx as *const TraversalContext<Self>);
            let _status_value = rt::guard(&raw mut status_value);
            if !status::Status::ok(&raw const status_value) {
                <StatusOr<T>>::construct_from_status_status(ret, &raw const status_value);
                return;
            }
        }
        {
            let mut seed = rt::room::<optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>>();
            DomainBase::<
                AggregateOfImpl1<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, Inner0, T, U>,
                TupleStringBasicStringI8,
                T,
                vector<T, allocator<T>>,
                vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>,
            >::maybe_get_random_seed::<(), ()>(
                &raw mut seed,
                this as *mut DomainBase<
                    Self,
                    TupleStringBasicStringI8,
                    T,
                    vector<T, allocator<T>>,
                    vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>,
                >,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<T, __optional_move_base<T, __optional_destruct_base<T>>>::to_bool(&raw const seed) {
                <StatusOr<T>>::construct_from_u(
                    ret,
                    optional_2::<T, __optional_move_base<T, __optional_destruct_base<T>>>::deref_move(&raw mut seed),
                );
                return;
            }
        }
        apply_index_init_with_traversal_ctx_closure_1_2::<T, Inner0, U, V, W, X>(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure_2::<
                AggregateOfImpl1<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, Inner0, T, U>,
            > {
                this_: this,
                prng: &raw mut prng,
                ctx,
            },
        );
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinter<Self, U> {
        AggregatePrinter::<
            AggregateOfImpl1<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, Inner0, T, U>,
            U,
        > {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_string_tuple_4(),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, U: Copy, V: Copy, W: Copy>
    AggregateOfImpl1<
        T,
        REQUIRE_CUSTOM,
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
        TupleList<list<W, allocator<W>>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init(ret: *mut TupleList<list<W, allocator<W>>>, this: *mut Self, mut prng: BitGenRef)
    where
        optional_2<
            TupleList<list<W, allocator<W>>>,
            __optional_move_base<
                TupleList<list<W, allocator<W>>>,
                __optional_destruct_base<TupleList<list<W, allocator<W>>>>,
            >,
        >: rt::Destroy,
        DomainBase<Self, T, TupleList<list<W, allocator<W>>>>: MaybeGetRandomSeed<TupleList<list<W, allocator<W>>>, ()>,
        list<W, allocator<W>>:
            memory_pool::ConstructMove<*const list<W, allocator<W>>, 0, (), (), (), (), (), (), (), (), (), ()>,
        *mut TupleList<list<W, allocator<W>>>: Apply<
                AggregateOfImplInitClosure<
                    T,
                    REQUIRE_CUSTOM,
                    SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
                >,
                *mut TupleVector<SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>>,
                0,
            >,
    {
        {
            let mut seed = rt::room::<
                optional_2<
                    TupleList<list<W, allocator<W>>>,
                    __optional_move_base<
                        TupleList<list<W, allocator<W>>>,
                        __optional_destruct_base<TupleList<list<W, allocator<W>>>>,
                    >,
                >,
            >();
            <DomainBase<Self, T, TupleList<list<W, allocator<W>>>> as MaybeGetRandomSeed<
                TupleList<list<W, allocator<W>>>,
                (),
            >>::maybe_get_random_seed(
                &raw mut seed,
                this as *mut DomainBase<Self, T, TupleList<list<W, allocator<W>>>>,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<
                TupleList<list<W, allocator<W>>>,
                __optional_move_base<
                    TupleList<list<W, allocator<W>>>,
                    __optional_destruct_base<TupleList<list<W, allocator<W>>>>,
                >,
            >::to_bool(&raw const seed)
            {
                TupleList::<list<W, allocator<W>>>::construct_copy(
                    ret,
                    optional_2::<
                        TupleList<list<W, allocator<W>>>,
                        __optional_move_base<
                            TupleList<list<W, allocator<W>>>,
                            __optional_destruct_base<TupleList<list<W, allocator<W>>>>,
                        >,
                    >::deref_mut(&raw mut seed),
                );
                return;
            }
        }
        <*mut TupleList<list<W, allocator<W>>> as Apply<
            AggregateOfImplInitClosure<
                T,
                REQUIRE_CUSTOM,
                SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            >,
            *mut TupleVector<SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>>,
            0,
        >>::apply(
            ret,
            &mut AggregateOfImplInitClosure::<
                T,
                REQUIRE_CUSTOM,
                SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            > {
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
            &raw mut (*this).inner,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<TupleList<list<W, allocator<W>>>>,
        this: *mut Self,
        mut prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    ) where
        InitTraversalContext<SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>>: rt::Destroy,
        StatusOr<list<W, allocator<W>>>: rt::Destroy,
        TupleOptional<
            optional_2<
                list<W, allocator<W>>,
                __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
            >,
        >: rt::Destroy,
        TupleList<list<W, allocator<W>>>: rt::Destroy,
        optional_2<
            TupleList<list<W, allocator<W>>>,
            __optional_move_base<
                TupleList<list<W, allocator<W>>>,
                __optional_destruct_base<TupleList<list<W, allocator<W>>>>,
            >,
        >: rt::Destroy,
        DomainBase<Self, T, TupleList<list<W, allocator<W>>>>: MaybeGetRandomSeed<TupleList<list<W, allocator<W>>>, ()>,
        SequenceContainerOfImplBase<vector<U, allocator<U>>, V, list<W, allocator<W>>>: InitWithTraversalCtx<
                list<W, allocator<W>>,
                StatusOrData<list<W, allocator<W>>>,
                InitTraversalContext<SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>>,
                (),
            >,
        optional_2<
            list<W, allocator<W>>,
            __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
        >: Emplace<list<W, allocator<W>>, list<W, allocator<W>>>,
    {
        {
            let mut status_value = rt::room!(status::Status);
            TraversalContext::<
                AggregateOfImpl1<
                    T,
                    REQUIRE_CUSTOM,
                    SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
                    TupleList<list<W, allocator<W>>>,
                >,
            >::status(&raw mut status_value, ctx as *const TraversalContext<Self>);
            let _status_value = rt::guard(&raw mut status_value);
            if !status::Status::ok(&raw const status_value) {
                <StatusOr<TupleList<list<W, allocator<W>>>>>::construct_from_status_status(
                    ret,
                    &raw const status_value,
                );
                return;
            }
        }
        {
            let mut seed = rt::room::<
                optional_2<
                    TupleList<list<W, allocator<W>>>,
                    __optional_move_base<
                        TupleList<list<W, allocator<W>>>,
                        __optional_destruct_base<TupleList<list<W, allocator<W>>>>,
                    >,
                >,
            >();
            <DomainBase<Self, T, TupleList<list<W, allocator<W>>>> as MaybeGetRandomSeed<
                TupleList<list<W, allocator<W>>>,
                (),
            >>::maybe_get_random_seed(
                &raw mut seed,
                this as *mut DomainBase<Self, T, TupleList<list<W, allocator<W>>>>,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<
                TupleList<list<W, allocator<W>>>,
                __optional_move_base<
                    TupleList<list<W, allocator<W>>>,
                    __optional_destruct_base<TupleList<list<W, allocator<W>>>>,
                >,
            >::to_bool(&raw const seed)
            {
                <StatusOr<TupleList<list<W, allocator<W>>>>>::construct_from_u_2::<
                    *mut TupleList<list<W, allocator<W>>>,
                    TupleList<list<W, allocator<W>>>,
                >(
                    ret,
                    optional_2::<
                        TupleList<list<W, allocator<W>>>,
                        __optional_move_base<
                            TupleList<list<W, allocator<W>>>,
                            __optional_destruct_base<TupleList<list<W, allocator<W>>>>,
                        >,
                    >::deref_move(&raw mut seed),
                );
                return;
            }
        }
        apply_index_1_2::<
            StatusOr<TupleList<list<W, allocator<W>>>>,
            AggregateOfImplInitWithTraversalCtxClosure_2<
                AggregateOfImpl1<
                    T,
                    REQUIRE_CUSTOM,
                    SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
                    TupleList<list<W, allocator<W>>>,
                >,
            >,
            (),
            (),
            (),
        >(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure_2::<
                AggregateOfImpl1<
                    T,
                    REQUIRE_CUSTOM,
                    SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
                    TupleList<list<W, allocator<W>>>,
                >,
            > {
                this_: this,
                prng: &raw mut prng,
                ctx,
            },
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn from_value(
        ret: *mut optional_2<
            TupleList<list<W, allocator<W>>>,
            __optional_move_base<
                TupleList<list<W, allocator<W>>>,
                __optional_destruct_base<TupleList<list<W, allocator<W>>>>,
            >,
        >,
        this: *const Self,
        value: *const T,
    ) where
        TupleList<list<W, allocator<W>>>: rt::Destroy,
        optional_2<
            list<W, allocator<W>>,
            __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
        >: rt::Destroy,
        *const T: BindAggregate<tuple_1<*const vector<U, allocator<U>>>>,
        ContainerOfImplBase<
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            vector<U, allocator<U>>,
            V,
            list<W, allocator<W>>,
        >: FromValueWithValue<W, vector<U, allocator<U>>>,
    {
        apply_index_1_2::<
            optional_2<
                TupleList<list<W, allocator<W>>>,
                __optional_move_base<
                    TupleList<list<W, allocator<W>>>,
                    __optional_destruct_base<TupleList<list<W, allocator<W>>>>,
                >,
            >,
            AggregateOfImplFromValueClosure<
                T,
                AggregateOfImpl1<
                    T,
                    REQUIRE_CUSTOM,
                    SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
                    TupleList<list<W, allocator<W>>>,
                >,
            >,
            (),
            (),
            (),
        >(
            ret,
            AggregateOfImplFromValueClosure::<
                T,
                AggregateOfImpl1<
                    T,
                    REQUIRE_CUSTOM,
                    SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
                    TupleList<list<W, allocator<W>>>,
                >,
            > {
                value,
                this_: this,
            },
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn parse_corpus_ir_object(
        ret: *mut optional_2<
            TupleList<list<W, allocator<W>>>,
            __optional_move_base<
                TupleList<list<W, allocator<W>>>,
                __optional_destruct_base<TupleList<list<W, allocator<W>>>>,
            >,
        >,
        this: *const Self,
        obj: *const IRObject,
    ) where
        TupleList<list<W, allocator<W>>>: rt::Destroy,
        list<W, allocator<W>>: rt::Destroy,
        optional_2<W, __optional_move_base<W, __optional_destruct_base<W>>>: rt::Destroy,
        optional_2<
            list<W, allocator<W>>,
            __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
        >: rt::Destroy,
        V: ParseCorpus_2<W, (), (), ()>,
        __list_imp<W, allocator<W>>: CreateNode<W, *mut W, W>,
    {
        parse_with_domain_tuple::<
            TupleList<list<W, allocator<W>>>,
            TupleVector<SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>>,
            1,
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            vector<U, allocator<U>>,
            V,
        >(ret, &raw const (*this).inner, obj, 0);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplInitClosure<T, const REQUIRE_CUSTOM: i32, Inner0> {
    pub prng: *mut BitGenRef,
    pub _of: std::marker::PhantomData<(T, Inner0)>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplInitClosure_2<T, const REQUIRE_CUSTOM: i32, Inner0, Inner1> {
    pub prng: *mut BitGenRef,
    pub _of: std::marker::PhantomData<(T, Inner0, Inner1)>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplInitClosure_4<T, const REQUIRE_CUSTOM: i32, Inner0, Inner1, Inner2> {
    pub prng: *mut BitGenRef,
    pub _of: std::marker::PhantomData<(T, Inner0, Inner1, Inner2)>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplInitClosure_3<T, const REQUIRE_CUSTOM: i32, Inner0, Inner1, Inner2, Inner3> {
    pub prng: *mut BitGenRef,
    pub _of: std::marker::PhantomData<(T, Inner0, Inner1, Inner2, Inner3)>,
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy> AggregateOfImplInitClosure<T, REQUIRE_CUSTOM, Inner0> {
    #[inline]
    pub unsafe fn call<U: Copy, V: Copy>(this: *const Self, inner: *mut Inner0) -> U
    where
        U: NewWithU<V, V>,
        Inner0: Init<V>,
    {
        <U as NewWithU<V, V>>::new(<Inner0 as Init<V>>::init(inner, *(*this).prng))
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    AggregateOfImplInitClosure_4<
        tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        { RequireCustomCorpusType::No as i32 },
        InGrammarImpl,
        Domain<Flags<i32, i32, i32>>,
        Domain<vector<T, allocator<T>>>,
    >
{
    #[inline]
    pub unsafe fn call(
        ret: *mut tuple::tuple<ASTNode, CopyableAny, CopyableAny>,
        this: *const Self,
        inner: *mut InGrammarImpl,
        inner_2: *mut Domain<Flags<i32, i32, i32>>,
        inner_3: *mut Domain<vector<T, allocator<T>>>,
    ) {
        {
            rt::temp!(t, ASTNode);
            rt::temp!(t_2, CopyableAny);
            rt::temp!(t_3, CopyableAny);
            InGrammarImpl::init(t.p(), inner, *(*this).prng);
            tuple::tuple::<ASTNode, CopyableAny, CopyableAny>::construct_with_3_u_ast_node(
                ret,
                t.live(),
                {
                    Domain::<Flags<i32, i32, i32>>::init(t_2.p(), inner_2, *(*this).prng);
                    t_2.live()
                },
                {
                    Domain::<vector<T, allocator<T>>>::init(t_3.p(), inner_3, *(*this).prng);
                    t_3.live()
                },
            );
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, U: Copy, V: Copy, W: Copy>
    AggregateOfImplInitClosure<
        T,
        REQUIRE_CUSTOM,
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
    >
{
    #[inline]
    pub unsafe fn call_vector_sequence_container_of_impl(
        ret: *mut TupleList<list<W, allocator<W>>>,
        this: *const Self,
        inner: *mut SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
    ) where
        __split_buffer<list<W, allocator<W>>>: rt::Destroy,
        optional_2<
            list<W, allocator<W>>,
            __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
        >: rt::Destroy,
        vector<vector<U, allocator<U>>, allocator<vector<U, allocator<U>>>>: rt::Destroy,
        list<W, allocator<W>>: rt::Destroy
            + memory_pool::ConstructMove<*const list<W, allocator<W>>, 0, (), (), (), (), (), (), (), (), (), ()>,
        W: rt::Destroy,
        __list_imp<W, allocator<W>>: DeleteNode<W> + CreateNode<W, *const W, *const W> + CreateNode<W, *mut W, W>,
        ContainerOfImplBase<
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            vector<U, allocator<U>>,
            V,
            list<W, allocator<W>>,
        >: FromValueWithValue<W, vector<U, allocator<U>>>,
        V: ValidateCorpusValue<W, (), (), (), (), ()> + container_of_impl::Init<W, (), ()>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<U, allocator<U>>, allocator<vector<U, allocator<U>>>>,
                *const __policy_storage,
            ),
        >: Assign,
    {
        {
            rt::temp!(t, list<W, allocator<W>>);
            <SequenceContainerOfImplBase<vector<U, allocator<U>>, V, list<W, allocator<W>>>>::init_bit_gen_ref(
                t.p(),
                inner as *mut SequenceContainerOfImplBase<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
                *(*this).prng,
            );
            TupleList::<list<W, allocator<W>>>::construct(ret, t.live());
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, Inner1: Copy>
    AggregateOfImplInitClosure_2<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1>
{
    #[inline]
    pub unsafe fn call<U: Copy, V: Copy, W: Copy>(this: *const Self, inner: *mut Inner0, inner_2: *mut Inner1) -> U
    where
        U: NewWith2U<V, W>,
        Inner0: Init<V>,
        Inner1: Init<W>,
    {
        <U as NewWith2U<V, W>>::new(
            <Inner0 as Init<V>>::init(inner, *(*this).prng),
            <Inner1 as Init<W>>::init(inner_2, *(*this).prng),
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, W: Copy, X: Copy, Y: Copy>
    AggregateOfImpl3<tuple::tuple<T, U, V>, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, W, X, Y>
{
    #[inline]
    pub unsafe fn init_with_traversal_ctx_tuple_aggregate_of_impl_init_traversal_context(
        ret: *mut StatusOr<tuple::tuple<W, X, Y>>,
        this: *mut Self,
        mut prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    ) where
        vector<tuple::tuple<T, U, V>, allocator<tuple::tuple<T, U, V>>>: rt::Destroy,
        optional_2<
            tuple::tuple<W, X, Y>,
            __optional_move_base<tuple::tuple<W, X, Y>, __optional_destruct_base<tuple::tuple<W, X, Y>>>,
        >: rt::Destroy + NewWithV<tuple::tuple<W, X, Y>, *mut tuple::tuple<W, X, Y>>,
        DomainBase<
            Self,
            tuple::tuple<T, U, V>,
            tuple::tuple<W, X, Y>,
            vector<tuple::tuple<W, X, Y>, allocator<tuple::tuple<W, X, Y>>>,
            vector<tuple::tuple<T, U, V>, allocator<tuple::tuple<T, U, V>>>,
        >: WithSeeds<tuple::tuple<T, U, V>, Self, (), ()>,
        __policy_func<
            unsafe fn(*mut vector<tuple::tuple<T, U, V>, allocator<tuple::tuple<T, U, V>>>, *const __policy_storage),
        >: Assign,
        __tuple_impl_3<W, X, Y>: NewMove_2,
        AggregateOfImplInitWithTraversalCtxClosure_2<Self>: CallWithIsAndIs<StatusOr<tuple::tuple<W, X, Y>>>,
    {
        {
            let mut status_value = rt::room!(status::Status);
            TraversalContext::<
                AggregateOfImpl3<
                    tuple::tuple<T, U, V>,
                    { RequireCustomCorpusType::No as i32 },
                    Inner0,
                    Inner1,
                    Inner2,
                    W,
                    X,
                    Y,
                >,
            >::status(&raw mut status_value, ctx as *const TraversalContext<Self>);
            let _status_value = rt::guard(&raw mut status_value);
            if !status::Status::ok(&raw const status_value) {
                <StatusOr<tuple::tuple<W, X, Y>>>::construct_from_status_status(ret, &raw const status_value);
                return;
            }
        }
        {
            let mut seed = rt::room::<
                optional_2<
                    tuple::tuple<W, X, Y>,
                    __optional_move_base<tuple::tuple<W, X, Y>, __optional_destruct_base<tuple::tuple<W, X, Y>>>,
                >,
            >();
            DomainBase::<
                AggregateOfImpl3<
                    tuple::tuple<T, U, V>,
                    { RequireCustomCorpusType::No as i32 },
                    Inner0,
                    Inner1,
                    Inner2,
                    W,
                    X,
                    Y,
                >,
                tuple::tuple<T, U, V>,
                tuple::tuple<W, X, Y>,
                vector<tuple::tuple<W, X, Y>, allocator<tuple::tuple<W, X, Y>>>,
                vector<tuple::tuple<T, U, V>, allocator<tuple::tuple<T, U, V>>>,
            >::maybe_get_random_seed_bit_gen_ref_5::<()>(
                &raw mut seed,
                this as *mut DomainBase<
                    Self,
                    tuple::tuple<T, U, V>,
                    tuple::tuple<W, X, Y>,
                    vector<tuple::tuple<W, X, Y>, allocator<tuple::tuple<W, X, Y>>>,
                    vector<tuple::tuple<T, U, V>, allocator<tuple::tuple<T, U, V>>>,
                >,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<
                tuple::tuple<W, X, Y>,
                __optional_move_base<tuple::tuple<W, X, Y>, __optional_destruct_base<tuple::tuple<W, X, Y>>>,
            >::to_bool(&raw const seed)
            {
                <StatusOr<tuple::tuple<W, X, Y>>>::construct_from_u(
                    ret,
                    optional_2::<
                        tuple::tuple<W, X, Y>,
                        __optional_move_base<tuple::tuple<W, X, Y>, __optional_destruct_base<tuple::tuple<W, X, Y>>>,
                    >::deref_move(&raw mut seed),
                );
                return;
            }
        }
        apply_index_3::<
            StatusOr<tuple::tuple<W, X, Y>>,
            AggregateOfImplInitWithTraversalCtxClosure_2<
                AggregateOfImpl3<
                    tuple::tuple<T, U, V>,
                    { RequireCustomCorpusType::No as i32 },
                    Inner0,
                    Inner1,
                    Inner2,
                    W,
                    X,
                    Y,
                >,
            >,
        >(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure_2::<
                AggregateOfImpl3<
                    tuple::tuple<T, U, V>,
                    { RequireCustomCorpusType::No as i32 },
                    Inner0,
                    Inner1,
                    Inner2,
                    W,
                    X,
                    Y,
                >,
            > {
                this_: this,
                prng: &raw mut prng,
                ctx,
            },
        );
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplInitWithTraversalCtxClosure_2<T> {
    pub this_: *mut T,
    pub prng: *mut BitGenRef,
    pub ctx: *mut InitTraversalContext<T>,
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, U: Copy, V: Copy>
    AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>>
{
    #[inline]
    pub unsafe fn call_2<W: Copy, X: Copy>(ret: *mut StatusOr<U>, this: *const Self, is: integral_constant<usize>)
    where
        InitTraversalContext<Inner0>: rt::Destroy,
        StatusOr<W>: rt::Destroy,
        __tuple_leaf<0, optional<W>>: tuple::New,
        DomainBase<Inner0, X, W, vector<W, allocator<W>>, vector<X, allocator<X>>>:
            InitWithTraversalCtx<W, StatusOrData<W>, InitTraversalContext<Inner0>, ()>,
        *mut V: GetOperation<*mut Inner0, Inner0>,
        U: NewWithU<W, W>,
    {
        let mut results = TupleOptional_2::<optional<W>>::new();
        let mut status = rt::room!(status::Status);
        ok_status(&raw mut status);
        let _status = rt::guard(&raw mut status);
        let init_one = AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>,
            TupleOptional_2<optional<W>>,
        > {
            this_: (*this).this_,
            prng: (*this).prng,
            ctx: (*this).ctx,
            status: &raw mut status,
            results: &raw mut results,
        };
        if !AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>,
            TupleOptional_2<optional<W>>,
        >::call::<W, DomainBase<Inner0, X, W, vector<W, allocator<W>>, vector<X, allocator<X>>>, Inner0, optional<W>>(
            &raw const init_one,
            is,
        ) {
            <StatusOr<U>>::construct_from_status(ret, &raw mut status);
            return;
        }
        <StatusOr<U>>::construct_from_u_3(
            ret,
            <U as NewWithU<W, W>>::new(*optional::<W>::deref_move(get_mut_optional_tuple::<W>(&raw mut results))),
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>>
{
    #[inline]
    pub unsafe fn call<W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        ret: *mut StatusOr<U>,
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
    ) where
        InitTraversalContext<Inner0>: rt::Destroy,
        StatusOr<list<X, allocator<X>>>: rt::Destroy,
        InitTraversalContext<Inner1>: rt::Destroy,
        StatusOr<T2>: rt::Destroy,
        W: rt::Destroy + New,
        U: rt::Destroy
            + ConstructI32List<X, T2, list<X, allocator<X>>>
            + memory_pool::ConstructMove<*mut U, 0, (), (), (), (), (), (), (), (), (), ()>,
        Y: InitWithTraversalCtx<
                list<X, allocator<X>>,
                StatusOrData<list<X, allocator<X>>>,
                InitTraversalContext<Inner0>,
                (),
            >,
        *mut V: Get<*mut Inner0, 0, Inner0, Inner1> + Get<*mut Inner1, 1, Inner0, Inner1>,
        optional_2<
            list<X, allocator<X>>,
            __optional_move_base<list<X, allocator<X>>, __optional_destruct_base<list<X, allocator<X>>>>,
        >: Emplace<list<X, allocator<X>>, list<X, allocator<X>>>,
        *mut W: Get<
                *mut optional_2<
                    list<X, allocator<X>>,
                    __optional_move_base<list<X, allocator<X>>, __optional_destruct_base<list<X, allocator<X>>>>,
                >,
                0,
                optional_2<
                    list<X, allocator<X>>,
                    __optional_move_base<list<X, allocator<X>>, __optional_destruct_base<list<X, allocator<X>>>>,
                >,
                Z,
            > + Get<
                *mut Z,
                1,
                optional_2<
                    list<X, allocator<X>>,
                    __optional_move_base<list<X, allocator<X>>, __optional_destruct_base<list<X, allocator<X>>>>,
                >,
                Z,
            >,
        T2_2: InitWithTraversalCtx<T2, StatusOrData<T2>, InitTraversalContext<Inner1>, ()>,
        Z: Emplace<T2, T2> + Deref_2<T2>,
        OperatorBase<T2>: Deref<T2>,
    {
        rt::scoped!(W, results = <W as New>::new());
        let mut status = rt::room!(status::Status);
        ok_status(&raw mut status);
        let _status = rt::guard(&raw mut status);
        let init_one =
            AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>, W> {
                this_: (*this).this_,
                prng: (*this).prng,
                ctx: (*this).ctx,
                status: &raw mut status,
                results: &raw mut results,
            };
        if !(AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>, W>::call::<list<X, allocator<X>>, StatusOrData<list<X, allocator<X>>>, Y, InitTraversalContext<Inner0>, Inner0, 0, optional_2<list<X, allocator<X>>, __optional_move_base<list<X, allocator<X>>, __optional_destruct_base<list<X, allocator<X>>>>>, optional_2<list<X, allocator<X>>, __optional_move_base<list<X, allocator<X>>, __optional_destruct_base<list<X, allocator<X>>>>>, Z, ()>(&raw const init_one, is) && AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>, W>::call::<T2, StatusOrData<T2>, T2_2, InitTraversalContext<Inner1>, Inner1, 1, Z, optional_2<list<X, allocator<X>>, __optional_move_base<list<X, allocator<X>>, __optional_destruct_base<list<X, allocator<X>>>>>, Z, ()>(&raw const init_one, is_2)) {
            <StatusOr<U>>::construct_from_status(ret, &raw mut status);
            return;
        }
        {
            rt::temp!(t, U);
            <U as ConstructI32List<X, T2, list<X, allocator<X>>>>::construct(
                t.p(),
                optional_2::<
                    list<X, allocator<X>>,
                    __optional_move_base<list<X, allocator<X>>, __optional_destruct_base<list<X, allocator<X>>>>,
                >::deref_move(<*mut W as Get<
                    *mut optional_2<
                        list<X, allocator<X>>,
                        __optional_move_base<list<X, allocator<X>>, __optional_destruct_base<list<X, allocator<X>>>>,
                    >,
                    0,
                    optional_2<
                        list<X, allocator<X>>,
                        __optional_move_base<list<X, allocator<X>>, __optional_destruct_base<list<X, allocator<X>>>>,
                    >,
                    Z,
                >>::get(&raw mut results)),
                <Z as Deref_2<T2>>::deref(<*mut W as Get<
                    *mut Z,
                    1,
                    optional_2<
                        list<X, allocator<X>>,
                        __optional_move_base<list<X, allocator<X>>, __optional_destruct_base<list<X, allocator<X>>>>,
                    >,
                    Z,
                >>::get(&raw mut results)),
            );
            <StatusOr<U>>::construct_from_u_2::<*mut U, U>(ret, t.live());
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, Inner1: Copy, W: Copy>
    AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImpl<
            T,
            { RequireCustomCorpusType::No as i32 },
            SequenceContainerOfImpl<
                U,
                InRangeImpl<V>,
                U,
                ContainerDictionary<U>,
                optional_2<
                    DictionaryEntry<U>,
                    __optional_move_base<DictionaryEntry<U>, __optional_destruct_base<DictionaryEntry<U>>>,
                >,
            >,
            Inner1,
            T,
            W,
        >,
    >
{
    #[inline]
    pub unsafe fn call_usize<X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        ret: *mut StatusOr<T>,
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
    ) where
        InitTraversalContext<
            SequenceContainerOfImpl<
                U,
                InRangeImpl<V>,
                U,
                ContainerDictionary<U>,
                optional_2<
                    DictionaryEntry<U>,
                    __optional_move_base<DictionaryEntry<U>, __optional_destruct_base<DictionaryEntry<U>>>,
                >,
            >,
        >: rt::Destroy,
        StatusOr<U>: rt::Destroy,
        InitTraversalContext<Inner1>: rt::Destroy,
        StatusOr<Z>: rt::Destroy,
        X: rt::Destroy + New,
        T: rt::Destroy + NewWithZone<*mut T, (), false, (), (), false> + NewWith2UString<U, Z>,
        SequenceContainerOfImplBase<
            U,
            InRangeImpl<V>,
            U,
            ContainerDictionary<U>,
            optional_2<
                DictionaryEntry<U>,
                __optional_move_base<DictionaryEntry<U>, __optional_destruct_base<DictionaryEntry<U>>>,
            >,
        >: InitWithTraversalCtx<
                U,
                StatusOrData<U>,
                InitTraversalContext<
                    SequenceContainerOfImpl<
                        U,
                        InRangeImpl<V>,
                        U,
                        ContainerDictionary<U>,
                        optional_2<
                            DictionaryEntry<U>,
                            __optional_move_base<DictionaryEntry<U>, __optional_destruct_base<DictionaryEntry<U>>>,
                        >,
                    >,
                >,
                T2_2,
            >,
        *mut W: Get<
                *mut SequenceContainerOfImpl<
                    U,
                    InRangeImpl<V>,
                    U,
                    ContainerDictionary<U>,
                    optional_2<
                        DictionaryEntry<U>,
                        __optional_move_base<DictionaryEntry<U>, __optional_destruct_base<DictionaryEntry<U>>>,
                    >,
                >,
                0,
                SequenceContainerOfImpl<
                    U,
                    InRangeImpl<V>,
                    U,
                    ContainerDictionary<U>,
                    optional_2<
                        DictionaryEntry<U>,
                        __optional_move_base<DictionaryEntry<U>, __optional_destruct_base<DictionaryEntry<U>>>,
                    >,
                >,
                Inner1,
            > + Get<
                *mut Inner1,
                1,
                SequenceContainerOfImpl<
                    U,
                    InRangeImpl<V>,
                    U,
                    ContainerDictionary<U>,
                    optional_2<
                        DictionaryEntry<U>,
                        __optional_move_base<DictionaryEntry<U>, __optional_destruct_base<DictionaryEntry<U>>>,
                    >,
                >,
                Inner1,
            >,
        optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>: Emplace<U, U>,
        *mut X: Get<
                *mut optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
                0,
                optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
                Y,
            > + Get<*mut Y, 1, optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>, Y>,
        OperatorBase<U>: Deref<U>,
        T2: InitWithTraversalCtx<Z, StatusOrData<Z>, InitTraversalContext<Inner1>, ()>,
        Y: Emplace<Z, Z> + Deref_2<Z>,
        OperatorBase<Z>: Deref<Z>,
    {
        rt::scoped!(X, results = <X as New>::new());
        let mut status = rt::room!(status::Status);
        ok_status(&raw mut status);
        let _status = rt::guard(&raw mut status);
        let init_one = AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImpl<
                T,
                { RequireCustomCorpusType::No as i32 },
                SequenceContainerOfImpl<
                    U,
                    InRangeImpl<V>,
                    U,
                    ContainerDictionary<U>,
                    optional_2<
                        DictionaryEntry<U>,
                        __optional_move_base<DictionaryEntry<U>, __optional_destruct_base<DictionaryEntry<U>>>,
                    >,
                >,
                Inner1,
                T,
                W,
            >,
            X,
        > {
            this_: (*this).this_,
            prng: (*this).prng,
            ctx: (*this).ctx,
            status: &raw mut status,
            results: &raw mut results,
        };
        if !(AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImpl<
                T,
                { RequireCustomCorpusType::No as i32 },
                SequenceContainerOfImpl<
                    U,
                    InRangeImpl<V>,
                    U,
                    ContainerDictionary<U>,
                    optional_2<
                        DictionaryEntry<U>,
                        __optional_move_base<DictionaryEntry<U>, __optional_destruct_base<DictionaryEntry<U>>>,
                    >,
                >,
                Inner1,
                T,
                W,
            >,
            X,
        >::call::<
            U,
            StatusOrData<U>,
            SequenceContainerOfImplBase<
                U,
                InRangeImpl<V>,
                U,
                ContainerDictionary<U>,
                optional_2<
                    DictionaryEntry<U>,
                    __optional_move_base<DictionaryEntry<U>, __optional_destruct_base<DictionaryEntry<U>>>,
                >,
            >,
            InitTraversalContext<
                SequenceContainerOfImpl<
                    U,
                    InRangeImpl<V>,
                    U,
                    ContainerDictionary<U>,
                    optional_2<
                        DictionaryEntry<U>,
                        __optional_move_base<DictionaryEntry<U>, __optional_destruct_base<DictionaryEntry<U>>>,
                    >,
                >,
            >,
            SequenceContainerOfImpl<
                U,
                InRangeImpl<V>,
                U,
                ContainerDictionary<U>,
                optional_2<
                    DictionaryEntry<U>,
                    __optional_move_base<DictionaryEntry<U>, __optional_destruct_base<DictionaryEntry<U>>>,
                >,
            >,
            0,
            optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
            optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
            Y,
            T2_2,
        >(&raw const init_one, is)
            && AggregateOfImplInitWithTraversalCtxClosure::<
                AggregateOfImpl<
                    T,
                    { RequireCustomCorpusType::No as i32 },
                    SequenceContainerOfImpl<
                        U,
                        InRangeImpl<V>,
                        U,
                        ContainerDictionary<U>,
                        optional_2<
                            DictionaryEntry<U>,
                            __optional_move_base<DictionaryEntry<U>, __optional_destruct_base<DictionaryEntry<U>>>,
                        >,
                    >,
                    Inner1,
                    T,
                    W,
                >,
                X,
            >::call::<
                Z,
                StatusOrData<Z>,
                T2,
                InitTraversalContext<Inner1>,
                Inner1,
                1,
                Y,
                optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
                Y,
                (),
            >(&raw const init_one, is_2))
        {
            <StatusOr<T>>::construct_from_status(ret, &raw mut status);
            return;
        }
        <StatusOr<T>>::construct_from_u(
            ret,
            &mut rt::scoped(<T as NewWith2UString<U, Z>>::new(
                optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::deref_move(<*mut X as Get<
                    *mut optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
                    0,
                    optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
                    Y,
                >>::get(
                    &raw mut results
                )),
                <Y as Deref_2<Z>>::deref(<*mut X as Get<
                    *mut Y,
                    1,
                    optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
                    Y,
                >>::get(&raw mut results)),
            ))
            .0,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImpl3<
            tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >,
    >
{
    #[inline]
    pub unsafe fn call(
        ret: *mut StatusOr<tuple::tuple<ASTNode, CopyableAny, CopyableAny>>,
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) where
        InitTraversalContext<Domain<vector<T, allocator<T>>>>: rt::Destroy,
    {
        rt::scoped!(tuple::tuple<OptionalASTNode, OptionalCopyableAny, OptionalCopyableAny>, results = tuple::tuple::<OptionalASTNode, OptionalCopyableAny, OptionalCopyableAny>::new());
        let mut status = rt::room!(status::Status);
        ok_status(&raw mut status);
        let _status = rt::guard(&raw mut status);
        let init_one = AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImpl3<
                tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                { RequireCustomCorpusType::No as i32 },
                InGrammarImpl,
                Domain<Flags<i32, i32, i32>>,
                Domain<vector<T, allocator<T>>>,
                ASTNode,
            >,
            tuple::tuple<OptionalASTNode, OptionalCopyableAny, OptionalCopyableAny>,
        > {
            this_: (*this).this_,
            prng: (*this).prng,
            ctx: (*this).ctx,
            status: &raw mut status,
            results: &raw mut results,
        };
        if !(AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImpl3<
                tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                { RequireCustomCorpusType::No as i32 },
                InGrammarImpl,
                Domain<Flags<i32, i32, i32>>,
                Domain<vector<T, allocator<T>>>,
                ASTNode,
            >,
            tuple::tuple<OptionalASTNode, OptionalCopyableAny, OptionalCopyableAny>,
        >::call::<DomainBase<InGrammarImpl, string, ASTNode>>(&raw const init_one, is)
            && (AggregateOfImplInitWithTraversalCtxClosure::<
                AggregateOfImpl3<
                    tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                    { RequireCustomCorpusType::No as i32 },
                    InGrammarImpl,
                    Domain<Flags<i32, i32, i32>>,
                    Domain<vector<T, allocator<T>>>,
                    ASTNode,
                >,
                tuple::tuple<OptionalASTNode, OptionalCopyableAny, OptionalCopyableAny>,
            >::call_2(&raw const init_one, is_2)
                && AggregateOfImplInitWithTraversalCtxClosure::<
                    AggregateOfImpl3<
                        tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                        { RequireCustomCorpusType::No as i32 },
                        InGrammarImpl,
                        Domain<Flags<i32, i32, i32>>,
                        Domain<vector<T, allocator<T>>>,
                        ASTNode,
                    >,
                    tuple::tuple<OptionalASTNode, OptionalCopyableAny, OptionalCopyableAny>,
                >::call_3(&raw const init_one, is_3)))
        {
            <StatusOr<tuple::tuple<ASTNode, CopyableAny, CopyableAny>>>::construct_from_status(ret, &raw mut status);
            return;
        }
        {
            rt::temp!(t, tuple::tuple<ASTNode, CopyableAny, CopyableAny>);
            tuple::tuple::<ASTNode, CopyableAny, CopyableAny>::construct_with_3_u_ast_node(
                t.p(),
                OptionalASTNode::deref_move(get_mut_0_2::<OptionalASTNode, OptionalCopyableAny, OptionalCopyableAny>(
                    &raw mut results,
                )),
                OptionalCopyableAny::deref_move(
                    get_mut_1_2::<OptionalASTNode, OptionalCopyableAny, OptionalCopyableAny>(&raw mut results),
                ),
                OptionalCopyableAny::deref_move(get_mut_2::<
                    OptionalASTNode,
                    OptionalCopyableAny,
                    OptionalCopyableAny,
                    2,
                    72,
                >(&raw mut results)),
            );
            <StatusOr<tuple::tuple<ASTNode, CopyableAny, CopyableAny>>>::construct_from_u_2::<
                *mut tuple::tuple<ASTNode, CopyableAny, CopyableAny>,
                tuple::tuple<ASTNode, CopyableAny, CopyableAny>,
            >(ret, t.live());
        }
    }
}

#[cfg(feature = "unittests")]
impl<Inner0: Copy, T: Copy, U: Copy>
    AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImpl1<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, Inner0, T, U>,
    >
{
    #[inline]
    pub unsafe fn call_3<V: Copy, W: Copy, X: Copy>(
        ret: *mut StatusOr<T>,
        this: *const Self,
        is: integral_constant<usize>,
    ) where
        InitTraversalContext<X>: rt::Destroy,
        StatusOr<V>: rt::Destroy,
        TupleOptional<optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>>: rt::Destroy,
        T: rt::Destroy + NewWithZone<*mut T, (), false, (), (), false> + NewWithP<*mut V, V, (), ()>,
        W: InitWithTraversalCtx<V, StatusOrData<V>, InitTraversalContext<X>, ()>,
        *mut U: GetOperation<*mut Inner0, Inner0>,
        optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>: Emplace<V, V>,
    {
        rt::scoped!(
            TupleOptional<optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>>,
            results = TupleOptional::<optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>>::new()
        );
        let mut status = rt::room!(status::Status);
        ok_status(&raw mut status);
        let _status = rt::guard(&raw mut status);
        let init_one = AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImpl1<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, Inner0, T, U>,
            TupleOptional<optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>>,
        > {
            this_: (*this).this_,
            prng: (*this).prng,
            ctx: (*this).ctx,
            status: &raw mut status,
            results: &raw mut results,
        };
        if !AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImpl1<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, Inner0, T, U>,
            TupleOptional<optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>>,
        >::call::<V, W, X, optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>>(
            &raw const init_one, is
        ) {
            <StatusOr<T>>::construct_from_status(ret, &raw mut status);
            return;
        }
        <StatusOr<T>>::construct_from_u(
            ret,
            &mut rt::scoped(<T as NewWithP<*mut V, V, (), ()>>::new(optional_2::<
                V,
                __optional_move_base<V, __optional_destruct_base<V>>,
            >::deref_move(
                get_mut_optional_tuple_2::<V>(&raw mut results)
            )))
            .0,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, U: Copy, V: Copy, W: Copy>
    AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImpl1<
            T,
            REQUIRE_CUSTOM,
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            TupleList<list<W, allocator<W>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn call(
        ret: *mut StatusOr<TupleList<list<W, allocator<W>>>>,
        this: *const Self,
        is: integral_constant<usize>,
    ) where
        InitTraversalContext<SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>>: rt::Destroy,
        StatusOr<list<W, allocator<W>>>: rt::Destroy,
        TupleOptional<
            optional_2<
                list<W, allocator<W>>,
                __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
            >,
        >: rt::Destroy,
        TupleList<list<W, allocator<W>>>: rt::Destroy,
        SequenceContainerOfImplBase<vector<U, allocator<U>>, V, list<W, allocator<W>>>: InitWithTraversalCtx<
                list<W, allocator<W>>,
                StatusOrData<list<W, allocator<W>>>,
                InitTraversalContext<SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>>,
                (),
            >,
        optional_2<
            list<W, allocator<W>>,
            __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
        >: Emplace<list<W, allocator<W>>, list<W, allocator<W>>>,
    {
        rt::scoped!(
            TupleOptional<
                optional_2<
                    list<W, allocator<W>>,
                    __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
                >,
            >,
            results = TupleOptional::<
                optional_2<
                    list<W, allocator<W>>,
                    __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
                >,
            >::new()
        );
        let mut status = rt::room!(status::Status);
        ok_status(&raw mut status);
        let _status = rt::guard(&raw mut status);
        let init_one = AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImpl1<
                T,
                REQUIRE_CUSTOM,
                SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
                TupleList<list<W, allocator<W>>>,
            >,
            TupleOptional<
                optional_2<
                    list<W, allocator<W>>,
                    __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
                >,
            >,
        > {
            this_: (*this).this_,
            prng: (*this).prng,
            ctx: (*this).ctx,
            status: &raw mut status,
            results: &raw mut results,
        };
        if !AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImpl1<
                T,
                REQUIRE_CUSTOM,
                SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
                TupleList<list<W, allocator<W>>>,
            >,
            TupleOptional<
                optional_2<
                    list<W, allocator<W>>,
                    __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
                >,
            >,
        >::call::<
            list<W, allocator<W>>,
            SequenceContainerOfImplBase<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            optional_2<
                list<W, allocator<W>>,
                __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
            >,
        >(&raw const init_one, is)
        {
            <StatusOr<TupleList<list<W, allocator<W>>>>>::construct_from_status(ret, &raw mut status);
            return;
        }
        {
            rt::temp!(t, TupleList<list<W, allocator<W>>>);
            TupleList::<list<W, allocator<W>>>::construct(
                t.p(),
                optional_2::<
                    list<W, allocator<W>>,
                    __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
                >::deref_move(get_mut_optional_tuple_2::<list<W, allocator<W>>>(&raw mut results)),
            );
            <StatusOr<TupleList<list<W, allocator<W>>>>>::construct_from_u_2::<
                *mut TupleList<list<W, allocator<W>>>,
                TupleList<list<W, allocator<W>>>,
            >(ret, t.live());
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
    >
{
    #[inline]
    pub unsafe fn call_usize_2<W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        ret: *mut StatusOr<U>,
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
    ) where
        InitTraversalContext<Inner0>: rt::Destroy,
        StatusOr<W, Y>: rt::Destroy + Ok + Status,
        InitTraversalContext<Inner1>: rt::Destroy,
        StatusOr<X, T2>: rt::Destroy + Ok + Status,
        __tuple_leaf<0, optional<W>>: tuple::New,
        __tuple_leaf<1, optional<X>>: tuple::New,
        DomainBase<Inner0, Z, W, vector<W, allocator<W>>, vector<Z, allocator<Z>>>:
            InitWithTraversalCtx<W, Y, InitTraversalContext<Inner0>, ()>,
        *mut V: Get<*mut Inner0, 0, Inner0, Inner1> + Get<*mut Inner1, 1, Inner0, Inner1>,
        OperatorBase<W>: Deref<W>,
        DomainBase<Inner1, T2_2, X, vector<X, allocator<X>>, vector<T2_2, allocator<T2_2>>>:
            InitWithTraversalCtx<X, T2, InitTraversalContext<Inner1>, ()>,
        OperatorBase<X>: Deref<X>,
        U: NewWith2U<W, X>,
    {
        let mut results = TupleOptionalOptional_3::<optional<W>, optional<X>>::new();
        let mut status = rt::room!(status::Status);
        ok_status(&raw mut status);
        let _status = rt::guard(&raw mut status);
        let init_one = AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
            TupleOptionalOptional_3<optional<W>, optional<X>>,
        > {
            this_: (*this).this_,
            prng: (*this).prng,
            ctx: (*this).ctx,
            status: &raw mut status,
            results: &raw mut results,
        };
        if !(AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
            TupleOptionalOptional_3<optional<W>, optional<X>>,
        >::call::<
            W,
            Y,
            DomainBase<Inner0, Z, W, vector<W, allocator<W>>, vector<Z, allocator<Z>>>,
            InitTraversalContext<Inner0>,
            Inner0,
            0,
            optional<W>,
            optional<W>,
            optional<X>,
            (),
        >(&raw const init_one, is)
            && AggregateOfImplInitWithTraversalCtxClosure::<
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
                TupleOptionalOptional_3<optional<W>, optional<X>>,
            >::call::<
                X,
                T2,
                DomainBase<Inner1, T2_2, X, vector<X, allocator<X>>, vector<T2_2, allocator<T2_2>>>,
                InitTraversalContext<Inner1>,
                Inner1,
                1,
                optional<X>,
                optional<W>,
                optional<X>,
                (),
            >(&raw const init_one, is_2))
        {
            <StatusOr<U>>::construct_from_status(ret, &raw mut status);
            return;
        }
        <StatusOr<U>>::construct_from_u_3(
            ret,
            <U as NewWith2U<W, X>>::new(
                *optional::<W>::deref_move(get_mut_optional_0_2::<W, X>(&raw mut results)),
                *optional::<X>::deref_move(get_mut_optional_1_2::<W, X>(&raw mut results)),
            ),
        );
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplInitWithTraversalCtxClosure<T, U> {
    pub this_: *mut T,
    pub prng: *mut BitGenRef,
    pub ctx: *mut InitTraversalContext<T>,
    pub status: *mut status::Status,
    pub results: *mut U,
}

#[cfg(feature = "unittests")]
impl<
    T: Copy,
    const REQUIRE_CUSTOM: i32,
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
    AggregateOfImplInitWithTraversalCtxClosure<
        AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>,
        tuple_4<V, W, X, Y>,
    >
{
    #[inline]
    pub unsafe fn call<
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        const N: usize,
        const M: usize,
        T2_5: Copy,
        const K: usize,
        T2_6: Copy,
    >(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> bool
    where
        T2_3: rt::Destroy + NewWithOther<AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>>,
        StatusOr<Z, T2>: rt::Destroy + Ok + Status,
        T2_2: InitWithTraversalCtx<Z, T2, T2_3, T2_6>,
        *mut tuple_4<Inner0, Inner1, Inner2, Inner3>:
            template_utils::Get<*mut T2_4, N, Inner0, Inner1, Inner2, Inner3, M>,
        T2_5: Emplace<Z, Z>,
        *mut tuple_4<V, W, X, Y>: template_utils::Get<*mut T2_5, N, V, W, X, Y, K>,
        OperatorBase<Z>: Deref<Z>,
    {
        let mut res = rt::room::<StatusOr<Z, T2>>();
        <T2_2 as InitWithTraversalCtx<Z, T2, T2_3, T2_6>>::init_with_traversal_ctx(
            &raw mut res,
            <*mut tuple_4<Inner0, Inner1, Inner2, Inner3> as template_utils::Get<
                *mut T2_4,
                N,
                Inner0,
                Inner1,
                Inner2,
                Inner3,
                M,
            >>::get(&raw mut (*(*this).this_).inner) as *mut T2_2,
            *(*this).prng,
            &mut rt::scoped(<T2_3 as NewWithOther<
                AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>,
            >>::new((*this).ctx))
            .0,
        );
        let _res = rt::guard(&raw mut res);
        if !<StatusOr<Z, T2> as Ok>::ok(&raw const res) {
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).status, {
                    <StatusOr<Z, T2> as Status>::status(t.p(), &raw mut res);
                    t.live()
                });
            }
            return false;
        }
        <T2_5 as Emplace<Z, Z>>::emplace(
            <*mut tuple_4<V, W, X, Y> as template_utils::Get<*mut T2_5, N, V, W, X, Y, K>>::get((*this).results),
            <OperatorBase<Z> as Deref<Z>>::deref(&raw mut res as *mut OperatorBase<Z>),
        );
        true
    }
}

#[cfg(feature = "unittests")]
impl AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplU8InRangeImplU8, tuple_16<optional<u8>>> {
    #[inline]
    pub unsafe fn call<const N: usize>(this: *const Self, i: integral_constant<usize>) -> bool
    where
        *mut tuple_16<InRangeImpl<u8>>: GetU8<InRangeImpl<u8>, N>,
        *mut tuple_16<optional<u8>>: GetU8<optional<u8>, N>,
    {
        let mut res = rt::room!(StatusOr<u8, StatusOrData_2<u8>>);
        DomainBaseU8InRangeImpl::init_with_traversal_ctx_3(
            &raw mut res,
            <*mut tuple_16<InRangeImpl<u8>> as GetU8<InRangeImpl<u8>, N>>::get(&raw mut (*(*this).this_).inner)
                as *mut DomainBaseU8InRangeImpl,
            *(*this).prng,
            &mut rt::scoped(InitTraversalContext::<InRangeImpl<u8>>::new::<AggregateOfImplU8InRangeImplU8>(
                (*this).ctx,
            ))
            .0,
        );
        let _res = rt::guard(&raw mut res);
        if !StatusOr::<u8, StatusOrData_2<u8>>::ok(&raw const res) {
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).status, {
                    StatusOr::<u8, StatusOrData_2<u8>>::status_move(t.p(), &raw mut res);
                    t.live()
                });
            }
            return false;
        }
        optional::<u8>::emplace(
            <*mut tuple_16<optional<u8>> as GetU8<optional<u8>, N>>::get((*this).results),
            OperatorBase::<u8>::deref_move_2(&raw mut res as *mut OperatorBase<u8>),
        );
        true
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    AggregateOfImplInitWithTraversalCtxClosure<
        AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, Inner0, Domain<U>, V, W>,
        X,
    >
{
    #[inline]
    pub unsafe fn call_2<const N: usize, Y: Copy>(this: *const Self, i: integral_constant<usize>) -> bool
    where
        InitTraversalContext<Domain<U>>: rt::Destroy,
        Domain<U>: InitWithTraversalCtxValue<CopyableAny, (), ()>,
        *mut W: Get<*mut Domain<U>, N, Inner0, Domain<U>>,
        *mut X: Get<*mut OptionalCopyableAny, N, Y, OptionalCopyableAny>,
    {
        let mut res = rt::room!(StatusOr<CopyableAny>);
        <Domain<U> as InitWithTraversalCtxValue<CopyableAny, (), ()>>::init_with_traversal_ctx(
            &raw mut res,
            <*mut W as Get<*mut Domain<U>, N, Inner0, Domain<U>>>::get(&raw mut (*(*this).this_).inner),
            *(*this).prng,
            &mut rt::scoped(InitTraversalContext::<Domain<U>>::new::<
                AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, Inner0, Domain<U>, V, W>,
            >((*this).ctx))
            .0,
        );
        let _res = rt::guard(&raw mut res);
        if !<StatusOr<CopyableAny>>::ok(&raw const res) {
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).status, {
                    <StatusOr<CopyableAny>>::status_move(t.p(), &raw mut res);
                    t.live()
                });
            }
            return false;
        }
        OptionalCopyableAny::emplace_move(
            <*mut X as Get<*mut OptionalCopyableAny, N, Y, OptionalCopyableAny>>::get((*this).results),
            OperatorBase::<CopyableAny>::deref_move(&raw mut res as *mut OperatorBase<CopyableAny>),
        );
        true
    }
}

#[cfg(feature = "unittests")]
impl<
    T: Copy,
    Inner0: Copy,
    Inner1: Copy,
    Inner2: Copy,
    Inner3: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
>
    AggregateOfImplInitWithTraversalCtxClosure<
        AggregateOfImpl4<
            T,
            { RequireCustomCorpusType::No as i32 },
            Inner0,
            Inner1,
            Inner2,
            Inner3,
            tuple_4<U, V, W, X>,
        >,
        tuple_4<Y, Z, T2, T2_2>,
    >
{
    #[inline]
    pub unsafe fn call_2<T2_3: Copy, const N: usize, const M: usize, const K: usize, T2_4: Copy, T2_5: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> bool
    where
        InitTraversalContext<T2_3>: rt::Destroy,
        T2_3: InitWithTraversalCtxValue<CopyableAny, T2_4, T2_5>,
        *mut tuple_4<Inner0, Inner1, Inner2, Inner3>:
            template_utils::Get<*mut T2_3, N, Inner0, Inner1, Inner2, Inner3, M>,
        *mut tuple_4<Y, Z, T2, T2_2>: template_utils::Get<*mut OptionalCopyableAny, N, Y, Z, T2, T2_2, K>,
    {
        let mut res = rt::room!(StatusOr<CopyableAny>);
        <T2_3 as InitWithTraversalCtxValue<CopyableAny, T2_4, T2_5>>::init_with_traversal_ctx(
            &raw mut res,
            <*mut tuple_4<Inner0, Inner1, Inner2, Inner3> as template_utils::Get<
                *mut T2_3,
                N,
                Inner0,
                Inner1,
                Inner2,
                Inner3,
                M,
            >>::get(&raw mut (*(*this).this_).inner),
            *(*this).prng,
            &mut rt::scoped(InitTraversalContext::<T2_3>::new::<
                AggregateOfImpl4<
                    T,
                    { RequireCustomCorpusType::No as i32 },
                    Inner0,
                    Inner1,
                    Inner2,
                    Inner3,
                    tuple_4<U, V, W, X>,
                >,
            >((*this).ctx))
            .0,
        );
        let _res = rt::guard(&raw mut res);
        if !<StatusOr<CopyableAny>>::ok(&raw const res) {
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).status, {
                    <StatusOr<CopyableAny>>::status_move(t.p(), &raw mut res);
                    t.live()
                });
            }
            return false;
        }
        OptionalCopyableAny::emplace_move(
            <*mut tuple_4<Y, Z, T2, T2_2> as template_utils::Get<*mut OptionalCopyableAny, N, Y, Z, T2, T2_2, K>>::get(
                (*this).results,
            ),
            OperatorBase::<CopyableAny>::deref_move(&raw mut res as *mut OperatorBase<CopyableAny>),
        );
        true
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy, W: Copy>
    AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>, W>
{
    #[inline]
    pub unsafe fn call<
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: usize,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
    >(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> bool
    where
        T2: rt::Destroy + NewWithOther<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>>,
        StatusOr<X, Y>: rt::Destroy + Ok + Status,
        Z: InitWithTraversalCtx<X, Y, T2, T2_6>,
        *mut V: Get<*mut T2_2, N, Inner0, Inner1>,
        T2_3: Emplace<X, X>,
        *mut W: Get<*mut T2_3, N, T2_4, T2_5>,
        OperatorBase<X>: Deref<X>,
    {
        let mut res = rt::room::<StatusOr<X, Y>>();
        <Z as InitWithTraversalCtx<X, Y, T2, T2_6>>::init_with_traversal_ctx(
            &raw mut res,
            <*mut V as Get<*mut T2_2, N, Inner0, Inner1>>::get(&raw mut (*(*this).this_).inner) as *mut Z,
            *(*this).prng,
            &mut rt::scoped(<T2 as NewWithOther<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>>>::new(
                (*this).ctx,
            ))
            .0,
        );
        let _res = rt::guard(&raw mut res);
        if !<StatusOr<X, Y> as Ok>::ok(&raw const res) {
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).status, {
                    <StatusOr<X, Y> as Status>::status(t.p(), &raw mut res);
                    t.live()
                });
            }
            return false;
        }
        <T2_3 as Emplace<X, X>>::emplace(
            <*mut W as Get<*mut T2_3, N, T2_4, T2_5>>::get((*this).results),
            <OperatorBase<X> as Deref<X>>::deref(&raw mut res as *mut OperatorBase<X>),
        );
        true
    }
}

#[cfg(feature = "unittests")]
impl<
    T: Copy,
    const REQUIRE_CUSTOM: i32,
    Inner0: Copy,
    Inner1: Copy,
    Inner2: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
>
    AggregateOfImplInitWithTraversalCtxClosure<
        AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
        tuple::tuple<optional<U>, X, Y>,
    >
{
    #[inline]
    pub unsafe fn call<Z: Copy, T2: Copy>(this: *const Self, i: integral_constant<usize>) -> bool
    where
        T2: rt::Destroy + NewWithOther<AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>>,
        StatusOr<U>: rt::Destroy,
        Inner0: Init<U>,
    {
        let mut res = rt::room::<StatusOr<U>>();
        DomainBase::<Inner0, Z, U, vector<U, allocator<U>>, vector<Z, allocator<Z>>>::init_with_traversal_ctx::<T2>(
            &raw mut res,
            get_mut_0_2::<Inner0, Inner1, Inner2>(&raw mut (*(*this).this_).inner)
                as *mut DomainBase<Inner0, Z, U, vector<U, allocator<U>>, vector<Z, allocator<Z>>>,
            *(*this).prng,
            &mut rt::scoped(<T2 as NewWithOther<
                AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
            >>::new((*this).ctx))
            .0,
        );
        let _res = rt::guard(&raw mut res);
        if !<StatusOr<U>>::ok(&raw const res) {
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).status, {
                    <StatusOr<U>>::status_move(t.p(), &raw mut res);
                    t.live()
                });
            }
            return false;
        }
        optional::<U>::emplace(
            get_mut_0::<optional<U>, X, Y>((*this).results),
            OperatorBase::<U>::deref_move(&raw mut res as *mut OperatorBase<U>),
        );
        true
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy>
    AggregateOfImplInitWithTraversalCtxClosure<
        AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, U, V>,
        tuple::tuple<optional<U>, optional<U>, W>,
    >
{
    #[inline]
    pub unsafe fn call_2<X: Copy>(this: *const Self, i: integral_constant<usize>) -> bool
    where
        InitTraversalContext<Inner1>: rt::Destroy,
        StatusOr<U>: rt::Destroy,
        Inner1: Init<U>,
    {
        let mut res = rt::room::<StatusOr<U>>();
        DomainBase::<Inner1, X, U, vector<U, allocator<U>>, vector<X, allocator<X>>>::init_with_traversal_ctx::<
            InitTraversalContext<Inner1>,
        >(
            &raw mut res,
            get_mut_1_2::<Inner0, Inner1, Inner2>(&raw mut (*(*this).this_).inner)
                as *mut DomainBase<Inner1, X, U, vector<U, allocator<U>>, vector<X, allocator<X>>>,
            *(*this).prng,
            &mut rt::scoped(InitTraversalContext::<Inner1>::new::<
                AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, U, V>,
            >((*this).ctx))
            .0,
        );
        let _res = rt::guard(&raw mut res);
        if !<StatusOr<U>>::ok(&raw const res) {
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).status, {
                    <StatusOr<U>>::status_move(t.p(), &raw mut res);
                    t.live()
                });
            }
            return false;
        }
        optional::<U>::emplace(
            get_mut_1::<optional<U>, optional<U>, W>((*this).results),
            OperatorBase::<U>::deref_move(&raw mut res as *mut OperatorBase<U>),
        );
        true
    }

    #[inline]
    pub unsafe fn call_3<X: Copy, Y: Copy, const N: usize, Z: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> bool
    where
        InitTraversalContext<Inner2>: rt::Destroy,
        StatusOr<V, X>: rt::Destroy + Ok + Status,
        Y: InitWithTraversalCtx<V, X, InitTraversalContext<Inner2>, Z>,
        W: Emplace<V, V>,
        OperatorBase<V>: Deref<V>,
    {
        let mut res = rt::room::<StatusOr<V, X>>();
        <Y as InitWithTraversalCtx<V, X, InitTraversalContext<Inner2>, Z>>::init_with_traversal_ctx(
            &raw mut res,
            get_mut_2::<Inner0, Inner1, Inner2, 2, N>(&raw mut (*(*this).this_).inner) as *mut Y,
            *(*this).prng,
            &mut rt::scoped(InitTraversalContext::<Inner2>::new::<
                AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, U, V>,
            >((*this).ctx))
            .0,
        );
        let _res = rt::guard(&raw mut res);
        if !<StatusOr<V, X> as Ok>::ok(&raw const res) {
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).status, {
                    <StatusOr<V, X> as Status>::status(t.p(), &raw mut res);
                    t.live()
                });
            }
            return false;
        }
        <W as Emplace<V, V>>::emplace(
            get_mut_2_2::<optional<U>, optional<U>, W>((*this).results),
            <OperatorBase<V> as Deref<V>>::deref(&raw mut res as *mut OperatorBase<V>),
        );
        true
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, U: Copy, V: Copy, W: Copy>
    AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>, W>
{
    #[inline]
    pub unsafe fn call<X: Copy, Y: Copy, Z: Copy, T2: Copy>(this: *const Self, i: integral_constant<usize>) -> bool
    where
        InitTraversalContext<Z>: rt::Destroy,
        StatusOr<X>: rt::Destroy,
        Y: InitWithTraversalCtx<X, StatusOrData<X>, InitTraversalContext<Z>, ()>,
        *mut V: GetOperation<*mut Inner0, Inner0>,
        T2: Emplace<X, X>,
        *mut W: GetOperation<*mut T2, T2>,
    {
        let mut res = rt::room::<StatusOr<X>>();
        <Y as InitWithTraversalCtx<X, StatusOrData<X>, InitTraversalContext<Z>, ()>>::init_with_traversal_ctx(
            &raw mut res,
            <*mut V as GetOperation<*mut Inner0, Inner0>>::get(&raw mut (*(*this).this_).inner) as *mut Y,
            *(*this).prng,
            &mut rt::scoped(InitTraversalContext::<Z>::new::<AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>>(
                (*this).ctx,
            ))
            .0,
        );
        let _res = rt::guard(&raw mut res);
        if !<StatusOr<X>>::ok(&raw const res) {
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).status, {
                    <StatusOr<X>>::status_move(t.p(), &raw mut res);
                    t.live()
                });
            }
            return false;
        }
        <T2 as Emplace<X, X>>::emplace(
            <*mut W as GetOperation<*mut T2, T2>>::get((*this).results),
            OperatorBase::<X>::deref_move(&raw mut res as *mut OperatorBase<X>),
        );
        true
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy>
    AggregateOfImplInitWithTraversalCtxClosure<
        AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
        tuple::tuple<
            optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
            optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>,
            optional_2<W, __optional_move_base<W, __optional_destruct_base<W>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn call<X: Copy>(this: *const Self, i: integral_constant<usize>) -> bool
    where
        InitTraversalContext<Inner0>: rt::Destroy,
        StatusOr<U>: rt::Destroy,
        X: InitWithTraversalCtx<U, StatusOrData<U>, InitTraversalContext<Inner0>, ()>,
        optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>: Emplace<U, U>,
    {
        let mut res = rt::room::<StatusOr<U>>();
        <X as InitWithTraversalCtx<U, StatusOrData<U>, InitTraversalContext<Inner0>, ()>>::init_with_traversal_ctx(
            &raw mut res,
            get_mut_0_2::<Inner0, Inner1, Inner2>(&raw mut (*(*this).this_).inner) as *mut X,
            *(*this).prng,
            &mut rt::scoped(InitTraversalContext::<Inner0>::new::<
                AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
            >((*this).ctx))
            .0,
        );
        let _res = rt::guard(&raw mut res);
        if !<StatusOr<U>>::ok(&raw const res) {
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).status, {
                    <StatusOr<U>>::status_move(t.p(), &raw mut res);
                    t.live()
                });
            }
            return false;
        }
        <optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>> as Emplace<U, U>>::emplace(
            get_mut_0_2::<
                optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
                optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>,
                optional_2<W, __optional_move_base<W, __optional_destruct_base<W>>>,
            >((*this).results),
            OperatorBase::<U>::deref_move(&raw mut res as *mut OperatorBase<U>),
        );
        true
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    AggregateOfImplInitWithTraversalCtxClosure<
        AggregateOfImpl3<
            tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >,
        tuple::tuple<OptionalASTNode, OptionalCopyableAny, OptionalCopyableAny>,
    >
{
    #[inline]
    pub unsafe fn call_2(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut res = rt::room!(StatusOr<CopyableAny>);
        Domain::<Flags<i32, i32, i32>>::init_with_traversal_ctx(
            &raw mut res,
            get_mut_1_2::<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>(
                &raw mut (*(*this).this_).inner,
            ),
            *(*this).prng,
            &mut rt::scoped(InitTraversalContext::<Domain<Flags<i32, i32, i32>>>::new::<
                AggregateOfImpl3<
                    tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                    { RequireCustomCorpusType::No as i32 },
                    InGrammarImpl,
                    Domain<Flags<i32, i32, i32>>,
                    Domain<vector<T, allocator<T>>>,
                    ASTNode,
                >,
            >((*this).ctx))
            .0,
        );
        let _res = rt::guard(&raw mut res);
        if !<StatusOr<CopyableAny>>::ok(&raw const res) {
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).status, {
                    <StatusOr<CopyableAny>>::status_move(t.p(), &raw mut res);
                    t.live()
                });
            }
            return false;
        }
        OptionalCopyableAny::emplace_move(
            get_mut_1_2::<OptionalASTNode, OptionalCopyableAny, OptionalCopyableAny>((*this).results),
            OperatorBase::<CopyableAny>::deref_move(&raw mut res as *mut OperatorBase<CopyableAny>),
        );
        true
    }

    #[inline]
    pub unsafe fn call_3(this: *const Self, i: integral_constant<usize>) -> bool
    where
        InitTraversalContext<Domain<vector<T, allocator<T>>>>: rt::Destroy,
    {
        let mut res = rt::room!(StatusOr<CopyableAny>);
        Domain::<vector<T, allocator<T>>>::init_with_traversal_ctx(
            &raw mut res,
            get_mut_2::<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>, 2, 64>(
                &raw mut (*(*this).this_).inner,
            ),
            *(*this).prng,
            &mut rt::scoped(InitTraversalContext::<Domain<vector<T, allocator<T>>>>::new::<
                AggregateOfImpl3<
                    tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                    { RequireCustomCorpusType::No as i32 },
                    InGrammarImpl,
                    Domain<Flags<i32, i32, i32>>,
                    Domain<vector<T, allocator<T>>>,
                    ASTNode,
                >,
            >((*this).ctx))
            .0,
        );
        let _res = rt::guard(&raw mut res);
        if !<StatusOr<CopyableAny>>::ok(&raw const res) {
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).status, {
                    <StatusOr<CopyableAny>>::status_move(t.p(), &raw mut res);
                    t.live()
                });
            }
            return false;
        }
        OptionalCopyableAny::emplace_move(
            get_mut_2::<OptionalASTNode, OptionalCopyableAny, OptionalCopyableAny, 2, 72>((*this).results),
            OperatorBase::<CopyableAny>::deref_move(&raw mut res as *mut OperatorBase<CopyableAny>),
        );
        true
    }
}

#[cfg(feature = "unittests")]
impl
    AggregateOfImplInitWithTraversalCtxClosure<
        AggregateOfImplWasmOpcodeElementOfImplSimd128,
        TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple,
    >
{
    #[inline]
    pub unsafe fn call_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: usize,
        const M: usize,
        const K: usize,
    >(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> bool
    where
        Z: rt::Destroy + NewWithOther<AggregateOfImplWasmOpcodeElementOfImplSimd128>,
        StatusOr<T, U>: rt::Destroy + Ok + Status,
        DomainBase<V, W, T, X, Y>: InitWithTraversalCtx<T, U, Z, ()>,
        *mut TupleWasmOpcodeElementOfImplSimd128: GetWasmOpcode<V, N, M>,
        *mut TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple: GetWasmOpcode<optional<T>, N, K>,
        OperatorBase<T>: Deref<T>,
    {
        let mut res = rt::room::<StatusOr<T, U>>();
        <DomainBase<V, W, T, X, Y> as InitWithTraversalCtx<T, U, Z, ()>>::init_with_traversal_ctx(
            &raw mut res,
            <*mut TupleWasmOpcodeElementOfImplSimd128 as GetWasmOpcode<V, N, M>>::get(&raw mut (*(*this).this_).inner)
                as *mut DomainBase<V, W, T, X, Y>,
            *(*this).prng,
            &mut rt::scoped(<Z as NewWithOther<AggregateOfImplWasmOpcodeElementOfImplSimd128>>::new((*this).ctx)).0,
        );
        let _res = rt::guard(&raw mut res);
        if !<StatusOr<T, U> as Ok>::ok(&raw const res) {
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).status, {
                    <StatusOr<T, U> as Status>::status(t.p(), &raw mut res);
                    t.live()
                });
            }
            return false;
        }
        optional::<T>::emplace(<*mut TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple as GetWasmOpcode<optional<T>, N, K>>::get((*this).results), <OperatorBase<T> as Deref<T>>::deref(&raw mut res as *mut OperatorBase<T>));
        true
    }

    #[inline]
    pub unsafe fn call<const N: usize, const M: usize, const K: usize>(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> bool {
        rt::object!(
            StatusOr<array<u8, 16>>,
            res = AggregateOfImplU8InRangeImplU8::init_with_traversal_ctx(
                get_mut::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128DomainSimd128Domain,
                    AggregateOfImplU8InRangeImplU8,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    AggregateOfImplU8InRangeImplU8,
                    N,
                    M,
                >(&raw mut (*(*this).this_).inner),
                *(*this).prng,
                &mut rt::scoped(InitTraversalContext::<AggregateOfImplU8InRangeImplU8>::new::<
                    AggregateOfImplWasmOpcodeElementOfImplSimd128,
                >((*this).ctx))
                .0
            )
        );
        if !<StatusOr<array<u8, 16>>>::ok(res) {
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).status, {
                    <StatusOr<array<u8, 16>>>::status_move(t.p(), res);
                    t.live()
                });
            }
            return false;
        }
        optional::<array<u8, 16>>::emplace(
            get_mut::<
                optional<usize>,
                OptionalCopyableAnyTupleCopyableAnyCopyableAny,
                optional<array<u8, 16>>,
                optional<i32>,
                optional<bool>,
                optional<array<u8, 16>>,
                N,
                K,
            >((*this).results),
            OperatorBase::<array<u8, 16>>::deref_move(res as *mut OperatorBase<array<u8, 16>>),
        );
        true
    }
}

#[cfg(feature = "unittests")]
impl
    AggregateOfImplInitWithTraversalCtxClosure<
        AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
        TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusTypeOptional,
    >
{
    #[inline]
    pub unsafe fn call<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: usize,
        const M: usize,
        const K: usize,
    >(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> bool
    where
        Z: rt::Destroy + NewWithOther<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode>,
        StatusOr<T, U>: rt::Destroy + Ok + Status,
        DomainBase<V, W, T, X, Y>: InitWithTraversalCtx<T, U, Z, ()>,
        *mut TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl: GetWasmOpcode_2<V, N, M>,
        *mut TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusTypeOptional:
            GetWasmOpcode_2<optional<T>, N, K>,
        OperatorBase<T>: Deref<T>,
    {
        let mut res = rt::room::<StatusOr<T, U>>();
        <DomainBase<V, W, T, X, Y> as InitWithTraversalCtx<T, U, Z, ()>>::init_with_traversal_ctx(
            &raw mut res,
            <*mut TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl as GetWasmOpcode_2<V, N, M>>::get(
                &raw mut (*(*this).this_).inner,
            ) as *mut DomainBase<V, W, T, X, Y>,
            *(*this).prng,
            &mut rt::scoped(<Z as NewWithOther<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode>>::new((*this).ctx)).0,
        );
        let _res = rt::guard(&raw mut res);
        if !<StatusOr<T, U> as Ok>::ok(&raw const res) {
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).status, {
                    <StatusOr<T, U> as Status>::status(t.p(), &raw mut res);
                    t.live()
                });
            }
            return false;
        }
        optional::<T>::emplace(
            <*mut TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusTypeOptional as GetWasmOpcode_2<
                optional<T>,
                N,
                K,
            >>::get((*this).results),
            <OperatorBase<T> as Deref<T>>::deref(&raw mut res as *mut OperatorBase<T>),
        );
        true
    }
}

#[cfg(feature = "unittests")]
impl AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleU8Optional> {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy, W: Copy, const N: usize, const M: usize, X: Copy, const K: usize>(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> bool
    where
        InitTraversalContext<W>: rt::Destroy,
        StatusOr<T, U>: rt::Destroy + Ok + Status,
        V: InitWithTraversalCtx<T, U, InitTraversalContext<W>, ()>,
        *mut TupleEdgeSpecSequenceContainerOfImpl: GetEdgeSpec<W, N, M>,
        X: Emplace<T, T>,
        *mut TupleU8Optional: GetEdgeSpec<X, N, K>,
        OperatorBase<T>: Deref<T>,
    {
        let mut res = rt::room::<StatusOr<T, U>>();
        <V as InitWithTraversalCtx<T, U, InitTraversalContext<W>, ()>>::init_with_traversal_ctx(
            &raw mut res,
            <*mut TupleEdgeSpecSequenceContainerOfImpl as GetEdgeSpec<W, N, M>>::get(&raw mut (*(*this).this_).inner)
                as *mut V,
            *(*this).prng,
            &mut rt::scoped(InitTraversalContext::<W>::new::<AggregateOfImplU8InRangeImplSourceModuleSpec>(
                (*this).ctx,
            ))
            .0,
        );
        let _res = rt::guard(&raw mut res);
        if !<StatusOr<T, U> as Ok>::ok(&raw const res) {
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).status, {
                    <StatusOr<T, U> as Status>::status(t.p(), &raw mut res);
                    t.live()
                });
            }
            return false;
        }
        <X as Emplace<T, T>>::emplace(
            <*mut TupleU8Optional as GetEdgeSpec<X, N, K>>::get((*this).results),
            <OperatorBase<T> as Deref<T>>::deref(&raw mut res as *mut OperatorBase<T>),
        );
        true
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplMutateClosure<T, U> {
    pub this_: *mut T,
    pub bound: *mut U,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[cfg(feature = "unittests")]
impl<
    T: Copy,
    const REQUIRE_CUSTOM: i32,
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
    AggregateOfImplMutateClosure<
        AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>,
        tuple_4<*mut V, *mut W, *mut X, *mut Y>,
    >
{
    #[inline]
    pub unsafe fn call<Z: Copy, T2: Copy, T2_2: Copy, const N: usize, const M: usize>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        Z: Mutate<T2, T2_2, T2_2, T2_2, T2_2, false>,
        *mut tuple_4<Inner0, Inner1, Inner2, Inner3>: template_utils::Get<*mut Z, N, Inner0, Inner1, Inner2, Inner3, M>,
        *mut tuple_4<*mut V, *mut W, *mut X, *mut Y>: GetTupleMut<*mut T2, N>,
    {
        <Z as Mutate<T2, T2_2, T2_2, T2_2, T2_2, false>>::mutate(
            <*mut tuple_4<Inner0, Inner1, Inner2, Inner3> as template_utils::Get<
                *mut Z,
                N,
                Inner0,
                Inner1,
                Inner2,
                Inner3,
                M,
            >>::get(&raw mut (*(*this).this_).inner),
            <*mut tuple_4<*mut V, *mut W, *mut X, *mut Y> as GetTupleMut<*mut T2, N>>::get((*this).bound),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

#[cfg(feature = "unittests")]
impl AggregateOfImplMutateClosure<AggregateOfImplU8InRangeImplU8, tuple_16<*mut u8>> {
    #[inline]
    pub unsafe fn call<const N: usize, const M: usize, const K: usize>(this: *const Self, i: integral_constant<usize>) {
        InRangeImpl::<u8>::mutate(
            get_mut_u8_in_range_impl::<N, M>(&raw mut (*(*this).this_).inner),
            get_mut_7::<*mut u8, N, K>((*this).bound),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    AggregateOfImplMutateClosure<
        AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, Inner0, Domain<U>, V, W>,
        tuple_2<*mut X, *mut CopyableAny>,
    >
{
    #[inline]
    pub unsafe fn call_3<Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy, const N: usize>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        DomainModel<ReversibleMapImpl<Y, Z, T2, U, T2_2, T2_3>, U>: UntypedMutate,
        *mut W: Get<*mut Domain<U>, N, Inner0, Domain<U>>,
        *mut tuple_2<*mut X, *mut CopyableAny>: GetMut<CopyableAny, N, *mut X, *mut CopyableAny>,
    {
        Domain::<U>::mutate_2::<ReversibleMapImpl<Y, Z, T2, U, T2_2, T2_3>>(
            <*mut W as Get<*mut Domain<U>, N, Inner0, Domain<U>>>::get(&raw mut (*(*this).this_).inner),
            <*mut tuple_2<*mut X, *mut CopyableAny> as GetMut<CopyableAny, N, *mut X, *mut CopyableAny>>::get(
                (*this).bound,
            ),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

#[cfg(feature = "unittests")]
impl AggregateOfImplMutateClosureSimd128 {
    #[inline]
    pub unsafe fn call_3<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *mut TupleSimd128DomainDomain:
            assembler::Get<*mut Domain<Simd128>, N, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>,
        *mut tuple::tuple<*mut CopyableAny, *mut CopyableAny, *mut CopyableAny>: GetTupleMut_3<*mut CopyableAny, N>,
    {
        Domain::<Simd128>::mutate_2::<ReversibleMapImplArbitrarySimdClosure>(
            <*mut TupleSimd128DomainDomain as assembler::Get<
                *mut Domain<Simd128>,
                N,
                Domain<Simd128>,
                Domain<Simd128>,
                Domain<Simd128>,
            >>::get(&raw mut (*(*this).this_).inner),
            <*mut tuple::tuple<*mut CopyableAny, *mut CopyableAny, *mut CopyableAny> as GetTupleMut_3<
                *mut CopyableAny,
                N,
            >>::get((*this).bound),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, Inner3: Copy, U: Copy>
    AggregateOfImplMutateClosure<
        AggregateOfImpl4<
            T,
            { RequireCustomCorpusType::No as i32 },
            Inner0,
            Inner0,
            Domain<Simd128>,
            Inner3,
            tuple_4<U, U, CopyableAny, CopyableAny>,
        >,
        tuple_4<*mut U, *mut U, *mut CopyableAny, *mut CopyableAny>,
    >
{
    #[inline]
    pub unsafe fn call_2<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *mut tuple_4<Inner0, Inner0, Domain<Simd128>, Inner3>:
            template_utils::Get<*mut Domain<Simd128>, N, Inner0, Inner0, Domain<Simd128>, Inner3, 0>,
        *mut tuple_4<*mut U, *mut U, *mut CopyableAny, *mut CopyableAny>: GetTupleMut<*mut CopyableAny, N>,
    {
        Domain::<Simd128>::mutate_2::<ReversibleMapImplArbitrarySimdClosure>(
            <*mut tuple_4<Inner0, Inner0, Domain<Simd128>, Inner3> as template_utils::Get<
                *mut Domain<Simd128>,
                N,
                Inner0,
                Inner0,
                Domain<Simd128>,
                Inner3,
                0,
            >>::get(&raw mut (*(*this).this_).inner),
            <*mut tuple_4<*mut U, *mut U, *mut CopyableAny, *mut CopyableAny> as GetTupleMut<*mut CopyableAny, N>>::get(
                (*this).bound,
            ),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    AggregateOfImplMutateClosure<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>, tuple_2<*mut W, *mut X>>
{
    #[inline]
    pub unsafe fn call_2<
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        const N: bool,
        const M: usize,
        const K: usize,
    >(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        ContainerOfImplBase<Y, Z, T2, W, T2_2, T2_3>: MutateCopyableAny<W, (), (), N, M>,
        *mut V: Get<*mut Inner0, K, Inner0, Inner1>,
        *mut tuple_2<*mut W, *mut X>: GetMut<W, K, *mut W, *mut X>,
    {
        <ContainerOfImplBase<Y, Z, T2, W, T2_2, T2_3> as MutateCopyableAny<W, (), (), N, M>>::mutate(
            <*mut V as Get<*mut Inner0, K, Inner0, Inner1>>::get(&raw mut (*(*this).this_).inner)
                as *mut ContainerOfImplBase<Y, Z, T2, W, T2_2, T2_3>,
            <*mut tuple_2<*mut W, *mut X> as GetMut<W, K, *mut W, *mut X>>::get((*this).bound),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call<Y: Copy, Z: Copy, const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        Y: Mutate<Z, (), (), (), (), false>,
        *mut V: Get<*mut Y, N, Inner0, Inner1>,
        *mut tuple_2<*mut W, *mut X>: GetMut<Z, N, *mut W, *mut X>,
    {
        <Y as Mutate<Z, (), (), (), (), false>>::mutate(
            <*mut V as Get<*mut Y, N, Inner0, Inner1>>::get(&raw mut (*(*this).this_).inner),
            <*mut tuple_2<*mut W, *mut X> as GetMut<Z, N, *mut W, *mut X>>::get((*this).bound),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy>
    AggregateOfImplMutateClosure<
        AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
        tuple::tuple<*mut U, *mut V, *mut W>,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>)
    where
        Inner0: Mutate<U, (), (), (), (), false>,
    {
        <Inner0 as Mutate<U, (), (), (), (), false>>::mutate(
            get_mut_0_2::<Inner0, Inner1, Inner2>(&raw mut (*(*this).this_).inner),
            get_mut_0_4::<*mut U, *mut V, *mut W>((*this).bound),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self, i: integral_constant<usize>)
    where
        Inner1: Mutate<V, (), (), (), (), false>,
    {
        <Inner1 as Mutate<V, (), (), (), (), false>>::mutate(
            get_mut_1_2::<Inner0, Inner1, Inner2>(&raw mut (*(*this).this_).inner),
            get_mut_1_4::<*mut U, *mut V, *mut W>((*this).bound),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_4<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        Inner2: Mutate<W, (), (), (), (), false>,
    {
        <Inner2 as Mutate<W, (), (), (), (), false>>::mutate(
            get_mut_2::<Inner0, Inner1, Inner2, 2, N>(&raw mut (*(*this).this_).inner),
            get_mut_2_3::<*mut U, *mut V, *mut W>((*this).bound),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, U: Copy, V: Copy, W: Copy>
    AggregateOfImplMutateClosure<AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>, tuple_1_2<*mut W>>
{
    #[inline]
    pub unsafe fn call<X: Copy, Y: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        Inner0: Mutate<W, X, Y, (), (), false>,
        *mut V: GetOperation<*mut Inner0, Inner0>,
    {
        <Inner0 as Mutate<W, X, Y, (), (), false>>::mutate(
            <*mut V as GetOperation<*mut Inner0, Inner0>>::get(&raw mut (*(*this).this_).inner),
            get_mut_tuple_ref_3::<W>((*this).bound),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_2<X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy, const N: bool>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        ContainerOfImplBase<SequenceContainerOfImpl<X, Y, W, Z, T2>, X, Y, W, Z, T2>:
            MutateCopyableAny<W, T2_2, T2_3, N, 0>,
        *mut V: GetOperation<*mut Inner0, Inner0>,
    {
        <ContainerOfImplBase<SequenceContainerOfImpl<X, Y, W, Z, T2>, X, Y, W, Z, T2> as MutateCopyableAny<
            W,
            T2_2,
            T2_3,
            N,
            0,
        >>::mutate(
            <*mut V as GetOperation<*mut Inner0, Inner0>>::get(&raw mut (*(*this).this_).inner)
                as *mut ContainerOfImplBase<SequenceContainerOfImpl<X, Y, W, Z, T2>, X, Y, W, Z, T2>,
            get_mut_tuple_ref_3::<W>((*this).bound),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

#[cfg(feature = "unittests")]
impl
    AggregateOfImplMutateClosure<
        AggregateOfImplWasmOpcodeElementOfImplSimd128,
        TupleElementOfImplCorpusTypeRefRefCopyableAny,
    >
{
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy, const N: usize, const M: usize, const K: usize>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        T: Mutate<U, V, V, V, V, false>,
    {
        <T as Mutate<U, V, V, V, V, false>>::mutate(
            get_mut::<
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128DomainSimd128Domain,
                AggregateOfImplU8InRangeImplU8,
                InRangeImpl<i32>,
                ArbitraryImplBool,
                T,
                N,
                M,
            >(&raw mut (*(*this).this_).inner),
            get_mut_5::<
                *mut ElementOfImplCorpusType,
                *mut tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                *mut array<u8, 16>,
                *mut i32,
                *mut bool,
                *mut U,
                N,
                K,
            >((*this).bound),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

#[cfg(feature = "unittests")]
impl
    AggregateOfImplMutateClosure<
        AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
        TupleElementOfImplCorpusTypeRefRefElementOfImplCorpusType,
    >
{
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy, const N: usize, const M: usize>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        T: Mutate<U, V, V, (), (), false>,
        *mut TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl: GetWasmOpcode_2<T, N, M>,
        *mut TupleElementOfImplCorpusTypeRefRefElementOfImplCorpusType: GetElementOfImplCorpusTypeMut<*mut U, N>,
    {
        <T as Mutate<U, V, V, (), (), false>>::mutate(
            <*mut TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl as GetWasmOpcode_2<T, N, M>>::get(
                &raw mut (*(*this).this_).inner,
            ),
            <*mut TupleElementOfImplCorpusTypeRefRefElementOfImplCorpusType as GetElementOfImplCorpusTypeMut<
                *mut U,
                N,
            >>::get((*this).bound),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

#[cfg(feature = "unittests")]
impl AggregateOfImplMutateClosure<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleU8RefRef> {
    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const N: usize, const M: usize>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        list<V, allocator<V>>: Erase<V>,
        SequenceContainerOfImplBase<vector<T, allocator<T>>, U, list<V, allocator<V>>>:
            GrowOne<V> + MutateElement<V, W, X>,
        *mut TupleEdgeSpecSequenceContainerOfImpl:
            GetEdgeSpec<SequenceContainerOfImpl<vector<T, allocator<T>>, U, list<V, allocator<V>>>, N, M>,
        *mut TupleU8RefRef: GetU8Tuple<*mut list<V, allocator<V>>, N>,
    {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, U, list<V, allocator<V>>>,
            vector<T, allocator<T>>,
            U,
            list<V, allocator<V>>,
        >>::mutate::<W, X>(
            <*mut TupleEdgeSpecSequenceContainerOfImpl as GetEdgeSpec<
                SequenceContainerOfImpl<vector<T, allocator<T>>, U, list<V, allocator<V>>>,
                N,
                M,
            >>::get(&raw mut (*(*this).this_).inner)
                as *mut ContainerOfImplBase<
                    SequenceContainerOfImpl<vector<T, allocator<T>>, U, list<V, allocator<V>>>,
                    vector<T, allocator<T>>,
                    U,
                    list<V, allocator<V>>,
                >,
            <*mut TupleU8RefRef as GetU8Tuple<*mut list<V, allocator<V>>, N>>::get((*this).bound),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, const N: usize, const M: usize>(this: *const Self, i: integral_constant<usize>)
    where
        T: Mutate<U, (), (), (), (), false>,
        *mut TupleEdgeSpecSequenceContainerOfImpl: GetEdgeSpec<T, N, M>,
        *mut TupleU8RefRef: GetU8Tuple<*mut U, N>,
    {
        <T as Mutate<U, (), (), (), (), false>>::mutate(
            <*mut TupleEdgeSpecSequenceContainerOfImpl as GetEdgeSpec<T, N, M>>::get(&raw mut (*(*this).this_).inner),
            <*mut TupleU8RefRef as GetU8Tuple<*mut U, N>>::get((*this).bound),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, U: Copy>
    AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn update_memory_dictionary<V: Copy, W: Copy, X: Copy, Y: Copy, const N: usize>(
        this: *mut Self,
        val: *const U,
        mut cmp_tables: *const TablesOfRecentCompares,
    ) where
        *const U: BindAggregate<tuple_4<*const V, *const W, *const X, *const Y>>,
        UpdateMemoryDictionaryClosure<Self, tuple_4<*const V, *const W, *const X, *const Y>>: CallWith3I_2<
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                N,
                0,
            >,
    {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound =
            <*const U as BindAggregate<tuple_4<*const V, *const W, *const X, *const Y>>>::bind_aggregate(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_4::<
            UpdateMemoryDictionaryClosure<
                AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
                tuple_4<*const V, *const W, *const X, *const Y>,
            >,
            N,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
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
        >(UpdateMemoryDictionaryClosure::<
            AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, U>,
            tuple_4<*const V, *const W, *const X, *const Y>,
        > {
            this_: this,
            bound: &raw mut bound,
            cmp_tables: &raw mut cmp_tables,
        });
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, U: Copy, V: Copy>
    AggregateOfImpl4<
        T,
        REQUIRE_CUSTOM,
        Inner0,
        Inner1,
        Inner2,
        Inner3,
        tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, U, V>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn update_memory_dictionary_element_of_impl_corpus_type<W: Copy, const N: usize, const M: usize>(
        this: *mut Self,
        val: *const tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, U, V>,
        mut cmp_tables: *const TablesOfRecentCompares,
    ) where
        W: UpdateMemoryDictionary<V, (), ()>,
        *mut tuple_4<*const ElementOfImplCorpusType, *const ElementOfImplCorpusType, *const U, *const V>:
            GetTupleMut<*const V, N>,
    {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_4::<ElementOfImplCorpusType, ElementOfImplCorpusType, U, V>(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_update_memory_dictionary_closure_4::<
            T,
            REQUIRE_CUSTOM,
            Inner0,
            Inner1,
            Inner2,
            Inner3,
            U,
            V,
            W,
            N,
            M,
        >(UpdateMemoryDictionaryClosure::<
            AggregateOfImpl4<
                T,
                REQUIRE_CUSTOM,
                Inner0,
                Inner1,
                Inner2,
                Inner3,
                tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, U, V>,
            >,
            tuple_4<*const ElementOfImplCorpusType, *const ElementOfImplCorpusType, *const U, *const V>,
        > {
            this_: this,
            bound: &raw mut bound,
            cmp_tables: &raw mut cmp_tables,
        });
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpdateMemoryDictionaryClosure<T, U> {
    pub this_: *mut T,
    pub bound: *mut U,
    pub cmp_tables: *mut *const TablesOfRecentCompares,
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, U: Copy, V: Copy>
    UpdateMemoryDictionaryClosure<
        AggregateOfImpl4<array<T, 4>, { RequireCustomCorpusType::No as i32 }, Inner0, Inner0, Inner0, Inner0, U>,
        tuple_4<*const V, *const V, *const V, *const V>,
    >
{
    #[inline]
    pub unsafe fn call<const N: usize>(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) where
        Inner0: UpdateMemoryDictionary<V, (), ()>,
        *mut tuple_4<Inner0, Inner0, Inner0, Inner0>: template_utils::Get<*mut Inner0, 0, Inner0, Inner0, Inner0, Inner0, 0>
            + template_utils::Get<*mut Inner0, 1, Inner0, Inner0, Inner0, Inner0, 0>
            + template_utils::Get<*mut Inner0, 2, Inner0, Inner0, Inner0, Inner0, 0>
            + template_utils::Get<*mut Inner0, 3, Inner0, Inner0, Inner0, Inner0, N>,
    {
        <Inner0 as UpdateMemoryDictionary<V, (), ()>>::update_memory_dictionary(
            <*mut tuple_4<Inner0, Inner0, Inner0, Inner0> as template_utils::Get<
                *mut Inner0,
                0,
                Inner0,
                Inner0,
                Inner0,
                Inner0,
                0,
            >>::get(&raw mut (*(*this).this_).inner),
            get_mut_0_tuple_3::<*const V, *const V, *const V, *const V>((*this).bound),
            *(*this).cmp_tables,
        );
        <Inner0 as UpdateMemoryDictionary<V, (), ()>>::update_memory_dictionary(
            <*mut tuple_4<Inner0, Inner0, Inner0, Inner0> as template_utils::Get<
                *mut Inner0,
                1,
                Inner0,
                Inner0,
                Inner0,
                Inner0,
                0,
            >>::get(&raw mut (*(*this).this_).inner),
            get_mut_1_tuple_3::<*const V, *const V, *const V, *const V>((*this).bound),
            *(*this).cmp_tables,
        );
        <Inner0 as UpdateMemoryDictionary<V, (), ()>>::update_memory_dictionary(
            <*mut tuple_4<Inner0, Inner0, Inner0, Inner0> as template_utils::Get<
                *mut Inner0,
                2,
                Inner0,
                Inner0,
                Inner0,
                Inner0,
                0,
            >>::get(&raw mut (*(*this).this_).inner),
            get_mut_2_tuple_2::<*const V, *const V, *const V, *const V>((*this).bound),
            *(*this).cmp_tables,
        );
        <Inner0 as UpdateMemoryDictionary<V, (), ()>>::update_memory_dictionary(
            <*mut tuple_4<Inner0, Inner0, Inner0, Inner0> as template_utils::Get<
                *mut Inner0,
                3,
                Inner0,
                Inner0,
                Inner0,
                Inner0,
                N,
            >>::get(&raw mut (*(*this).this_).inner),
            get_mut_3_tuple_2::<*const V, *const V, *const V, *const V>((*this).bound),
            *(*this).cmp_tables,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    UpdateMemoryDictionaryClosure<
        AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, U, V>,
        tuple_2_2<*const W, *const X>,
    >
{
    #[inline]
    pub unsafe fn call_usize<Y: Copy>(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>)
    where
        flat_hash_set<
            DictionaryEntry<W>,
            Hash<DictionaryEntry<W>>,
            equal_to<DictionaryEntry<W>>,
            allocator<DictionaryEntry<W>>,
            raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<W>>>,
        >: rt::Destroy,
        vector<DictionaryEntry<W>, allocator<DictionaryEntry<W>>>: rt::Destroy
            + table_of_recent_compares::New<
                W,
                raw_hash_set_iterator<FlatHashSetPolicy<DictionaryEntry<W>>, DictionaryEntry<W>>,
            > + Insert<DictionaryEntry<W>, __wrap_iter<*const DictionaryEntry<W>>>,
        __split_buffer<DictionaryEntry<W>>: rt::Destroy,
        TableOfRecentlyComparedBuffers: GetMatchingContainerDictionaryEntries<W>,
        raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<W>>>: FindOrPrepareInsertSmallString<W>
            + EqualTo<*const DictionaryEntry<W>, DictionaryEntry<W>, DictionaryEntry<W>, (), ()>
            + raw_hash_set::Construct<DictionaryEntry<W>, *const DictionaryEntry<W>, *const DictionaryEntry<W>>,
        HashElement<Hash<DictionaryEntry<W>>, true, 0>:
            container_memory::Call<*const DictionaryEntry<W>, DictionaryEntry<W>>,
        FlatHashSetPolicy<DictionaryEntry<W>>: raw_hash_set::Value,
        FunctionRef<unsafe fn(usize, usize) -> usize>: function_ref::New<
                *mut HashKey<Hash<DictionaryEntry<W>>, DictionaryEntry<W>, true, 0, *const DictionaryEntry<W>>,
                HashKey<Hash<DictionaryEntry<W>>, DictionaryEntry<W>, true, 0, *const DictionaryEntry<W>>,
            >,
        W: Size + v8_maybe::Destroy<(), (), (), 0, 0, 0> + NewWithZone<*mut W, (), false, (), (), false>,
        *mut V: Get<*mut Inner0, 0, Inner0, Inner1> + Get<*mut Inner1, 1, Inner0, Inner1>,
        Inner1: UpdateMemoryDictionary<X, (), ()>,
    {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                W,
                Y,
                W,
                ContainerDictionary<W>,
                optional_2<
                    DictionaryEntry<W>,
                    __optional_move_base<DictionaryEntry<W>, __optional_destruct_base<DictionaryEntry<W>>>,
                >,
            >,
            W,
            Y,
            W,
            ContainerDictionary<W>,
            optional_2<
                DictionaryEntry<W>,
                __optional_move_base<DictionaryEntry<W>, __optional_destruct_base<DictionaryEntry<W>>>,
            >,
        >::update_memory_dictionary(
            <*mut V as Get<*mut Inner0, 0, Inner0, Inner1>>::get(&raw mut (*(*this).this_).inner)
                as *mut ContainerOfImplBase<
                    SequenceContainerOfImpl<
                        W,
                        Y,
                        W,
                        ContainerDictionary<W>,
                        optional_2<
                            DictionaryEntry<W>,
                            __optional_move_base<DictionaryEntry<W>, __optional_destruct_base<DictionaryEntry<W>>>,
                        >,
                    >,
                    W,
                    Y,
                    W,
                    ContainerDictionary<W>,
                    optional_2<
                        DictionaryEntry<W>,
                        __optional_move_base<DictionaryEntry<W>, __optional_destruct_base<DictionaryEntry<W>>>,
                    >,
                >,
            get_mut_0_3::<W, X>((*this).bound),
            *(*this).cmp_tables,
        );
        <Inner1 as UpdateMemoryDictionary<X, (), ()>>::update_memory_dictionary(
            <*mut V as Get<*mut Inner1, 1, Inner0, Inner1>>::get(&raw mut (*(*this).this_).inner),
            get_mut_1_3::<W, X>((*this).bound),
            *(*this).cmp_tables,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, U: Copy, V: Copy, W: Copy>
    UpdateMemoryDictionaryClosure<AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>, tuple_1<*const W>>
{
    #[inline]
    pub unsafe fn call<X: Copy, Y: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        Inner0: UpdateMemoryDictionary<W, X, Y>,
        *mut V: GetOperation<*mut Inner0, Inner0>,
    {
        <Inner0 as UpdateMemoryDictionary<W, X, Y>>::update_memory_dictionary(
            <*mut V as GetOperation<*mut Inner0, Inner0>>::get(&raw mut (*(*this).this_).inner),
            get_mut_tuple_ref_2::<W>((*this).bound),
            *(*this).cmp_tables,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, Inner0: Copy, W: Copy>
    UpdateMemoryDictionaryClosure<
        AggregateOfImpl3<
            tuple::tuple<T, U, V>,
            { RequireCustomCorpusType::No as i32 },
            Inner0,
            Domain<U>,
            Domain<V>,
            W,
        >,
        tuple::tuple<*const W, *const CopyableAny, *const CopyableAny>,
    >
{
    #[inline]
    pub unsafe fn call<const N: usize>(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) where
        Domain<U>: UpdateMemoryDictionary<CopyableAny, (), ()>,
        Domain<V>: UpdateMemoryDictionary<CopyableAny, (), ()>,
    {
        <Domain<U> as UpdateMemoryDictionary<CopyableAny, (), ()>>::update_memory_dictionary(
            get_mut_1_2::<Inner0, Domain<U>, Domain<V>>(&raw mut (*(*this).this_).inner),
            get_mut_1_4::<*const W, *const CopyableAny, *const CopyableAny>((*this).bound),
            *(*this).cmp_tables,
        );
        <Domain<V> as UpdateMemoryDictionary<CopyableAny, (), ()>>::update_memory_dictionary(
            get_mut_2::<Inner0, Domain<U>, Domain<V>, 2, N>(&raw mut (*(*this).this_).inner),
            get_mut_2_3::<*const W, *const CopyableAny, *const CopyableAny>((*this).bound),
            *(*this).cmp_tables,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    UpdateMemoryDictionaryClosure<
        AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>,
        tuple_2_2<*const W, *const X>,
    >
{
    #[inline]
    pub unsafe fn call<Y: Copy, Z: Copy, const N: usize>(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) where
        Y: UpdateMemoryDictionary<Z, (), ()>,
        *mut V: Get<*mut Y, N, Inner0, Inner1>,
        *mut tuple_2_2<*const W, *const X>: GetTupleMut_2<Z, N>,
    {
        <Y as UpdateMemoryDictionary<Z, (), ()>>::update_memory_dictionary(
            <*mut V as Get<*mut Y, N, Inner0, Inner1>>::get(&raw mut (*(*this).this_).inner),
            <*mut tuple_2_2<*const W, *const X> as GetTupleMut_2<Z, N>>::get((*this).bound),
            *(*this).cmp_tables,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, U: Copy, V: Copy>
    UpdateMemoryDictionaryClosure<
        AggregateOfImpl4<
            T,
            REQUIRE_CUSTOM,
            Inner0,
            Inner1,
            Inner2,
            Inner3,
            tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, U, V>,
        >,
        tuple_4<*const ElementOfImplCorpusType, *const ElementOfImplCorpusType, *const U, *const V>,
    >
{
    #[inline]
    pub unsafe fn call_usize<W: Copy, const N: usize, const M: usize>(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) where
        W: UpdateMemoryDictionary<V, (), ()>,
        *mut tuple_4<*const ElementOfImplCorpusType, *const ElementOfImplCorpusType, *const U, *const V>:
            GetTupleMut<*const V, N>,
    {
        <W as UpdateMemoryDictionary<V, (), ()>>::update_memory_dictionary(get_mut_tuple_ref::<Inner0, Inner1, Inner2, Inner3, W, N, M>(&raw mut (*(*this).this_).inner), <*mut tuple_4<*const ElementOfImplCorpusType, *const ElementOfImplCorpusType, *const U, *const V> as GetTupleMut<*const V, N>>::get((*this).bound), *(*this).cmp_tables);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, Inner1: Copy, W: Copy>
    AggregateOfImpl<
        T,
        { RequireCustomCorpusType::No as i32 },
        SequenceContainerOfImpl<
            U,
            InRangeImpl<V>,
            U,
            ContainerDictionary<U>,
            optional_2<
                DictionaryEntry<U>,
                __optional_move_base<DictionaryEntry<U>, __optional_destruct_base<DictionaryEntry<U>>>,
            >,
        >,
        Inner1,
        T,
        W,
    >
{
    #[inline]
    pub unsafe fn get_value_3(ret: *mut T, this: *const Self, value: *const T)
    where
        T: NewWithZone<*const T, (), false, (), (), false>,
    {
        *ret = <T as NewWithZone<*const T, (), false, (), (), false>>::new(value);
    }

    #[inline]
    pub unsafe fn from_value_tuple(
        ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        this: *const Self,
        value: *const T,
    ) where
        T: NewWithZone<*const T, (), false, (), (), false>,
    {
        *ret = optional_2::<T, __optional_move_base<T, __optional_destruct_base<T>>>::from_v_3(value);
    }

    #[inline]
    pub unsafe fn parse_corpus_ir_object_2<X: Copy>(
        ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        this: *const Self,
        obj: *const IRObject,
    ) where
        X: rt::Destroy,
        IRObjectToCorpusClosure_2<T>: CallWithIs<X, (), (), (), (), (), ()>,
        *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>:
            Apply<IRObjectToCorpusClosure<T>, *mut X, 0>,
    {
        IRObject::to_corpus::<T, 2, X>(ret, obj);
    }

    #[inline]
    pub unsafe fn serialize_corpus_2(ret: *mut IRObject, this: *const Self, v: *const T)
    where
        *mut IRObject: Apply<FromCorpusClosure<T>, *const T, 0>,
    {
        IRObject::from_corpus_2::<T>(ret, v);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, Inner0: Copy, U: Copy, V: Copy>
    AggregateOfImpl1<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U, V>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_value_tuple(this: *const Self, value: *const U) -> T
    where
        AggregateOfImplGetValueClosure<Self, U>: meta::Call<T, (), ()>,
    {
        apply_index_1::<
            AggregateOfImplGetValueClosure<
                AggregateOfImpl1<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U, V>,
                U,
            >,
            T,
            (),
            (),
        >(AggregateOfImplGetValueClosure::<
            AggregateOfImpl1<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U, V>,
            U,
        > {
            this_: this,
            value,
        })
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn from_value_2<W: Copy, X: Copy>(
        this: *const Self,
        value: *const T,
    ) -> optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>
    where
        *const T: BindAggregate<tuple_1<*const W>>,
        AggregateOfImplFromValueClosure0<T, { RequireCustomCorpusType::Yes as i32 }, Inner0>:
            CallElementOfImplCorpusType<X, U>,
        Inner0: FromValueValue<W, X, (), ()>,
        *const V: GetI32Array<Inner0>,
    {
        apply_index_1::<
            AggregateOfImplFromValueClosure<
                T,
                AggregateOfImpl1<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U, V>,
            >,
            optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>,
            W,
            X,
        >(AggregateOfImplFromValueClosure::<
            T,
            AggregateOfImpl1<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U, V>,
        > {
            value,
            this_: this,
        })
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn parse_corpus<W: Copy>(
        this: *const Self,
        obj: *const IRObject,
    ) -> optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>
    where
        ParseWithDomainTupleClosureUsize<Inner0>: CallBool<W, U>,
        Inner0: ParseCorpus<W>,
        *const V: GetI32Array<Inner0>,
    {
        parse_with_domain_tuple_tuple::<V, U, 1, Inner0, W, (), (), ()>(&raw const (*this).inner, obj, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplGetValueClosure<T, U> {
    pub this_: *const T,
    pub value: *const U,
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    AggregateOfImplGetValueClosure<
        AggregateOfImpl3<
            tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >,
        tuple::tuple<ASTNode, CopyableAny, CopyableAny>,
    >
{
    #[inline]
    pub unsafe fn call(
        ret: *mut tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) where
        vector<T, allocator<T>>: rt::Destroy,
    {
        *ret = {
            rt::temp!(t, string);
            rt::temp!(t_2, vector<T, allocator<T>>);
            InGrammarImpl::get_value(
                t.p(),
                get_copy_0_tuple_2::<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>(
                    &raw const (*(*this).this_).inner,
                ),
                get_copy_0_tuple_2::<ASTNode, CopyableAny, CopyableAny>((*this).value),
            );
            tuple::tuple::<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>::with_3_u_flags(
                t.live(),
                &mut Domain::<Flags<i32, i32, i32>>::get_value_copyable_any_2(
                    get_copy_1_tuple_2::<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>(
                        &raw const (*(*this).this_).inner,
                    ),
                    get_copy_1_tuple_2::<ASTNode, CopyableAny, CopyableAny>((*this).value),
                ),
                {
                    Domain::<vector<T, allocator<T>>>::get_value_copyable_any(
                        t_2.p(),
                        get_copy_2_3::<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>, 64>(
                            &raw const (*(*this).this_).inner,
                        ),
                        get_copy_2_3::<ASTNode, CopyableAny, CopyableAny, 56>((*this).value),
                    );
                    t_2.live()
                },
            )
        };
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, Inner0: Copy, U: Copy, V: Copy>
    AggregateOfImplGetValueClosure<AggregateOfImpl1<T, { RequireCustomCorpusType::No as i32 }, Inner0, U, V>, U>
{
    #[inline]
    pub unsafe fn call<W: Copy, X: Copy>(ret: *mut T, this: *const Self, i: integral_constant<usize>)
    where
        W: rt::Destroy,
        Inner0: GetValue<W, X, ()>,
        *const V: GetI32Array<Inner0>,
        *const U: GetOperation<*const X, X>,
        T: NewWithP<*mut W, W, (), ()>,
    {
        *ret = {
            rt::temp!(t, W);
            <Inner0 as GetValue<W, X, ()>>::get_value(
                t.p(),
                <*const V as GetI32Array<Inner0>>::get(&raw const (*(*this).this_).inner),
                <*const U as GetOperation<*const X, X>>::get((*this).value),
            );
            <T as NewWithP<*mut W, W, (), ()>>::new(t.live())
        };
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, Inner0: Copy, U: Copy, V: Copy>
    AggregateOfImpl1<T, { RequireCustomCorpusType::No as i32 }, Inner0, U, V>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn from_value_tuple<W: Copy, X: Copy>(
        ret: *mut optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
        this: *const Self,
        value: *const T,
    ) where
        optional_2<X, __optional_move_base<X, __optional_destruct_base<X>>>: rt::Destroy,
        *const T: BindAggregate<tuple_1<*const W>>,
        AggregateOfImplFromValueClosure0<T, { RequireCustomCorpusType::No as i32 }, Inner0>:
            Call<U, X, optional_2<X, __optional_move_base<X, __optional_destruct_base<X>>>>,
        Inner0: FromValue<X, W, (), (), (), (), ()>,
        *const V: GetI32Array<Inner0>,
    {
        apply_index_from_value_closure_1::<U, T, Inner0, V, W, X>(
            ret,
            AggregateOfImplFromValueClosure::<
                T,
                AggregateOfImpl1<T, { RequireCustomCorpusType::No as i32 }, Inner0, U, V>,
            > {
                value,
                this_: this,
            },
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn parse_corpus_ir_object_2<W: Copy>(
        ret: *mut optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
        this: *const Self,
        obj: *const IRObject,
    ) where
        optional_2<W, __optional_move_base<W, __optional_destruct_base<W>>>: rt::Destroy,
        ParseWithDomainTupleClosureUsize<Inner0>:
            serialization_helpers::Call<U, W, optional_2<W, __optional_move_base<W, __optional_destruct_base<W>>>>,
        Inner0: ParseCorpus_2<W, (), (), ()>,
        *const V: GetI32Array<Inner0>,
    {
        parse_with_domain_tuple_tuple_3::<U, V, W, Inner0>(ret, &raw const (*this).inner, obj, 0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplFromValueClosure<T, U> {
    pub value: *const T,
    pub this_: *const U,
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, U: Copy, V: Copy>
    AggregateOfImplFromValueClosure<
        T,
        AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner0, TupleListList<list<U, allocator<U>>>, V>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call<W: Copy, X: Copy>(
        ret: *mut optional_2<
            TupleListList<list<U, allocator<U>>>,
            __optional_move_base<
                TupleListList<list<U, allocator<U>>>,
                __optional_destruct_base<TupleListList<list<U, allocator<U>>>>,
            >,
        >,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) where
        optional_2<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >: rt::Destroy,
        *const T: BindAggregate<tuple_2_2<*const W, *const W>>,
        ContainerOfImplBase<Inner0, W, X, list<U, allocator<U>>>: FromValueWithValue<U, W>,
        *const V: GetI32<Inner0, 0, Inner0, Inner0> + GetI32<Inner0, 1, Inner0, Inner0>,
    {
        let mut bound = <*const T as BindAggregate<tuple_2_2<*const W, *const W>>>::bind_aggregate(
            (*this).value,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        {
            rt::temp!(
                t,
                optional_2<
                    list<U, allocator<U>>,
                    __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                >
            );
            rt::temp!(
                t_2,
                optional_2<
                    list<U, allocator<U>>,
                    __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                >
            );
            AggregateOfImplFromValueClosure1::<T, REQUIRE_CUSTOM, Inner0, Inner0>::call_list::<U>(
                ret,
                &AggregateOfImplFromValueClosure1::<T, REQUIRE_CUSTOM, Inner0, Inner0> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    <ContainerOfImplBase<Inner0, W, X, list<U, allocator<U>>> as FromValueWithValue<U, W>>::from_value(
                        t.p(),
                        <*const V as GetI32<Inner0, 0, Inner0, Inner0>>::get(&raw const (*(*this).this_).inner)
                            as *const ContainerOfImplBase<Inner0, W, X, list<U, allocator<U>>>,
                        get_mut_0_3::<W, W>(&raw mut bound),
                    );
                    t.live()
                },
                {
                    <ContainerOfImplBase<Inner0, W, X, list<U, allocator<U>>> as FromValueWithValue<U, W>>::from_value(
                        t_2.p(),
                        <*const V as GetI32<Inner0, 1, Inner0, Inner0>>::get(&raw const (*(*this).this_).inner)
                            as *const ContainerOfImplBase<Inner0, W, X, list<U, allocator<U>>>,
                        get_mut_1_3::<W, W>(&raw mut bound),
                    );
                    t_2.live()
                },
            );
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    AggregateOfImplFromValueClosure<
        tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        AggregateOfImpl3<
            tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >,
    >
{
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalASTNodeTuple,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        let mut bound = bind_aggregate_value_3::<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>(
            (*this).value,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        {
            rt::temp!(t, OptionalASTNode);
            rt::temp!(t_2, OptionalCopyableAny);
            rt::temp!(t_3, OptionalCopyableAny);
            AggregateOfImplFromValueClosure0_2::<
                tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                { RequireCustomCorpusType::No as i32 },
                InGrammarImpl,
                Domain<Flags<i32, i32, i32>>,
                Domain<vector<T, allocator<T>>>,
            >::call::<ASTNode, CopyableAny, CopyableAny>(
                ret,
                &AggregateOfImplFromValueClosure0_2::<
                    tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                    { RequireCustomCorpusType::No as i32 },
                    InGrammarImpl,
                    Domain<Flags<i32, i32, i32>>,
                    Domain<vector<T, allocator<T>>>,
                > {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    InGrammarImpl::from_value(
                        t.p(),
                        get_copy_0_tuple_2::<
                            InGrammarImpl,
                            Domain<Flags<i32, i32, i32>>,
                            Domain<vector<T, allocator<T>>>,
                        >(&raw const (*(*this).this_).inner),
                        get_mut_0_4::<*const string, *const Flags<i32, i32, i32>, *const vector<T, allocator<T>>>(
                            &raw mut bound,
                        ),
                    );
                    t.live()
                },
                {
                    Domain::<Flags<i32, i32, i32>>::from_value_2::<
                        unsafe fn(*mut TypedDomainConcept<Flags<i32, i32, i32>>, BitGenRef) -> Flags<i32, i32, i32>,
                        unsafe fn(
                            *const TypedDomainConcept<Flags<i32, i32, i32>>,
                            *const CopyableAny,
                        ) -> Flags<i32, i32, i32>,
                    >(
                        t_2.p(),
                        get_copy_1_tuple_2::<
                            InGrammarImpl,
                            Domain<Flags<i32, i32, i32>>,
                            Domain<vector<T, allocator<T>>>,
                        >(&raw const (*(*this).this_).inner),
                        get_mut_1_4::<*const string, *const Flags<i32, i32, i32>, *const vector<T, allocator<T>>>(
                            &raw mut bound,
                        ),
                    );
                    t_2.live()
                },
                {
                    Domain::<vector<T, allocator<T>>>::from_value_2::<
                        unsafe fn(
                            *mut vector<T, allocator<T>>,
                            *mut TypedDomainConcept<vector<T, allocator<T>>>,
                            BitGenRef,
                        ),
                        unsafe fn(
                            *mut vector<T, allocator<T>>,
                            *const TypedDomainConcept<vector<T, allocator<T>>>,
                            *const CopyableAny,
                        ),
                    >(
                        t_3.p(),
                        get_copy_2_3::<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>, 64>(
                            &raw const (*(*this).this_).inner,
                        ),
                        get_mut_2_3::<*const string, *const Flags<i32, i32, i32>, *const vector<T, allocator<T>>>(
                            &raw mut bound,
                        ),
                    );
                    t_3.live()
                },
            );
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, Inner0: Copy, U: Copy, V: Copy>
    AggregateOfImplFromValueClosure<T, AggregateOfImpl1<T, { RequireCustomCorpusType::No as i32 }, Inner0, U, V>>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_2<W: Copy, X: Copy>(
        ret: *mut optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        optional_2<X, __optional_move_base<X, __optional_destruct_base<X>>>: rt::Destroy,
        *const T: BindAggregate<tuple_1<*const W>>,
        AggregateOfImplFromValueClosure0<T, { RequireCustomCorpusType::No as i32 }, Inner0>:
            Call<U, X, optional_2<X, __optional_move_base<X, __optional_destruct_base<X>>>>,
        Inner0: FromValue<X, W, (), (), (), (), ()>,
        *const V: GetI32Array<Inner0>,
    {
        let mut bound = <*const T as BindAggregate<tuple_1<*const W>>>::bind_aggregate(
            (*this).value,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        {
            rt::temp!(t, optional_2<X, __optional_move_base<X, __optional_destruct_base<X>>>);
            <AggregateOfImplFromValueClosure0<T, { RequireCustomCorpusType::No as i32 }, Inner0> as Call<
                U,
                X,
                optional_2<X, __optional_move_base<X, __optional_destruct_base<X>>>,
            >>::call(
                ret,
                &AggregateOfImplFromValueClosure0::<T, { RequireCustomCorpusType::No as i32 }, Inner0> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    <Inner0 as FromValue<X, W, (), (), (), (), ()>>::from_value(
                        t.p(),
                        <*const V as GetI32Array<Inner0>>::get(&raw const (*(*this).this_).inner),
                        get_mut_tuple_ref_2::<W>(&raw mut bound),
                    );
                    t.live()
                },
            );
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, U: Copy, V: Copy, W: Copy>
    AggregateOfImplFromValueClosure<
        T,
        AggregateOfImpl1<
            T,
            REQUIRE_CUSTOM,
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            TupleList<list<W, allocator<W>>>,
        >,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        ret: *mut optional_2<
            TupleList<list<W, allocator<W>>>,
            __optional_move_base<
                TupleList<list<W, allocator<W>>>,
                __optional_destruct_base<TupleList<list<W, allocator<W>>>>,
            >,
        >,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        TupleList<list<W, allocator<W>>>: rt::Destroy,
        optional_2<
            list<W, allocator<W>>,
            __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
        >: rt::Destroy,
        *const T: BindAggregate<tuple_1<*const vector<U, allocator<U>>>>,
        ContainerOfImplBase<
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            vector<U, allocator<U>>,
            V,
            list<W, allocator<W>>,
        >: FromValueWithValue<W, vector<U, allocator<U>>>,
    {
        let mut bound = <*const T as BindAggregate<tuple_1<*const vector<U, allocator<U>>>>>::bind_aggregate(
            (*this).value,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        {
            rt::temp!(
                t,
                optional_2<
                    list<W, allocator<W>>,
                    __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
                >
            );
            AggregateOfImplFromValueClosure0::<
                T,
                REQUIRE_CUSTOM,
                SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            >::call(
                ret,
                &AggregateOfImplFromValueClosure0::<
                    T,
                    REQUIRE_CUSTOM,
                    SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
                > {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    <ContainerOfImplBase<
                        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
                        vector<U, allocator<U>>,
                        V,
                        list<W, allocator<W>>,
                    > as FromValueWithValue<W, vector<U, allocator<U>>>>::from_value(
                        t.p(),
                        get_copy_vector::<U, V, W>(&raw const (*(*this).this_).inner)
                            as *const ContainerOfImplBase<
                                SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
                                vector<U, allocator<U>>,
                                V,
                                list<W, allocator<W>>,
                            >,
                        get_mut_tuple_ref_2::<vector<U, allocator<U>>>(&raw mut bound),
                    );
                    t.live()
                },
            );
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, Inner0: Copy, U: Copy, V: Copy>
    AggregateOfImplFromValueClosure<T, AggregateOfImpl1<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U, V>>
{
    #[inline]
    pub unsafe fn call_3<W: Copy, X: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>
    where
        *const T: BindAggregate<tuple_1<*const W>>,
        AggregateOfImplFromValueClosure0<T, { RequireCustomCorpusType::Yes as i32 }, Inner0>:
            CallElementOfImplCorpusType<X, U>,
        Inner0: FromValueValue<W, X, (), ()>,
        *const V: GetI32Array<Inner0>,
    {
        let mut bound = <*const T as BindAggregate<tuple_1<*const W>>>::bind_aggregate(
            (*this).value,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        <AggregateOfImplFromValueClosure0<T, { RequireCustomCorpusType::Yes as i32 }, Inner0> as CallElementOfImplCorpusType<X, U>>::call(&AggregateOfImplFromValueClosure0::<T, { RequireCustomCorpusType::Yes as i32 }, Inner0> { _empty: 0, _of: std::marker::PhantomData }, <Inner0 as FromValueValue<W, X, (), ()>>::from_value(<*const V as GetI32Array<Inner0>>::get(&raw const (*(*this).this_).inner), get_mut_tuple_ref_2::<W>(&raw mut bound)))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplFromValueClosure0<T, const REQUIRE_CUSTOM: i32, Inner0> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, Inner0)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplFromValueClosure0_2<T, const REQUIRE_CUSTOM: i32, Inner0, Inner1, Inner2> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, Inner0, Inner1, Inner2)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplFromValueClosure1<T, const REQUIRE_CUSTOM: i32, Inner0, Inner1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, Inner0, Inner1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplFromValueClosure_2<T, const REQUIRE_CUSTOM: i32, Inner0, Inner1, Inner2, Inner3> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, Inner0, Inner1, Inner2, Inner3)>,
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, U: Copy>
    AggregateOfImplFromValueClosure1<T, { RequireCustomCorpusType::No as i32 }, Inner0, Domain<U>>
{
    #[inline]
    pub unsafe fn call<V: Copy, W: Copy>(
        ret: *mut optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>,
        this: *const Self,
        optional_values: *mut optional_2<W, __optional_move_base<W, __optional_destruct_base<W>>>,
        optional_values_2: *mut OptionalCopyableAny,
    ) where
        V: rt::Destroy + NewWithZone<*mut V, (), false, (), (), false> + NewWith2UCopyableAny<W>,
    {
        if __optional_storage_base::<W, __optional_destruct_base<W>>::has_value(
            optional_values as *const __optional_storage_base<W, __optional_destruct_base<W>>,
        ) && __optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::has_value(
            optional_values_2 as *const __optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>>,
        ) {
            *ret = {
                optional_2::<V, __optional_move_base<V, __optional_destruct_base<V>>>::from_v(
                    &mut rt::scoped(<V as NewWith2UCopyableAny<W>>::new(
                        optional_2::<W, __optional_move_base<W, __optional_destruct_base<W>>>::deref_move(
                            optional_values,
                        ),
                        OptionalCopyableAny::deref_move(optional_values_2),
                    ))
                    .0,
                )
            };
        } else {
            *ret = optional_2::<V, __optional_move_base<V, __optional_destruct_base<V>>>::from_nullopt_t(NULLOPT);
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy>
    AggregateOfImplFromValueClosure1<T, REQUIRE_CUSTOM, Inner0, Inner0>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_list<U: Copy>(
        ret: *mut optional_2<
            TupleListList<list<U, allocator<U>>>,
            __optional_move_base<
                TupleListList<list<U, allocator<U>>>,
                __optional_destruct_base<TupleListList<list<U, allocator<U>>>>,
            >,
        >,
        this: *const Self,
        optional_values: *mut optional_2<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >,
        optional_values_2: *mut optional_2<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >,
    ) {
        if __optional_storage_base::<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>::has_value(optional_values as *const __optional_storage_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>) && __optional_storage_base::<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>::has_value(optional_values_2 as *const __optional_storage_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>) {
            {
                rt::temp!(t, TupleListList<list<U, allocator<U>>>);
                TupleListList::<list<U, allocator<U>>>::construct(t.p(), optional_2::<list<U, allocator<U>>, __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>>::deref_move(optional_values), optional_2::<list<U, allocator<U>>, __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>>::deref_move(optional_values_2));
                optional_2::<TupleListList<list<U, allocator<U>>>, __optional_move_base<TupleListList<list<U, allocator<U>>>, __optional_destruct_base<TupleListList<list<U, allocator<U>>>>>>::construct_from_v(ret, t.live());
            }
        } else {
            *ret = optional_2::<TupleListList<list<U, allocator<U>>>, __optional_move_base<TupleListList<list<U, allocator<U>>>, __optional_destruct_base<TupleListList<list<U, allocator<U>>>>>>::from_nullopt_t(NULLOPT);
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy>
    AggregateOfImplFromValueClosure0_2<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call<U: Copy, V: Copy, W: Copy>(
        ret: *mut optional_2<
            tuple::tuple<U, V, W>,
            __optional_move_base<tuple::tuple<U, V, W>, __optional_destruct_base<tuple::tuple<U, V, W>>>,
        >,
        this: *const Self,
        optional_values: *mut optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
        optional_values_2: *mut optional_2<V, __optional_move_base<V, __optional_destruct_base<V>>>,
        optional_values_3: *mut optional_2<W, __optional_move_base<W, __optional_destruct_base<W>>>,
    ) where
        tuple::tuple<U, V, W>: rt::Destroy
            + ConstructBool<*mut U, *mut V, W, U>
            + memory_pool::ConstructMove<*mut tuple::tuple<U, V, W>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        if __optional_storage_base::<U, __optional_destruct_base<U>>::has_value(
            optional_values as *const __optional_storage_base<U, __optional_destruct_base<U>>,
        ) && (__optional_storage_base::<V, __optional_destruct_base<V>>::has_value(
            optional_values_2 as *const __optional_storage_base<V, __optional_destruct_base<V>>,
        ) && __optional_storage_base::<W, __optional_destruct_base<W>>::has_value(
            optional_values_3 as *const __optional_storage_base<W, __optional_destruct_base<W>>,
        )) {
            {
                rt::temp!(t, tuple::tuple<U, V, W>);
                <tuple::tuple<U, V, W> as ConstructBool<*mut U, *mut V, W, U>>::construct(
                    t.p(),
                    optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::deref_move(optional_values),
                    optional_2::<V, __optional_move_base<V, __optional_destruct_base<V>>>::deref_move(
                        optional_values_2,
                    ),
                    optional_2::<W, __optional_move_base<W, __optional_destruct_base<W>>>::deref_move(
                        optional_values_3,
                    ),
                );
                optional_2::<
                    tuple::tuple<U, V, W>,
                    __optional_move_base<tuple::tuple<U, V, W>, __optional_destruct_base<tuple::tuple<U, V, W>>>,
                >::construct_from_v(ret, t.live());
            }
        } else {
            *ret = optional_2::<
                tuple::tuple<U, V, W>,
                __optional_move_base<tuple::tuple<U, V, W>, __optional_destruct_base<tuple::tuple<U, V, W>>>,
            >::from_nullopt_t(NULLOPT);
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, U: Copy, V: Copy, W: Copy>
    AggregateOfImplFromValueClosure0<
        T,
        REQUIRE_CUSTOM,
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        ret: *mut optional_2<
            TupleList<list<W, allocator<W>>>,
            __optional_move_base<
                TupleList<list<W, allocator<W>>>,
                __optional_destruct_base<TupleList<list<W, allocator<W>>>>,
            >,
        >,
        this: *const Self,
        optional_values: *mut optional_2<
            list<W, allocator<W>>,
            __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
        >,
    ) where
        TupleList<list<W, allocator<W>>>: rt::Destroy,
    {
        if __optional_storage_base::<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>::has_value(
            optional_values
                as *const __optional_storage_base<
                    list<W, allocator<W>>,
                    __optional_destruct_base<list<W, allocator<W>>>,
                >,
        ) {
            {
                rt::temp!(t, TupleList<list<W, allocator<W>>>);
                TupleList::<list<W, allocator<W>>>::construct(
                    t.p(),
                    optional_2::<
                        list<W, allocator<W>>,
                        __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
                    >::deref_move(optional_values),
                );
                optional_2::<
                    TupleList<list<W, allocator<W>>>,
                    __optional_move_base<
                        TupleList<list<W, allocator<W>>>,
                        __optional_destruct_base<TupleList<list<W, allocator<W>>>>,
                    >,
                >::construct_from_v(ret, t.live());
            }
        } else {
            *ret = optional_2::<
                TupleList<list<W, allocator<W>>>,
                __optional_move_base<
                    TupleList<list<W, allocator<W>>>,
                    __optional_destruct_base<TupleList<list<W, allocator<W>>>>,
                >,
            >::from_nullopt_t(NULLOPT);
        }
    }
}

impl<T: Copy, Inner0: Copy, Inner1: Copy>
    AggregateOfImplFromValueClosure1<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1>
{
    #[inline]
    pub unsafe fn call_optional<U: Copy, V: Copy, W: Copy>(
        this: *const Self,
        mut optional_values: optional<U>,
        mut optional_values_2: optional<V>,
    ) -> optional_2<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>>
    where
        W: NewWith2U<U, V>,
    {
        if optional_values.base.base.base.base.base.has_value()
            && optional_values_2.base.base.base.base.base.has_value()
        {
            optional_2::<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>>::from_v(<W as NewWith2U<U, V>>::new(
                *optional::<U>::deref_move(&raw mut optional_values),
                *optional::<V>::deref_move(&raw mut optional_values_2),
            ))
        } else {
            optional_2::<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>>::from_nullopt_t(NULLOPT)
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner2: Copy, Inner3: Copy>
    AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, ArbitraryImpl<i32>, ArbitraryImpl<i32>, Inner2, Inner3>
{
    #[inline]
    pub unsafe fn serialize_corpus_2(ret: *mut IRObject, this: *const Self, v: *const T)
    where
        *mut IRObject: Apply<FromCorpusClosure<T>, *const T, 0>,
    {
        IRObject::from_corpus_2::<T>(ret, v);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, Inner0: Copy, U: Copy> AggregateOfImpl1<T, { RequireCustomCorpusType::No as i32 }, Inner0, T, U> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn serialize_corpus_tuple(ret: *mut IRObject, this: *const Self, v: *const T)
    where
        *mut IRObject: Apply<FromCorpusClosure<T>, *const T, 0>,
    {
        IRObject::from_corpus_2::<T>(ret, v);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy>
    AggregateOfImpl1<
        T,
        { RequireCustomCorpusType::Yes as i32 },
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
        TupleList<list<W, allocator<W>>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn serialize_corpus_list(
        ret: *mut IRObject,
        this: *const Self,
        v: *const TupleList<list<W, allocator<W>>>,
    ) where
        V: SerializeCorpus<W>,
    {
        serialize_with_domain_tuple_tuple_2::<
            TupleVector<SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>>,
            TupleList<list<W, allocator<W>>>,
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            vector<U, allocator<U>>,
            V,
            list<W, allocator<W>>,
            bool,
            optional<bool>,
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
        >(ret, &raw const (*this).inner, v);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, U: Copy, V: Copy>
    AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner0, U, V>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn validate_corpus_value<W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        ret: *mut status::Status,
        this: *const Self,
        corpus_value: *const U,
    ) where
        ContainerOfImplBase<Inner0, W, X, Y, Z, T2>: ValidateCorpusValueString<Y, T2_2>,
        *const V: GetI32<Inner0, 0, Inner0, Inner0> + GetI32<Inner0, 1, Inner0, Inner0>,
        *const U: Get<*const Y, 0, Y, Y> + Get<*const Y, 1, Y, Y>,
    {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index::<
            AggregateOfImplValidateCorpusValueClosure<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner0, U, V>, U>,
            W,
            X,
            0,
            Y,
            Z,
            T2,
            T2_2,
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
        >(AggregateOfImplValidateCorpusValueClosure::<
            AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner0, U, V>,
            U,
        > {
            result: ret,
            this_: this,
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplValidateCorpusValueClosure<T, U> {
    pub result: *mut status::Status,
    pub this_: *const T,
    pub corpus_value: *const U,
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    AggregateOfImplValidateCorpusValueClosure<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>, U>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_usize<W: Copy, X: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) where
        Inner0: ValidateCorpusValue<W, (), (), (), (), ()>,
        *const V: GetI32<Inner0, 0, Inner0, Inner1> + GetI32<Inner1, 1, Inner0, Inner1>,
        *const U: GetTuple<W, X> + GetTuple_2<X, W>,
        Inner1: ValidateCorpusValue<X, (), (), (), (), ()>,
    {
        'at_once: {
            if !status::Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(status::Status);
            <Inner0 as ValidateCorpusValue<W, (), (), (), (), ()>>::validate_corpus_value(
                &raw mut s,
                <*const V as GetI32<Inner0, 0, Inner0, Inner1>>::get(&raw const (*(*this).this_).inner),
                <*const U as GetTuple<W, X>>::get((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !status::Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(status::Status);
            <Inner1 as ValidateCorpusValue<X, (), (), (), (), ()>>::validate_corpus_value(
                &raw mut s,
                <*const V as GetI32<Inner1, 1, Inner0, Inner1>>::get(&raw const (*(*this).this_).inner),
                <*const U as GetTuple_2<X, W>>::get((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_usize_3<W: Copy>(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>)
    where
        Inner0: ValidateCorpusValueElementOfImplCorpusType,
        *const V: GetI32<Inner0, 0, Inner0, Inner1> + GetI32<Inner1, 1, Inner0, Inner1>,
        *const U: GetElementOfImplCorpusType<W> + GetElementOfImplCorpusType_2<W>,
        Inner1: ValidateCorpusValue<W, (), (), (), (), ()>,
    {
        'at_once: {
            if !status::Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(status::Status);
            <Inner0 as ValidateCorpusValueElementOfImplCorpusType>::validate_corpus_value(
                &raw mut s,
                <*const V as GetI32<Inner0, 0, Inner0, Inner1>>::get(&raw const (*(*this).this_).inner),
                *<*const U as GetElementOfImplCorpusType<W>>::get((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !status::Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(status::Status);
            <Inner1 as ValidateCorpusValue<W, (), (), (), (), ()>>::validate_corpus_value(
                &raw mut s,
                <*const V as GetI32<Inner1, 1, Inner0, Inner1>>::get(&raw const (*(*this).this_).inner),
                <*const U as GetElementOfImplCorpusType_2<W>>::get((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, U: Copy, Inner2: Copy, Inner3: Copy, V: Copy, W: Copy, X: Copy>
    AggregateOfImplValidateCorpusValueClosure<
        AggregateOfImpl4<
            T,
            { RequireCustomCorpusType::No as i32 },
            Inner0,
            Domain<U>,
            Inner2,
            Inner3,
            tuple_4<V, CopyableAny, W, X>,
        >,
        tuple_4<V, CopyableAny, W, X>,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) where
        Inner0: ValidateCorpusValue<V, (), (), (), (), ()>,
        *const tuple_4<Inner0, Domain<U>, Inner2, Inner3>: template_utils::Get<*const Inner0, 0, Inner0, Domain<U>, Inner2, Inner3, 0>
            + template_utils::Get<*const Domain<U>, 1, Inner0, Domain<U>, Inner2, Inner3, 0>
            + template_utils::Get<*const Inner2, 2, Inner0, Domain<U>, Inner2, Inner3, 0>
            + template_utils::Get<*const Inner3, 3, Inner0, Domain<U>, Inner2, Inner3, 0>,
        *const tuple_4<V, CopyableAny, W, X>: template_utils::Get<*const V, 0, V, CopyableAny, W, X, 0>
            + template_utils::Get<*const CopyableAny, 1, V, CopyableAny, W, X, 0>
            + template_utils::Get<*const W, 2, V, CopyableAny, W, X, 0>
            + template_utils::Get<*const X, 3, V, CopyableAny, W, X, 0>,
        Domain<U>: ValidateCorpusValue<CopyableAny, (), (), (), (), ()>,
        Inner2: ValidateCorpusValue<W, (), (), (), (), ()>,
        Inner3: ValidateCorpusValue<X, (), (), (), (), ()>,
    {
        'at_once: {
            if !status::Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(status::Status);
            <Inner0 as ValidateCorpusValue<V, (), (), (), (), ()>>::validate_corpus_value(&raw mut s, <*const tuple_4<Inner0, Domain<U>, Inner2, Inner3> as template_utils::Get<*const Inner0, 0, Inner0, Domain<U>, Inner2, Inner3, 0>>::get(&raw const (*(*this).this_).inner), <*const tuple_4<V, CopyableAny, W, X> as template_utils::Get<*const V, 0, V, CopyableAny, W, X, 0>>::get((*this).corpus_value));
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !status::Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(status::Status);
            <Domain<U> as ValidateCorpusValue<CopyableAny, (), (), (), (), ()>>::validate_corpus_value(
                &raw mut s,
                <*const tuple_4<Inner0, Domain<U>, Inner2, Inner3> as template_utils::Get<
                    *const Domain<U>,
                    1,
                    Inner0,
                    Domain<U>,
                    Inner2,
                    Inner3,
                    0,
                >>::get(&raw const (*(*this).this_).inner),
                <*const tuple_4<V, CopyableAny, W, X> as template_utils::Get<
                    *const CopyableAny,
                    1,
                    V,
                    CopyableAny,
                    W,
                    X,
                    0,
                >>::get((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !status::Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(status::Status);
            <Inner2 as ValidateCorpusValue<W, (), (), (), (), ()>>::validate_corpus_value(&raw mut s, <*const tuple_4<Inner0, Domain<U>, Inner2, Inner3> as template_utils::Get<*const Inner2, 2, Inner0, Domain<U>, Inner2, Inner3, 0>>::get(&raw const (*(*this).this_).inner), <*const tuple_4<V, CopyableAny, W, X> as template_utils::Get<*const W, 2, V, CopyableAny, W, X, 0>>::get((*this).corpus_value));
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !status::Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(status::Status);
            <Inner3 as ValidateCorpusValue<X, (), (), (), (), ()>>::validate_corpus_value(&raw mut s, <*const tuple_4<Inner0, Domain<U>, Inner2, Inner3> as template_utils::Get<*const Inner3, 3, Inner0, Domain<U>, Inner2, Inner3, 0>>::get(&raw const (*(*this).this_).inner), <*const tuple_4<V, CopyableAny, W, X> as template_utils::Get<*const X, 3, V, CopyableAny, W, X, 0>>::get((*this).corpus_value));
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    AggregateOfImplValidateCorpusValueClosure<
        AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, U, V>,
        U,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_usize_2<W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) where
        W: Size + Begin<*const W, __wrap_iter<*const Y>> + End<*const W, __wrap_iter<*const Y>>,
        X: ValidateCorpusValue<Y, (), (), (), (), ()>,
        *const V: GetI32<Inner0, 0, Inner0, Inner1> + GetI32<Inner1, 1, Inner0, Inner1>,
        *const U: Get<*const W, 0, W, Z> + Get<*const Z, 1, W, Z>,
        Inner1: ValidateCorpusValue<Z, (), (), (), (), ()>,
    {
        'at_once: {
            if !status::Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(status::Status);
            ContainerOfImplBase::<
                SequenceContainerOfImpl<
                    W,
                    X,
                    W,
                    ContainerDictionary<W>,
                    optional_2<
                        DictionaryEntry<W>,
                        __optional_move_base<DictionaryEntry<W>, __optional_destruct_base<DictionaryEntry<W>>>,
                    >,
                >,
                W,
                X,
                W,
                ContainerDictionary<W>,
                optional_2<
                    DictionaryEntry<W>,
                    __optional_move_base<DictionaryEntry<W>, __optional_destruct_base<DictionaryEntry<W>>>,
                >,
            >::validate_corpus_value::<Y>(
                &raw mut s,
                <*const V as GetI32<Inner0, 0, Inner0, Inner1>>::get(&raw const (*(*this).this_).inner)
                    as *const ContainerOfImplBase<
                        SequenceContainerOfImpl<
                            W,
                            X,
                            W,
                            ContainerDictionary<W>,
                            optional_2<
                                DictionaryEntry<W>,
                                __optional_move_base<DictionaryEntry<W>, __optional_destruct_base<DictionaryEntry<W>>>,
                            >,
                        >,
                        W,
                        X,
                        W,
                        ContainerDictionary<W>,
                        optional_2<
                            DictionaryEntry<W>,
                            __optional_move_base<DictionaryEntry<W>, __optional_destruct_base<DictionaryEntry<W>>>,
                        >,
                    >,
                <*const U as Get<*const W, 0, W, Z>>::get((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !status::Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(status::Status);
            <Inner1 as ValidateCorpusValue<Z, (), (), (), (), ()>>::validate_corpus_value(
                &raw mut s,
                <*const V as GetI32<Inner1, 1, Inner0, Inner1>>::get(&raw const (*(*this).this_).inner),
                <*const U as Get<*const Z, 1, W, Z>>::get((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, U: Copy, V: Copy>
    AggregateOfImplValidateCorpusValueClosure<AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>, U>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call<W: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        Inner0: ValidateCorpusValue<W, (), (), (), (), ()>,
        *const V: GetI32Array<Inner0>,
        *const U: GetOperation<*const W, W>,
    {
        'at_once: {
            if !status::Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(status::Status);
            <Inner0 as ValidateCorpusValue<W, (), (), (), (), ()>>::validate_corpus_value(
                &raw mut s,
                <*const V as GetI32Array<Inner0>>::get(&raw const (*(*this).this_).inner),
                <*const U as GetOperation<*const W, W>>::get((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_2<W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        ContainerOfImplBase<SequenceContainerOfImpl<W, X, Y, Z, T2>, W, X, Y, Z, T2>:
            ValidateCorpusValueString<Y, T2_2>,
        *const V: GetI32Array<Inner0>,
        *const U: GetOperation<*const Y, Y>,
    {
        'at_once: {
            if !status::Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(status::Status);
            <ContainerOfImplBase<SequenceContainerOfImpl<W, X, Y, Z, T2>, W, X, Y, Z, T2> as ValidateCorpusValueString<Y, T2_2>>::validate_corpus_value(&raw mut s, <*const V as GetI32Array<Inner0>>::get(&raw const (*(*this).this_).inner) as *const ContainerOfImplBase<SequenceContainerOfImpl<W, X, Y, Z, T2>, W, X, Y, Z, T2>, <*const U as GetOperation<*const Y, Y>>::get((*this).corpus_value));
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, U: Copy, V: Copy>
    AggregateOfImplValidateCorpusValueClosure<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner0, U, V>, U>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call<W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) where
        ContainerOfImplBase<Inner0, W, X, Y, Z, T2>: ValidateCorpusValueString<Y, T2_2>,
        *const V: GetI32<Inner0, 0, Inner0, Inner0> + GetI32<Inner0, 1, Inner0, Inner0>,
        *const U: Get<*const Y, 0, Y, Y> + Get<*const Y, 1, Y, Y>,
    {
        'at_once: {
            if !status::Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(status::Status);
            <ContainerOfImplBase<Inner0, W, X, Y, Z, T2> as ValidateCorpusValueString<Y, T2_2>>::validate_corpus_value(
                &raw mut s,
                <*const V as GetI32<Inner0, 0, Inner0, Inner0>>::get(&raw const (*(*this).this_).inner)
                    as *const ContainerOfImplBase<Inner0, W, X, Y, Z, T2>,
                <*const U as Get<*const Y, 0, Y, Y>>::get((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !status::Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(status::Status);
            <ContainerOfImplBase<Inner0, W, X, Y, Z, T2> as ValidateCorpusValueString<Y, T2_2>>::validate_corpus_value(
                &raw mut s,
                <*const V as GetI32<Inner0, 1, Inner0, Inner0>>::get(&raw const (*(*this).this_).inner)
                    as *const ContainerOfImplBase<Inner0, W, X, Y, Z, T2>,
                <*const U as Get<*const Y, 1, Y, Y>>::get((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    AggregateOfImplValidateCorpusValueClosure<
        AggregateOfImpl3<
            tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >,
        tuple::tuple<ASTNode, CopyableAny, CopyableAny>,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        'at_once: {
            if !status::Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(status::Status);
            InGrammarImpl::validate_corpus_value(
                &raw mut s,
                get_copy_0_tuple_2::<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>(
                    &raw const (*(*this).this_).inner,
                ),
                get_copy_0_tuple_2::<ASTNode, CopyableAny, CopyableAny>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !status::Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(status::Status);
            Domain::<Flags<i32, i32, i32>>::validate_corpus_value(
                &raw mut s,
                get_copy_1_tuple_2::<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>>(
                    &raw const (*(*this).this_).inner,
                ),
                get_copy_1_tuple_2::<ASTNode, CopyableAny, CopyableAny>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !status::Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(status::Status);
            Domain::<vector<T, allocator<T>>>::validate_corpus_value(
                &raw mut s,
                get_copy_2_3::<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>, 64>(
                    &raw const (*(*this).this_).inner,
                ),
                get_copy_2_3::<ASTNode, CopyableAny, CopyableAny, 56>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, status::Status);
                status::Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
    }
}

pub trait ConstructBool<T, U, _Tp2, _Up0>: Sized {
    unsafe fn construct(this: *mut Self, __u: T, __u_2: U, __u_3: *mut _Tp2);
}

pub trait ConstructI32ArbitraryImpl<T, U, _Tp2, _Tp3>: Sized {
    unsafe fn construct(this: *mut Self, __u: T, __u_2: U, __u_3: *mut _Tp2, __u_4: *mut _Tp3);
}

#[cfg(not(feature = "libv8.so"))]
pub trait Construct<_Tp0>: Sized {
    unsafe fn construct(this: *mut Self, __u: *mut _Tp0);
}

pub trait ConstructI32<_Tp0, _Tp1>: Sized {
    unsafe fn construct(this: *mut Self, __u: *mut _Tp0, __u_2: *mut _Tp1);
}

#[cfg(feature = "unittests")]
pub trait MaybeGetRandomSeed<CorpusType, T>: Sized {
    unsafe fn maybe_get_random_seed(
        ret: *mut optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>,
        this: *mut Self,
        prng: BitGenRef,
    );
}

#[cfg(feature = "unittests")]
pub trait MaybeGetRandomSeed_2<CorpusType>: Sized {
    unsafe fn maybe_get_random_seed(
        ret: *mut optional_2<CorpusType, __optional_move_base<CorpusType, __optional_destruct_base<CorpusType>>>,
        this: *mut Self,
        prng: BitGenRef,
    );
}

#[cfg(not(feature = "libv8.so"))]
pub trait Apply<_Fn, _Tuple, const N: usize>: Sized {
    unsafe fn apply(ret: Self, __f: *mut _Fn, __t: _Tuple);
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32ArbitraryImpl as Init<array<i32, 4>>: init(this: *mut Self, prng: BitGenRef) -> array<i32, 4> = Self::init_i32);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8InRangeImplU8 as Init<array<u8, 16>>: init(this: *mut Self, prng: BitGenRef) -> array<u8, 16> = Self::init);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> container_of_impl::Init<T, (), ()>
    for AggregateOfImpl<U, { RequireCustomCorpusType::No as i32 }, V, Domain<W>, T, X>
where
    optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>: rt::Destroy,
    vector<U, allocator<U>>: rt::Destroy,
    __split_buffer<T>: rt::Destroy,
    T: NewWithZone<*const T, (), false, (), (), false>
        + NewWithZone<*mut T, (), false, (), (), false>
        + v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    AggregateOfImplInitClosure_2<U, { RequireCustomCorpusType::No as i32 }, V, Domain<W>>:
        CallWith2Ops<T, *mut V, *mut Domain<W>, V, Domain<W>>,
    *mut X: Get<*mut V, 0, V, Domain<W>> + Get<*mut Domain<W>, 1, V, Domain<W>>,
    AggregateOfImplFromValueClosure<U, Self>:
        CallWithIs<optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>, (), (), (), (), (), ()>,
    DomainBase<Self, U, T>: ReportBadSeedAndExit<U>,
    Self: ValidateCorpusValue<T, (), (), (), (), ()>,
    __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: Assign,
{
    #[inline(always)]
    unsafe fn init(ret: *mut T, this: *mut Self, prng: BitGenRef) {
        AggregateOfImpl::<U, { RequireCustomCorpusType::No as i32 }, V, Domain<W>, T, X>::init(ret, this, prng)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplStringStringSequenceContainerOfImpl as container_of_impl::Init<TupleStringBasicStringString, (), ()>: init(ret: *mut TupleStringBasicStringString, this: *mut Self, prng: BitGenRef) = Self::init);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32Vector as container_of_impl::Init<TupleI32VectorI32, (), ()>: init(ret: *mut TupleI32VectorI32, this: *mut Self, prng: BitGenRef) = Self::init);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSimd128DomainSimd128 as container_of_impl::Init<tuple::tuple<CopyableAny, CopyableAny, CopyableAny>, (), ()>: init(ret: *mut tuple::tuple<CopyableAny, CopyableAny, CopyableAny>, this: *mut Self, prng: BitGenRef) = Self::init_simd128);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    container_of_impl::Init<tuple_4<T, CopyableAny, U, V>, (), ()>
    for AggregateOfImpl4<W, { RequireCustomCorpusType::No as i32 }, X, Domain<Y>, Z, T2, tuple_4<T, CopyableAny, U, V>>
where
    optional_2<
        tuple_4<T, CopyableAny, U, V>,
        __optional_move_base<tuple_4<T, CopyableAny, U, V>, __optional_destruct_base<tuple_4<T, CopyableAny, U, V>>>,
    >: rt::Destroy,
    vector<W, allocator<W>>: rt::Destroy,
    TupleImplUsize_2<T, CopyableAny, U, V>: tuple::NewCopy,
    *mut tuple_4<X, Domain<Y>, Z, T2>: template_utils::Get<*mut X, 0, X, Domain<Y>, Z, T2, 0>
        + template_utils::Get<*mut Domain<Y>, 1, X, Domain<Y>, Z, T2, 0>
        + template_utils::Get<*mut Z, 2, X, Domain<Y>, Z, T2, 0>
        + template_utils::Get<*mut T2, 3, X, Domain<Y>, Z, T2, 0>,
    AggregateOfImplInitClosure_3<W, { RequireCustomCorpusType::No as i32 }, X, Domain<Y>, Z, T2>:
        CallWith4Inner<tuple_4<T, CopyableAny, U, V>, *mut X, *mut Domain<Y>, *mut Z, *mut T2, X, Domain<Y>, Z, T2>,
    DomainBase<Self, W, tuple_4<T, CopyableAny, U, V>>: WithSeeds<W, Self, (), ()>,
    __policy_func<unsafe fn(*mut vector<W, allocator<W>>, *const __policy_storage)>: Assign,
{
    #[inline(always)]
    unsafe fn init(ret: *mut tuple_4<T, CopyableAny, U, V>, this: *mut Self, prng: BitGenRef) {
        AggregateOfImpl4::<W, { RequireCustomCorpusType::No as i32 }, X, Domain<Y>, Z, T2, tuple_4<T, CopyableAny, U, V>>::init::<0>(ret, this, prng)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32InRangeImplWasmOpcode as container_of_impl::Init<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny, (), ()>: init(ret: *mut TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny, this: *mut Self, prng: BitGenRef) = Self::init::<296>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8SequenceContainerOfImplBool as container_of_impl::Init<TupleI32I32U8Allocator, (), ()>: init(ret: *mut TupleI32I32U8Allocator, this: *mut Self, prng: BitGenRef) = Self::init_bit_gen_ref::<584>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSimd128DomainFuzzBinopOp as container_of_impl::Init<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>, (), ()>: init(ret: *mut tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>, this: *mut Self, prng: BitGenRef) = Self::init_bit_gen_ref::<168>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8SequenceContainerOfImplI32 as container_of_impl::Init<TupleI32I32U8, (), ()>: init(ret: *mut TupleI32I32U8, this: *mut Self, prng: BitGenRef) = Self::init_i32);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32 as Init<tuple_1_3>: init(this: *mut Self, prng: BitGenRef) -> tuple_1_3 = Self::init);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32Set as container_of_impl::Init<TupleListList<list<i32, allocator<i32>>>, (), ()>: init(ret: *mut TupleListList<list<i32, allocator<i32>>>, this: *mut Self, prng: BitGenRef) = Self::init_bit_gen_ref);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValType as container_of_impl::Init<TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>, (), ()>: init(ret: *mut TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>, this: *mut Self, prng: BitGenRef) = Self::init_bit_gen_ref);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSubType as container_of_impl::Init<TupleVariant, (), ()>: init(ret: *mut TupleVariant, this: *mut Self, prng: BitGenRef) = Self::init_bit_gen_ref);

#[cfg(feature = "unittests")]
impl<T: Copy> container_of_impl::Init<tuple::tuple<ASTNode, CopyableAny, CopyableAny>, (), ()>
    for AggregateOfImpl3<
        tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        { RequireCustomCorpusType::No as i32 },
        InGrammarImpl,
        Domain<Flags<i32, i32, i32>>,
        Domain<vector<T, allocator<T>>>,
        ASTNode,
    >
where
    vector<
        tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        allocator<tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
    >: rt::Destroy,
    Self: ValidateCorpusValue<tuple::tuple<ASTNode, CopyableAny, CopyableAny>, (), (), (), (), ()>,
    __policy_func<
        unsafe fn(
            *mut vector<
                tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                allocator<tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
            >,
            *const __policy_storage,
        ),
    >: Assign,
    AutodetectAggregatePrinter: PrintUserValue<tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
{
    #[inline(always)]
    unsafe fn init(ret: *mut tuple::tuple<ASTNode, CopyableAny, CopyableAny>, this: *mut Self, prng: BitGenRef) {
        <AggregateOfImpl3<
            tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >>::init::<64>(ret, this, prng)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplDriverActionSpec as container_of_impl::Init<TupleU8ListTupleU8, (), ()>: init(ret: *mut TupleU8ListTupleU8, this: *mut Self, prng: BitGenRef) = Self::init::<1880>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplStringStringBasicString as container_of_impl::Init<TupleStringBasicStringI8, (), ()>: init(ret: *mut TupleStringBasicStringI8, this: *mut Self, prng: BitGenRef) = Self::init_2);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFn as container_of_impl::Init<TupleTuple<TupleCopyableAny>, (), ()>: init(ret: *mut TupleTuple<TupleCopyableAny>, this: *mut Self, prng: BitGenRef) = Self::init_2);

#[cfg(feature = "unittests")]
impl<W: Copy, T: Copy, const REQUIRE_CUSTOM: i32, U: Copy, V: Copy>
    container_of_impl::Init<TupleList<list<W, allocator<W>>>, (), ()>
    for AggregateOfImpl1<
        T,
        REQUIRE_CUSTOM,
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
        TupleList<list<W, allocator<W>>>,
    >
where
    optional_2<
        TupleList<list<W, allocator<W>>>,
        __optional_move_base<
            TupleList<list<W, allocator<W>>>,
            __optional_destruct_base<TupleList<list<W, allocator<W>>>>,
        >,
    >: rt::Destroy,
    DomainBase<Self, T, TupleList<list<W, allocator<W>>>>: MaybeGetRandomSeed<TupleList<list<W, allocator<W>>>, ()>,
    list<W, allocator<W>>:
        memory_pool::ConstructMove<*const list<W, allocator<W>>, 0, (), (), (), (), (), (), (), (), (), ()>,
    *mut TupleList<list<W, allocator<W>>>: Apply<
            AggregateOfImplInitClosure<
                T,
                REQUIRE_CUSTOM,
                SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            >,
            *mut TupleVector<SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>>,
            0,
        >,
{
    #[inline(always)]
    unsafe fn init(ret: *mut TupleList<list<W, allocator<W>>>, this: *mut Self, prng: BitGenRef) {
        <AggregateOfImpl1<
            T,
            REQUIRE_CUSTOM,
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            TupleList<list<W, allocator<W>>>,
        >>::init(ret, this, prng)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplModuleGraphSpec as container_of_impl::Init<TupleU8Tuple, (), ()>: init(ret: *mut TupleU8Tuple, this: *mut Self, prng: BitGenRef) = Self::init);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFloat32 as container_of_impl::Init<tuple::tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>, (), ()>: init(ret: *mut tuple::tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>, this: *mut Self, prng: BitGenRef) = Self::init_wasm_opcode);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplWasmOpcodeElementOfImplSimd128 as container_of_impl::Init<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, (), ()>: init(ret: *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, this: *mut Self, prng: BitGenRef) = Self::init);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplWasmOpcodeElementOfImplWasmOpcode as container_of_impl::Init<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny, (), ()>: init(ret: *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny, this: *mut Self, prng: BitGenRef) = Self::init);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplDriverActionKind as Init<TupleElementOfImplCorpusTypeU8>: init(this: *mut Self, prng: BitGenRef) -> TupleElementOfImplCorpusTypeU8 = Self::init_bit_gen_ref_2::<ElementOfImplCorpusType, u8>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8 as Init<TupleU8ElementOfImplCorpusType>: init(this: *mut Self, prng: BitGenRef) -> TupleU8ElementOfImplCorpusType = Self::init_bit_gen_ref_2::<u8, ElementOfImplCorpusType>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8InRangeImplSourceModuleSpec as container_of_impl::Init<TupleU8ListU8, (), ()>: init(ret: *mut TupleU8ListU8, this: *mut Self, prng: BitGenRef) = Self::init);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplOpKind as Init<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>: init(this: *mut Self, prng: BitGenRef) -> tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8> = Self::init_stmt_spec);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8ArbitraryImpl as Init<tuple::tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>: init(this: *mut Self, prng: BitGenRef) -> tuple::tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8> = Self::init_then_export_spec);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplYes as Init<TupleElementOfImplCorpusTypeTuple>: init(this: *mut Self, prng: BitGenRef) -> TupleElementOfImplCorpusTypeTuple = Self::init);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplConstructorOfClosure as Init<TupleElementOfImplCorpusTypeVariantVariant>: init(this: *mut Self, prng: BitGenRef) -> TupleElementOfImplCorpusTypeVariantVariant = Self::init_field_type);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImpl_2 as Init<tuple_1_4>: init(this: *mut Self, prng: BitGenRef) -> tuple_1_4 = Self::init);

#[cfg(feature = "unittests")]
pub trait Init<T>: Sized {
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> T;
}

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureFloat32 = AggregateOfImplInitClosure_2<
    TupleWasmOpcode,
    { RequireCustomCorpusType::No as i32 },
    ElementOfImplWasmOpcode,
    Domain<Float32>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureThenSettleKind = AggregateOfImplInitClosure_4<
    ThenExportSpec,
    { RequireCustomCorpusType::Yes as i32 },
    ElementOfImpl<ThenSettleKind>,
    ElementOfImpl<OpKind>,
    ArbitraryImpl<u8>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosure2 = AggregateOfImplInitClosure_2<
    array<Simd128, 2>,
    { RequireCustomCorpusType::No as i32 },
    Domain<Simd128>,
    Domain<Simd128>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureStringU16 = AggregateOfImplInitClosure_4<
    TupleStringBasicStringFlagsU16,
    { RequireCustomCorpusType::No as i32 },
    InGrammarImpl,
    Domain<Flags<i32, i32, i32>>,
    Domain<vector<u16, allocator<u16>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureI32Tuple = AggregateOfImplInitClosure_4<
    TupleI32I32U8,
    { RequireCustomCorpusType::No as i32 },
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    SequenceContainerOfImplU8,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureBoolSimd128 = AggregateOfImplInitClosure_3<
    TupleSimd128ArraySimd128,
    { RequireCustomCorpusType::No as i32 },
    AggregateOfImplSimd128DomainSimd128Domain,
    Domain<FuzzExtMulPairwiseTree>,
    InRangeImpl<i32>,
    ArbitraryImplBool,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureI32ArbitraryImpl = AggregateOfImplInitClosure_3<
    array<i32, 4>,
    { RequireCustomCorpusType::No as i32 },
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureU8 = AggregateOfImplInitClosure_2<
    DriverActionSpec,
    { RequireCustomCorpusType::Yes as i32 },
    ElementOfImpl<DriverActionKind>,
    ArbitraryImpl<u8>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureBoolI32 = AggregateOfImplInitClosure_3<
    TupleI32I32U8Allocator,
    { RequireCustomCorpusType::No as i32 },
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    SequenceContainerOfImplU8,
    ArbitraryImplBool,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureStringU8 = AggregateOfImplInitClosure_4<
    TupleStringBasicStringFlagsU8,
    { RequireCustomCorpusType::No as i32 },
    InGrammarImpl,
    Domain<Flags<i32, i32, i32>>,
    Domain<vector<u8, allocator<u8>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureSimd128Domain = AggregateOfImplInitClosure_3<
    array<Simd128, 4>,
    { RequireCustomCorpusType::No as i32 },
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureWasmOpcode = AggregateOfImplInitClosure_4<
    tuple::tuple<WasmOpcode, Float32, Float32>,
    { RequireCustomCorpusType::No as i32 },
    ElementOfImplWasmOpcode,
    Domain<Float32>,
    Domain<Float32>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureValue = AggregateOfImplInitClosure_2<
    pair<string, Value>,
    { RequireCustomCorpusType::No as i32 },
    ArbitraryImplString,
    Domain<Value>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureI32Vector = AggregateOfImplInitClosure_2<
    TupleI32VectorI32,
    { RequireCustomCorpusType::No as i32 },
    SequenceContainerOfImplI32,
    InRangeImpl<i32>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureU8ArbitraryImpl = AggregateOfImplInitClosure_3<
    StmtSpec,
    { RequireCustomCorpusType::Yes as i32 },
    ElementOfImpl<WrapperKind>,
    ElementOfImpl<OpKind>,
    ElementOfImpl<OpKind>,
    ArbitraryImpl<u8>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureSourceModuleSpec = AggregateOfImplInitClosure_4<
    ModuleGraphSpec,
    { RequireCustomCorpusType::Yes as i32 },
    SequenceContainerOfImplSourceModuleSpec,
    SequenceContainerOfImplSyntheticModuleKind,
    SequenceContainerOfImplDriverActionSpec,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureBoolWasmOpcode = AggregateOfImplInitClosure_3<
    TupleWasmOpcodeBoolSimd128,
    { RequireCustomCorpusType::No as i32 },
    ElementOfImplWasmOpcode,
    AggregateOfImplSimd128DomainSimd128,
    InRangeImpl<i32>,
    ArbitraryImplBool,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureVoid = AggregateOfImplInitClosure_2<
    EdgeSpec,
    { RequireCustomCorpusType::Yes as i32 },
    ArbitraryImpl<u8>,
    ElementOfImpl<EdgeKind>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureI32Set = AggregateOfImplInitClosure_2<
    TupleI32Set,
    { RequireCustomCorpusType::No as i32 },
    AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>,
    AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureFuzzBinopOp = AggregateOfImplInitClosure_3<
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
    { RequireCustomCorpusType::No as i32 },
    ElementOfImplWasmOpcode,
    ElementOfImplWasmOpcode,
    Domain<Simd128>,
    FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureSimd128 = AggregateOfImplInitClosure_4<
    array<Simd128, 3>,
    { RequireCustomCorpusType::No as i32 },
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureConstructorOfClosure = AggregateOfImplInitClosure_2<
    RecursionGroup,
    { RequireCustomCorpusType::Yes as i32 },
    SequenceContainerOfImplConstructorOfClosureSubType,
    ElementOfImpl<bool, VectorBool>,
>;

pub trait NewWithU<_Tp0, _Up0>: Sized {
    unsafe fn new(__u: _Tp0) -> Self;
}

pub trait NewWith2U<_Tp0, _Tp1>: Sized {
    unsafe fn new(__u: _Tp0, __u_2: _Tp1) -> Self;
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureI32ArbitraryImpl as CallWith4Ops<*mut ArbitraryImpl<i32>, *mut ArbitraryImpl<i32>, *mut ArbitraryImpl<i32>, array<i32, 4>, ArbitraryImpl<i32>, ArbitraryImpl<i32>, ArbitraryImpl<i32>>: call(this: *const Self, inner: *mut ArbitraryImpl<i32>, inner_2: *mut ArbitraryImpl<i32>, inner_3: *mut ArbitraryImpl<i32>, inner_4: *mut ArbitraryImpl<i32>) -> array<i32, 4> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureU8InRangeImpl as CallWith16Inner<InRangeImpl<u8>, array<u8, 16>>: call(this: *const Self, inner: *mut InRangeImpl<u8>, inner_2: *mut InRangeImpl<u8>, inner_3: *mut InRangeImpl<u8>, inner_4: *mut InRangeImpl<u8>, inner_5: *mut InRangeImpl<u8>, inner_6: *mut InRangeImpl<u8>, inner_7: *mut InRangeImpl<u8>, inner_8: *mut InRangeImpl<u8>, inner_9: *mut InRangeImpl<u8>, inner_10: *mut InRangeImpl<u8>, inner_11: *mut InRangeImpl<u8>, inner_12: *mut InRangeImpl<u8>, inner_13: *mut InRangeImpl<u8>, inner_14: *mut InRangeImpl<u8>, inner_15: *mut InRangeImpl<u8>, inner_16: *mut InRangeImpl<u8>) -> array<u8, 16> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosure2 as CallWith2Ops<TupleCopyableAnyCopyableAny, *mut Domain<Simd128>, *mut Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>: call(ret: *mut TupleCopyableAnyCopyableAny, this: *const Self, inner: *mut Domain<Simd128>, inner_2: *mut Domain<Simd128>) = Self::call_simd128);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureSimd128 as CallWith3Inner<tuple::tuple<CopyableAny, CopyableAny, CopyableAny>, *mut Domain<Simd128>, *mut Domain<Simd128>, *mut Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>: call(ret: *mut tuple::tuple<CopyableAny, CopyableAny, CopyableAny>, this: *const Self, inner: *mut Domain<Simd128>, inner_2: *mut Domain<Simd128>, inner_3: *mut Domain<Simd128>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureSimd128Domain as CallWith4Inner<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, *mut Domain<Simd128>, *mut Domain<Simd128>, *mut Domain<Simd128>, *mut Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>: call(ret: *mut tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, this: *const Self, inner: *mut Domain<Simd128>, inner_2: *mut Domain<Simd128>, inner_3: *mut Domain<Simd128>, inner_4: *mut Domain<Simd128>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureValue as CallWith2Ops<TupleStringBasicStringCopyableAny, *mut ArbitraryImplString, *mut Domain<Value>, ArbitraryImplString, Domain<Value>>: call(ret: *mut TupleStringBasicStringCopyableAny, this: *const Self, inner: *mut ArbitraryImplString, inner_2: *mut Domain<Value>) = Self::call_string_arbitrary_impl);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureBoolI32 as CallWith4Inner<TupleI32I32U8Allocator, *mut ArbitraryImpl<i32>, *mut ArbitraryImpl<i32>, *mut SequenceContainerOfImplU8, *mut ArbitraryImplBool, ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8, ArbitraryImplBool>: call(ret: *mut TupleI32I32U8Allocator, this: *const Self, inner: *mut ArbitraryImpl<i32>, inner_2: *mut ArbitraryImpl<i32>, inner_3: *mut SequenceContainerOfImplU8, inner_4: *mut ArbitraryImplBool) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureI32Tuple as CallWith3Inner<TupleI32I32U8, *mut ArbitraryImpl<i32>, *mut ArbitraryImpl<i32>, *mut SequenceContainerOfImplU8, ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8>: call(ret: *mut TupleI32I32U8, this: *const Self, inner: *mut ArbitraryImpl<i32>, inner_2: *mut ArbitraryImpl<i32>, inner_3: *mut SequenceContainerOfImplU8) = Self::call);

#[cfg(feature = "unittests")]
impl<Inner0: Copy, U: Copy, T: Copy, const REQUIRE_CUSTOM: i32, V: Copy>
    CallWithArgsAndArgs<*mut Inner0, U, Inner0, V, 0, 0, 0> for AggregateOfImplInitClosure<T, REQUIRE_CUSTOM, Inner0>
where
    U: NewWithU<V, V>,
    Inner0: Init<V>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, inner: *mut Inner0) -> U {
        AggregateOfImplInitClosure::<T, REQUIRE_CUSTOM, Inner0>::call::<U, V>(this, inner)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureBoolSimd128 as CallWith4Inner<TupleCopyableAnyTupleCopyableAny, *mut AggregateOfImplSimd128DomainSimd128Domain, *mut Domain<FuzzExtMulPairwiseTree>, *mut InRangeImpl<i32>, *mut ArbitraryImplBool, AggregateOfImplSimd128DomainSimd128Domain, Domain<FuzzExtMulPairwiseTree>, InRangeImpl<i32>, ArbitraryImplBool>: call(ret: *mut TupleCopyableAnyTupleCopyableAny, this: *const Self, inner: *mut AggregateOfImplSimd128DomainSimd128Domain, inner_2: *mut Domain<FuzzExtMulPairwiseTree>, inner_3: *mut InRangeImpl<i32>, inner_4: *mut ArbitraryImplBool) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureI32Set as CallWith2Ops<TupleListList<list<i32, allocator<i32>>>, *mut AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>, *mut AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>, AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>, AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>>: call(ret: *mut TupleListList<list<i32, allocator<i32>>>, this: *const Self, inner: *mut AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>, inner_2: *mut AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>) = Self::call_i32_set);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosure_2<TupleStringBasicStringString, { RequireCustomCorpusType::No as i32 }, SequenceContainerOfImplI8InRangeImpl, SequenceContainerOfImplI8InRangeImpl> as CallWith2Ops<TupleStringBasicStringString, *mut SequenceContainerOfImplI8InRangeImpl, *mut SequenceContainerOfImplI8InRangeImpl, SequenceContainerOfImplI8InRangeImpl, SequenceContainerOfImplI8InRangeImpl>: call(ret: *mut TupleStringBasicStringString, this: *const Self, inner: *mut SequenceContainerOfImplI8InRangeImpl, inner_2: *mut SequenceContainerOfImplI8InRangeImpl) = AggregateOfImplInitClosure_2::<TupleStringBasicStringString, { RequireCustomCorpusType::No as i32 }, SequenceContainerOfImplI8InRangeImpl, SequenceContainerOfImplI8InRangeImpl>::call_string_sequence_container_of_impl);

#[cfg(feature = "unittests")]
impl<T: Copy>
    CallWith3Inner<
        tuple::tuple<ASTNode, CopyableAny, CopyableAny>,
        *mut InGrammarImpl,
        *mut Domain<Flags<i32, i32, i32>>,
        *mut Domain<vector<T, allocator<T>>>,
        InGrammarImpl,
        Domain<Flags<i32, i32, i32>>,
        Domain<vector<T, allocator<T>>>,
    >
    for AggregateOfImplInitClosure_4<
        tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        { RequireCustomCorpusType::No as i32 },
        InGrammarImpl,
        Domain<Flags<i32, i32, i32>>,
        Domain<vector<T, allocator<T>>>,
    >
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut tuple::tuple<ASTNode, CopyableAny, CopyableAny>,
        this: *const Self,
        inner: *mut InGrammarImpl,
        inner_2: *mut Domain<Flags<i32, i32, i32>>,
        inner_3: *mut Domain<vector<T, allocator<T>>>,
    ) {
        AggregateOfImplInitClosure_4::<
            tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
        >::call(ret, this, inner, inner_2, inner_3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosure<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, ArbitraryImplString> as CallWithAs<TupleStringBasicStringI8, *mut ArbitraryImplString, ArbitraryImplString>: call(ret: *mut TupleStringBasicStringI8, this: *const Self, inner: *mut ArbitraryImplString) = AggregateOfImplInitClosure::<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, ArbitraryImplString>::call_string);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosure<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, MapImplValue> as CallWithAs<TupleTuple<TupleCopyableAny>, *mut MapImplValue, MapImplValue>: call(ret: *mut TupleTuple<TupleCopyableAny>, this: *const Self, inner: *mut MapImplValue) = AggregateOfImplInitClosure::<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, MapImplValue>::call_fn);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureI32Vector as CallWith2Ops<TupleI32VectorI32, *mut SequenceContainerOfImplI32, *mut InRangeImpl<i32>, SequenceContainerOfImplI32, InRangeImpl<i32>>: call(ret: *mut TupleI32VectorI32, this: *const Self, inner: *mut SequenceContainerOfImplI32, inner_2: *mut InRangeImpl<i32>) = Self::call_i32_vector);

#[cfg(feature = "unittests")]
impl<W: Copy, U: Copy, V: Copy, T: Copy, const REQUIRE_CUSTOM: i32>
    CallWithAs<
        TupleList<list<W, allocator<W>>>,
        *mut SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
    >
    for AggregateOfImplInitClosure<
        T,
        REQUIRE_CUSTOM,
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
    >
where
    __split_buffer<list<W, allocator<W>>>: rt::Destroy,
    optional_2<
        list<W, allocator<W>>,
        __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
    >: rt::Destroy,
    vector<vector<U, allocator<U>>, allocator<vector<U, allocator<U>>>>: rt::Destroy,
    list<W, allocator<W>>: rt::Destroy
        + memory_pool::ConstructMove<*const list<W, allocator<W>>, 0, (), (), (), (), (), (), (), (), (), ()>,
    W: rt::Destroy,
    __list_imp<W, allocator<W>>: DeleteNode<W> + CreateNode<W, *const W, *const W> + CreateNode<W, *mut W, W>,
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
        vector<U, allocator<U>>,
        V,
        list<W, allocator<W>>,
    >: FromValueWithValue<W, vector<U, allocator<U>>>,
    V: ValidateCorpusValue<W, (), (), (), (), ()> + container_of_impl::Init<W, (), ()>,
    __policy_func<
        unsafe fn(*mut vector<vector<U, allocator<U>>, allocator<vector<U, allocator<U>>>>, *const __policy_storage),
    >: Assign,
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut TupleList<list<W, allocator<W>>>,
        this: *const Self,
        inner: *mut SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
    ) {
        AggregateOfImplInitClosure::<
            T,
            REQUIRE_CUSTOM,
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
        >::call_vector_sequence_container_of_impl(ret, this, inner)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosure<TupleModuleGraphSpec, { RequireCustomCorpusType::No as i32 }, AggregateOfImplDriverActionSpec> as CallWithAs<TupleU8Tuple, *mut AggregateOfImplDriverActionSpec, AggregateOfImplDriverActionSpec>: call(ret: *mut TupleU8Tuple, this: *const Self, inner: *mut AggregateOfImplDriverActionSpec) = AggregateOfImplInitClosure::<TupleModuleGraphSpec, { RequireCustomCorpusType::No as i32 }, AggregateOfImplDriverActionSpec>::call_module_graph_spec);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureBoolWasmOpcode as CallWith4Inner<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny, *mut ElementOfImplWasmOpcode, *mut AggregateOfImplSimd128DomainSimd128, *mut InRangeImpl<i32>, *mut ArbitraryImplBool, ElementOfImplWasmOpcode, AggregateOfImplSimd128DomainSimd128, InRangeImpl<i32>, ArbitraryImplBool>: call(ret: *mut TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny, this: *const Self, inner: *mut ElementOfImplWasmOpcode, inner_2: *mut AggregateOfImplSimd128DomainSimd128, inner_3: *mut InRangeImpl<i32>, inner_4: *mut ArbitraryImplBool) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureWasmOpcode as CallWith3Inner<tuple::tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>, *mut ElementOfImplWasmOpcode, *mut Domain<Float32>, *mut Domain<Float32>, ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>>: call(ret: *mut tuple::tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>, this: *const Self, inner: *mut ElementOfImplWasmOpcode, inner_2: *mut Domain<Float32>, inner_3: *mut Domain<Float32>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureFloat32 as CallWith2Ops<TupleElementOfImplCorpusTypeCopyableAny, *mut ElementOfImplWasmOpcode, *mut Domain<Float32>, ElementOfImplWasmOpcode, Domain<Float32>>: call(ret: *mut TupleElementOfImplCorpusTypeCopyableAny, this: *const Self, inner: *mut ElementOfImplWasmOpcode, inner_2: *mut Domain<Float32>) = Self::call_wasm_opcode);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureFuzzBinopOp as CallWith4Inner<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>, *mut ElementOfImplWasmOpcode, *mut ElementOfImplWasmOpcode, *mut Domain<Simd128>, *mut FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>, ElementOfImplWasmOpcode, ElementOfImplWasmOpcode, Domain<Simd128>, FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>>: call(ret: *mut tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>, this: *const Self, inner: *mut ElementOfImplWasmOpcode, inner_2: *mut ElementOfImplWasmOpcode, inner_3: *mut Domain<Simd128>, inner_4: *mut FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>) = Self::call);

#[cfg(feature = "unittests")]
impl<Inner0: Copy, Inner1: Copy, U: Copy, T: Copy, V: Copy, W: Copy>
    CallWithOps<*mut Inner0, *mut Inner1, U, Inner0, Inner1, V, 0, 0, 0, 0, 0, 0, W>
    for AggregateOfImplInitClosure_2<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1>
where
    U: NewWith2U<V, W>,
    Inner0: Init<V>,
    Inner1: Init<W>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, inner: *mut Inner0, inner_2: *mut Inner1) -> U {
        AggregateOfImplInitClosure_2::<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1>::call::<U, V, W>(
            this, inner, inner_2,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureSourceModuleSpec as CallWith3Inner<TupleU8ListTupleU8, *mut SequenceContainerOfImplSourceModuleSpec, *mut SequenceContainerOfImplSyntheticModuleKind, *mut SequenceContainerOfImplDriverActionSpec, SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplDriverActionSpec>: call(ret: *mut TupleU8ListTupleU8, this: *const Self, inner: *mut SequenceContainerOfImplSourceModuleSpec, inner_2: *mut SequenceContainerOfImplSyntheticModuleKind, inner_3: *mut SequenceContainerOfImplDriverActionSpec) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureU8ArbitraryImpl as CallWith4Ops<*mut ElementOfImpl<WrapperKind>, *mut ElementOfImpl<OpKind>, *mut ArbitraryImpl<u8>, tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, ElementOfImpl<WrapperKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>>: call(this: *const Self, inner: *mut ElementOfImpl<WrapperKind>, inner_2: *mut ElementOfImpl<OpKind>, inner_3: *mut ElementOfImpl<OpKind>, inner_4: *mut ArbitraryImpl<u8>) -> tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureThenSettleKind as CallWith3Args<*mut ElementOfImpl<ThenSettleKind>, *mut ElementOfImpl<OpKind>, *mut ArbitraryImpl<u8>, tuple::tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>, 0, 0, 0, 0, 0, 0, 0, 0, 0, (), (), (), ()>: call(this: *const Self, inner: *mut ElementOfImpl<ThenSettleKind>, inner_2: *mut ElementOfImpl<OpKind>, inner_3: *mut ArbitraryImpl<u8>) -> tuple::tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosure_2<FunctionType, { RequireCustomCorpusType::Yes as i32 }, SequenceContainerOfImplConstructorOfClosureValType, SequenceContainerOfImplConstructorOfClosureValType> as CallWith2Ops<TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>, *mut SequenceContainerOfImplConstructorOfClosureValType, *mut SequenceContainerOfImplConstructorOfClosureValType, SequenceContainerOfImplConstructorOfClosureValType, SequenceContainerOfImplConstructorOfClosureValType>: call(ret: *mut TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>, this: *const Self, inner: *mut SequenceContainerOfImplConstructorOfClosureValType, inner_2: *mut SequenceContainerOfImplConstructorOfClosureValType) = AggregateOfImplInitClosure_2::<FunctionType, { RequireCustomCorpusType::Yes as i32 }, SequenceContainerOfImplConstructorOfClosureValType, SequenceContainerOfImplConstructorOfClosureValType>::call_val_type);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureConstructorOfClosure as CallWith2Ops<TupleVariant, *mut SequenceContainerOfImplConstructorOfClosureSubType, *mut ElementOfImpl<bool, VectorBool>, SequenceContainerOfImplConstructorOfClosureSubType, ElementOfImpl<bool, VectorBool>>: call(ret: *mut TupleVariant, this: *const Self, inner: *mut SequenceContainerOfImplConstructorOfClosureSubType, inner_2: *mut ElementOfImpl<bool, VectorBool>) = Self::call_sub_type);

#[cfg(not(feature = "libv8.so"))]
pub trait ApplyIndex<T, U, V, W, X, Y, Z, T2, T2_2, F>: Sized {
    unsafe fn apply_index(ret: Self, f: F);
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplDriverActionKind as InitWithTraversalCtxValue<TupleElementOfImplCorpusTypeU8, (), ()>: init_with_traversal_ctx(ret: *mut StatusOr<TupleElementOfImplCorpusTypeU8>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<AggregateOfImplDriverActionKind>) = Self::init_with_traversal_ctx_bit_gen_ref::<ElementOfImplCorpusType, u8, StatusOrData<usize>, DriverActionKind, StatusOrData_2<u8>, u8>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8 as InitWithTraversalCtxValue<TupleU8ElementOfImplCorpusType, (), ()>: init_with_traversal_ctx(ret: *mut StatusOr<TupleU8ElementOfImplCorpusType>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<AggregateOfImplU8>) = Self::init_with_traversal_ctx_bit_gen_ref::<u8, ElementOfImplCorpusType, StatusOrData_2<u8>, u8, StatusOrData<usize>, EdgeKind>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8InRangeImplSourceModuleSpec as InitWithTraversalCtxValue<TupleU8ListU8, (), ()>: init_with_traversal_ctx(ret: *mut StatusOr<TupleU8ListU8>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<AggregateOfImplU8InRangeImplSourceModuleSpec>) = Self::init_with_traversal_ctx);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplOpKind as InitWithTraversalCtxValue<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, (), ()>: init_with_traversal_ctx(ret: *mut StatusOrElementOfImplCorpusTypeTupleElementOfImplCorpusType, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<AggregateOfImplOpKind>) = Self::init_with_traversal_ctx_yes);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplConstructorOfClosure as InitWithTraversalCtxValue<TupleElementOfImplCorpusTypeVariantVariant, (), ()>: init_with_traversal_ctx(ret: *mut StatusOr<TupleElementOfImplCorpusTypeVariantVariant>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<AggregateOfImplConstructorOfClosure>) = Self::init_with_traversal_ctx_field_type);

pub trait NewWithP<T, _Deleter, U, V>: Sized {
    unsafe fn new(__p: T) -> Self;
}

pub trait Deref_2<_Tp>: Sized {
    unsafe fn deref(this: *mut Self) -> *mut _Tp;
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

#[cfg(not(feature = "libv8.so"))]
pub trait ConstructI32List<T, _Tp1, _Up0>: Sized {
    unsafe fn construct(this: *mut Self, __u: *mut _Up0, __u_2: *mut _Tp1);
}

pub trait NewWith2UString<_Tp0, _Tp1>: Sized {
    unsafe fn new(__u: *mut _Tp0, __u_2: *mut _Tp1) -> Self;
}

pub trait Get<T, const IP: usize, _Tp0, _Tp1>: Sized {
    unsafe fn get(__t: Self) -> T;
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplI32ArbitraryImpl> as CallWith3I_3<StatusOr<array<i32, 4>>>: call(ret: *mut StatusOr<array<i32, 4>>, this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = AggregateOfImplInitWithTraversalCtxClosure_2::<AggregateOfImplI32ArbitraryImpl>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplU8InRangeImplU8> as CallWith15I_3<StatusOr<array<u8, 16>>>: call(ret: *mut StatusOr<array<u8, 16>>, this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>, is_5: integral_constant<usize>, is_6: integral_constant<usize>, is_7: integral_constant<usize>, is_8: integral_constant<usize>, is_9: integral_constant<usize>, is_10: integral_constant<usize>, is_11: integral_constant<usize>, is_12: integral_constant<usize>, is_13: integral_constant<usize>, is_14: integral_constant<usize>, is_15: integral_constant<usize>, is_16: integral_constant<usize>) = AggregateOfImplInitWithTraversalCtxClosure_2::<AggregateOfImplU8InRangeImplU8>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplSimd128> as CallWithIs<StatusOr<TupleCopyableAnyCopyableAny>, (), (), (), (), (), ()>: call(ret: *mut StatusOr<TupleCopyableAnyCopyableAny>, this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>) = AggregateOfImplInitWithTraversalCtxClosure_2::<AggregateOfImplSimd128>::call_simd128);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplSimd128DomainSimd128> as CallWithIsAndIs<StatusOr<tuple::tuple<CopyableAny, CopyableAny, CopyableAny>>>: call(ret: *mut StatusOr<tuple::tuple<CopyableAny, CopyableAny, CopyableAny>>, this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>) = AggregateOfImplInitWithTraversalCtxClosure_2::<AggregateOfImplSimd128DomainSimd128>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplSimd128DomainSimd128Domain> as CallWith3I_3<StatusOrCopyableAnyTuple>: call(ret: *mut StatusOrCopyableAnyTuple, this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = AggregateOfImplInitWithTraversalCtxClosure_2::<AggregateOfImplSimd128DomainSimd128Domain>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplStringValue> as CallWithIs<StatusOr<TupleStringBasicStringCopyableAny>, (), (), (), (), (), ()>: call(ret: *mut StatusOr<TupleStringBasicStringCopyableAny>, this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>) = AggregateOfImplInitWithTraversalCtxClosure_2::<AggregateOfImplStringValue>::call_string);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplU8SequenceContainerOfImplI32> as CallWithIsAndIs<StatusOr<TupleI32I32U8>>: call(ret: *mut StatusOr<TupleI32I32U8>, this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>) = AggregateOfImplInitWithTraversalCtxClosure_2::<AggregateOfImplU8SequenceContainerOfImplI32>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplI32InRangeImplSimd128> as CallWith3I_3<StatusOr<TupleCopyableAnyTupleCopyableAny>>: call(ret: *mut StatusOr<TupleCopyableAnyTupleCopyableAny>, this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = AggregateOfImplInitWithTraversalCtxClosure_2::<AggregateOfImplI32InRangeImplSimd128>::call);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, Inner1: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>
    CallWithIs<StatusOr<T>, X, Y, Z, T2, T2_2, ()>
    for AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImpl<
            T,
            { RequireCustomCorpusType::No as i32 },
            SequenceContainerOfImpl<
                U,
                InRangeImpl<V>,
                U,
                ContainerDictionary<U>,
                optional_2<
                    DictionaryEntry<U>,
                    __optional_move_base<DictionaryEntry<U>, __optional_destruct_base<DictionaryEntry<U>>>,
                >,
            >,
            Inner1,
            T,
            W,
        >,
    >
where
    InitTraversalContext<
        SequenceContainerOfImpl<
            U,
            InRangeImpl<V>,
            U,
            ContainerDictionary<U>,
            optional_2<
                DictionaryEntry<U>,
                __optional_move_base<DictionaryEntry<U>, __optional_destruct_base<DictionaryEntry<U>>>,
            >,
        >,
    >: rt::Destroy,
    StatusOr<U>: rt::Destroy,
    InitTraversalContext<Inner1>: rt::Destroy,
    StatusOr<Z>: rt::Destroy,
    X: rt::Destroy + New,
    T: rt::Destroy + NewWithZone<*mut T, (), false, (), (), false> + NewWith2UString<U, Z>,
    SequenceContainerOfImplBase<
        U,
        InRangeImpl<V>,
        U,
        ContainerDictionary<U>,
        optional_2<
            DictionaryEntry<U>,
            __optional_move_base<DictionaryEntry<U>, __optional_destruct_base<DictionaryEntry<U>>>,
        >,
    >: InitWithTraversalCtx<
            U,
            StatusOrData<U>,
            InitTraversalContext<
                SequenceContainerOfImpl<
                    U,
                    InRangeImpl<V>,
                    U,
                    ContainerDictionary<U>,
                    optional_2<
                        DictionaryEntry<U>,
                        __optional_move_base<DictionaryEntry<U>, __optional_destruct_base<DictionaryEntry<U>>>,
                    >,
                >,
            >,
            T2_2,
        >,
    *mut W: Get<
            *mut SequenceContainerOfImpl<
                U,
                InRangeImpl<V>,
                U,
                ContainerDictionary<U>,
                optional_2<
                    DictionaryEntry<U>,
                    __optional_move_base<DictionaryEntry<U>, __optional_destruct_base<DictionaryEntry<U>>>,
                >,
            >,
            0,
            SequenceContainerOfImpl<
                U,
                InRangeImpl<V>,
                U,
                ContainerDictionary<U>,
                optional_2<
                    DictionaryEntry<U>,
                    __optional_move_base<DictionaryEntry<U>, __optional_destruct_base<DictionaryEntry<U>>>,
                >,
            >,
            Inner1,
        > + Get<
            *mut Inner1,
            1,
            SequenceContainerOfImpl<
                U,
                InRangeImpl<V>,
                U,
                ContainerDictionary<U>,
                optional_2<
                    DictionaryEntry<U>,
                    __optional_move_base<DictionaryEntry<U>, __optional_destruct_base<DictionaryEntry<U>>>,
                >,
            >,
            Inner1,
        >,
    optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>: Emplace<U, U>,
    *mut X: Get<
            *mut optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
            0,
            optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
            Y,
        > + Get<*mut Y, 1, optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>, Y>,
    OperatorBase<U>: Deref<U>,
    T2: InitWithTraversalCtx<Z, StatusOrData<Z>, InitTraversalContext<Inner1>, ()>,
    Y: Emplace<Z, Z> + Deref_2<Z>,
    OperatorBase<Z>: Deref<Z>,
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut StatusOr<T>,
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
    ) {
        AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImpl<
                T,
                { RequireCustomCorpusType::No as i32 },
                SequenceContainerOfImpl<
                    U,
                    InRangeImpl<V>,
                    U,
                    ContainerDictionary<U>,
                    optional_2<
                        DictionaryEntry<U>,
                        __optional_move_base<DictionaryEntry<U>, __optional_destruct_base<DictionaryEntry<U>>>,
                    >,
                >,
                Inner1,
                T,
                W,
            >,
        >::call_usize::<X, Y, Z, T2, T2_2>(ret, this, is, is_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CallWithIsAndIs<StatusOr<tuple::tuple<ASTNode, CopyableAny, CopyableAny>>>
    for AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImpl3<
            tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >,
    >
where
    InitTraversalContext<Domain<vector<T, allocator<T>>>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut StatusOr<tuple::tuple<ASTNode, CopyableAny, CopyableAny>>,
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImpl3<
                tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                { RequireCustomCorpusType::No as i32 },
                InGrammarImpl,
                Domain<Flags<i32, i32, i32>>,
                Domain<vector<T, allocator<T>>>,
                ASTNode,
            >,
        >::call(ret, this, is, is_2, is_3)
    }
}

#[cfg(feature = "unittests")]
impl<W: Copy, T: Copy, const REQUIRE_CUSTOM: i32, U: Copy, V: Copy>
    Call_2<StatusOr<TupleList<list<W, allocator<W>>>>, (), (), ()>
    for AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImpl1<
            T,
            REQUIRE_CUSTOM,
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            TupleList<list<W, allocator<W>>>,
        >,
    >
where
    InitTraversalContext<SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>>: rt::Destroy,
    StatusOr<list<W, allocator<W>>>: rt::Destroy,
    TupleOptional<
        optional_2<
            list<W, allocator<W>>,
            __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
        >,
    >: rt::Destroy,
    TupleList<list<W, allocator<W>>>: rt::Destroy,
    SequenceContainerOfImplBase<vector<U, allocator<U>>, V, list<W, allocator<W>>>: InitWithTraversalCtx<
            list<W, allocator<W>>,
            StatusOrData<list<W, allocator<W>>>,
            InitTraversalContext<SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>>,
            (),
        >,
    optional_2<
        list<W, allocator<W>>,
        __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
    >: Emplace<list<W, allocator<W>>, list<W, allocator<W>>>,
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut StatusOr<TupleList<list<W, allocator<W>>>>,
        this: *const Self,
        is: integral_constant<usize>,
    ) {
        AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImpl1<
                T,
                REQUIRE_CUSTOM,
                SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
                TupleList<list<W, allocator<W>>>,
            >,
        >::call(ret, this, is)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplModuleGraphSpec> as Call_2<StatusOr<TupleU8Tuple>, (), (), ()>: call(ret: *mut StatusOr<TupleU8Tuple>, this: *const Self, is: integral_constant<usize>) = AggregateOfImplInitWithTraversalCtxClosure_2::<AggregateOfImplModuleGraphSpec>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplI32InRangeImplWasmOpcode> as CallWith3I_3<StatusOr<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>>: call(ret: *mut StatusOr<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>, this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = AggregateOfImplInitWithTraversalCtxClosure_2::<AggregateOfImplI32InRangeImplWasmOpcode>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplFloat32> as CallWithIsAndIs<StatusOr<tuple::tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>>: call(ret: *mut StatusOr<tuple::tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>, this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>) = AggregateOfImplInitWithTraversalCtxClosure_2::<AggregateOfImplFloat32>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplWasmOpcodeElementOfImplSimd128> as CallWithIsAnd10Is<StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>>: call(ret: *mut StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>, this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>, is_5: integral_constant<usize>, is_6: integral_constant<usize>, is_7: integral_constant<usize>, is_8: integral_constant<usize>, is_9: integral_constant<usize>, is_10: integral_constant<usize>, is_11: integral_constant<usize>, is_12: integral_constant<usize>) = AggregateOfImplInitWithTraversalCtxClosure_2::<AggregateOfImplWasmOpcodeElementOfImplSimd128>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode> as CallWithIsAnd7Is<StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>>: call(ret: *mut StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>, this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>, is_5: integral_constant<usize>, is_6: integral_constant<usize>, is_7: integral_constant<usize>, is_8: integral_constant<usize>, is_9: integral_constant<usize>) = AggregateOfImplInitWithTraversalCtxClosure_2::<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode>::call);

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy, Inner0: Copy, Inner1: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>
    CallWithIs<StatusOr<U>, W, X, Y, Z, T2, T2_2>
    for AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
    >
where
    InitTraversalContext<Inner0>: rt::Destroy,
    StatusOr<W, Y>: rt::Destroy + Ok + Status,
    InitTraversalContext<Inner1>: rt::Destroy,
    StatusOr<X, T2>: rt::Destroy + Ok + Status,
    __tuple_leaf<0, optional<W>>: tuple::New,
    __tuple_leaf<1, optional<X>>: tuple::New,
    DomainBase<Inner0, Z, W, vector<W, allocator<W>>, vector<Z, allocator<Z>>>:
        InitWithTraversalCtx<W, Y, InitTraversalContext<Inner0>, ()>,
    *mut V: Get<*mut Inner0, 0, Inner0, Inner1> + Get<*mut Inner1, 1, Inner0, Inner1>,
    OperatorBase<W>: Deref<W>,
    DomainBase<Inner1, T2_2, X, vector<X, allocator<X>>, vector<T2_2, allocator<T2_2>>>:
        InitWithTraversalCtx<X, T2, InitTraversalContext<Inner1>, ()>,
    OperatorBase<X>: Deref<X>,
    U: NewWith2U<W, X>,
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut StatusOr<U>,
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
    ) {
        AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
        >::call_usize_2::<W, X, Y, Z, T2, T2_2>(ret, this, is, is_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplDriverActionSpec> as CallWithIsAndIs<StatusOr<TupleU8ListTupleU8>>: call(ret: *mut StatusOr<TupleU8ListTupleU8>, this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>) = AggregateOfImplInitWithTraversalCtxClosure_2::<AggregateOfImplDriverActionSpec>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplU8InRangeImplSourceModuleSpec> as CallWithIsAnd3Is<StatusOr<TupleU8ListU8>>: call(ret: *mut StatusOr<TupleU8ListU8>, this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>, is_5: integral_constant<usize>) = AggregateOfImplInitWithTraversalCtxClosure_2::<AggregateOfImplU8InRangeImplSourceModuleSpec>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplOpKind> as CallWith3I_3<StatusOrElementOfImplCorpusTypeTupleElementOfImplCorpusType>: call(ret: *mut StatusOrElementOfImplCorpusTypeTupleElementOfImplCorpusType, this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = AggregateOfImplInitWithTraversalCtxClosure_2::<AggregateOfImplOpKind>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplU8ArbitraryImpl> as CallWithIsAndIs<StatusOr<tuple::tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>>: call(ret: *mut StatusOr<tuple::tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>, this: *const Self, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>) = AggregateOfImplInitWithTraversalCtxClosure_2::<AggregateOfImplU8ArbitraryImpl>::call);

pub trait Deref<T>: Sized {
    unsafe fn deref(this: *mut Self) -> *mut T;
}

pub trait Ok: Sized {
    unsafe fn ok(this: *const Self) -> bool;
}

pub trait Status: Sized {
    unsafe fn status(ret: *mut status::Status, this: *mut Self);
}

#[cfg(feature = "unittests")]
pub trait InitWithTraversalCtxValue<T, U, V>: Sized {
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<T>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    );
}

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitWithTraversalCtxClosureEdgeKind = AggregateOfImplInitWithTraversalCtxClosure<
    AggregateOfImplU8,
    TupleOptionalOptional_3<optional<u8>, optional<usize>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitWithTraversalCtxClosureNo = AggregateOfImplInitWithTraversalCtxClosure<
    AggregateOfImplSimd128DomainSimd128Domain,
    tuple_4<OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitWithTraversalCtxClosureSimd128 = AggregateOfImplInitWithTraversalCtxClosure<
    AggregateOfImplSimd128DomainSimd128,
    tuple::tuple<OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitWithTraversalCtxClosureBool = AggregateOfImplInitWithTraversalCtxClosure<
    AggregateOfImplSubType,
    TupleOptionalOptional_2<OptionalVariantTuple, optional<usize>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitWithTraversalCtxClosurePatternNodeU16 = AggregateOfImplInitWithTraversalCtxClosure<
    AggregateOfImplU16,
    tuple::tuple<OptionalASTNode, OptionalCopyableAny, OptionalCopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitWithTraversalCtxClosureWasmOpcode = AggregateOfImplInitWithTraversalCtxClosure<
    AggregateOfImplFloat32,
    tuple::tuple<optional<usize>, OptionalCopyableAny, OptionalCopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitWithTraversalCtxClosureSourceModuleSpec = AggregateOfImplInitWithTraversalCtxClosure<
    AggregateOfImplDriverActionSpec,
    tuple::tuple<OptionalU8ListTuple, OptionalElementOfImplCorpusTypeList, OptionalElementOfImplCorpusTypeListU8>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitWithTraversalCtxClosureU8 = AggregateOfImplInitWithTraversalCtxClosure<
    AggregateOfImplDriverActionKind,
    TupleOptionalOptional_3<optional<usize>, optional<u8>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitWithTraversalCtxClosureI32 = AggregateOfImplInitWithTraversalCtxClosure<
    AggregateOfImplI32Vector,
    TupleOptionalOptional_2<OptionalI32Vector, optional<i32>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitWithTraversalCtxClosurePatternNodeU8 = AggregateOfImplInitWithTraversalCtxClosure<
    AggregateOfImplU8Domain,
    tuple::tuple<OptionalASTNode, OptionalCopyableAny, OptionalCopyableAny>,
>;

#[cfg(feature = "unittests")]
pub trait InitWithTraversalCtx<T, U, V, W>: Sized {
    unsafe fn init_with_traversal_ctx(ret: *mut StatusOr<T, U>, this: *mut Self, prng: BitGenRef, ctx: *mut V);
}

#[cfg(feature = "unittests")]
pub trait NewWithOther<OtherDomain>: Sized {
    unsafe fn new(other: *const InitTraversalContext<OtherDomain>) -> Self;
}

pub trait Emplace<_Tp, _Args0>: Sized {
    unsafe fn emplace(this: *mut Self, __args: *mut _Tp) -> *mut _Tp;
}

pub trait GetWasmOpcode<T, const IP: usize, const N: usize>: Sized {
    unsafe fn get(__t: Self) -> *mut T;
}

pub trait GetWasmOpcode_2<T, const IP: usize, const N: usize>: Sized {
    unsafe fn get(__t: Self) -> *mut T;
}

pub trait GetU8<_Tp0, const IP: usize>: Sized {
    unsafe fn get(__t: Self) -> *mut _Tp0;
}

pub trait GetEdgeSpec<T, const IP: usize, const N: usize>: Sized {
    unsafe fn get(__t: Self) -> *mut T;
}

#[cfg(not(feature = "libv8.so"))]
pub trait BindAggregateList<T>: Sized {
    unsafe fn bind_aggregate(value: Self, p2: integral_constant<i32>) -> tuple_1_2<*mut T>;
}

pub trait BindAggregateI32<T, U>: Sized {
    unsafe fn bind_aggregate(value: Self, p2: integral_constant<i32>) -> tuple_2<*mut T, *mut U>;
}

pub trait BindAggregateMut<T, U, V, W>: Sized {
    unsafe fn bind_aggregate(value: Self, p2: integral_constant<i32>) -> tuple_4<*mut T, *mut U, *mut V, *mut W>;
}

#[cfg(feature = "unittests")]
impl<
    U: Copy,
    T: Copy,
    const REQUIRE_CUSTOM: i32,
    Inner0: Copy,
    Inner1: Copy,
    Inner2: Copy,
    Inner3: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
> Mutate<U, V, W, X, Y, false> for AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>
where
    *mut U: BindAggregateMut<V, W, X, Y>,
    SwitchClosure<4, AggregateOfImplMutateClosure<Self, tuple_4<*mut V, *mut W, *mut X, *mut Y>>>: CallWith3I<
        *const Option<unsafe fn(*mut AggregateOfImplMutateClosure<Self, tuple_4<*mut V, *mut W, *mut X, *mut Y>>)>,
    >,
{
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut U,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        AggregateOfImpl4::<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>::mutate::<V, W, X, Y>(
            this,
            val,
            prng,
            metadata,
            only_shrink,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8InRangeImplU8 as Mutate<array<u8, 16>, (), (), (), (), false>: mutate(this: *mut Self, val: *mut array<u8, 16>, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, V: Copy, W: Copy, X: Copy>
    Mutate<U, W, X, (), (), false> for AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>
where
    *mut U: BindAggregateI32<W, X>,
    SwitchClosure<2, AggregateOfImplMutateClosure<Self, tuple_2<*mut W, *mut X>>>: CallWithI<
            *const Option<unsafe fn(*mut AggregateOfImplMutateClosure<Self, tuple_2<*mut W, *mut X>>)>,
            (),
            (),
            (),
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut U,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        AggregateOfImpl::<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>::mutate::<W, X>(
            this,
            val,
            prng,
            metadata,
            only_shrink,
        )
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, V: Copy, W: Copy, T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy>
    Mutate<tuple::tuple<U, V, W>, (), (), (), (), false>
    for AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>
where
    SwitchClosure<3, AggregateOfImplMutateClosure<Self, tuple::tuple<*mut U, *mut V, *mut W>>>: CallWith2I<
        *const Option<unsafe fn(*mut AggregateOfImplMutateClosure<Self, tuple::tuple<*mut U, *mut V, *mut W>>)>,
    >,
{
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut tuple::tuple<U, V, W>,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        AggregateOfImpl3::<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>::mutate(
            this,
            val,
            prng,
            metadata,
            only_shrink,
        )
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, V: Copy, W: Copy> Mutate<U, W, (), (), (), false>
    for AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>
where
    *mut U: BindAggregateList<W>,
    SwitchClosure<1, AggregateOfImplMutateClosure<Self, tuple_1_2<*mut W>>>:
        meta::Call<*const Option<unsafe fn(*mut AggregateOfImplMutateClosure<Self, tuple_1_2<*mut W>>)>, (), ()>,
{
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut U,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        AggregateOfImpl1::<T, REQUIRE_CUSTOM, Inner0, U, V>::mutate::<W>(this, val, prng, metadata, only_shrink)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplWasmOpcodeElementOfImplSimd128 as Mutate<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, (), (), (), (), false>: mutate(this: *mut Self, val: *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplWasmOpcodeElementOfImplWasmOpcode as Mutate<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny, (), (), (), (), false>: mutate(this: *mut Self, val: *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8InRangeImplSourceModuleSpec as Mutate<TupleU8ListU8, (), (), (), (), false>: mutate(this: *mut Self, val: *mut TupleU8ListU8, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);

#[cfg(feature = "unittests")]
pub trait Mutate<T, U, V, W, X, const N: bool>: Sized {
    unsafe fn mutate(this: *mut Self, val: *mut T, prng: BitGenRef, p3: *const MutationMetadata, only_shrink: bool);
}

#[cfg(feature = "unittests")]
pub type AggregateOfImplMutateClosureModule =
    AggregateOfImplMutateClosure<AggregateOfImplModule, tuple_1_2<*mut list<CopyableAny, allocator<CopyableAny>>>>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplMutateClosureSimd128Domain = AggregateOfImplMutateClosure<
    AggregateOfImplSimd128DomainSimd128Domain,
    tuple_4<*mut CopyableAny, *mut CopyableAny, *mut CopyableAny, *mut CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplMutateClosureThenSettleKind = AggregateOfImplMutateClosure<
    AggregateOfImplU8ArbitraryImpl,
    tuple::tuple<*mut ElementOfImplCorpusType, *mut ElementOfImplCorpusType, *mut u8>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplMutateClosureSimd128 = AggregateOfImplMutateClosure<
    AggregateOfImplSimd128DomainSimd128,
    tuple::tuple<*mut CopyableAny, *mut CopyableAny, *mut CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplMutateClosureRecursionGroup = AggregateOfImplMutateClosure<
    AggregateOfImplRecursionGroup,
    tuple_1_2<*mut list<VariantVariant, allocator<VariantVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplMutateClosureConstructorOfClosure = AggregateOfImplMutateClosure<
    AggregateOfImplConstructorOfClosure,
    tuple_2<*mut variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, *mut bool>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplMutateClosureStringU16 =
    AggregateOfImplMutateClosure<AggregateOfImplU16, tuple::tuple<*mut ASTNode, *mut CopyableAny, *mut CopyableAny>>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplMutateClosureU8 = AggregateOfImplMutateClosure<
    AggregateOfImplOpKind,
    tuple_4<*mut ElementOfImplCorpusType, *mut ElementOfImplCorpusType, *mut ElementOfImplCorpusType, *mut u8>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplMutateClosureFuzzBinopOp = AggregateOfImplMutateClosure<
    AggregateOfImplSimd128DomainFuzzBinopOp,
    tuple_4<*mut ElementOfImplCorpusType, *mut ElementOfImplCorpusType, *mut CopyableAny, *mut CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplMutateClosureWasmOpcode = AggregateOfImplMutateClosure<
    AggregateOfImplFloat32,
    tuple::tuple<*mut ElementOfImplCorpusType, *mut CopyableAny, *mut CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplMutateClosureI32 =
    AggregateOfImplMutateClosure<AggregateOfImplI32ArbitraryImpl, tuple_4<*mut i32, *mut i32, *mut i32, *mut i32>>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplMutateClosureFieldType = AggregateOfImplMutateClosure<
    AggregateOfImplFieldType,
    tuple_1_2<
        *mut list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplMutateClosureStringU8 = AggregateOfImplMutateClosure<
    AggregateOfImplU8Domain,
    tuple::tuple<*mut ASTNode, *mut CopyableAny, *mut CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub trait MutateCopyableAny<T, U, V, const N: bool, const M: usize>: Sized {
    unsafe fn mutate(
        this: *mut Self,
        val: *mut T,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    );
}

pub trait GetTupleMut<T, const IP: usize>: Sized {
    unsafe fn get(__t: Self) -> T;
}

pub trait GetTupleMut_3<T, const IP: usize>: Sized {
    unsafe fn get(__t: Self) -> T;
}

pub trait GetElementOfImplCorpusTypeMut<T, const IP: usize>: Sized {
    unsafe fn get(__t: Self) -> T;
}

pub trait GetU8Tuple<T, const IP: usize>: Sized {
    unsafe fn get(__t: Self) -> T;
}

pub trait GetMut<T, const IP: usize, _Tp0, _Tp1>: Sized {
    unsafe fn get(__t: Self) -> *mut T;
}

#[cfg(feature = "unittests")]
impl<
    T: Copy,
    const REQUIRE_CUSTOM: i32,
    Inner0: Copy,
    Inner1: Copy,
    Inner2: Copy,
    Inner3: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    const N: usize,
    const M: usize,
> Call_7<Z, T2, T2_2, N, M, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), ()>
    for AggregateOfImplMutateClosure<
        AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>,
        tuple_4<*mut V, *mut W, *mut X, *mut Y>,
    >
where
    Z: Mutate<T2, T2_2, T2_2, T2_2, T2_2, false>,
    *mut tuple_4<Inner0, Inner1, Inner2, Inner3>: template_utils::Get<*mut Z, N, Inner0, Inner1, Inner2, Inner3, M>,
    *mut tuple_4<*mut V, *mut W, *mut X, *mut Y>: GetTupleMut<*mut T2, N>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        AggregateOfImplMutateClosure::<
            AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>,
            tuple_4<*mut V, *mut W, *mut X, *mut Y>,
        >::call::<Z, T2, T2_2, N, M>(this, i)
    }
}

#[cfg(feature = "unittests")]
impl<
    T: Copy,
    const REQUIRE_CUSTOM: i32,
    Inner0: Copy,
    Inner1: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    const N: usize,
> Call_4<Y, Z, (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), N>
    for AggregateOfImplMutateClosure<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>, tuple_2<*mut W, *mut X>>
where
    Y: Mutate<Z, (), (), (), (), false>,
    *mut V: Get<*mut Y, N, Inner0, Inner1>,
    *mut tuple_2<*mut W, *mut X>: GetMut<Z, N, *mut W, *mut X>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        AggregateOfImplMutateClosure::<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>, tuple_2<*mut W, *mut X>>::call::<Y, Z, N>(this, i)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy>
    Call_6<(), (), (), (), 0, (), (), (), 0>
    for AggregateOfImplMutateClosure<
        AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
        tuple::tuple<*mut U, *mut V, *mut W>,
    >
where
    Inner0: Mutate<U, (), (), (), (), false>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        AggregateOfImplMutateClosure::<
            AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
            tuple::tuple<*mut U, *mut V, *mut W>,
        >::call(this, i)
    }
}

pub trait BindAggregate<T>: Sized {
    unsafe fn bind_aggregate(value: Self, p2: integral_constant<i32>) -> T;
}

#[cfg(not(feature = "libv8.so"))]
pub trait BindAggregateElementOfImplCorpusType<T, U>: Sized {
    unsafe fn bind_aggregate(value: Self, p2: integral_constant<i32>) -> tuple_2_2<*const T, *const U>;
}

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, V: Copy, W: Copy, X: Copy>
    UpdateMemoryDictionary<U, W, X> for AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>
where
    *const U: BindAggregate<tuple_2_2<*const W, *const X>>,
{
    #[inline(always)]
    unsafe fn update_memory_dictionary(this: *mut Self, val: *const U, cmp_tables: *const TablesOfRecentCompares) {
        AggregateOfImpl::<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>::update_memory_dictionary::<W, X>(
            this, val, cmp_tables,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplDriverActionSpec as UpdateMemoryDictionary<TupleU8ListTupleU8, (), ()>: update_memory_dictionary(this: *mut Self, val: *const TupleU8ListTupleU8, cmp_tables: *const TablesOfRecentCompares) = Self::update_memory_dictionary);

#[cfg(feature = "unittests")]
pub trait UpdateMemoryDictionary<T, U, V>: Sized {
    unsafe fn update_memory_dictionary(
        this: *mut Self,
        corpus_value: *const T,
        cmp_tables: *const TablesOfRecentCompares,
    );
}

#[cfg(feature = "unittests")]
pub type UpdateMemoryDictionaryClosureModule =
    UpdateMemoryDictionaryClosure<AggregateOfImplModule, tuple_1<*const list<CopyableAny, allocator<CopyableAny>>>>;

#[cfg(feature = "unittests")]
pub type UpdateMemoryDictionaryClosureSimd128Domain = UpdateMemoryDictionaryClosure<
    AggregateOfImplSimd128DomainSimd128Domain,
    tuple_4<*const CopyableAny, *const CopyableAny, *const CopyableAny, *const CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type UpdateMemoryDictionaryClosureThenSettleKind = UpdateMemoryDictionaryClosure<
    AggregateOfImplU8ArbitraryImpl,
    tuple::tuple<*const ElementOfImplCorpusType, *const ElementOfImplCorpusType, *const u8>,
>;

#[cfg(feature = "unittests")]
pub type UpdateMemoryDictionaryClosureSimd128 = UpdateMemoryDictionaryClosure<
    AggregateOfImplSimd128DomainSimd128,
    tuple::tuple<*const CopyableAny, *const CopyableAny, *const CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type UpdateMemoryDictionaryClosureRecursionGroup = UpdateMemoryDictionaryClosure<
    AggregateOfImplRecursionGroup,
    tuple_1<*const list<VariantVariant, allocator<VariantVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type UpdateMemoryDictionaryClosureConstructorOfClosure = UpdateMemoryDictionaryClosure<
    AggregateOfImplConstructorOfClosure,
    tuple_2_2<*const variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, *const bool>,
>;

#[cfg(feature = "unittests")]
pub type UpdateMemoryDictionaryClosureStringU16 = UpdateMemoryDictionaryClosure<
    AggregateOfImplU16,
    tuple::tuple<*const ASTNode, *const CopyableAny, *const CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type UpdateMemoryDictionaryClosureU8 = UpdateMemoryDictionaryClosure<
    AggregateOfImplOpKind,
    tuple_4<*const ElementOfImplCorpusType, *const ElementOfImplCorpusType, *const ElementOfImplCorpusType, *const u8>,
>;

#[cfg(feature = "unittests")]
pub type UpdateMemoryDictionaryClosureFuzzBinopOp = UpdateMemoryDictionaryClosure<
    AggregateOfImplSimd128DomainFuzzBinopOp,
    tuple_4<*const ElementOfImplCorpusType, *const ElementOfImplCorpusType, *const CopyableAny, *const CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type UpdateMemoryDictionaryClosureWasmOpcode = UpdateMemoryDictionaryClosure<
    AggregateOfImplFloat32,
    tuple::tuple<*const ElementOfImplCorpusType, *const CopyableAny, *const CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type UpdateMemoryDictionaryClosureI32 = UpdateMemoryDictionaryClosure<
    AggregateOfImplI32ArbitraryImpl,
    tuple_4<*const i32, *const i32, *const i32, *const i32>,
>;

#[cfg(feature = "unittests")]
pub type UpdateMemoryDictionaryClosureFieldType = UpdateMemoryDictionaryClosure<
    AggregateOfImplFieldType,
    tuple_1<
        *const list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type UpdateMemoryDictionaryClosureStringU8 = UpdateMemoryDictionaryClosure<
    AggregateOfImplU8Domain,
    tuple::tuple<*const ASTNode, *const CopyableAny, *const CopyableAny>,
>;

pub trait GetTupleMut_2<T, const IP: usize>: Sized {
    unsafe fn get(__t: Self) -> *const T;
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, U: Copy, V: Copy, const N: usize>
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
        N,
        0,
    >
    for UpdateMemoryDictionaryClosure<
        AggregateOfImpl4<array<T, 4>, { RequireCustomCorpusType::No as i32 }, Inner0, Inner0, Inner0, Inner0, U>,
        tuple_4<*const V, *const V, *const V, *const V>,
    >
where
    Inner0: UpdateMemoryDictionary<V, (), ()>,
    *mut tuple_4<Inner0, Inner0, Inner0, Inner0>: template_utils::Get<*mut Inner0, 0, Inner0, Inner0, Inner0, Inner0, 0>
        + template_utils::Get<*mut Inner0, 1, Inner0, Inner0, Inner0, Inner0, 0>
        + template_utils::Get<*mut Inner0, 2, Inner0, Inner0, Inner0, Inner0, 0>
        + template_utils::Get<*mut Inner0, 3, Inner0, Inner0, Inner0, Inner0, N>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        UpdateMemoryDictionaryClosure::<
            AggregateOfImpl4<array<T, 4>, { RequireCustomCorpusType::No as i32 }, Inner0, Inner0, Inner0, Inner0, U>,
            tuple_4<*const V, *const V, *const V, *const V>,
        >::call::<N>(this, i, i_2, i_3, i_4)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UpdateMemoryDictionaryClosure<AggregateOfImplU8InRangeImplU8, tuple_16<*const u8>> as CallWith15I: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>, i_6: integral_constant<usize>, i_7: integral_constant<usize>, i_8: integral_constant<usize>, i_9: integral_constant<usize>, i_10: integral_constant<usize>, i_11: integral_constant<usize>, i_12: integral_constant<usize>, i_13: integral_constant<usize>, i_14: integral_constant<usize>, i_15: integral_constant<usize>, i_16: integral_constant<usize>) = UpdateMemoryDictionaryClosure::<AggregateOfImplU8InRangeImplU8, tuple_16<*const u8>>::call);
#[cfg(feature = "unittests")]
rt::forward!(UpdateMemoryDictionaryClosure<AggregateOfImplU8SequenceContainerOfImplBool, TupleI32I32> as CallWith3I_2<(), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0, 0>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = UpdateMemoryDictionaryClosure::<AggregateOfImplU8SequenceContainerOfImplBool, TupleI32I32>::call);
#[cfg(feature = "unittests")]
rt::forward!(UpdateMemoryDictionaryClosure<AggregateOfImplI32InRangeImplSimd128, TupleCopyableAnyTuple> as CallWith3I_2<(), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0, 0>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = UpdateMemoryDictionaryClosure::<AggregateOfImplI32InRangeImplSimd128, TupleCopyableAnyTuple>::call);
#[cfg(feature = "unittests")]
rt::forward!(UpdateMemoryDictionaryClosure<AggregateOfImplI32InRangeImplWasmOpcode, TupleElementOfImplCorpusTypeCopyableAnyTuple> as CallWith3I_2<(), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0, 0>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = UpdateMemoryDictionaryClosure::<AggregateOfImplI32InRangeImplWasmOpcode, TupleElementOfImplCorpusTypeCopyableAnyTuple>::call);

#[cfg(feature = "unittests")]
impl<
    T: Copy,
    const REQUIRE_CUSTOM: i32,
    Inner0: Copy,
    Inner1: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    const N: usize,
>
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
        N,
    >
    for UpdateMemoryDictionaryClosure<
        AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>,
        tuple_2_2<*const W, *const X>,
    >
where
    Y: UpdateMemoryDictionary<Z, (), ()>,
    *mut V: Get<*mut Y, N, Inner0, Inner1>,
    *mut tuple_2_2<*const W, *const X>: GetTupleMut_2<Z, N>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        UpdateMemoryDictionaryClosure::<
            AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>,
            tuple_2_2<*const W, *const X>,
        >::call::<Y, Z, N>(this, i, i_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UpdateMemoryDictionaryClosure<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8> as CallWith11I: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>, i_6: integral_constant<usize>, i_7: integral_constant<usize>, i_8: integral_constant<usize>, i_9: integral_constant<usize>, i_10: integral_constant<usize>, i_11: integral_constant<usize>, i_12: integral_constant<usize>) = UpdateMemoryDictionaryClosure::<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8>::call);
#[cfg(feature = "unittests")]
rt::forward!(UpdateMemoryDictionaryClosure<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleElementOfImplCorpusTypeElementOfImplCorpusType> as CallWith8I: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>, i_6: integral_constant<usize>, i_7: integral_constant<usize>, i_8: integral_constant<usize>, i_9: integral_constant<usize>) = UpdateMemoryDictionaryClosure::<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleElementOfImplCorpusTypeElementOfImplCorpusType>::call);
#[cfg(feature = "unittests")]
rt::forward!(UpdateMemoryDictionaryClosure<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleU8List> as CallWith4I: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>) = UpdateMemoryDictionaryClosure::<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleU8List>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32ArbitraryImpl as GetPrinter<AggregatePrinter<AggregateOfImplI32ArbitraryImpl, TupleI32ArbitraryImplI32ArbitraryImpl>>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplI32ArbitraryImpl, TupleI32ArbitraryImplI32ArbitraryImpl> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8InRangeImplU8 as GetPrinter<AggregatePrinter<AggregateOfImplU8InRangeImplU8, tuple_16<InRangeImpl<u8>>>>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplU8InRangeImplU8, tuple_16<InRangeImpl<u8>>> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSimd128 as GetPrinter<AggregatePrinter<AggregateOfImplSimd128, TupleSimd128Domain>>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplSimd128, TupleSimd128Domain> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSimd128DomainSimd128 as GetPrinter<AggregatePrinter<AggregateOfImplSimd128DomainSimd128, TupleSimd128DomainDomain>>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplSimd128DomainSimd128, TupleSimd128DomainDomain> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSimd128DomainSimd128Domain as GetPrinter<AggregatePrinter<AggregateOfImplSimd128DomainSimd128Domain, TupleSimd128DomainDomainDomain>>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplSimd128DomainSimd128Domain, TupleSimd128DomainDomainDomain> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplStringValue as GetPrinter<AggregatePrinter<AggregateOfImplStringValue, TupleStringArbitraryImplValue>>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplStringValue, TupleStringArbitraryImplValue> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8SequenceContainerOfImplBool as GetPrinter<AggregatePrinter<AggregateOfImplU8SequenceContainerOfImplBool, TupleI32ArbitraryImplBool>>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplU8SequenceContainerOfImplBool, TupleI32ArbitraryImplBool> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8SequenceContainerOfImplI32 as GetPrinter<AggregatePrinter<AggregateOfImplU8SequenceContainerOfImplI32, TupleI32ArbitraryImplI32>>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplU8SequenceContainerOfImplI32, TupleI32ArbitraryImplI32> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32 as GetPrinter_3<TupleInRangeImpl<InRangeImpl<i32>>>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplI32, TupleInRangeImpl<InRangeImpl<i32>>> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32InRangeImplSimd128 as GetPrinter<AggregatePrinter<AggregateOfImplI32InRangeImplSimd128, TupleSimd128AggregateOfImpl>>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplI32InRangeImplSimd128, TupleSimd128AggregateOfImpl> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32Set as GetPrinter<AggregatePrinter<AggregateOfImplI32Set, TupleI32SetAssociativeContainerOfImpl>>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplI32Set, TupleI32SetAssociativeContainerOfImpl> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplStringStringSequenceContainerOfImpl as GetPrinter<AggregatePrinter<AggregateOfImplStringStringSequenceContainerOfImpl, TupleSequenceContainerOfImpl<SequenceContainerOfImplI8InRangeImpl>>>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplStringStringSequenceContainerOfImpl, TupleSequenceContainerOfImpl<SequenceContainerOfImplI8InRangeImpl>> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8Domain as GetPrinter<AggregatePrinter<AggregateOfImplU8Domain, TuplePatternNodeU8>>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplU8Domain, TuplePatternNodeU8> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU16 as GetPrinter<AggregatePrinter<AggregateOfImplU16, TuplePatternNodeU16>>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplU16, TuplePatternNodeU16> = Self::get_printer);

#[cfg(feature = "unittests")]
impl<Inner0: Copy, T: Copy, U: Copy>
    GetPrinter<
        AggregatePrinter<
            AggregateOfImpl1<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, Inner0, T, U>,
            U,
        >,
    > for AggregateOfImpl1<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, Inner0, T, U>
{
    #[inline(always)]
    unsafe fn get_printer(
        this: *const Self,
    ) -> AggregatePrinter<
        AggregateOfImpl1<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, Inner0, T, U>,
        U,
    > {
        AggregateOfImpl1::<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, Inner0, T, U>::get_printer(
            this,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32Vector as GetPrinter_2<TupleI32VectorSequenceContainerOfImpl>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplI32Vector, TupleI32VectorSequenceContainerOfImpl> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplModule as GetPrinter<AggregatePrinter<AggregateOfImplModule, TupleVector<SequenceContainerOfImplModule>>>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplModule, TupleVector<SequenceContainerOfImplModule>> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplModuleGraphSpec as GetPrinter<AggregatePrinter<AggregateOfImplModuleGraphSpec, TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>>>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplModuleGraphSpec, TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32InRangeImplWasmOpcode as GetPrinter<AggregatePrinter<AggregateOfImplI32InRangeImplWasmOpcode, TupleWasmOpcodeElementOfImplBool>>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplI32InRangeImplWasmOpcode, TupleWasmOpcodeElementOfImplBool> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSimd128DomainFuzzBinopOp as GetPrinter<AggregatePrinter<AggregateOfImplSimd128DomainFuzzBinopOp, TupleWasmOpcodeElementOfImplFuzzBinopOp>>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplSimd128DomainFuzzBinopOp, TupleWasmOpcodeElementOfImplFuzzBinopOp> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplWasmOpcodeElementOfImplSimd128 as GetPrinter<AggregatePrinter<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeElementOfImplSimd128>>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeElementOfImplSimd128> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplWasmOpcodeElementOfImplWasmOpcode as GetPrinter<AggregatePrinter<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl>>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplDriverActionKind as GetPrinter<AggregatePrinterDriverActionSpec>: get_printer(this: *const Self) -> AggregatePrinterDriverActionSpec = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8 as GetPrinter<AggregatePrinter<AggregateOfImplU8, TupleU8ArbitraryImpl>>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplU8, TupleU8ArbitraryImpl> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplDriverActionSpec as GetPrinter<AggregatePrinterModuleGraphSpec>: get_printer(this: *const Self) -> AggregatePrinterModuleGraphSpec = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8InRangeImplSourceModuleSpec as GetPrinter<AggregatePrinter<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleEdgeSpecSequenceContainerOfImpl>>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleEdgeSpecSequenceContainerOfImpl> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplOpKind as GetPrinter<AggregatePrinter<AggregateOfImplOpKind, TupleWrapperKind>>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplOpKind, TupleWrapperKind> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8ArbitraryImpl as GetPrinter<AggregatePrinter<AggregateOfImplU8ArbitraryImpl, TupleThenSettleKind>>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplU8ArbitraryImpl, TupleThenSettleKind> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplYes as GetPrinter<AggregatePrinter<AggregateOfImplYes, TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>>>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplYes, TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplConstructorOfClosure as GetPrinter_2<TupleConstructorOfClosureOneOfImpl>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplConstructorOfClosure, TupleConstructorOfClosureOneOfImpl> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValType as GetPrinter<AggregatePrinter<AggregateOfImplValType, TupleSequenceContainerOfImpl<SequenceContainerOfImplConstructorOfClosureValType>>>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplValType, TupleSequenceContainerOfImpl<SequenceContainerOfImplConstructorOfClosureValType>> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplRecursionGroup as GetPrinter<AggregatePrinter<AggregateOfImplRecursionGroup, TupleVector<SequenceContainerOfImplRecursionGroup>>>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplRecursionGroup, TupleVector<SequenceContainerOfImplRecursionGroup>> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImpl_2 as GetPrinter_3<TupleValueTypeElementOfImpl>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImpl_2, TupleValueTypeElementOfImpl> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSubType as GetPrinter_2<TupleSubTypeSequenceContainerOfImpl>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplSubType, TupleSubTypeSequenceContainerOfImpl> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFieldType as GetPrinter<AggregatePrinter<AggregateOfImplFieldType, TupleVector<SequenceContainerOfImplFieldType>>>: get_printer(this: *const Self) -> AggregatePrinter<AggregateOfImplFieldType, TupleVector<SequenceContainerOfImplFieldType>> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32ArbitraryImpl as GetValueElementOfImplCorpusType<array<i32, 4>, array<i32, 4>>: get_value(this: *const Self, value: array<i32, 4>) -> array<i32, 4> = Self::get_value_i32_array);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8InRangeImplU8 as GetValueElementOfImplCorpusType<array<u8, 16>, array<u8, 16>>: get_value(this: *const Self, value: array<u8, 16>) -> array<u8, 16> = Self::get_value);

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, V: Copy>
    container_of_impl::GetValue<U, T, ()> for AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>
where
    AggregateOfImplGetValueClosure<Self, U>: CallWithI<T, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn get_value(this: *const Self, value: *const U) -> T {
        AggregateOfImpl::<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>::get_value_2(this, value)
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, V: Copy, W: Copy, T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy>
    container_of_impl::GetValue<tuple::tuple<U, V, W>, T, ()>
    for AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>
where
    AggregateOfImplGetValueClosure<Self, tuple::tuple<U, V, W>>: CallWith2I<T>,
{
    #[inline(always)]
    unsafe fn get_value(this: *const Self, value: *const tuple::tuple<U, V, W>) -> T {
        AggregateOfImpl3::<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>::get_value(this, value)
    }
}

#[cfg(feature = "unittests")]
impl<
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    T: Copy,
    const REQUIRE_CUSTOM: i32,
    Inner0: Copy,
    Inner1: Copy,
    Inner2: Copy,
    Inner3: Copy,
> container_of_impl::GetValue<tuple_4<U, V, W, X>, T, ()>
    for AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, tuple_4<U, V, W, X>>
where
    AggregateOfImplGetValueClosure<Self, tuple_4<U, V, W, X>>: CallWith3I<T>,
{
    #[inline(always)]
    unsafe fn get_value(this: *const Self, value: *const tuple_4<U, V, W, X>) -> T {
        AggregateOfImpl4::<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, tuple_4<U, V, W, X>>::get_value(
            this, value,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplStringValue as GetValue<pair<string, Value>, TupleStringBasicStringCopyableAny, ()>: get_value(ret: *mut pair<string, Value>, this: *const Self, value: *const TupleStringBasicStringCopyableAny) = Self::get_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32Set as GetValue<TupleI32Set, TupleListList<list<i32, allocator<i32>>>, ()>: get_value(ret: *mut TupleI32Set, this: *const Self, value: *const TupleListList<list<i32, allocator<i32>>>) = Self::get_value);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy> GetValue<T, U, ()>
    for AggregateOfImpl<
        T,
        { RequireCustomCorpusType::Yes as i32 },
        SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<X, allocator<X>>>,
        Y,
        U,
        Z,
    >
where
    AggregateOfImplGetValueClosure<Self, U>: CallWithIs<T, (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn get_value(ret: *mut T, this: *const Self, value: *const U) {
        AggregateOfImpl::<
            T,
            { RequireCustomCorpusType::Yes as i32 },
            SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<X, allocator<X>>>,
            Y,
            U,
            Z,
        >::get_value(ret, this, value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8SequenceContainerOfImplBool as GetValue<TupleI32I32U8Allocator, TupleI32I32U8Allocator, ()>: get_value(ret: *mut TupleI32I32U8Allocator, this: *const Self, value: *const TupleI32I32U8Allocator) = Self::get_value_i32_tuple);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8SequenceContainerOfImplI32 as GetValue<TupleI32I32U8, TupleI32I32U8, ()>: get_value(ret: *mut TupleI32I32U8, this: *const Self, value: *const TupleI32I32U8) = Self::get_value_i32);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32 as GetValueElementOfImplCorpusType<tuple_1_3, tuple_1_3>: get_value(this: *const Self, value: tuple_1_3) -> tuple_1_3 = Self::get_value_i32);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, Inner1: Copy, W: Copy> GetValue<T, T, ()>
    for AggregateOfImpl<
        T,
        { RequireCustomCorpusType::No as i32 },
        SequenceContainerOfImpl<
            U,
            InRangeImpl<V>,
            U,
            ContainerDictionary<U>,
            optional_2<
                DictionaryEntry<U>,
                __optional_move_base<DictionaryEntry<U>, __optional_destruct_base<DictionaryEntry<U>>>,
            >,
        >,
        Inner1,
        T,
        W,
    >
where
    T: NewWithZone<*const T, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn get_value(ret: *mut T, this: *const Self, value: *const T) {
        AggregateOfImpl::<
            T,
            { RequireCustomCorpusType::No as i32 },
            SequenceContainerOfImpl<
                U,
                InRangeImpl<V>,
                U,
                ContainerDictionary<U>,
                optional_2<
                    DictionaryEntry<U>,
                    __optional_move_base<DictionaryEntry<U>, __optional_destruct_base<DictionaryEntry<U>>>,
                >,
            >,
            Inner1,
            T,
            W,
        >::get_value_3(ret, this, value)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    GetValue<
        tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        tuple::tuple<ASTNode, CopyableAny, CopyableAny>,
        (),
    >
    for AggregateOfImpl3<
        tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        { RequireCustomCorpusType::No as i32 },
        InGrammarImpl,
        Domain<Flags<i32, i32, i32>>,
        Domain<vector<T, allocator<T>>>,
        ASTNode,
    >
where
    vector<T, allocator<T>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn get_value(
        ret: *mut tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        this: *const Self,
        value: *const tuple::tuple<ASTNode, CopyableAny, CopyableAny>,
    ) {
        <AggregateOfImpl3<
            tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >>::get_value_tuple(ret, this, value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplDriverActionSpec as GetValue<ModuleGraphSpec, TupleU8ListTupleU8, ()>: get_value(ret: *mut ModuleGraphSpec, this: *const Self, value: *const TupleU8ListTupleU8) = Self::get_value_tuple);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplStringStringBasicString as GetValue<TupleStringBasicStringI8, TupleStringBasicStringI8, ()>: get_value(ret: *mut TupleStringBasicStringI8, this: *const Self, value: *const TupleStringBasicStringI8) = Self::get_value_string);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFn as GetValue<TupleStringBasicStringI8, TupleTuple<TupleCopyableAny>, ()>: get_value(ret: *mut TupleStringBasicStringI8, this: *const Self, value: *const TupleTuple<TupleCopyableAny>) = Self::get_value::<string, TupleCopyableAny>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplModuleGraphSpec as GetValue<TupleModuleGraphSpec, TupleU8Tuple, ()>: get_value(ret: *mut TupleModuleGraphSpec, this: *const Self, value: *const TupleU8Tuple) = Self::get_value::<ModuleGraphSpec, TupleU8ListTupleU8>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy> GetValue<T, TupleList<list<U, allocator<U>>>, ()>
    for AggregateOfImpl1<
        T,
        { RequireCustomCorpusType::Yes as i32 },
        SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<U, allocator<U>>>,
        TupleList<list<U, allocator<U>>>,
    >
where
    AggregateOfImplGetValueClosure<Self, TupleList<list<U, allocator<U>>>>: Call_2<T, (), (), ()>,
{
    #[inline(always)]
    unsafe fn get_value(ret: *mut T, this: *const Self, value: *const TupleList<list<U, allocator<U>>>) {
        <AggregateOfImpl1<
            T,
            { RequireCustomCorpusType::Yes as i32 },
            SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<U, allocator<U>>>,
            TupleList<list<U, allocator<U>>>,
        >>::get_value::<(), ()>(ret, this, value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplModule as GetValue<TupleModule, TupleList<list<CopyableAny, allocator<CopyableAny>>>, ()>: get_value(ret: *mut TupleModule, this: *const Self, value: *const TupleList<list<CopyableAny, allocator<CopyableAny>>>) = Self::get_value_module);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSimd128DomainFuzzBinopOp as GetValue<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>, ()>: get_value(ret: *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, this: *const Self, value: *const tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>) = Self::get_value_wasm_opcode);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplWasmOpcodeElementOfImplSimd128 as container_of_impl::GetValue<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleWasmOpcodeSimd128Simd128, ()>: get_value(this: *const Self, value: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2) -> TupleWasmOpcodeSimd128Simd128 = Self::get_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplWasmOpcodeElementOfImplWasmOpcode as container_of_impl::GetValue<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny, TupleWasmOpcodeWasmOpcodeSimd128, ()>: get_value(this: *const Self, value: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny) -> TupleWasmOpcodeWasmOpcodeSimd128 = Self::get_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8InRangeImplSourceModuleSpec as GetValue<SourceModuleSpec, TupleU8ListU8, ()>: get_value(ret: *mut SourceModuleSpec, this: *const Self, value: *const TupleU8ListU8) = Self::get_value);

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy, Inner0: Copy, V: Copy> container_of_impl::GetValue<U, T, ()>
    for AggregateOfImpl1<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U, V>
where
    AggregateOfImplGetValueClosure<Self, U>: meta::Call<T, (), ()>,
{
    #[inline(always)]
    unsafe fn get_value(this: *const Self, value: *const U) -> T {
        AggregateOfImpl1::<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U, V>::get_value_tuple(this, value)
    }
}

#[cfg(not(feature = "libv8.so"))]
pub trait GetValue<T, U, V>: Sized {
    unsafe fn get_value(ret: *mut T, this: *const Self, v: *const U);
}

#[cfg(feature = "unittests")]
pub type AggregateOfImplGetValueClosureModule =
    AggregateOfImplGetValueClosure<AggregateOfImplModule, TupleList<list<CopyableAny, allocator<CopyableAny>>>>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplGetValueClosure4 = AggregateOfImplGetValueClosure<
    AggregateOfImplSimd128DomainSimd128Domain,
    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplGetValueClosureU8 = AggregateOfImplGetValueClosure<
    AggregateOfImplU8ArbitraryImpl,
    tuple::tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplGetValueClosureSimd128 = AggregateOfImplGetValueClosure<
    AggregateOfImplSimd128DomainSimd128,
    tuple::tuple<CopyableAny, CopyableAny, CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplGetValueClosureRecursionGroup = AggregateOfImplGetValueClosure<
    AggregateOfImplRecursionGroup,
    TupleList<list<VariantVariant, allocator<VariantVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplGetValueClosureU16 =
    AggregateOfImplGetValueClosure<AggregateOfImplU16, tuple::tuple<ASTNode, CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplGetValueClosureOpKind = AggregateOfImplGetValueClosure<
    AggregateOfImplOpKind,
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplGetValueClosureConstructorOfClosure = AggregateOfImplGetValueClosure<
    AggregateOfImplValType,
    TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplGetValueClosureWasmOpcode = AggregateOfImplGetValueClosure<
    AggregateOfImplSimd128DomainFuzzBinopOp,
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplGetValueClosureFloat32 = AggregateOfImplGetValueClosure<
    AggregateOfImplFloat32,
    tuple::tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplGetValueClosureFieldType = AggregateOfImplGetValueClosure<
    AggregateOfImplFieldType,
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplGetValueClosureU8Vector =
    AggregateOfImplGetValueClosure<AggregateOfImplU8Domain, tuple::tuple<ASTNode, CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplGetValueClosureI32 =
    AggregateOfImplGetValueClosure<AggregateOfImplI32Set, TupleListList<list<i32, allocator<i32>>>>;

#[cfg(not(feature = "libv8.so"))]
pub trait GetI32Array<_Tp0>: Sized {
    unsafe fn get(__t: Self) -> *const _Tp0;
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure<AggregateOfImplSimd128, TupleCopyableAnyCopyableAny> as CallWithI<array<Simd128, 2>, (), (), (), (), ()>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) -> array<Simd128, 2> = AggregateOfImplGetValueClosure::<AggregateOfImplSimd128, TupleCopyableAnyCopyableAny>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosureSimd128 as CallWith2I<array<Simd128, 3>>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) -> array<Simd128, 3> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure4 as CallWith3I<array<Simd128, 4>>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) -> array<Simd128, 4> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure<AggregateOfImplStringValue, TupleStringBasicStringCopyableAny> as CallWithIs<pair<string, Value>, (), (), (), (), (), ()>: call(ret: *mut pair<string, Value>, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) = AggregateOfImplGetValueClosure::<AggregateOfImplStringValue, TupleStringBasicStringCopyableAny>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure<AggregateOfImplI32InRangeImplSimd128, TupleCopyableAnyTupleCopyableAny> as CallWith3I<TupleSimd128ArraySimd128>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) -> TupleSimd128ArraySimd128 = AggregateOfImplGetValueClosure::<AggregateOfImplI32InRangeImplSimd128, TupleCopyableAnyTupleCopyableAny>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosureI32 as CallWithIs<TupleI32Set, (), (), (), (), (), ()>: call(ret: *mut TupleI32Set, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call);

#[cfg(feature = "unittests")]
impl<T: Copy> CallWithIsAndIs<tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>
    for AggregateOfImplGetValueClosure<
        AggregateOfImpl3<
            tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >,
        tuple::tuple<ASTNode, CopyableAny, CopyableAny>,
    >
where
    vector<T, allocator<T>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        AggregateOfImplGetValueClosure::<
            AggregateOfImpl3<
                tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                { RequireCustomCorpusType::No as i32 },
                InGrammarImpl,
                Domain<Flags<i32, i32, i32>>,
                Domain<vector<T, allocator<T>>>,
                ASTNode,
            >,
            tuple::tuple<ASTNode, CopyableAny, CopyableAny>,
        >::call(ret, this, i, i_2, i_3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, U: Copy, V: Copy, W: Copy, X: Copy> Call_2<T, W, X, ()>
    for AggregateOfImplGetValueClosure<AggregateOfImpl1<T, { RequireCustomCorpusType::No as i32 }, Inner0, U, V>, U>
where
    W: rt::Destroy,
    Inner0: GetValue<W, X, ()>,
    *const V: GetI32Array<Inner0>,
    *const U: GetOperation<*const X, X>,
    T: NewWithP<*mut W, W, (), ()>,
{
    #[inline(always)]
    unsafe fn call(ret: *mut T, this: *const Self, i: integral_constant<usize>) {
        AggregateOfImplGetValueClosure::<AggregateOfImpl1<T, { RequireCustomCorpusType::No as i32 }, Inner0, U, V>, U>::call::<W, X>(ret, this, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure<AggregateOfImplI32InRangeImplWasmOpcode, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny> as CallWith3I<TupleWasmOpcodeBoolSimd128>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) -> TupleWasmOpcodeBoolSimd128 = AggregateOfImplGetValueClosure::<AggregateOfImplI32InRangeImplWasmOpcode, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosureFloat32 as CallWith2I<tuple::tuple<WasmOpcode, Float32, Float32>>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) -> tuple::tuple<WasmOpcode, Float32, Float32> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure<AggregateOfImplWasmOpcode, TupleElementOfImplCorpusTypeCopyableAny> as CallWithI<TupleWasmOpcode, (), (), (), (), ()>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) -> TupleWasmOpcode = AggregateOfImplGetValueClosure::<AggregateOfImplWasmOpcode, TupleElementOfImplCorpusTypeCopyableAny>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosureWasmOpcode as CallWith3I_3<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>: call(ret: *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2> as CallWith11I_2<TupleWasmOpcodeSimd128Simd128>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>, i_6: integral_constant<usize>, i_7: integral_constant<usize>, i_8: integral_constant<usize>, i_9: integral_constant<usize>, i_10: integral_constant<usize>, i_11: integral_constant<usize>, i_12: integral_constant<usize>) -> TupleWasmOpcodeSimd128Simd128 = AggregateOfImplGetValueClosure::<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny> as CallWith8I_2<TupleWasmOpcodeWasmOpcodeSimd128>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>, i_6: integral_constant<usize>, i_7: integral_constant<usize>, i_8: integral_constant<usize>, i_9: integral_constant<usize>) -> TupleWasmOpcodeWasmOpcodeSimd128 = AggregateOfImplGetValueClosure::<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure<AggregateOfImplDriverActionKind, TupleElementOfImplCorpusTypeU8> as CallWithI<DriverActionSpec, (), (), (), (), ()>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) -> DriverActionSpec = AggregateOfImplGetValueClosure::<AggregateOfImplDriverActionKind, TupleElementOfImplCorpusTypeU8>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure<AggregateOfImplU8, TupleU8ElementOfImplCorpusType> as CallWithI<EdgeSpec, (), (), (), (), ()>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) -> EdgeSpec = AggregateOfImplGetValueClosure::<AggregateOfImplU8, TupleU8ElementOfImplCorpusType>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure<AggregateOfImplDriverActionSpec, TupleU8ListTupleU8> as CallWithIsAndIs<ModuleGraphSpec>: call(ret: *mut ModuleGraphSpec, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = AggregateOfImplGetValueClosure::<AggregateOfImplDriverActionSpec, TupleU8ListTupleU8>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleU8ListU8> as CallWithIsAnd3Is<SourceModuleSpec>: call(ret: *mut SourceModuleSpec, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>) = AggregateOfImplGetValueClosure::<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleU8ListU8>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosureOpKind as CallWith3I<StmtSpec>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) -> StmtSpec = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosureU8 as CallWith2I<ThenExportSpec>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) -> ThenExportSpec = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure<AggregateOfImplYes, TupleElementOfImplCorpusTypeTuple> as meta::Call<ArrayType, (), ()>: call(this: *const Self, i: integral_constant<usize>) -> ArrayType = AggregateOfImplGetValueClosure::<AggregateOfImplYes, TupleElementOfImplCorpusTypeTuple>::call_array_type);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure<AggregateOfImplConstructorOfClosure, TupleElementOfImplCorpusTypeVariantVariant> as CallWithI<FieldType, (), (), (), (), ()>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) -> FieldType = AggregateOfImplGetValueClosure::<AggregateOfImplConstructorOfClosure, TupleElementOfImplCorpusTypeVariantVariant>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosureConstructorOfClosure as CallWithIs<FunctionType, (), (), (), (), (), ()>: call(ret: *mut FunctionType, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosureRecursionGroup as Call_2<Module, (), (), ()>: call(ret: *mut Module, this: *const Self, i: integral_constant<usize>) = Self::call_module);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure<AggregateOfImpl_2, tuple_1_4> as meta::Call<NumType, (), ()>: call(this: *const Self, i: integral_constant<usize>) -> NumType = AggregateOfImplGetValueClosure::<AggregateOfImpl_2, tuple_1_4>::call_num_type);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure<AggregateOfImplSubType, TupleVariant> as CallWithIs<RecursionGroup, (), (), (), (), (), ()>: call(ret: *mut RecursionGroup, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) = AggregateOfImplGetValueClosure::<AggregateOfImplSubType, TupleVariant>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosureFieldType as Call_2<StructType, (), (), ()>: call(ret: *mut StructType, this: *const Self, i: integral_constant<usize>) = Self::call_struct_type);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32ArbitraryImpl as FromValueWithValueI32<i32, 4>: from_value(this: *const Self, value: array<i32, 4>) -> optional<array<i32, 4>> = Self::from_value_i32_array);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8InRangeImplU8 as FromValueWithValueI32<u8, 16>: from_value(this: *const Self, value: array<u8, 16>) -> optional<array<u8, 16>> = Self::from_value);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> FromValue<T, U, (), (), (), (), ()>
    for AggregateOfImpl<U, { RequireCustomCorpusType::No as i32 }, V, Domain<W>, T, X>
where
    AggregateOfImplFromValueClosure<U, Self>:
        CallWithIs<optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>, (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        this: *const Self,
        value: *const U,
    ) {
        AggregateOfImpl::<U, { RequireCustomCorpusType::No as i32 }, V, Domain<W>, T, X>::from_value::<(), ()>(
            ret, this, value,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32Set as FromValue<TupleListList<list<i32, allocator<i32>>>, TupleI32Set, (), (), (), (), ()>: from_value(ret: *mut OptionalI32ListTuple, this: *const Self, value: *const TupleI32Set) = Self::from_value::<SetI32Allocator, InRangeImpl<i32>>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValType as FromValue<TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>, FunctionType, (), (), (), (), ()>: from_value(ret: *mut OptionalElementOfImplCorpusTypeVariant_2, this: *const Self, value: *const FunctionType) = Self::from_value::<vector<ValType, allocator<ValType>>, MapImplNumTypeVariant>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSubType as FromValue<TupleVariant, RecursionGroup, (), (), (), (), ()>: from_value(ret: *mut OptionalTupleList, this: *const Self, value: *const RecursionGroup) = Self::from_value::<(), ()>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    FromValue<tuple::tuple<T, CopyableAny, CopyableAny>, U, (), (), (), (), ()>
    for AggregateOfImpl3<
        U,
        { RequireCustomCorpusType::No as i32 },
        V,
        Domain<W>,
        Domain<X>,
        T,
        CopyableAny,
        CopyableAny,
    >
where
    AggregateOfImplFromValueClosure<U, Self>: CallWithIsAndIs<
        optional_2<
            tuple::tuple<T, CopyableAny, CopyableAny>,
            __optional_move_base<
                tuple::tuple<T, CopyableAny, CopyableAny>,
                __optional_destruct_base<tuple::tuple<T, CopyableAny, CopyableAny>>,
            >,
        >,
    >,
{
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<
            tuple::tuple<T, CopyableAny, CopyableAny>,
            __optional_move_base<
                tuple::tuple<T, CopyableAny, CopyableAny>,
                __optional_destruct_base<tuple::tuple<T, CopyableAny, CopyableAny>>,
            >,
        >,
        this: *const Self,
        value: *const U,
    ) {
        AggregateOfImpl3::<
            U,
            { RequireCustomCorpusType::No as i32 },
            V,
            Domain<W>,
            Domain<X>,
            T,
            CopyableAny,
            CopyableAny,
        >::from_value(ret, this, value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplDriverActionSpec as FromValue<TupleU8ListTupleU8, ModuleGraphSpec, (), (), (), (), ()>: from_value(ret: *mut OptionalU8TupleList, this: *const Self, value: *const ModuleGraphSpec) = Self::from_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8SequenceContainerOfImplBool as FromValue<TupleI32I32U8Allocator, TupleI32I32U8Allocator, (), (), (), (), ()>: from_value(ret: *mut OptionalI32TupleBool, this: *const Self, value: *const TupleI32I32U8Allocator) = Self::from_value_i32_tuple);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8SequenceContainerOfImplI32 as FromValue<TupleI32I32U8, TupleI32I32U8, (), (), (), (), ()>: from_value(ret: *mut OptionalI32TupleU8, this: *const Self, value: *const TupleI32I32U8) = Self::from_value_i32);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32 as FromValueWithValueI32Tuple<tuple_1_3, tuple_1_3>: from_value(this: *const Self, value: tuple_1_3) -> OptionalI32Tuple = Self::from_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplStringStringSequenceContainerOfImpl as FromValue<TupleStringBasicStringString, TupleStringBasicStringString, (), (), (), (), ()>: from_value(ret: *mut OptionalStringTupleString, this: *const Self, value: *const TupleStringBasicStringString) = Self::from_value_tuple);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32Vector as FromValue<TupleI32VectorI32, TupleI32VectorI32, (), (), (), (), ()>: from_value(ret: *mut OptionalI32VectorTuple, this: *const Self, value: *const TupleI32VectorI32) = Self::from_value_tuple);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplStringStringBasicString as FromValue<TupleStringBasicStringI8, TupleStringBasicStringI8, (), (), (), (), ()>: from_value(ret: *mut OptionalStringTupleI8, this: *const Self, value: *const TupleStringBasicStringI8) = Self::from_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFn as FromValue<TupleTuple<TupleCopyableAny>, TupleStringBasicStringI8, (), (), (), (), ()>: from_value(ret: *mut optional_2<TupleTuple<TupleCopyableAny>, OptionalMoveBaseCopyableAnyTupleTuple>, this: *const Self, value: *const TupleStringBasicStringI8) = Self::from_value_tuple::<string, TupleCopyableAny>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplModuleGraphSpec as FromValue<TupleU8Tuple, TupleModuleGraphSpec, (), (), (), (), ()>: from_value(ret: *mut OptionalU8TupleTuple, this: *const Self, value: *const TupleModuleGraphSpec) = Self::from_value_tuple::<ModuleGraphSpec, TupleU8ListTupleU8>);

#[cfg(feature = "unittests")]
impl<W: Copy, T: Copy, const REQUIRE_CUSTOM: i32, U: Copy, V: Copy>
    FromValue<TupleList<list<W, allocator<W>>>, T, (), (), (), (), ()>
    for AggregateOfImpl1<
        T,
        REQUIRE_CUSTOM,
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
        TupleList<list<W, allocator<W>>>,
    >
where
    TupleList<list<W, allocator<W>>>: rt::Destroy,
    optional_2<
        list<W, allocator<W>>,
        __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
    >: rt::Destroy,
    *const T: BindAggregate<tuple_1<*const vector<U, allocator<U>>>>,
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
        vector<U, allocator<U>>,
        V,
        list<W, allocator<W>>,
    >: FromValueWithValue<W, vector<U, allocator<U>>>,
{
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<
            TupleList<list<W, allocator<W>>>,
            __optional_move_base<
                TupleList<list<W, allocator<W>>>,
                __optional_destruct_base<TupleList<list<W, allocator<W>>>>,
            >,
        >,
        this: *const Self,
        value: *const T,
    ) {
        <AggregateOfImpl1<
            T,
            REQUIRE_CUSTOM,
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            TupleList<list<W, allocator<W>>>,
        >>::from_value(ret, this, value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplWasmOpcodeElementOfImplSimd128 as FromValueWithValueWasmOpcode<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleWasmOpcodeSimd128Simd128>: from_value(ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple, this: *const Self, value: *const TupleWasmOpcodeSimd128Simd128) = Self::from_value);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, Inner0: Copy, Inner1: Copy, V: Copy>
    FromValueValue<T, optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>, (), ()>
    for AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>
where
    AggregateOfImplFromValueClosure<T, Self>:
        CallWithI<optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn from_value(
        this: *const Self,
        value: *const T,
    ) -> optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>> {
        AggregateOfImpl::<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>::from_value_2(this, value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8InRangeImplSourceModuleSpec as FromValue<TupleU8ListU8, SourceModuleSpec, (), (), (), (), ()>: from_value(ret: *mut OptionalU8TupleList_2, this: *const Self, value: *const SourceModuleSpec) = Self::from_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplOpKind as FromValueValue<StmtSpec, OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType, (), ()>: from_value(this: *const Self, value: *const StmtSpec) -> OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType = Self::from_value_stmt_spec);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8ArbitraryImpl as FromValueValue<ThenExportSpec, OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2, (), ()>: from_value(this: *const Self, value: *const ThenExportSpec) -> OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2 = Self::from_value_then_export_spec);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, Inner0: Copy, V: Copy, W: Copy, X: Copy>
    FromValueValue<T, optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>, W, X>
    for AggregateOfImpl1<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U, V>
where
    *const T: BindAggregate<tuple_1<*const W>>,
    AggregateOfImplFromValueClosure0<T, { RequireCustomCorpusType::Yes as i32 }, Inner0>:
        CallElementOfImplCorpusType<X, U>,
    Inner0: FromValueValue<W, X, (), ()>,
    *const V: GetI32Array<Inner0>,
{
    #[inline(always)]
    unsafe fn from_value(
        this: *const Self,
        value: *const T,
    ) -> optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>> {
        AggregateOfImpl1::<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U, V>::from_value_2::<W, X>(this, value)
    }
}

#[cfg(not(feature = "libv8.so"))]
pub trait FromValue<T, U, V, W, X, Y, Z>: Sized {
    unsafe fn from_value(
        ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        this: *const Self,
        user_value: *const U,
    );
}

#[cfg(not(feature = "libv8.so"))]
pub trait FromValueValue<T, U, V, W>: Sized {
    unsafe fn from_value(this: *const Self, p1: *const T) -> U;
}

#[cfg(feature = "unittests")]
pub type AggregateOfImplFromValueClosureWasmOpcode =
    AggregateOfImplFromValueClosure<tuple::tuple<WasmOpcode, Float32, Float32>, AggregateOfImplFloat32>;

#[cfg(not(feature = "libv8.so"))]
pub trait Call<T, U, optional_values_auto0>: Sized {
    unsafe fn call(
        ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        this: *const Self,
        optional_values: *mut optional_values_auto0,
    );
}

#[cfg(not(feature = "libv8.so"))]
pub trait CallElementOfImplCorpusType<optional_values_auto0, T>: Sized {
    unsafe fn call(
        this: *const Self,
        optional_values: optional_values_auto0,
    ) -> optional_2<T, OptionalMoveBaseTrue<T, __optional_copy_base<T>>>;
}

#[cfg(not(feature = "libv8.so"))]
pub trait FromValueWithValue<T, T_2>: Sized {
    unsafe fn from_value(
        ret: *mut optional_2<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >,
        this: *const Self,
        value: *const T_2,
    );
}

pub trait GetI32<T, const IP: usize, _Tp0, _Tp1>: Sized {
    unsafe fn get(__t: Self) -> *const T;
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<array<Simd128, 2>, AggregateOfImplSimd128> as CallWithIs<OptionalCopyableAnyTupleCopyableAny, (), (), (), (), (), ()>: call(ret: *mut OptionalCopyableAnyTupleCopyableAny, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) = AggregateOfImplFromValueClosure::<array<Simd128, 2>, AggregateOfImplSimd128>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<array<Simd128, 3>, AggregateOfImplSimd128DomainSimd128> as CallWithIsAndIs<OptionalCopyableAnyTupleCopyableAnyCopyableAny_2>: call(ret: *mut OptionalCopyableAnyTupleCopyableAnyCopyableAny_2, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = AggregateOfImplFromValueClosure::<array<Simd128, 3>, AggregateOfImplSimd128DomainSimd128>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<array<Simd128, 4>, AggregateOfImplSimd128DomainSimd128Domain> as CallWith3I_3<OptionalCopyableAnyTupleCopyableAnyCopyableAny>: call(ret: *mut OptionalCopyableAnyTupleCopyableAnyCopyableAny, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = AggregateOfImplFromValueClosure::<array<Simd128, 4>, AggregateOfImplSimd128DomainSimd128Domain>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<pair<string, Value>, AggregateOfImplStringValue> as CallWithIs<OptionalStringTupleCopyableAny, (), (), (), (), (), ()>: call(ret: *mut OptionalStringTupleCopyableAny, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) = AggregateOfImplFromValueClosure::<pair<string, Value>, AggregateOfImplStringValue>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<TupleSimd128ArraySimd128, AggregateOfImplI32InRangeImplSimd128> as CallWith3I_3<OptionalCopyableAnyTupleTuple>: call(ret: *mut OptionalCopyableAnyTupleTuple, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = AggregateOfImplFromValueClosure::<TupleSimd128ArraySimd128, AggregateOfImplI32InRangeImplSimd128>::call);

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, V: Copy, W: Copy, X: Copy>
    CallWithIs<
        optional_2<
            TupleListList<list<U, allocator<U>>>,
            __optional_move_base<
                TupleListList<list<U, allocator<U>>>,
                __optional_destruct_base<TupleListList<list<U, allocator<U>>>>,
            >,
        >,
        W,
        X,
        (),
        (),
        (),
        (),
    >
    for AggregateOfImplFromValueClosure<
        T,
        AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner0, TupleListList<list<U, allocator<U>>>, V>,
    >
where
    optional_2<
        list<U, allocator<U>>,
        __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
    >: rt::Destroy,
    *const T: BindAggregate<tuple_2_2<*const W, *const W>>,
    ContainerOfImplBase<Inner0, W, X, list<U, allocator<U>>>: FromValueWithValue<U, W>,
    *const V: GetI32<Inner0, 0, Inner0, Inner0> + GetI32<Inner0, 1, Inner0, Inner0>,
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<
            TupleListList<list<U, allocator<U>>>,
            __optional_move_base<
                TupleListList<list<U, allocator<U>>>,
                __optional_destruct_base<TupleListList<list<U, allocator<U>>>>,
            >,
        >,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        AggregateOfImplFromValueClosure::<
            T,
            AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner0, TupleListList<list<U, allocator<U>>>, V>,
        >::call::<W, X>(ret, this, i, i_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CallWithIsAndIs<OptionalASTNodeTuple>
    for AggregateOfImplFromValueClosure<
        tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        AggregateOfImpl3<
            tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >,
    >
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut OptionalASTNodeTuple,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        AggregateOfImplFromValueClosure::<
            tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            AggregateOfImpl3<
                tuple::tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                { RequireCustomCorpusType::No as i32 },
                InGrammarImpl,
                Domain<Flags<i32, i32, i32>>,
                Domain<vector<T, allocator<T>>>,
                ASTNode,
            >,
        >::call(ret, this, i, i_2, i_3)
    }
}

#[cfg(feature = "unittests")]
impl<W: Copy, T: Copy, const REQUIRE_CUSTOM: i32, U: Copy, V: Copy>
    Call_2<
        optional_2<
            TupleList<list<W, allocator<W>>>,
            __optional_move_base<
                TupleList<list<W, allocator<W>>>,
                __optional_destruct_base<TupleList<list<W, allocator<W>>>>,
            >,
        >,
        (),
        (),
        (),
    >
    for AggregateOfImplFromValueClosure<
        T,
        AggregateOfImpl1<
            T,
            REQUIRE_CUSTOM,
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            TupleList<list<W, allocator<W>>>,
        >,
    >
where
    TupleList<list<W, allocator<W>>>: rt::Destroy,
    optional_2<
        list<W, allocator<W>>,
        __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
    >: rt::Destroy,
    *const T: BindAggregate<tuple_1<*const vector<U, allocator<U>>>>,
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
        vector<U, allocator<U>>,
        V,
        list<W, allocator<W>>,
    >: FromValueWithValue<W, vector<U, allocator<U>>>,
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<
            TupleList<list<W, allocator<W>>>,
            __optional_move_base<
                TupleList<list<W, allocator<W>>>,
                __optional_destruct_base<TupleList<list<W, allocator<W>>>>,
            >,
        >,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        AggregateOfImplFromValueClosure::<
            T,
            AggregateOfImpl1<
                T,
                REQUIRE_CUSTOM,
                SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
                TupleList<list<W, allocator<W>>>,
            >,
        >::call(ret, this, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<TupleWasmOpcodeBoolSimd128, AggregateOfImplI32InRangeImplWasmOpcode> as CallWith3I_3<OptionalElementOfImplCorpusTypeTupleBool>: call(ret: *mut OptionalElementOfImplCorpusTypeTupleBool, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = AggregateOfImplFromValueClosure::<TupleWasmOpcodeBoolSimd128, AggregateOfImplI32InRangeImplWasmOpcode>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<TupleWasmOpcode, AggregateOfImplWasmOpcode> as CallWithIs<OptionalElementOfImplCorpusTypeTupleCopyableAny_2, (), (), (), (), (), ()>: call(ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAny_2, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) = AggregateOfImplFromValueClosure::<TupleWasmOpcode, AggregateOfImplWasmOpcode>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, AggregateOfImplSimd128DomainFuzzBinopOp> as CallWith3I_3<OptionalElementOfImplCorpusTypeTupleCopyableAny_3>: call(ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAny_3, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = AggregateOfImplFromValueClosure::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, AggregateOfImplSimd128DomainFuzzBinopOp>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<TupleWasmOpcodeSimd128Simd128, AggregateOfImplWasmOpcodeElementOfImplSimd128> as CallWithIsAnd10Is<OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple>: call(ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>, i_6: integral_constant<usize>, i_7: integral_constant<usize>, i_8: integral_constant<usize>, i_9: integral_constant<usize>, i_10: integral_constant<usize>, i_11: integral_constant<usize>, i_12: integral_constant<usize>) = AggregateOfImplFromValueClosure::<TupleWasmOpcodeSimd128Simd128, AggregateOfImplWasmOpcodeElementOfImplSimd128>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<TupleWasmOpcodeWasmOpcodeSimd128, AggregateOfImplWasmOpcodeElementOfImplWasmOpcode> as CallWithIsAnd7Is<OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType>: call(ret: *mut OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>, i_6: integral_constant<usize>, i_7: integral_constant<usize>, i_8: integral_constant<usize>, i_9: integral_constant<usize>) = AggregateOfImplFromValueClosure::<TupleWasmOpcodeWasmOpcodeSimd128, AggregateOfImplWasmOpcodeElementOfImplWasmOpcode>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<DriverActionSpec, AggregateOfImplDriverActionKind> as CallWithI<OptionalElementOfImplCorpusTypeTupleU8, (), (), (), (), ()>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) -> OptionalElementOfImplCorpusTypeTupleU8 = AggregateOfImplFromValueClosure::<DriverActionSpec, AggregateOfImplDriverActionKind>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<EdgeSpec, AggregateOfImplU8> as CallWithI<OptionalU8Tuple, (), (), (), (), ()>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) -> OptionalU8Tuple = AggregateOfImplFromValueClosure::<EdgeSpec, AggregateOfImplU8>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<ModuleGraphSpec, AggregateOfImplDriverActionSpec> as CallWithIsAndIs<OptionalU8TupleList>: call(ret: *mut OptionalU8TupleList, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = AggregateOfImplFromValueClosure::<ModuleGraphSpec, AggregateOfImplDriverActionSpec>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<SourceModuleSpec, AggregateOfImplU8InRangeImplSourceModuleSpec> as CallWithIsAnd3Is<OptionalU8TupleList_2>: call(ret: *mut OptionalU8TupleList_2, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>) = AggregateOfImplFromValueClosure::<SourceModuleSpec, AggregateOfImplU8InRangeImplSourceModuleSpec>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<StmtSpec, AggregateOfImplOpKind> as CallWith3I<OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) -> OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType = AggregateOfImplFromValueClosure::<StmtSpec, AggregateOfImplOpKind>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<ThenExportSpec, AggregateOfImplU8ArbitraryImpl> as CallWith2I<OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) -> OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2 = AggregateOfImplFromValueClosure::<ThenExportSpec, AggregateOfImplU8ArbitraryImpl>::call);

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy, Inner0: Copy, V: Copy, W: Copy, X: Copy>
    meta::Call<optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>, W, X>
    for AggregateOfImplFromValueClosure<T, AggregateOfImpl1<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U, V>>
where
    *const T: BindAggregate<tuple_1<*const W>>,
    AggregateOfImplFromValueClosure0<T, { RequireCustomCorpusType::Yes as i32 }, Inner0>:
        CallElementOfImplCorpusType<X, U>,
    Inner0: FromValueValue<W, X, (), ()>,
    *const V: GetI32Array<Inner0>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>> {
        AggregateOfImplFromValueClosure::<T, AggregateOfImpl1<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U, V>>::call_3::<W, X>(this, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<FieldType, AggregateOfImplConstructorOfClosure> as CallWithI<OptionalElementOfImplCorpusTypeVariant_4, (), (), (), (), ()>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) -> OptionalElementOfImplCorpusTypeVariant_4 = AggregateOfImplFromValueClosure::<FieldType, AggregateOfImplConstructorOfClosure>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<RecursionGroup, AggregateOfImplSubType> as CallWithIs<OptionalTupleList, (), (), (), (), (), ()>: call(ret: *mut OptionalTupleList, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) = AggregateOfImplFromValueClosure::<RecursionGroup, AggregateOfImplSubType>::call);

#[cfg(feature = "unittests")]
pub type AggregateOfImplFromValueClosureThenSettleKind = AggregateOfImplFromValueClosure0_2<
    ThenExportSpec,
    { RequireCustomCorpusType::Yes as i32 },
    ElementOfImpl<ThenSettleKind>,
    ElementOfImpl<OpKind>,
    ArbitraryImpl<u8>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplFromValueClosureU8 = AggregateOfImplFromValueClosure1<
    DriverActionSpec,
    { RequireCustomCorpusType::Yes as i32 },
    ElementOfImpl<DriverActionKind>,
    ArbitraryImpl<u8>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplFromValueClosureEdgeKind = AggregateOfImplFromValueClosure1<
    EdgeSpec,
    { RequireCustomCorpusType::Yes as i32 },
    ArbitraryImpl<u8>,
    ElementOfImpl<EdgeKind>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplFromValueClosureI32 = AggregateOfImplFromValueClosure1<
    TupleI32Set,
    { RequireCustomCorpusType::No as i32 },
    AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>,
    AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplFromValueClosureSourceModuleSpecVector = AggregateOfImplFromValueClosure0_2<
    ModuleGraphSpec,
    { RequireCustomCorpusType::Yes as i32 },
    SequenceContainerOfImplSourceModuleSpec,
    SequenceContainerOfImplSyntheticModuleKind,
    SequenceContainerOfImplDriverActionSpec,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplFromValueClosurePatternNodeU8 = AggregateOfImplFromValueClosure0_2<
    TupleStringBasicStringFlagsU8,
    { RequireCustomCorpusType::No as i32 },
    InGrammarImpl,
    Domain<Flags<i32, i32, i32>>,
    Domain<vector<u8, allocator<u8>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplFromValueClosureNoFuzzExtMulPairwiseTree = AggregateOfImplFromValueClosure_2<
    TupleSimd128ArraySimd128,
    { RequireCustomCorpusType::No as i32 },
    AggregateOfImplSimd128DomainSimd128Domain,
    Domain<FuzzExtMulPairwiseTree>,
    InRangeImpl<i32>,
    ArbitraryImplBool,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplFromValueClosureFloat32 = AggregateOfImplFromValueClosure1<
    TupleWasmOpcode,
    { RequireCustomCorpusType::No as i32 },
    ElementOfImplWasmOpcode,
    Domain<Float32>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplFromValueClosureYes = AggregateOfImplFromValueClosure_2<
    StmtSpec,
    { RequireCustomCorpusType::Yes as i32 },
    ElementOfImpl<WrapperKind>,
    ElementOfImpl<OpKind>,
    ElementOfImpl<OpKind>,
    ArbitraryImpl<u8>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplFromValueClosurePatternNodeU16 = AggregateOfImplFromValueClosure0_2<
    TupleStringBasicStringFlagsU16,
    { RequireCustomCorpusType::No as i32 },
    InGrammarImpl,
    Domain<Flags<i32, i32, i32>>,
    Domain<vector<u16, allocator<u16>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplFromValueClosureWasmOpcodeElementOfImpl = AggregateOfImplFromValueClosure0_2<
    tuple::tuple<WasmOpcode, Float32, Float32>,
    { RequireCustomCorpusType::No as i32 },
    ElementOfImplWasmOpcode,
    Domain<Float32>,
    Domain<Float32>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplFromValueClosureBool = AggregateOfImplFromValueClosure1<
    RecursionGroup,
    { RequireCustomCorpusType::Yes as i32 },
    SequenceContainerOfImplConstructorOfClosureSubType,
    ElementOfImpl<bool, VectorBool>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplFromValueClosureNoWasmOpcode = AggregateOfImplFromValueClosure_2<
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
    { RequireCustomCorpusType::No as i32 },
    ElementOfImplWasmOpcode,
    ElementOfImplWasmOpcode,
    Domain<Simd128>,
    FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplFromValueClosureValue = AggregateOfImplFromValueClosure1<
    pair<string, Value>,
    { RequireCustomCorpusType::No as i32 },
    ArbitraryImplString,
    Domain<Value>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplFromValueClosureSimd128Simd128 = AggregateOfImplFromValueClosure1<
    array<Simd128, 2>,
    { RequireCustomCorpusType::No as i32 },
    Domain<Simd128>,
    Domain<Simd128>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplFromValueClosureNoSimd128Domain = AggregateOfImplFromValueClosure_2<
    array<Simd128, 4>,
    { RequireCustomCorpusType::No as i32 },
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplFromValueClosureNoSimd128Array = AggregateOfImplFromValueClosure_2<
    TupleWasmOpcodeBoolSimd128,
    { RequireCustomCorpusType::No as i32 },
    ElementOfImplWasmOpcode,
    AggregateOfImplSimd128DomainSimd128,
    InRangeImpl<i32>,
    ArbitraryImplBool,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplFromValueClosureSimd128Usize = AggregateOfImplFromValueClosure0_2<
    array<Simd128, 3>,
    { RequireCustomCorpusType::No as i32 },
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
>;

#[cfg(feature = "unittests")]
pub trait NewWith2UCopyableAny<_Tp0>: Sized {
    unsafe fn new(__u: *mut _Tp0, __u_2: *mut CopyableAny) -> Self;
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure0<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, MapImplValue> as Call<TupleTuple<TupleCopyableAny>, TupleCopyableAny, OptionalCopyableAnyTuple>: call(ret: *mut optional_2<TupleTuple<TupleCopyableAny>, OptionalMoveBaseCopyableAnyTupleTuple>, this: *const Self, optional_values: *mut OptionalCopyableAnyTuple) = AggregateOfImplFromValueClosure0::<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, MapImplValue>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure0<TupleModuleGraphSpec, { RequireCustomCorpusType::No as i32 }, AggregateOfImplDriverActionSpec> as Call<TupleU8Tuple, TupleU8ListTupleU8, OptionalU8TupleList>: call(ret: *mut OptionalU8TupleTuple, this: *const Self, optional_values: *mut OptionalU8TupleList) = AggregateOfImplFromValueClosure0::<TupleModuleGraphSpec, { RequireCustomCorpusType::No as i32 }, AggregateOfImplDriverActionSpec>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure0<ArrayType, { RequireCustomCorpusType::Yes as i32 }, AggregateOfImplConstructorOfClosure> as CallElementOfImplCorpusType<OptionalElementOfImplCorpusTypeVariant_4, TupleElementOfImplCorpusTypeTuple>: call(this: *const Self, optional_values: OptionalElementOfImplCorpusTypeVariant_4) -> OptionalElementOfImplCorpusTypeVariantTuple = AggregateOfImplFromValueClosure0::<ArrayType, { RequireCustomCorpusType::Yes as i32 }, AggregateOfImplConstructorOfClosure>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure0<NumType, { RequireCustomCorpusType::Yes as i32 }, ElementOfImpl<ValueType>> as CallElementOfImplCorpusType<optional<usize>, tuple_1_4>: call(this: *const Self, optional_values: optional<usize>) -> OptionalElementOfImplCorpusTypeTuple = AggregateOfImplFromValueClosure0::<NumType, { RequireCustomCorpusType::Yes as i32 }, ElementOfImpl<ValueType>>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32ArbitraryImpl as serialization_helpers::ParseCorpus_2<array<i32, 4>>: parse_corpus(this: *const Self, obj: *const IRObject) -> optional<array<i32, 4>> = Self::parse_corpus_i32_array);

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    ParseCorpus_2<U, W, X, Y> for AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>
where
    ParseWithDomainTupleClosure<V>:
        CallWithIs<optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>, W, X, Y, (), (), ()>,
{
    #[inline(always)]
    unsafe fn parse_corpus(
        ret: *mut optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        AggregateOfImpl::<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>::parse_corpus::<W, X, Y>(ret, this, obj)
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, V: Copy, W: Copy, T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy>
    ParseCorpus_2<tuple::tuple<U, V, W>, (), (), ()>
    for AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>
where
    ParseWithDomainTupleClosure<tuple::tuple<Inner0, Inner1, Inner2>>: CallWithIsAndIs<
        optional_2<
            tuple::tuple<U, V, W>,
            __optional_move_base<tuple::tuple<U, V, W>, __optional_destruct_base<tuple::tuple<U, V, W>>>,
        >,
    >,
{
    #[inline(always)]
    unsafe fn parse_corpus(
        ret: *mut optional_2<
            tuple::tuple<U, V, W>,
            __optional_move_base<tuple::tuple<U, V, W>, __optional_destruct_base<tuple::tuple<U, V, W>>>,
        >,
        this: *const Self,
        obj: *const IRObject,
    ) {
        AggregateOfImpl3::<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>::parse_corpus(ret, this, obj)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32 as ParseCorpus_4<tuple_1_3, (), ()>: parse_corpus(this: *const Self, obj: *const IRObject) -> OptionalI32Tuple = Self::parse_corpus_i32);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplStringStringBasicString as ParseCorpus_3: parse_corpus(ret: *mut OptionalStringTupleI8, this: *const Self, obj: *const IRObject) = Self::parse_corpus_string);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplModule as domain_type_erasure::ParseCorpus<CopyableAny, ()>: parse_corpus(ret: *mut OptionalCopyableAnyListTuple, this: *const Self, obj: *const IRObject) = Self::parse_corpus_ir_object);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplRecursionGroup as domain_type_erasure::ParseCorpus<VariantVariant, ()>: parse_corpus(ret: *mut OptionalVariantList, this: *const Self, obj: *const IRObject) = Self::parse_corpus_ir_object);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplDriverActionKind as ParseCorpus<OptionalElementOfImplCorpusTypeTupleU8>: parse_corpus(this: *const Self, obj: *const IRObject) -> OptionalElementOfImplCorpusTypeTupleU8 = Self::parse_corpus_ir_object::<optional<usize>, u8, vector<u8, allocator<u8>>>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplConstructorOfClosure as ParseCorpus<OptionalElementOfImplCorpusTypeVariant_4>: parse_corpus(this: *const Self, obj: *const IRObject) -> OptionalElementOfImplCorpusTypeVariant_4 = Self::parse_corpus_ir_object::<optional_2<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, OptionalMoveBaseElementOfImplCorpusTypeVariantVariant>, bool, VectorBool>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8 as ParseCorpus<OptionalU8Tuple>: parse_corpus(this: *const Self, obj: *const IRObject) -> OptionalU8Tuple = Self::parse_corpus_edge_spec);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplOpKind as ParseCorpus<OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType>: parse_corpus(this: *const Self, obj: *const IRObject) -> OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType = Self::parse_corpus_stmt_spec);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFieldType as domain_type_erasure::ParseCorpus<TupleElementOfImplCorpusTypeVariantVariant, ()>: parse_corpus(ret: *mut OptionalTupleVariantVariant, this: *const Self, obj: *const IRObject) = Self::parse_corpus_struct_type);

#[cfg(feature = "unittests")]
pub trait SerializeWithDomainTuple<Domain0, Domain1, Domain2, T, U, V>: Sized {
    unsafe fn serialize_with_domain_tuple(
        ret: *mut IRObject,
        domains: *const tuple::tuple<Domain0, Domain1, Domain2>,
        corpus: *const tuple::tuple<T, U, V>,
    );
}

#[cfg(feature = "unittests")]
pub trait SerializeWithDomainTupleModuleGraphSpec<T, U>: Sized {
    unsafe fn serialize_with_domain_tuple(ret: *mut IRObject, domains: *const T, corpus: *const U);
}

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, V: Copy> SerializeCorpus<U>
    for AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>
where
    SerializeWithDomainTupleClosure<V, U>: CallWithI_2<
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
        >,
{
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const U) {
        AggregateOfImpl::<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>::serialize_corpus(ret, this, v)
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, V: Copy, W: Copy, T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy>
    SerializeCorpus<tuple::tuple<U, V, W>> for AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>
where
    *mut IRObject: SerializeWithDomainTuple<Inner0, Inner1, Inner2, U, V, W>,
{
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const tuple::tuple<U, V, W>) {
        AggregateOfImpl3::<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>::serialize_corpus(ret, this, v)
    }
}

#[cfg(feature = "unittests")]
impl<
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    T: Copy,
    const REQUIRE_CUSTOM: i32,
    Inner0: Copy,
    Inner1: Copy,
    Inner2: Copy,
    Inner3: Copy,
> SerializeCorpus<tuple_4<U, V, W, X>>
    for AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, tuple_4<U, V, W, X>>
where
    SerializeWithDomainTupleClosure<tuple_4<Inner0, Inner1, Inner2, Inner3>, tuple_4<U, V, W, X>>: CallWith3I_2<
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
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
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const tuple_4<U, V, W, X>) {
        AggregateOfImpl4::<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, tuple_4<U, V, W, X>>::serialize_corpus(
            ret, this, v,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFn as SerializeCorpusCopyableAny<TupleTuple<TupleCopyableAny>, (), (), (), (), (), ()>: serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const TupleTuple<TupleCopyableAny>) = Self::serialize_corpus);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, const N: i32, V: Copy> SerializeCorpusCopyableAny<T, (), (), (), (), (), ()>
    for AggregateOfImpl1<U, N, V, T, TupleAggregateOfImpl<V>>
where
    *mut IRObject: SerializeWithDomainTupleModuleGraphSpec<TupleAggregateOfImpl<V>, T>,
{
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const T) {
        AggregateOfImpl1::<U, N, V, T, TupleAggregateOfImpl<V>>::serialize_corpus(ret, this, v)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8InRangeImplSourceModuleSpec as SerializeCorpus<TupleU8ListU8>: serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const TupleU8ListU8) = Self::serialize_corpus);

#[cfg(feature = "unittests")]
impl<W: Copy, T: Copy, U: Copy, V: Copy>
    SerializeCorpusCopyableAny<TupleList<list<W, allocator<W>>>, (), (), (), (), (), ()>
    for AggregateOfImpl1<
        T,
        { RequireCustomCorpusType::Yes as i32 },
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
        TupleList<list<W, allocator<W>>>,
    >
where
    V: SerializeCorpus<W>,
{
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const TupleList<list<W, allocator<W>>>) {
        <AggregateOfImpl1<
            T,
            { RequireCustomCorpusType::Yes as i32 },
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            TupleList<list<W, allocator<W>>>,
        >>::serialize_corpus_list(ret, this, v)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImpl_2 as SerializeCorpus<tuple_1_4>: serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const tuple_1_4) = Self::serialize_corpus_num_type);

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy>
    ValidateCorpusValue<U, (), (), (), (), ()>
    for AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>
where
    AggregateOfImplValidateCorpusValueClosure<Self, U>: CallWith3I_2<
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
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
    unsafe fn validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: *const U) {
        AggregateOfImpl4::<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>::validate_corpus_value(
            ret,
            this,
            corpus_value,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8InRangeImplU8 as ValidateCorpusValue<array<u8, 16>, (), (), (), (), ()>: validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: *const array<u8, 16>) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSimd128 as ValidateCorpusValue<TupleCopyableAnyCopyableAny, (), (), (), (), ()>: validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: *const TupleCopyableAnyCopyableAny) = Self::validate_corpus_value_tuple::<CopyableAny, CopyableAny>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplConstructorOfClosure as ValidateCorpusValue<TupleElementOfImplCorpusTypeVariantVariant, (), (), (), (), ()>: validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: *const TupleElementOfImplCorpusTypeVariantVariant) = Self::validate_corpus_value_tuple::<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, bool>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplStringValue as ValidateCorpusValue<TupleStringBasicStringCopyableAny, (), (), (), (), ()>: validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: *const TupleStringBasicStringCopyableAny) = Self::validate_corpus_value_tuple_2::<string, ArbitraryImpl<i8>, i8, CopyableAny>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32Vector as ValidateCorpusValue<TupleI32VectorI32, (), (), (), (), ()>: validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: *const TupleI32VectorI32) = Self::validate_corpus_value_tuple_2::<vector<i32, allocator<i32>>, InRangeImpl<i32>, i32, i32>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8SequenceContainerOfImplI32 as ValidateCorpusValue<TupleI32I32U8, (), (), (), (), ()>: validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: *const TupleI32I32U8) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32 as domain_base::ValidateCorpusValue<tuple_1_3>: validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: *const tuple_1_3) = Self::validate_corpus_value_i32);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32Set as ValidateCorpusValue<TupleListList<list<i32, allocator<i32>>>, (), (), (), (), ()>: validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: *const TupleListList<list<i32, allocator<i32>>>) = Self::validate_corpus_value::<SetI32Allocator, InRangeImpl<i32>, list<i32, allocator<i32>>, bool, optional<bool>, ()>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, const N: i32, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    ValidateCorpusValue<T, T2, (), (), (), ()>
    for AggregateOfImpl<
        U,
        N,
        SequenceContainerOfImpl<V, W, X, Y, Z>,
        SequenceContainerOfImpl<V, W, X, Y, Z>,
        T,
        TupleSequenceContainerOfImpl<SequenceContainerOfImpl<V, W, X, Y, Z>>,
    >
where
    ContainerOfImplBase<SequenceContainerOfImpl<V, W, X, Y, Z>, V, W, X, Y, Z>: ValidateCorpusValueString<X, T2>,
    *const T: Get<*const X, 0, X, X> + Get<*const X, 1, X, X>,
{
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: *const T) {
        AggregateOfImpl::<
            U,
            N,
            SequenceContainerOfImpl<V, W, X, Y, Z>,
            SequenceContainerOfImpl<V, W, X, Y, Z>,
            T,
            TupleSequenceContainerOfImpl<SequenceContainerOfImpl<V, W, X, Y, Z>>,
        >::validate_corpus_value::<V, W, X, Y, Z, T2>(ret, this, corpus_value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8Domain as ValidateCorpusValue<tuple::tuple<ASTNode, CopyableAny, CopyableAny>, (), (), (), (), ()>: validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: *const tuple::tuple<ASTNode, CopyableAny, CopyableAny>) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU16 as ValidateCorpusValue<tuple::tuple<ASTNode, CopyableAny, CopyableAny>, (), (), (), (), ()>: validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: *const tuple::tuple<ASTNode, CopyableAny, CopyableAny>) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplStringStringBasicString as ValidateCorpusValue<TupleStringBasicStringI8, (), (), (), (), ()>: validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: *const TupleStringBasicStringI8) = Self::validate_corpus_value::<string, ArbitraryImpl<i8>, string, ContainerDictionary<string>, optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>, i8>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, const N: i32, V: Copy, W: Copy>
    ValidateCorpusValue<TupleList<list<T, allocator<T>>>, (), (), (), (), ()>
    for AggregateOfImpl1<
        U,
        N,
        SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<T, allocator<T>>>,
        TupleList<list<T, allocator<T>>>,
    >
where
    W: ValidateCorpusValue<T, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn validate_corpus_value(
        ret: *mut status::Status,
        this: *const Self,
        corpus_value: *const TupleList<list<T, allocator<T>>>,
    ) {
        <AggregateOfImpl1<
            U,
            N,
            SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<T, allocator<T>>>,
            TupleList<list<T, allocator<T>>>,
        >>::validate_corpus_value::<vector<V, allocator<V>>, W, list<T, allocator<T>>, bool, optional<bool>, ()>(
            ret,
            this,
            corpus_value,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFn as ValidateCorpusValue<TupleTuple<TupleCopyableAny>, (), (), (), (), ()>: validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: *const TupleTuple<TupleCopyableAny>) = Self::validate_corpus_value_string);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplModuleGraphSpec as ValidateCorpusValue<TupleU8Tuple, (), (), (), (), ()>: validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: *const TupleU8Tuple) = Self::validate_corpus_value_module_graph_spec);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplWasmOpcode as ValidateCorpusValue<TupleElementOfImplCorpusTypeCopyableAny, (), (), (), (), ()>: validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: *const TupleElementOfImplCorpusTypeCopyableAny) = Self::validate_corpus_value_element_of_impl_corpus_type::<CopyableAny>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplDriverActionKind as ValidateCorpusValue<TupleElementOfImplCorpusTypeU8, (), (), (), (), ()>: validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: *const TupleElementOfImplCorpusTypeU8) = Self::validate_corpus_value_element_of_impl_corpus_type::<u8>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplWasmOpcodeElementOfImplSimd128 as domain_base::ValidateCorpusValueElementOfImplCorpusType<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>: validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8 as ValidateCorpusValue<TupleU8ElementOfImplCorpusType, (), (), (), (), ()>: validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: *const TupleU8ElementOfImplCorpusType) = Self::validate_corpus_value_edge_spec);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplDriverActionSpec as ValidateCorpusValue<TupleU8ListTupleU8, (), (), (), (), ()>: validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: *const TupleU8ListTupleU8) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8InRangeImplSourceModuleSpec as ValidateCorpusValue<TupleU8ListU8, (), (), (), (), ()>: validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: *const TupleU8ListU8) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8ArbitraryImpl as ValidateCorpusValue<tuple::tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, (), (), (), (), ()>: validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: *const tuple::tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplYes as ValidateCorpusValue<TupleElementOfImplCorpusTypeTuple, (), (), (), (), ()>: validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: *const TupleElementOfImplCorpusTypeTuple) = Self::validate_corpus_value_array_type);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImpl_2 as ValidateCorpusValue<tuple_1_4, (), (), (), (), ()>: validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: *const tuple_1_4) = Self::validate_corpus_value_num_type);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSubType as ValidateCorpusValue<TupleVariant, (), (), (), (), ()>: validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: *const TupleVariant) = Self::validate_corpus_value_recursion_group);

pub trait ValidateCorpusValue<T, U, V, W, X, Y>: Sized {
    unsafe fn validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: *const T);
}

#[cfg(feature = "unittests")]
pub type AggregateOfImplValidateCorpusValueClosureModule = AggregateOfImplValidateCorpusValueClosure<
    AggregateOfImplModule,
    TupleList<list<CopyableAny, allocator<CopyableAny>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplValidateCorpusValueClosure4 = AggregateOfImplValidateCorpusValueClosure<
    AggregateOfImplSimd128DomainSimd128Domain,
    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplValidateCorpusValueClosureU8 = AggregateOfImplValidateCorpusValueClosure<
    AggregateOfImplU8ArbitraryImpl,
    tuple::tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplValidateCorpusValueClosureSimd128 = AggregateOfImplValidateCorpusValueClosure<
    AggregateOfImplSimd128DomainSimd128,
    tuple::tuple<CopyableAny, CopyableAny, CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplValidateCorpusValueClosureRecursionGroup = AggregateOfImplValidateCorpusValueClosure<
    AggregateOfImplRecursionGroup,
    TupleList<list<VariantVariant, allocator<VariantVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplValidateCorpusValueClosureU16 =
    AggregateOfImplValidateCorpusValueClosure<AggregateOfImplU16, tuple::tuple<ASTNode, CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplValidateCorpusValueClosureOpKind = AggregateOfImplValidateCorpusValueClosure<
    AggregateOfImplOpKind,
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplValidateCorpusValueClosureConstructorOfClosure = AggregateOfImplValidateCorpusValueClosure<
    AggregateOfImplValType,
    TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplValidateCorpusValueClosureWasmOpcode = AggregateOfImplValidateCorpusValueClosure<
    AggregateOfImplSimd128DomainFuzzBinopOp,
    tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplValidateCorpusValueClosureFloat32 = AggregateOfImplValidateCorpusValueClosure<
    AggregateOfImplFloat32,
    tuple::tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplValidateCorpusValueClosureFieldType = AggregateOfImplValidateCorpusValueClosure<
    AggregateOfImplFieldType,
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplValidateCorpusValueClosureU8Vector =
    AggregateOfImplValidateCorpusValueClosure<AggregateOfImplU8Domain, tuple::tuple<ASTNode, CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplValidateCorpusValueClosureI32 =
    AggregateOfImplValidateCorpusValueClosure<AggregateOfImplI32Set, TupleListList<list<i32, allocator<i32>>>>;

pub trait ValidateCorpusValueString<T, U>: Sized {
    unsafe fn validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: *const T);
}

#[cfg(not(feature = "libv8.so"))]
pub trait ValidateCorpusValueElementOfImplCorpusType: Sized {
    unsafe fn validate_corpus_value(ret: *mut status::Status, this: *const Self, corpus_value: ElementOfImplCorpusType);
}

pub trait GetTuple<_Tp0, _Tp1>: Sized {
    unsafe fn get(__t: Self) -> *const _Tp0;
}

pub trait GetElementOfImplCorpusType<_Tp1>: Sized {
    unsafe fn get(__t: Self) -> *const ElementOfImplCorpusType;
}

pub trait GetTuple_2<_Tp1, _Tp0>: Sized {
    unsafe fn get(__t: Self) -> *const _Tp1;
}

pub trait GetElementOfImplCorpusType_2<_Tp1>: Sized {
    unsafe fn get(__t: Self) -> *const _Tp1;
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosure<AggregateOfImplI32ArbitraryImpl, array<i32, 4>> as CallWith3I_2<(), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0, 0>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = AggregateOfImplValidateCorpusValueClosure::<AggregateOfImplI32ArbitraryImpl, array<i32, 4>>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosure<AggregateOfImplU8InRangeImplU8, array<u8, 16>> as CallWith15I: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>, i_6: integral_constant<usize>, i_7: integral_constant<usize>, i_8: integral_constant<usize>, i_9: integral_constant<usize>, i_10: integral_constant<usize>, i_11: integral_constant<usize>, i_12: integral_constant<usize>, i_13: integral_constant<usize>, i_14: integral_constant<usize>, i_15: integral_constant<usize>, i_16: integral_constant<usize>) = AggregateOfImplValidateCorpusValueClosure::<AggregateOfImplU8InRangeImplU8, array<u8, 16>>::call);

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, U: Copy, Inner2: Copy, Inner3: Copy, V: Copy, W: Copy, X: Copy>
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
        0,
        0,
    >
    for AggregateOfImplValidateCorpusValueClosure<
        AggregateOfImpl4<
            T,
            { RequireCustomCorpusType::No as i32 },
            Inner0,
            Domain<U>,
            Inner2,
            Inner3,
            tuple_4<V, CopyableAny, W, X>,
        >,
        tuple_4<V, CopyableAny, W, X>,
    >
where
    Inner0: ValidateCorpusValue<V, (), (), (), (), ()>,
    *const tuple_4<Inner0, Domain<U>, Inner2, Inner3>: template_utils::Get<*const Inner0, 0, Inner0, Domain<U>, Inner2, Inner3, 0>
        + template_utils::Get<*const Domain<U>, 1, Inner0, Domain<U>, Inner2, Inner3, 0>
        + template_utils::Get<*const Inner2, 2, Inner0, Domain<U>, Inner2, Inner3, 0>
        + template_utils::Get<*const Inner3, 3, Inner0, Domain<U>, Inner2, Inner3, 0>,
    *const tuple_4<V, CopyableAny, W, X>: template_utils::Get<*const V, 0, V, CopyableAny, W, X, 0>
        + template_utils::Get<*const CopyableAny, 1, V, CopyableAny, W, X, 0>
        + template_utils::Get<*const W, 2, V, CopyableAny, W, X, 0>
        + template_utils::Get<*const X, 3, V, CopyableAny, W, X, 0>,
    Domain<U>: ValidateCorpusValue<CopyableAny, (), (), (), (), ()>,
    Inner2: ValidateCorpusValue<W, (), (), (), (), ()>,
    Inner3: ValidateCorpusValue<X, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        AggregateOfImplValidateCorpusValueClosure::<
            AggregateOfImpl4<
                T,
                { RequireCustomCorpusType::No as i32 },
                Inner0,
                Domain<U>,
                Inner2,
                Inner3,
                tuple_4<V, CopyableAny, W, X>,
            >,
            tuple_4<V, CopyableAny, W, X>,
        >::call(this, i, i_2, i_3, i_4)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosure<AggregateOfImplU8SequenceContainerOfImplBool, TupleI32I32U8Allocator> as CallWith3I_2<(), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0, 0>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = AggregateOfImplValidateCorpusValueClosure::<AggregateOfImplU8SequenceContainerOfImplBool, TupleI32I32U8Allocator>::call);

#[cfg(feature = "unittests")]
impl<
    T: Copy,
    const REQUIRE_CUSTOM: i32,
    Inner0: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
>
    CallWithI_2<
        W,
        X,
        Y,
        Z,
        0,
        T2,
        T2_2,
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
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
    > for AggregateOfImplValidateCorpusValueClosure<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner0, U, V>, U>
where
    ContainerOfImplBase<Inner0, W, X, Y, Z, T2>: ValidateCorpusValueString<Y, T2_2>,
    *const V: GetI32<Inner0, 0, Inner0, Inner0> + GetI32<Inner0, 1, Inner0, Inner0>,
    *const U: Get<*const Y, 0, Y, Y> + Get<*const Y, 1, Y, Y>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        AggregateOfImplValidateCorpusValueClosure::<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner0, U, V>, U>::call::<
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
        >(this, i, i_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosure<AggregateOfImplI32InRangeImplWasmOpcode, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny> as CallWith3I_2<(), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0, 0>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = AggregateOfImplValidateCorpusValueClosure::<AggregateOfImplI32InRangeImplWasmOpcode, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosureWasmOpcode as CallWith3I_2<(), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0, 0>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosure<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2> as CallWith11I: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>, i_6: integral_constant<usize>, i_7: integral_constant<usize>, i_8: integral_constant<usize>, i_9: integral_constant<usize>, i_10: integral_constant<usize>, i_11: integral_constant<usize>, i_12: integral_constant<usize>) = AggregateOfImplValidateCorpusValueClosure::<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosure<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny> as CallWith8I: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>, i_6: integral_constant<usize>, i_7: integral_constant<usize>, i_8: integral_constant<usize>, i_9: integral_constant<usize>) = AggregateOfImplValidateCorpusValueClosure::<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosure<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleU8ListU8> as CallWith4I: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>) = AggregateOfImplValidateCorpusValueClosure::<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleU8ListU8>::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosureOpKind as CallWith3I_2<(), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0, 0>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call);

#[cfg(feature = "libv8.so")]
#[path = "../../../../../../embed/third_party/fuzztest/src/fuzztest/internal/domains/aggregate_of_impl.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
