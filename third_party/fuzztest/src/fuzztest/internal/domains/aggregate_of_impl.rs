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

use crate::lib::list::list;
use crate::lib::memory::allocator;
use crate::lib::optional::{
    NULLOPT, OptionalMoveBaseTrue, __optional_copy_base, __optional_destruct_base, __optional_move_base, optional,
    optional_2,
};
use crate::lib::type_traits::integral_constant;
use crate::third_party::abseil_cpp::absl::status::status;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "unittests")]
use crate::experimental::fuzztests::modules_fuzztest::{
    DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, ModuleGraphSpec, OpKind, StmtSpec, ThenExportSpec,
    ThenSettleKind, WrapperKind,
};
#[cfg(feature = "unittests")]
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
#[cfg(feature = "unittests")]
use crate::lib::absl::random::distributions::uniform_bit_gen_ref;
#[cfg(feature = "unittests")]
use crate::lib::json::value::Value;
#[cfg(feature = "unittests")]
use crate::lib::optional::{
    OptionalASTNode, OptionalASTNodeTuple, OptionalCopyableAny, OptionalCopyableAnyTuple,
    OptionalCopyableAnyTupleCopyableAny, OptionalCopyableAnyTupleCopyableAnyCopyableAny,
    OptionalCopyableAnyTupleCopyableAnyCopyableAny_2, OptionalCopyableAnyTupleTuple,
    OptionalElementOfImplCorpusTypeListU8, OptionalElementOfImplCorpusTypeTupleBool,
    OptionalElementOfImplCorpusTypeTupleCopyableAny, OptionalElementOfImplCorpusTypeTupleCopyableAny_2,
    OptionalElementOfImplCorpusTypeTupleCopyableAny_3, OptionalElementOfImplCorpusTypeTupleU8,
    OptionalElementOfImplCorpusTypeVariantTuple, OptionalElementOfImplCorpusTypeVariant_4,
    OptionalMoveBaseCopyableAnyTupleTuple, OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
    OptionalMoveBaseStringDictionaryEntry, OptionalStringTupleCopyableAny, OptionalTupleList, OptionalU8ListTuple,
    OptionalU8Tuple, OptionalU8TupleList, OptionalU8TupleTuple, OptionalVariantTuple,
};
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    TupleCopyableAnyTuple, TupleCopyableAnyTupleCopyableAny, TupleEdgeSpecSequenceContainerOfImpl,
    TupleElementOfImplCorpusTypeCopyableAnyTuple, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusType, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8,
    TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple,
    TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusTypeOptional,
    TupleElementOfImplCorpusTypeOptionalTuple, TupleI32ArbitraryImplBool, TupleI32ArbitraryImplI32,
    TupleI32ArbitraryImplI32ArbitraryImpl, TuplePatternNodeU16, TuplePatternNodeU8, TupleSimd128AggregateOfImpl,
    TupleSimd128ArraySimd128, TupleSimd128DomainDomain, TupleSimd128DomainDomainDomain, TupleThenSettleKind,
    TupleU8List, TupleU8ListTupleU8, TupleU8ListU8, TupleU8Optional, TupleWasmOpcodeBoolSimd128,
    TupleWasmOpcodeElementOfImplBool, TupleWasmOpcodeElementOfImplFuzzBinopOp, TupleWasmOpcodeElementOfImplSimd128,
    TupleWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl,
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWrapperKind, get_copy_vector, get_mut_u8_in_range_impl,
};
#[cfg(feature = "unittests")]
use crate::lib::type_traits::CallWith4InnerI32;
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
    ACTUAL_SIZE, ACTUAL_SIZE_2, ACTUAL_SIZE_3, ACTUAL_SIZE_4, AggregateOfImplU8InRangeImplSourceModuleSpec,
    AggregateOfImplU8InRangeImplU8, AggregateOfImplWasmOpcodeElementOfImplSimd128,
    AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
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
use crate::third_party::abseil_cpp::absl::status::statusor::{
    StatusOrCopyableAnyTuple, StatusOrElementOfImplCorpusTypeTupleCopyableAny,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::common::fuzztest_status_macros::fuzztest_return_if_not_ok;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::domain_core;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::domain_core::{ConstructConstructorOfClosure, ConstructString, Ctor};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::meta;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{container_of_impl, domain_base};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplString,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, ConstructCopy, ConstructCopyString, ConstructMove, ContainerOfImplBase,
    ContainerOfImplBaseI32Allocator, GrowOne, MutateElement, SequenceContainerOfImpl, SequenceContainerOfImplBase,
    SequenceContainerOfImplConstructorOfClosureSubType, SequenceContainerOfImplConstructorOfClosureValType,
    SequenceContainerOfImplDriverActionSpec, SequenceContainerOfImplFieldType, SequenceContainerOfImplI32,
    SequenceContainerOfImplI8ArbitraryImpl, SequenceContainerOfImplI8InRangeImpl, SequenceContainerOfImplModule,
    SequenceContainerOfImplRecursionGroup, SequenceContainerOfImplSourceModuleSpec,
    SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplU8, ValidateCorpusValueCopyableAny,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, GetValueAstNode, GetValueCopyableAny, GetValueI32, GetValueString, HasProbabilityToReturnSeed,
    HasProbabilityToReturnSeed_11, HasProbabilityToReturnSeed_2, HasProbabilityToReturnSeed_4, Init_3, Init_5, Init_6,
    Init_7, Init_8, PrintUserValue, ReportBadSeedAndExit, WithSeeds, WithSeedsSimd128, WithSeedsValue,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::UpdateMemoryDictionary;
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
    MapImplValue, ReversibleMapImplArbitrarySimdClosure,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers::{
    ParseWithDomainTupleClosure, SerializeWithDomainTupleClosure, parse_with_domain_tuple, parse_with_domain_tuple_2,
    serialize_with_domain_tuple,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::InitTraversalContext;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    CallWith2Values, CallWith2Values_10, CallWith2Values_17, CallWith2Values_2, CallWith2Values_3, CallWith2Values_4,
    CallWith2Values_6, CallWith2Values_7, CallWith3Values, CallWith3Values_2, CallWith3Values_4, CallWith3Values_5,
    CallWith3Values_6, CallWith3Values_7, CallWith3Values_8, CallWithIs, CallWithIsAnd2Is_2, CallWithIsAnd3Is_2,
    CallWithIsAndIs, CallWithUsize, CallWithUsize_10, CallWithUsize_11, CallWithUsize_2, CallWithUsize_3,
    CallWithUsize_4, CallWithUsize_5, CallWithUsize_7, CallWithUsize_8, CallWithUsize_9, Call_10, Call_12, Call_13,
    Call_14, Call_18, Call_22, Call_23, Call_25, Call_26, Call_27, Call_9, SwitchClosure, apply_index, apply_index_1,
    apply_index_1_2, apply_index_2, apply_index_2_2, apply_index_3, apply_index_3_2, apply_index_3_3, apply_index_4,
    apply_index_4_2, apply_index_4_3, bind_aggregate_value_18, switch,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::{
    Apply, FromCorpusClosure, IRObject, IRObjectToCorpusClosure, IRObjectToCorpusClosure_2,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::status::prefix;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry, TablesOfRecentCompares,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AggregatePrinterDriverActionSpec, AggregatePrinterModuleGraphSpec,
};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::NewWithZone;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::array::array;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::{Assign, NewCopy, NewMove, __policy_func, __policy_storage};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::list::{CreateNode, DeleteNode, __list_imp};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{ConstructAtChunkSourceChunk, DestroyAt};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::{
    OptionalElementOfImplCorpusTypeList, OptionalElementOfImplCorpusTypeTuple, OptionalI32List, OptionalI32Vector,
    OptionalMoveBaseI32List, OptionalStringBasicString, Reset, __optional_move_assign_base, __optional_storage_base,
    optional_3,
};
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
    ApplyTupleImplInitClosure, ApplyTupleImplInitClosureSimd128, ConstructCopyModule, ConstructCopySimd128,
    ConstructCopyUsize, ConstructCopyUsize_2, ConstructForwardArgs, ConstructForwardArgsI32, ConstructMoveUsize,
    ConstructMoveUsize_2, Destroy, Destroy_2, Destroy_3, NewCopyUsize, NewCopyUsize_2, NewMoveUsize, NewMoveUsize_2,
    TupleAggregateOfImpl, TupleElementOfImplArbitraryImpl, TupleI32I32, TupleI32I32U8, TupleI32I32U8Allocator,
    TupleI32I32_2, TupleI32List, TupleI32Vector, TupleImplUsize_2, TupleInRangeImpl, TupleList, TupleListList,
    TupleOptional, TupleOptionalOptional, TupleOptionalOptional_2, TupleOptionalOptional_3, TupleOptional_2,
    TupleSequenceContainerOfImpl, TupleStringBasicStringFlagsU16, TupleStringBasicStringFlagsU8, TupleTuple,
    TupleVector, __tuple_impl_3, __tuple_leaf, apply, apply_move, apply_move_2, apply_move_4, apply_move_5,
    apply_move_6, get_copy_0_tuple_2, get_copy_1_tuple_2, get_copy_2_3, get_mut, get_mut_0, get_mut_0_2, get_mut_0_3,
    get_mut_0_4, get_mut_0_tuple_2, get_mut_0_tuple_3, get_mut_1, get_mut_1_2, get_mut_1_3, get_mut_1_4,
    get_mut_1_tuple, get_mut_1_tuple_2, get_mut_1_tuple_3, get_mut_2, get_mut_2_3, get_mut_2_4, get_mut_2_tuple,
    get_mut_2_tuple_2, get_mut_3, get_mut_3_tuple, get_mut_3_tuple_2, get_mut_5, get_mut_6, get_mut_7,
    get_mut_optional_0, get_mut_optional_0_3, get_mut_optional_1, get_mut_optional_1_3, get_mut_optional_tuple,
    get_mut_optional_tuple_2, get_mut_tuple_ref_2, tuple, tuple_1, tuple_16, tuple_1_2, tuple_1_3, tuple_2, tuple_4,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::type_traits::{
    CallWith2Inner, CallWith2InnerDriverActionKind, CallWith3InnerPatternNode, CallWith4Inner, CallWithInnerI32,
    CallWithInnerModule,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::{in_place_t, pair};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::{VectorConstructTransaction, vector};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::flags::Flags;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::fast_hash;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::{
    OperatorBase, StatusOrData, StatusOrData_2,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::status::status::ok_status;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::status::statusor::{
    ConstructInPlaceT, StatusOr, StatusOrElementOfImplCorpusTypeTupleElementOfImplCorpusType,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    DomainModel, GetPrinter, GetPrinter_2, GetPrinter_3, GetPrinter_4, TypedDomainConcept,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{AggregatePrinter, AutodetectAggregatePrinter};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::strings::internal::str_format::arg;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::strings::internal::str_format::arg::FormatArgImpl;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::variant::variant_2;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::simd128::Simd128;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::lib::vector::VectorBool;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::regexp::regexp_bytecode_generator::GetI8;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::utils::boxed_float::Float32;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::value_type::ValueType;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_opcodes::WasmOpcode;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RequireCustomCorpusType {
    No,
    Yes,
}

#[cfg(feature = "unittests")]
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
rt::derives!([T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, U: Copy] AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>, base: DomainBase<AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>);

#[cfg(feature = "unittests")]
pub type AggregateOfImplI32ArbitraryImpl = AggregateOfImpl4<
    array<i32, 4>,
    { RequireCustomCorpusType::No as i32 },
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
>;

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, U: Copy>
    AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>
{
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        TupleImplUsize_2<Inner0, Inner1, Inner2, Inner3>: ConstructMoveUsize_2,
    {
        *self.p().cast::<DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>>().m() =
            DomainBase::<
                AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>,
                T,
                U,
                vector<U, allocator<U>>,
                vector<T, allocator<T>>,
            >::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        p1: in_place_t,
        inner: Ptr<Inner0>,
        inner_2: Ptr<Inner1>,
        inner_3: Ptr<Inner2>,
        inner_4: Ptr<Inner3>,
    ) where
        DomainModel<Self, T>: rt::Destroy + domain_base::Construct<Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
        TupleImplUsize_2<Inner0, Inner1, Inner2, Inner3>:
            ConstructForwardArgsI32<Ptr<Inner0>, Ptr<Inner1>, Inner2, Inner3>,
    {
        *self.p().cast::<DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>>().m() = DomainBase::<
            AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>,
            T,
            U,
            vector<U, allocator<U>>,
            vector<T, allocator<T>>,
        >::new(
        );
        self.inner.construct::<Ptr<Inner0>, Ptr<Inner1>>(inner, inner_2, inner_3, inner_4);
    }

    #[inline]
    pub unsafe fn mutate<V: Copy, W: Copy, X: Copy, Y: Copy>(
        &self,
        val: Ptr<U>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) where
        Ptr<U>: BindAggregate<tuple_4<Ptr<V>, Ptr<W>, Ptr<X>, Ptr<Y>>>,
        SwitchClosure<4, AggregateOfImplMutateClosure<Self, tuple_4<Ptr<V>, Ptr<W>, Ptr<X>, Ptr<Y>>>>: CallWith3Values<
            unsafe fn(*mut AggregateOfImplMutateClosure<Self, tuple_4<Ptr<V>, Ptr<W>, Ptr<X>, Ptr<Y>>>),
        >,
    {
        let size = rt::room!(integral_constant<i32>);
        let mut bound = <Ptr<U> as BindAggregate<tuple_4<Ptr<V>, Ptr<W>, Ptr<X>, Ptr<Y>>>>::bind_aggregate(val, size);
        // Filter the tuple to only the mutable fields.
        // The const ones can't be mutated.
        // Eg in `std::pair<const int, int>` for maps.
        let offset = uniform_bit_gen_ref(prng.p(), 0, ACTUAL_SIZE_4 as i32);
        switch::<4, _>(
            offset as usize,
            AggregateOfImplMutateClosure::<
                AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>,
                tuple_4<Ptr<V>, Ptr<W>, Ptr<X>, Ptr<Y>>,
            > {
                this_: self.p(),
                bound: bound.p(),
                prng: prng.p(),
                metadata,
                only_shrink: only_shrink.p(),
            },
        );
    }

    #[inline]
    pub unsafe fn update_memory_dictionary<V: Copy, W: Copy, X: Copy, Y: Copy>(
        &self,
        val: Ptr<U>,
        mut cmp_tables: Ptr<TablesOfRecentCompares>,
    ) where
        Ptr<U>: BindAggregate<tuple_4<Ptr<V>, Ptr<W>, Ptr<X>, Ptr<Y>>>,
        UpdateMemoryDictionaryClosure<Self, tuple_4<Ptr<V>, Ptr<W>, Ptr<X>, Ptr<Y>>>: CallWith3Values_4,
    {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = <Ptr<U> as BindAggregate<tuple_4<Ptr<V>, Ptr<W>, Ptr<X>, Ptr<Y>>>>::bind_aggregate(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_4(UpdateMemoryDictionaryClosure::<
            AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>,
            tuple_4<Ptr<V>, Ptr<W>, Ptr<X>, Ptr<Y>>,
        > {
            this_: self.p(),
            bound: bound.p(),
            cmp_tables: cmp_tables.p(),
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<status::Status>, corpus_value: Ptr<U>)
    where
        AggregateOfImplValidateCorpusValueClosure<Self, U>: CallWith3Values_2,
    {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_4(AggregateOfImplValidateCorpusValueClosure::<
            AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>,
            U,
        > {
            result: ret,
            this_: self.p(),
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
    pub unsafe fn destroy_2(&self)
    where
        __tuple_leaf<2, Inner1>: Destroy<()>,
        __tuple_leaf<1, Inner1>: Destroy<()>,
        __tuple_leaf<0, Inner0>: Destroy<()>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
        __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: functional::Destroy,
    {
        self.inner.destroy();
        DomainBase::<
            AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner1, ArbitraryImpl<U>, V>,
            T,
            V,
            vector<V, allocator<V>>,
            vector<T, allocator<T>>,
        >::destroy_2(self);
    }
}

#[cfg(feature = "unittests")]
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
    pub _of: PhantomData<(Inner0, Inner1)>,
}

#[cfg(feature = "unittests")]
rt::derives!([T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy] AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>, base: DomainBase<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>);

#[cfg(feature = "unittests")]
pub type AggregateOfImplSimd128 = AggregateOfImpl<
    array<Simd128, 2>,
    { RequireCustomCorpusType::No as i32 },
    Domain<Simd128>,
    Domain<Simd128>,
    TupleCopyableAnyCopyableAny,
    TupleSimd128Domain,
>;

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
        tuple<U, V, W>,
        vector<tuple<U, V, W>, allocator<tuple<U, V, W>>>,
        vector<T, allocator<T>>,
    >,
    pub inner: tuple<Inner0, Inner1, Inner2>,
}

#[cfg(feature = "unittests")]
rt::derives!([T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy] AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>, base: DomainBase<AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>, T, tuple<U, V, W>, vector<tuple<U, V, W>, allocator<tuple<U, V, W>>>, vector<T, allocator<T>>>);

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
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        VectorConstructTransaction<
            tuple<U, V, W>,
            allocator<tuple<U, V, W>>,
            vector<tuple<U, V, W>, allocator<tuple<U, V, W>>>,
        >: rt::Destroy,
        Ptr<tuple<U, V, W>>: ConstructAtChunkSourceChunk<Ptr<tuple<U, V, W>>, Ptr<tuple<U, V, W>>, 0, 0, false>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
        __tuple_impl_3<Inner0, Inner1, Inner2>: ConstructCopyUsize,
    {
        *self
            .p()
            .cast::<DomainBase<
                Self,
                T,
                tuple<U, V, W>,
                vector<tuple<U, V, W>, allocator<tuple<U, V, W>>>,
                vector<T, allocator<T>>,
            >>()
            .m() = DomainBase::<
            AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
            T,
            tuple<U, V, W>,
            vector<tuple<U, V, W>, allocator<tuple<U, V, W>>>,
            vector<T, allocator<T>>,
        >::new_copy(other.cast());
        self.inner.construct_copy(other.inner.p());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        __tuple_impl_3<Inner0, Inner1, Inner2>: ConstructMoveUsize,
    {
        *self
            .p()
            .cast::<DomainBase<
                Self,
                T,
                tuple<U, V, W>,
                vector<tuple<U, V, W>, allocator<tuple<U, V, W>>>,
                vector<T, allocator<T>>,
            >>()
            .m() = DomainBase::<
            AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
            T,
            tuple<U, V, W>,
            vector<tuple<U, V, W>, allocator<tuple<U, V, W>>>,
            vector<T, allocator<T>>,
        >::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        __tuple_impl_3<Inner0, Inner1, Inner2>: Destroy_2,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
        __tuple_impl_3<U, V, W>: Destroy_2,
    {
        self.inner.destroy();
        DomainBase::<
            AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
            T,
            tuple<U, V, W>,
            vector<tuple<U, V, W>, allocator<tuple<U, V, W>>>,
            vector<T, allocator<T>>,
        >::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, p1: in_place_t, inner: Ptr<Inner0>, inner_2: Ptr<Inner1>, inner_3: Ptr<Inner2>)
    where
        DomainModel<Self, T>: rt::Destroy + domain_base::Construct<Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
        __tuple_impl_3<Inner0, Inner1, Inner2>: ConstructForwardArgs<Ptr<Inner0>, Ptr<Inner1>, Inner2, Inner0>,
    {
        *self
            .p()
            .cast::<DomainBase<
                Self,
                T,
                tuple<U, V, W>,
                vector<tuple<U, V, W>, allocator<tuple<U, V, W>>>,
                vector<T, allocator<T>>,
            >>()
            .m() = DomainBase::<
            AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
            T,
            tuple<U, V, W>,
            vector<tuple<U, V, W>, allocator<tuple<U, V, W>>>,
            vector<T, allocator<T>>,
        >::new();
        self.inner.construct_with_3_values::<Inner0, Ptr<Inner0>, Ptr<Inner1>>(inner, inner_2, inner_3);
    }

    #[inline]
    pub unsafe fn init_bit_gen_ref(&self, ret: Ptr<tuple<U, V, W>>, mut prng: BitGenRef)
    where
        optional<tuple<U, V, W>, __optional_move_base<tuple<U, V, W>, __optional_destruct_base<tuple<U, V, W>>>>:
            rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        __split_buffer<tuple<U, V, W>>: rt::Destroy,
        __tuple_impl_3<U, V, W>: ConstructCopyUsize + Destroy_2,
        Ptr<tuple<U, V, W>>: ApplyTupleImplInitClosure<
                AggregateOfImplInitClosure_3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2>,
                Inner0,
                Inner1,
                Inner2,
                Ptr<tuple<Inner0, Inner1, Inner2>>,
            > + ConstructAtChunkSourceChunk<Ptr<tuple<U, V, W>>, tuple<U, V, W>, 0, 0, false>,
        AggregateOfImplFromValueClosure<T, Self>: CallWith2Values_4<U, V, W>,
        DomainBase<Self, T, tuple<U, V, W>>: ReportBadSeedAndExit<T>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        Self: HasProbabilityToReturnSeed<T, tuple<U, V, W>>,
        AggregateOfImplValidateCorpusValueClosure<Self, tuple<U, V, W>>: CallWith2Values_2,
    {
        {
            rt::object!(optional<tuple<U, V, W>, __optional_move_base<tuple<U, V, W>, __optional_destruct_base<tuple<U, V, W>>>>, mut seed = self.maybe_get_random_seed(prng));
            if seed.to_bool_2() {
                ret.construct_copy(seed.deref_mut_2());
                return;
            }
        }
        apply_move_5(
            ret,
            Ptr::to(&mut AggregateOfImplInitClosure_3::<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2> {
                prng: prng.p(),
                _of: PhantomData,
            }),
            self.inner.p(),
        );
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx_bit_gen_ref(
        &self,
        ret: Ptr<StatusOr<tuple<U, V, W>>>,
        mut prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<Self>>,
    ) where
        optional<tuple<U, V, W>, __optional_move_base<tuple<U, V, W>, __optional_destruct_base<tuple<U, V, W>>>>:
            rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        __split_buffer<tuple<U, V, W>>: rt::Destroy,
        __tuple_impl_3<U, V, W>: ConstructMoveUsize + Destroy_2 + ConstructCopyUsize,
        AggregateOfImplInitWithTraversalCtxClosure<Self>: CallWithIsAnd2Is_2<U, V, W>,
        Ptr<tuple<U, V, W>>: ConstructAtChunkSourceChunk<Ptr<tuple<U, V, W>>, tuple<U, V, W>, 0, 0, false>,
        AggregateOfImplFromValueClosure<T, Self>: CallWith2Values_4<U, V, W>,
        DomainBase<Self, T, tuple<U, V, W>>: ReportBadSeedAndExit<T>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        Self: HasProbabilityToReturnSeed<T, tuple<U, V, W>>,
        AggregateOfImplValidateCorpusValueClosure<Self, tuple<U, V, W>>: CallWith2Values_2,
    {
        fuzztest_return_if_not_ok!(ctx, ret);
        {
            rt::object!(optional<tuple<U, V, W>, __optional_move_base<tuple<U, V, W>, __optional_destruct_base<tuple<U, V, W>>>>, mut seed = self.maybe_get_random_seed(prng));
            if seed.to_bool_2() {
                ret.construct_from_value_2(seed.deref_move_2());
                return;
            }
        }
        apply_index_3_2(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure::<
                AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
            > {
                this_: self.p(),
                prng: prng.p(),
                ctx,
            },
        );
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<tuple<U, V, W>>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) where
        SwitchClosure<3, AggregateOfImplMutateClosure<Self, tuple<Ptr<U>, Ptr<V>, Ptr<W>>>>:
            CallWith2Values<unsafe fn(*mut AggregateOfImplMutateClosure<Self, tuple<Ptr<U>, Ptr<V>, Ptr<W>>>)>,
    {
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_18(val, size);
        // Filter the tuple to only the mutable fields.
        // The const ones can't be mutated.
        // Eg in `std::pair<const int, int>` for maps.
        let offset = uniform_bit_gen_ref(prng.p(), 0, ACTUAL_SIZE_3 as i32);
        switch::<3, _>(
            offset as usize,
            AggregateOfImplMutateClosure::<
                AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
                tuple<Ptr<U>, Ptr<V>, Ptr<W>>,
            > {
                this_: self.p(),
                bound: bound.p(),
                prng: prng.p(),
                metadata,
                only_shrink: only_shrink.p(),
            },
        );
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(&self, val: Ptr<tuple<U, V, W>>, mut cmp_tables: Ptr<TablesOfRecentCompares>)
    where
        UpdateMemoryDictionaryClosure<Self, tuple<Ptr<U>, Ptr<V>, Ptr<W>>>: CallWith2Values_7,
    {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_18(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_3(UpdateMemoryDictionaryClosure::<
            AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
            tuple<Ptr<U>, Ptr<V>, Ptr<W>>,
        > {
            this_: self.p(),
            bound: bound.p(),
            cmp_tables: cmp_tables.p(),
        });
    }

    #[inline]
    pub unsafe fn get_value(&self, value: Ptr<tuple<U, V, W>>) -> T
    where
        AggregateOfImplGetValueClosure<Self, tuple<U, V, W>>: CallWith2Values_6<T>,
    {
        apply_index_3_3(AggregateOfImplGetValueClosure::<
            AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
            tuple<U, V, W>,
        > {
            this_: self.p(),
            value,
        })
    }

    #[inline]
    pub unsafe fn get_value_tuple(&self, ret: Ptr<T>, value: Ptr<tuple<U, V, W>>)
    where
        AggregateOfImplGetValueClosure<Self, tuple<U, V, W>>: CallWith2Values_17<T>,
    {
        apply_index_3_2(
            ret,
            AggregateOfImplGetValueClosure::<
                AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
                tuple<U, V, W>,
            > {
                this_: self.p(),
                value,
            },
        );
    }

    #[inline]
    pub unsafe fn from_value(
        &self,
        ret: Ptr<
            optional<tuple<U, V, W>, __optional_move_base<tuple<U, V, W>, __optional_destruct_base<tuple<U, V, W>>>>,
        >,
        value: Ptr<T>,
    ) where
        AggregateOfImplFromValueClosure<T, Self>: CallWith2Values_4<U, V, W>,
    {
        apply_index_3_2(
            ret,
            AggregateOfImplFromValueClosure::<T, AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>> {
                value,
                this_: self.p(),
            },
        );
    }

    /// Use the generic serializer when no custom corpus type is used, since it is
    /// more efficient. Eg a string value can be serialized as a string instead of
    /// as a sequence of char values.
    #[inline]
    pub unsafe fn parse_corpus(
        &self,
        ret: Ptr<
            optional<tuple<U, V, W>, __optional_move_base<tuple<U, V, W>, __optional_destruct_base<tuple<U, V, W>>>>,
        >,
        obj: Ptr<IRObject>,
    ) where
        ParseWithDomainTupleClosure<tuple<Inner0, Inner1, Inner2>>: CallWith2Values_10<U, V, W>,
    {
        parse_with_domain_tuple::<_, _, 3, _, _, _>(ret, self.inner.p(), obj, 0);
    }

    #[inline]
    pub unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<tuple<U, V, W>>)
    where
        SerializeWithDomainTupleClosure<tuple<Inner0, Inner1, Inner2>, tuple<U, V, W>>: CallWith2Values_3,
    {
        serialize_with_domain_tuple::<_, _, 3>(ret, self.inner.p(), v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<status::Status>, corpus_value: Ptr<tuple<U, V, W>>)
    where
        AggregateOfImplValidateCorpusValueClosure<Self, tuple<U, V, W>>: CallWith2Values_2,
    {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_3(AggregateOfImplValidateCorpusValueClosure::<
            AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
            tuple<U, V, W>,
        > {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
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
> AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, tuple_4<U, V, W, X>>
{
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        VectorConstructTransaction<
            tuple_4<U, V, W, X>,
            allocator<tuple_4<U, V, W, X>>,
            vector<tuple_4<U, V, W, X>, allocator<tuple_4<U, V, W, X>>>,
        >: rt::Destroy,
        Ptr<tuple_4<U, V, W, X>>:
            ConstructAtChunkSourceChunk<Ptr<tuple_4<U, V, W, X>>, Ptr<tuple_4<U, V, W, X>>, 0, 0, false>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
        TupleImplUsize_2<Inner0, Inner1, Inner2, Inner3>: ConstructCopyUsize_2,
    {
        *self
            .p()
            .cast::<DomainBase<
                Self,
                T,
                tuple_4<U, V, W, X>,
                vector<tuple_4<U, V, W, X>, allocator<tuple_4<U, V, W, X>>>,
                vector<T, allocator<T>>,
            >>()
            .m() = DomainBase::<
            AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, tuple_4<U, V, W, X>>,
            T,
            tuple_4<U, V, W, X>,
            vector<tuple_4<U, V, W, X>, allocator<tuple_4<U, V, W, X>>>,
            vector<T, allocator<T>>,
        >::new_copy(other.cast());
        self.inner.construct_copy(other.inner.p());
    }

    #[inline]
    pub unsafe fn get_value(&self, value: Ptr<tuple_4<U, V, W, X>>) -> T
    where
        AggregateOfImplGetValueClosure<Self, tuple_4<U, V, W, X>>: CallWith3Values_6<T>,
    {
        apply_index_4_3(AggregateOfImplGetValueClosure::<
            AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, tuple_4<U, V, W, X>>,
            tuple_4<U, V, W, X>,
        > {
            this_: self.p(),
            value,
        })
    }

    #[inline]
    pub unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<tuple_4<U, V, W, X>>)
    where
        SerializeWithDomainTupleClosure<tuple_4<Inner0, Inner1, Inner2, Inner3>, tuple_4<U, V, W, X>>:
            CallWith3Values_7,
    {
        serialize_with_domain_tuple::<_, _, 4>(ret, self.inner.p(), v);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3, tuple_4<U, V, W, X>>
{
    #[inline]
    pub unsafe fn destroy(&self)
    where
        TupleImplUsize_2<Inner0, Inner1, Inner2, Inner3>: Destroy_3,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
        TupleImplUsize_2<U, V, W, X>: Destroy_3,
    {
        self.inner.destroy();
        DomainBase::<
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
            vector<tuple_4<U, V, W, X>, allocator<tuple_4<U, V, W, X>>>,
            vector<T, allocator<T>>,
        >::destroy(self);
    }

    #[inline]
    pub unsafe fn init<const N: usize, const M: usize>(&self, ret: Ptr<tuple_4<U, V, W, X>>, mut prng: BitGenRef)
    where
        vector<T, allocator<T>>: rt::Destroy,
        optional<
            tuple_4<U, V, W, X>,
            __optional_move_base<tuple_4<U, V, W, X>, __optional_destruct_base<tuple_4<U, V, W, X>>>,
        >: rt::Destroy,
        DomainBase<Self, T, tuple_4<U, V, W, X>>: WithSeeds<T, Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        Self: HasProbabilityToReturnSeed_4<T, tuple_4<U, V, W, X>>,
        TupleImplUsize_2<U, V, W, X>: NewCopyUsize_2,
        Ptr<tuple_4<U, V, W, X>>: ApplyTupleImplInitClosureSimd128<
                AggregateOfImplInitClosure<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, Inner3>,
                tuple_4<Inner0, Inner1, Inner2, Inner3>,
                Ptr<tuple_4<Inner0, Inner1, Inner2, Inner3>>,
                N,
                M,
            >,
    {
        {
            rt::object!(optional<tuple_4<U, V, W, X>, __optional_move_base<tuple_4<U, V, W, X>, __optional_destruct_base<tuple_4<U, V, W, X>>>>, mut seed = self.maybe_get_random_seed_bit_gen_ref_4(prng));
            if seed.to_bool_2() {
                *ret.m() = tuple_4::<U, V, W, X>::new_copy(seed.deref_mut_2());
                return;
            }
        }
        apply_move_6::<_, _, _, N, M>(
            ret,
            Ptr::to(&mut AggregateOfImplInitClosure::<
                T,
                { RequireCustomCorpusType::No as i32 },
                Inner0,
                Inner1,
                Inner2,
                Inner3,
            > {
                prng: prng.p(),
                _of: PhantomData,
            }),
            self.inner.p(),
        );
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<tuple_4<U, V, W, X>>>,
        mut prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<Self>>,
    ) where
        vector<T, allocator<T>>: rt::Destroy,
        optional<
            tuple_4<U, V, W, X>,
            __optional_move_base<tuple_4<U, V, W, X>, __optional_destruct_base<tuple_4<U, V, W, X>>>,
        >: rt::Destroy + ToBool + Deref_2<tuple_4<U, V, W, X>>,
        DomainBase<
            Self,
            T,
            tuple_4<U, V, W, X>,
            vector<tuple_4<U, V, W, X>, allocator<tuple_4<U, V, W, X>>>,
            vector<T, allocator<T>>,
        >: WithSeeds<T, Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        Self: HasProbabilityToReturnSeed_4<T, tuple_4<U, V, W, X>>,
        TupleImplUsize_2<U, V, W, X>: NewCopyUsize_2 + NewMoveUsize,
        AggregateOfImplInitWithTraversalCtxClosure<Self>: CallWithIsAnd3Is_2<tuple_4<U, V, W, X>>,
    {
        fuzztest_return_if_not_ok!(ctx, ret);
        {
            rt::object!(optional<tuple_4<U, V, W, X>, __optional_move_base<tuple_4<U, V, W, X>, __optional_destruct_base<tuple_4<U, V, W, X>>>>, mut seed = self.maybe_get_random_seed_bit_gen_ref_4(prng));
            if <optional<
                tuple_4<U, V, W, X>,
                __optional_move_base<tuple_4<U, V, W, X>, __optional_destruct_base<tuple_4<U, V, W, X>>>,
            > as ToBool>::to_bool(&seed)
            {
                ret.construct_from_value_2(<optional<
                    tuple_4<U, V, W, X>,
                    __optional_move_base<tuple_4<U, V, W, X>, __optional_destruct_base<tuple_4<U, V, W, X>>>,
                > as Deref_2<tuple_4<U, V, W, X>>>::deref(&seed));
                return;
            }
        }
        apply_index_4_2(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure::<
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
                this_: self.p(),
                prng: prng.p(),
                ctx,
            },
        );
    }

    #[inline]
    pub unsafe fn from_value(
        &self,
        ret: Ptr<
            optional<
                tuple_4<U, V, W, X>,
                __optional_move_base<tuple_4<U, V, W, X>, __optional_destruct_base<tuple_4<U, V, W, X>>>,
            >,
        >,
        value: Ptr<T>,
    ) where
        AggregateOfImplFromValueClosure<T, Self>: CallWith3Values_5<U, V, W, X>,
    {
        apply_index_4_2(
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
                this_: self.p(),
            },
        );
    }

    #[inline]
    pub unsafe fn parse_corpus(
        &self,
        ret: Ptr<
            optional<
                tuple_4<U, V, W, X>,
                __optional_move_base<tuple_4<U, V, W, X>, __optional_destruct_base<tuple_4<U, V, W, X>>>,
            >,
        >,
        obj: Ptr<IRObject>,
    ) where
        ParseWithDomainTupleClosure<tuple_4<Inner0, Inner1, Inner2, Inner3>>: CallWith3Values_8<U, V, W, X>,
    {
        parse_with_domain_tuple::<_, _, 4, _, _, _>(ret, self.inner.p(), obj, 0);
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

#[cfg(feature = "unittests")]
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
    pub _of: PhantomData<Inner0>,
}

#[cfg(feature = "unittests")]
rt::derives!([T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, U: Copy, V: Copy] AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>, base: DomainBase<AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>);

#[cfg(feature = "unittests")]
pub type AggregateOfImplI32 = AggregateOfImpl1<
    tuple_1_2,
    { RequireCustomCorpusType::No as i32 },
    InRangeImpl<i32>,
    tuple_1_2,
    TupleInRangeImpl<InRangeImpl<i32>>,
>;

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
    AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>,
    AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>,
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
impl<T: Copy, const REQUIRE_CUSTOM: i32, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    AggregateOfImpl<
        T,
        REQUIRE_CUSTOM,
        SequenceContainerOfImpl<U, V, W, X, Y>,
        SequenceContainerOfImpl<U, V, W, X, Y>,
        Z,
        TupleSequenceContainerOfImpl<SequenceContainerOfImpl<U, V, W, X, Y>>,
    >
{
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        ContainerOfImplBase<SequenceContainerOfImpl<U, V, W, X, Y>, U, V, W, X, Y>: ConstructMove,
    {
        *self.p().cast::<DomainBase<Self, T, Z, vector<Z, allocator<Z>>, vector<T, allocator<T>>>>().m() =
            DomainBase::<
                AggregateOfImpl<
                    T,
                    REQUIRE_CUSTOM,
                    SequenceContainerOfImpl<U, V, W, X, Y>,
                    SequenceContainerOfImpl<U, V, W, X, Y>,
                    Z,
                    TupleSequenceContainerOfImpl<SequenceContainerOfImpl<U, V, W, X, Y>>,
                >,
                T,
                Z,
                vector<Z, allocator<Z>>,
                vector<T, allocator<T>>,
            >::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        VectorConstructTransaction<Z, allocator<Z>, vector<Z, allocator<Z>>>: rt::Destroy,
        Ptr<Z>: ConstructAtChunkSourceChunk<Ptr<Z>, Ptr<Z>, 0, 0, false>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
        ContainerOfImplBase<SequenceContainerOfImpl<U, V, W, X, Y>, U, V, W, X, Y>: ConstructCopy,
    {
        *self.p().cast::<DomainBase<Self, T, Z, vector<Z, allocator<Z>>, vector<T, allocator<T>>>>().m() =
            DomainBase::<
                AggregateOfImpl<
                    T,
                    REQUIRE_CUSTOM,
                    SequenceContainerOfImpl<U, V, W, X, Y>,
                    SequenceContainerOfImpl<U, V, W, X, Y>,
                    Z,
                    TupleSequenceContainerOfImpl<SequenceContainerOfImpl<U, V, W, X, Y>>,
                >,
                T,
                Z,
                vector<Z, allocator<Z>>,
                vector<T, allocator<T>>,
            >::new_copy(other.cast());
        self.inner.construct_copy(other.inner.p());
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
        ContainerOfImplBase<SequenceContainerOfImpl<U, V, W, X, Y>, U, V, W, X, Y>: container_of_impl::Destroy_2,
        Ptr<Z>: DestroyAt<()>,
    {
        self.inner.destroy();
        DomainBase::<
            AggregateOfImpl<
                T,
                REQUIRE_CUSTOM,
                SequenceContainerOfImpl<U, V, W, X, Y>,
                SequenceContainerOfImpl<U, V, W, X, Y>,
                Z,
                TupleSequenceContainerOfImpl<SequenceContainerOfImpl<U, V, W, X, Y>>,
            >,
            T,
            Z,
            vector<Z, allocator<Z>>,
            vector<T, allocator<T>>,
        >::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        p1: in_place_t,
        inner: Ptr<SequenceContainerOfImpl<U, V, W, X, Y>>,
        inner_2: Ptr<SequenceContainerOfImpl<U, V, W, X, Y>>,
    ) where
        DomainModel<Self, T>: rt::Destroy + domain_base::Construct<Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
        ContainerOfImplBase<SequenceContainerOfImpl<U, V, W, X, Y>, U, V, W, X, Y>: ConstructMove,
    {
        *self.p().cast::<DomainBase<Self, T, Z, vector<Z, allocator<Z>>, vector<T, allocator<T>>>>().m() = DomainBase::<
            AggregateOfImpl<
                T,
                REQUIRE_CUSTOM,
                SequenceContainerOfImpl<U, V, W, X, Y>,
                SequenceContainerOfImpl<U, V, W, X, Y>,
                Z,
                TupleSequenceContainerOfImpl<SequenceContainerOfImpl<U, V, W, X, Y>>,
            >,
            T,
            Z,
            vector<Z, allocator<Z>>,
            vector<T, allocator<T>>,
        >::new(
        );
        self.inner.construct(inner, inner_2);
    }
}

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
impl<T: Copy, const REQUIRE_CUSTOM: i32, U: Copy, V: Copy, W: Copy>
    AggregateOfImpl1<
        T,
        REQUIRE_CUSTOM,
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
        TupleList<list<W, allocator<W>>>,
    >
{
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        ContainerOfImplBase<
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            vector<U, allocator<U>>,
            V,
            list<W, allocator<W>>,
        >: ConstructMove,
    {
        *self.p().cast::<DomainBase<Self, T, TupleList<list<W, allocator<W>>>>>().m() =
            <DomainBase<
                AggregateOfImpl1<
                    T,
                    REQUIRE_CUSTOM,
                    SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
                    TupleList<list<W, allocator<W>>>,
                >,
                T,
                TupleList<list<W, allocator<W>>>,
            >>::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        VectorConstructTransaction<
            TupleList<list<W, allocator<W>>>,
            allocator<TupleList<list<W, allocator<W>>>>,
            vector<TupleList<list<W, allocator<W>>>, allocator<TupleList<list<W, allocator<W>>>>>,
        >: rt::Destroy,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
        ContainerOfImplBase<
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            vector<U, allocator<U>>,
            V,
            list<W, allocator<W>>,
        >: ConstructCopy,
        __list_imp<W, allocator<W>>: CreateNode<W, W, Ptr<W>>,
    {
        *self.p().cast::<DomainBase<Self, T, TupleList<list<W, allocator<W>>>>>().m() =
            <DomainBase<
                AggregateOfImpl1<
                    T,
                    REQUIRE_CUSTOM,
                    SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
                    TupleList<list<W, allocator<W>>>,
                >,
                T,
                TupleList<list<W, allocator<W>>>,
            >>::new_copy(other.cast());
        self.inner.construct_copy(other.inner.p());
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
        ContainerOfImplBase<
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            vector<U, allocator<U>>,
            V,
            list<W, allocator<W>>,
        >: container_of_impl::Destroy_2,
        __list_imp<W, allocator<W>>: DeleteNode<W, ()>,
    {
        self.inner.destroy();
        <DomainBase<
            AggregateOfImpl1<
                T,
                REQUIRE_CUSTOM,
                SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
                TupleList<list<W, allocator<W>>>,
            >,
            T,
            TupleList<list<W, allocator<W>>>,
        >>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        p1: in_place_t,
        inner: Ptr<SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>>,
    ) where
        DomainModel<Self, T>: rt::Destroy + domain_base::Construct<Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
        ContainerOfImplBase<
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            vector<U, allocator<U>>,
            V,
            list<W, allocator<W>>,
        >: ConstructMove,
    {
        *self.p().cast::<DomainBase<Self, T, TupleList<list<W, allocator<W>>>>>().m() = <DomainBase<
            AggregateOfImpl1<
                T,
                REQUIRE_CUSTOM,
                SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
                TupleList<list<W, allocator<W>>>,
            >,
            T,
            TupleList<list<W, allocator<W>>>,
        >>::new();
        self.inner.construct(inner);
    }

    #[inline]
    pub unsafe fn init_bit_gen_ref(&self, ret: Ptr<TupleList<list<W, allocator<W>>>>, mut prng: BitGenRef)
    where
        list<W, allocator<W>>: rt::Destroy,
        optional<
            TupleList<list<W, allocator<W>>>,
            __optional_move_base<
                TupleList<list<W, allocator<W>>>,
                __optional_destruct_base<TupleList<list<W, allocator<W>>>>,
            >,
        >: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        __split_buffer<TupleList<list<W, allocator<W>>>>: rt::Destroy,
        TupleList<list<W, allocator<W>>>: rt::Destroy,
        optional<
            list<W, allocator<W>>,
            __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
        >: rt::Destroy,
        __list_imp<W, allocator<W>>: CreateNode<W, W, Ptr<W>> + DeleteNode<W, ()>,
        SequenceContainerOfImplBase<vector<U, allocator<U>>, V, list<W, allocator<W>>>: Init<list<W, allocator<W>>>,
        Ptr<T>: BindAggregate<tuple_1<Ptr<vector<U, allocator<U>>>>>,
        ContainerOfImplBase<
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            vector<U, allocator<U>>,
            V,
            list<W, allocator<W>>,
        >: FromValue<W, vector<U, allocator<U>>>,
        Self: domain_base::ValidateCorpusValue<TupleList<list<W, allocator<W>>>>
            + HasProbabilityToReturnSeed<T, TupleList<list<W, allocator<W>>>>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        AutodetectAggregatePrinter: PrintUserValue<T>,
    {
        {
            rt::object!(optional<TupleList<list<W, allocator<W>>>, __optional_move_base<TupleList<list<W, allocator<W>>>, __optional_destruct_base<TupleList<list<W, allocator<W>>>>>>, mut seed = self.maybe_get_random_seed(prng));
            if seed.to_bool() {
                ret.construct_copy(seed.deref_mut());
                return;
            }
        }
        apply_move_2(
            ret,
            Ptr::to(&mut AggregateOfImplInitClosure_4::<
                T,
                REQUIRE_CUSTOM,
                SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            > {
                prng: prng.p(),
                _of: PhantomData,
            }),
            self.inner.p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub type AggregateOfImplModuleGraphSpec = AggregateOfImpl1<
    TupleModuleGraphSpec,
    { RequireCustomCorpusType::No as i32 },
    AggregateOfImplDriverActionSpec,
    TupleU8Tuple,
    TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>,
>;

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, U: Copy>
    AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, TupleAggregateOfImpl<Inner0>>
{
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        __tuple_leaf<0, Inner0>: crate::lib::tuple::ConstructMove,
    {
        *self.p().cast::<DomainBase<Self, T, U>>().m() =
            <DomainBase<AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, TupleAggregateOfImpl<Inner0>>, T, U>>::new_move(
                other.cast(),
            );
        self.inner.construct_move(other.inner.p());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        VectorConstructTransaction<U, allocator<U>, vector<U, allocator<U>>>: rt::Destroy,
        Ptr<U>: ConstructAtChunkSourceChunk<Ptr<U>, Ptr<U>, 0, 0, false>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
        __tuple_leaf<0, Inner0>: crate::lib::tuple::ConstructCopy,
    {
        *self.p().cast::<DomainBase<Self, T, U>>().m() =
            <DomainBase<AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, TupleAggregateOfImpl<Inner0>>, T, U>>::new_copy(
                other.cast(),
            );
        self.inner.construct_copy(other.inner.p());
    }

    #[inline]
    pub unsafe fn construct(&self, p1: in_place_t, inner: Ptr<Inner0>)
    where
        DomainModel<Self, T>: rt::Destroy + domain_base::Construct<Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
        __tuple_leaf<0, Inner0>: crate::lib::tuple::Construct<Inner0>,
    {
        *self.p().cast::<DomainBase<Self, T, U>>().m() =
            <DomainBase<AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, TupleAggregateOfImpl<Inner0>>, T, U>>::new();
        self.inner.construct(inner);
    }
}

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
    tuple<WasmOpcode, Float32, Float32>,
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
    tuple_1_3,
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

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32ArbitraryImpl as ConstructCopySimd128: construct_copy(&self, other: Ptr<AggregateOfImplI32ArbitraryImpl>) = Self::construct_copy_i32);

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, U: Copy>
    Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>
    for AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    TupleImplUsize_2<Inner0, Inner1, Inner2, Inner3>: ConstructMoveUsize_2,
{
    #[inline(always)]
    unsafe fn ctor(&self, other: Ptr<AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>>) {
        AggregateOfImpl4::<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>::construct_move(self, other)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32ArbitraryImpl as domain_type_erasure::Destroy_2: destroy(&self) = Self::destroy_2);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplOpKind as domain_type_erasure::Destroy_2: destroy(&self) = Self::destroy_2);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSimd128 as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>: ctor(&self, other: Ptr<AggregateOfImplSimd128>) = Self::construct_move);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSimd128 as ConstructCopyString: construct_copy(&self, other: Ptr<AggregateOfImplSimd128>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSimd128 as container_of_impl::Destroy_3: destroy(&self) = Self::destroy);

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy>
    Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>
    for AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    __tuple_impl_3<Inner0, Inner1, Inner2>: ConstructMoveUsize,
{
    #[inline(always)]
    unsafe fn ctor(&self, other: Ptr<AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>>) {
        AggregateOfImpl3::<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>::construct_move(self, other)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy> domain_type_erasure::Destroy_3
    for AggregateOfImpl3<T, { RequireCustomCorpusType::No as i32 }, U, V, W, X, Y, Z>
where
    __tuple_impl_3<U, V, W>: Destroy_2,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    __tuple_impl_3<X, Y, Z>: Destroy_2,
{
    #[inline(always)]
    unsafe fn destroy(&self) {
        AggregateOfImpl3::<T, { RequireCustomCorpusType::No as i32 }, U, V, W, X, Y, Z>::destroy(self)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplDriverActionSpec as domain_type_erasure::Destroy_3: destroy(&self) = Self::destroy);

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
> ConstructCopySimd128 for AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, tuple_4<U, V, W, X>>
where
    VectorConstructTransaction<
        tuple_4<U, V, W, X>,
        allocator<tuple_4<U, V, W, X>>,
        vector<tuple_4<U, V, W, X>, allocator<tuple_4<U, V, W, X>>>,
    >: rt::Destroy,
    Ptr<tuple_4<U, V, W, X>>:
        ConstructAtChunkSourceChunk<Ptr<tuple_4<U, V, W, X>>, Ptr<tuple_4<U, V, W, X>>, 0, 0, false>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    TupleImplUsize_2<Inner0, Inner1, Inner2, Inner3>: ConstructCopyUsize_2,
{
    #[inline(always)]
    unsafe fn construct_copy(
        &self,
        other: Ptr<AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, tuple_4<U, V, W, X>>>,
    ) {
        AggregateOfImpl4::<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, tuple_4<U, V, W, X>>::construct_copy(
            self, other,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSimd128DomainSimd128Domain as domain_type_erasure::Destroy_2: destroy(&self) = Self::destroy);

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
> domain_type_erasure::Destroy_2
    for AggregateOfImpl4<
        tuple_4<T, U, V, W>,
        { RequireCustomCorpusType::No as i32 },
        X,
        Y,
        Z,
        T2,
        tuple_4<T2_2, T2_3, T2_4, T2_5>,
    >
where
    TupleImplUsize_2<X, Y, Z, T2>: Destroy_3,
    __policy_func<unsafe fn(*mut vector<tuple_4<T, U, V, W>, allocator<tuple_4<T, U, V, W>>>, *const __policy_storage)>:
        functional::Destroy,
    TupleImplUsize_2<T2_2, T2_3, T2_4, T2_5>: Destroy_3,
{
    #[inline(always)]
    unsafe fn destroy(&self) {
        AggregateOfImpl4::<
            tuple_4<T, U, V, W>,
            { RequireCustomCorpusType::No as i32 },
            X,
            Y,
            Z,
            T2,
            tuple_4<T2_2, T2_3, T2_4, T2_5>,
        >::destroy(self)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplStringValue as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>: ctor(&self, other: Ptr<AggregateOfImplStringValue>) = Self::construct_move);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplStringValue as ConstructCopyString: construct_copy(&self, other: Ptr<AggregateOfImplStringValue>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplStringValue as container_of_impl::Destroy_3: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32 as domain_type_erasure::Destroy: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32Set as container_of_impl::Destroy_3: destroy(&self) = Self::destroy);

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>
    for AggregateOfImpl<
        T,
        REQUIRE_CUSTOM,
        SequenceContainerOfImpl<U, V, W, X, Y>,
        SequenceContainerOfImpl<U, V, W, X, Y>,
        Z,
        TupleSequenceContainerOfImpl<SequenceContainerOfImpl<U, V, W, X, Y>>,
    >
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    ContainerOfImplBase<SequenceContainerOfImpl<U, V, W, X, Y>, U, V, W, X, Y>: ConstructMove,
{
    #[inline(always)]
    unsafe fn ctor(
        &self,
        other: Ptr<
            AggregateOfImpl<
                T,
                REQUIRE_CUSTOM,
                SequenceContainerOfImpl<U, V, W, X, Y>,
                SequenceContainerOfImpl<U, V, W, X, Y>,
                Z,
                TupleSequenceContainerOfImpl<SequenceContainerOfImpl<U, V, W, X, Y>>,
            >,
        >,
    ) {
        AggregateOfImpl::<
            T,
            REQUIRE_CUSTOM,
            SequenceContainerOfImpl<U, V, W, X, Y>,
            SequenceContainerOfImpl<U, V, W, X, Y>,
            Z,
            TupleSequenceContainerOfImpl<SequenceContainerOfImpl<U, V, W, X, Y>>,
        >::construct_move(self, other)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy> ConstructCopyString
    for AggregateOfImpl<
        T,
        REQUIRE_CUSTOM,
        SequenceContainerOfImpl<U, V, W, X, Y>,
        SequenceContainerOfImpl<U, V, W, X, Y>,
        Z,
        TupleSequenceContainerOfImpl<SequenceContainerOfImpl<U, V, W, X, Y>>,
    >
where
    VectorConstructTransaction<Z, allocator<Z>, vector<Z, allocator<Z>>>: rt::Destroy,
    Ptr<Z>: ConstructAtChunkSourceChunk<Ptr<Z>, Ptr<Z>, 0, 0, false>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    ContainerOfImplBase<SequenceContainerOfImpl<U, V, W, X, Y>, U, V, W, X, Y>: ConstructCopy,
{
    #[inline(always)]
    unsafe fn construct_copy(
        &self,
        other: Ptr<
            AggregateOfImpl<
                T,
                REQUIRE_CUSTOM,
                SequenceContainerOfImpl<U, V, W, X, Y>,
                SequenceContainerOfImpl<U, V, W, X, Y>,
                Z,
                TupleSequenceContainerOfImpl<SequenceContainerOfImpl<U, V, W, X, Y>>,
            >,
        >,
    ) {
        AggregateOfImpl::<
            T,
            REQUIRE_CUSTOM,
            SequenceContainerOfImpl<U, V, W, X, Y>,
            SequenceContainerOfImpl<U, V, W, X, Y>,
            Z,
            TupleSequenceContainerOfImpl<SequenceContainerOfImpl<U, V, W, X, Y>>,
        >::construct_copy(self, other)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    container_of_impl::Destroy_3
    for AggregateOfImpl<
        T,
        REQUIRE_CUSTOM,
        SequenceContainerOfImpl<U, V, W, X, Y>,
        SequenceContainerOfImpl<U, V, W, X, Y>,
        Z,
        TupleSequenceContainerOfImpl<SequenceContainerOfImpl<U, V, W, X, Y>>,
    >
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    ContainerOfImplBase<SequenceContainerOfImpl<U, V, W, X, Y>, U, V, W, X, Y>: container_of_impl::Destroy_2,
    Ptr<Z>: DestroyAt<()>,
{
    #[inline(always)]
    unsafe fn destroy(&self) {
        AggregateOfImpl::<
            T,
            REQUIRE_CUSTOM,
            SequenceContainerOfImpl<U, V, W, X, Y>,
            SequenceContainerOfImpl<U, V, W, X, Y>,
            Z,
            TupleSequenceContainerOfImpl<SequenceContainerOfImpl<U, V, W, X, Y>>,
        >::destroy(self)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplStringStringBasicString as domain_type_erasure::Destroy: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFn as domain_type_erasure::Destroy: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32Vector as container_of_impl::Destroy_3: destroy(&self) = Self::destroy);

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, U: Copy, V: Copy, W: Copy> domain_core::ConstructMove
    for AggregateOfImpl1<
        T,
        REQUIRE_CUSTOM,
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
        TupleList<list<W, allocator<W>>>,
    >
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
        vector<U, allocator<U>>,
        V,
        list<W, allocator<W>>,
    >: ConstructMove,
{
    #[inline(always)]
    unsafe fn construct_move(
        &self,
        other: Ptr<
            AggregateOfImpl1<
                T,
                REQUIRE_CUSTOM,
                SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
                TupleList<list<W, allocator<W>>>,
            >,
        >,
    ) {
        <AggregateOfImpl1<
            T,
            REQUIRE_CUSTOM,
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            TupleList<list<W, allocator<W>>>,
        >>::construct_move(self, other)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, U: Copy, V: Copy, W: Copy> ConstructCopyModule
    for AggregateOfImpl1<
        T,
        REQUIRE_CUSTOM,
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
        TupleList<list<W, allocator<W>>>,
    >
where
    VectorConstructTransaction<
        TupleList<list<W, allocator<W>>>,
        allocator<TupleList<list<W, allocator<W>>>>,
        vector<TupleList<list<W, allocator<W>>>, allocator<TupleList<list<W, allocator<W>>>>>,
    >: rt::Destroy,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
        vector<U, allocator<U>>,
        V,
        list<W, allocator<W>>,
    >: ConstructCopy,
    __list_imp<W, allocator<W>>: CreateNode<W, W, Ptr<W>>,
{
    #[inline(always)]
    unsafe fn construct_copy(
        &self,
        other: Ptr<
            AggregateOfImpl1<
                T,
                REQUIRE_CUSTOM,
                SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
                TupleList<list<W, allocator<W>>>,
            >,
        >,
    ) {
        <AggregateOfImpl1<
            T,
            REQUIRE_CUSTOM,
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            TupleList<list<W, allocator<W>>>,
        >>::construct_copy(self, other)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, U: Copy, V: Copy, W: Copy> domain_type_erasure::Destroy
    for AggregateOfImpl1<
        T,
        REQUIRE_CUSTOM,
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
        TupleList<list<W, allocator<W>>>,
    >
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
        vector<U, allocator<U>>,
        V,
        list<W, allocator<W>>,
    >: container_of_impl::Destroy_2,
    __list_imp<W, allocator<W>>: DeleteNode<W, ()>,
{
    #[inline(always)]
    unsafe fn destroy(&self) {
        <AggregateOfImpl1<
            T,
            REQUIRE_CUSTOM,
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            TupleList<list<W, allocator<W>>>,
        >>::destroy(self)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, U: Copy> domain_core::ConstructMove
    for AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, TupleAggregateOfImpl<Inner0>>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    __tuple_leaf<0, Inner0>: crate::lib::tuple::ConstructMove,
{
    #[inline(always)]
    unsafe fn construct_move(
        &self,
        other: Ptr<AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, TupleAggregateOfImpl<Inner0>>>,
    ) {
        AggregateOfImpl1::<T, REQUIRE_CUSTOM, Inner0, U, TupleAggregateOfImpl<Inner0>>::construct_move(self, other)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, U: Copy> ConstructCopyModule
    for AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, TupleAggregateOfImpl<Inner0>>
where
    VectorConstructTransaction<U, allocator<U>, vector<U, allocator<U>>>: rt::Destroy,
    Ptr<U>: ConstructAtChunkSourceChunk<Ptr<U>, Ptr<U>, 0, 0, false>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    __tuple_leaf<0, Inner0>: crate::lib::tuple::ConstructCopy,
{
    #[inline(always)]
    unsafe fn construct_copy(
        &self,
        other: Ptr<AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, TupleAggregateOfImpl<Inner0>>>,
    ) {
        AggregateOfImpl1::<T, REQUIRE_CUSTOM, Inner0, U, TupleAggregateOfImpl<Inner0>>::construct_copy(self, other)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplModuleGraphSpec as domain_type_erasure::Destroy: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplWasmOpcode as container_of_impl::Destroy_3: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplDriverActionKind as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>: ctor(&self, other: Ptr<AggregateOfImplDriverActionKind>) = Self::construct_move);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplDriverActionKind as ConstructCopyString: construct_copy(&self, other: Ptr<AggregateOfImplDriverActionKind>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplDriverActionKind as container_of_impl::Destroy_3: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8 as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>: ctor(&self, other: Ptr<AggregateOfImplU8>) = Self::construct_move);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8 as ConstructCopyString: construct_copy(&self, other: Ptr<AggregateOfImplU8>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8 as container_of_impl::Destroy_3: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8InRangeImplSourceModuleSpec as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>: ctor(&self, other: Ptr<AggregateOfImplU8InRangeImplSourceModuleSpec>) = Self::construct_move);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8ArbitraryImpl as domain_type_erasure::Destroy_3: destroy(&self) = Self::destroy_then_export_spec);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplYes as domain_type_erasure::Destroy: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplConstructorOfClosure as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>: ctor(&self, other: Ptr<AggregateOfImplConstructorOfClosure>) = Self::construct_move);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplConstructorOfClosure as ConstructCopyString: construct_copy(&self, other: Ptr<AggregateOfImplConstructorOfClosure>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplConstructorOfClosure as container_of_impl::Destroy_3: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImpl_2 as domain_core::ConstructMove: construct_move(&self, other: Ptr<AggregateOfImpl_2>) = Self::construct_move);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImpl_2 as ConstructCopyModule: construct_copy(&self, other: Ptr<AggregateOfImpl_2>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImpl_2 as domain_type_erasure::Destroy: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSubType as ConstructCopyString: construct_copy(&self, other: Ptr<AggregateOfImplSubType>) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSubType as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>: ctor(&self, other: Ptr<AggregateOfImplSubType>) = Self::construct_move);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSubType as container_of_impl::Destroy_3: destroy(&self) = Self::destroy);

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, U, V>
{
    #[inline]
    pub unsafe fn init(&self, ret: Ptr<U>, mut prng: BitGenRef)
    where
        vector<T, allocator<T>>: rt::Destroy,
        optional<U, __optional_move_base<U, __optional_destruct_base<U>>>: rt::Destroy,
        DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>: WithSeeds<T, Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        Self: HasProbabilityToReturnSeed_4<T, U>,
        U: NewWithZone<Ptr<U>, false, (), (), (), false>,
        AggregateOfImplInitClosure_2<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1>:
            CallWith2Inner<U, Inner0, Inner1>,
        Ptr<V>: Get<Inner0, 0, Inner0, Inner1> + Get<Inner1, 1, Inner0, Inner1>,
    {
        {
            rt::object!(optional<U, __optional_move_base<U, __optional_destruct_base<U>>>, mut seed = self.maybe_get_random_seed_bit_gen_ref_4(prng));
            if seed.to_bool() {
                *ret.m() = <U as NewWithZone<Ptr<U>, false, (), (), (), false>>::new(seed.deref_mut());
                return;
            }
        }
        apply_move_4::<_, _, _, Inner0, Inner1>(
            ret,
            Ptr::to(&mut AggregateOfImplInitClosure_2::<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1> {
                prng: prng.p(),
                _of: PhantomData,
            }),
            self.inner.p(),
        );
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<U>>,
        mut prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<Self>>,
    ) where
        vector<T, allocator<T>>: rt::Destroy,
        optional<U, __optional_move_base<U, __optional_destruct_base<U>>>: rt::Destroy,
        DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>: WithSeeds<T, Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        Self: HasProbabilityToReturnSeed_4<T, U>,
        U: NewWithZone<Ptr<U>, false, (), (), (), false>,
        StatusOr<U>: ConstructInPlaceT<U>,
        AggregateOfImplInitWithTraversalCtxClosure<Self>: CallWithIsAndIs<U, (), ()>,
    {
        fuzztest_return_if_not_ok!(ctx, ret);
        {
            rt::object!(optional<U, __optional_move_base<U, __optional_destruct_base<U>>>, mut seed = self.maybe_get_random_seed_bit_gen_ref_4(prng));
            if seed.to_bool() {
                ret.construct_from_value_2(seed.deref_move());
                return;
            }
        }
        apply_index_2::<
            AggregateOfImplInitWithTraversalCtxClosure<
                AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, U, V>,
            >,
            StatusOr<U>,
            (),
            (),
            (),
        >(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure::<
                AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, U, V>,
            > {
                this_: self.p(),
                prng: prng.p(),
                ctx,
            },
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy>
    AggregateOfImpl3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>
{
    #[inline]
    pub unsafe fn init(&self, ret: Ptr<tuple<U, V, W>>, mut prng: BitGenRef)
    where
        vector<T, allocator<T>>: rt::Destroy,
        optional<tuple<U, V, W>, __optional_move_base<tuple<U, V, W>, __optional_destruct_base<tuple<U, V, W>>>>:
            rt::Destroy,
        DomainBase<Self, T, tuple<U, V, W>, vector<tuple<U, V, W>, allocator<tuple<U, V, W>>>, vector<T, allocator<T>>>:
            WithSeedsSimd128<T, Inner0, Inner1, Inner2, U, V, W>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        Self: HasProbabilityToReturnSeed_11<tuple<U, V, W>>,
        __tuple_impl_3<U, V, W>: NewCopyUsize,
        Ptr<tuple<U, V, W>>: ApplyTupleImplInitClosure<
                AggregateOfImplInitClosure_3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2>,
                Inner0,
                Inner1,
                Inner2,
                Ptr<tuple<Inner0, Inner1, Inner2>>,
            >,
    {
        {
            rt::object!(optional<tuple<U, V, W>, __optional_move_base<tuple<U, V, W>, __optional_destruct_base<tuple<U, V, W>>>>, mut seed = self.maybe_get_random_seed_bit_gen_ref_6(prng));
            if seed.to_bool() {
                *ret.m() = tuple::<U, V, W>::new_copy(seed.deref_mut());
                return;
            }
        }
        apply_move_5(
            ret,
            Ptr::to(&mut AggregateOfImplInitClosure_3::<
                T,
                { RequireCustomCorpusType::No as i32 },
                Inner0,
                Inner1,
                Inner2,
            > {
                prng: prng.p(),
                _of: PhantomData,
            }),
            self.inner.p(),
        );
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<tuple<U, V, W>>>,
        mut prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<Self>>,
    ) where
        vector<T, allocator<T>>: rt::Destroy,
        optional<tuple<U, V, W>, __optional_move_base<tuple<U, V, W>, __optional_destruct_base<tuple<U, V, W>>>>:
            rt::Destroy,
        DomainBase<Self, T, tuple<U, V, W>, vector<tuple<U, V, W>, allocator<tuple<U, V, W>>>, vector<T, allocator<T>>>:
            WithSeedsSimd128<T, Inner0, Inner1, Inner2, U, V, W>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        Self: HasProbabilityToReturnSeed_11<tuple<U, V, W>>,
        __tuple_impl_3<U, V, W>: NewCopyUsize + NewMoveUsize_2,
        AggregateOfImplInitWithTraversalCtxClosure<Self>: CallWithIsAnd2Is_2<U, V, W>,
    {
        fuzztest_return_if_not_ok!(ctx, ret);
        {
            rt::object!(optional<tuple<U, V, W>, __optional_move_base<tuple<U, V, W>, __optional_destruct_base<tuple<U, V, W>>>>, mut seed = self.maybe_get_random_seed_bit_gen_ref_6(prng));
            if seed.to_bool() {
                ret.construct_from_value(seed.deref_move());
                return;
            }
        }
        apply_index_3_2(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure::<
                AggregateOfImpl3<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, Inner2, U, V, W>,
            > {
                this_: self.p(),
                prng: prng.p(),
                ctx,
            },
        );
    }
}

#[cfg(feature = "unittests")]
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
    #[inline]
    pub unsafe fn init_bit_gen_ref<const N: usize, const M: usize>(
        &self,
        ret: Ptr<tuple_4<W, W, X, Y>>,
        mut prng: BitGenRef,
    ) where
        vector<tuple_4<T, T, U, V>, allocator<tuple_4<T, T, U, V>>>: rt::Destroy,
        optional<
            tuple_4<W, W, X, Y>,
            __optional_move_base<tuple_4<W, W, X, Y>, __optional_destruct_base<tuple_4<W, W, X, Y>>>,
        >: rt::Destroy,
        DomainBase<
            Self,
            tuple_4<T, T, U, V>,
            tuple_4<W, W, X, Y>,
            vector<tuple_4<W, W, X, Y>, allocator<tuple_4<W, W, X, Y>>>,
            vector<tuple_4<T, T, U, V>, allocator<tuple_4<T, T, U, V>>>,
        >: WithSeeds<tuple_4<T, T, U, V>, Self>,
        __policy_func<
            unsafe fn(*mut vector<tuple_4<T, T, U, V>, allocator<tuple_4<T, T, U, V>>>, *const __policy_storage),
        >: Assign,
        Self: HasProbabilityToReturnSeed_4<tuple_4<T, T, U, V>, tuple_4<W, W, X, Y>>,
        TupleImplUsize_2<W, W, X, Y>: NewCopyUsize_2,
        AggregateOfImplInitClosure<
            tuple_4<T, T, U, V>,
            { RequireCustomCorpusType::No as i32 },
            Inner0,
            Inner0,
            Inner2,
            Inner3,
        >: CallWith4Inner<W, W, X, Y, Inner0, Inner0, Inner2, Inner3>,
    {
        {
            rt::object!(optional<tuple_4<W, W, X, Y>, __optional_move_base<tuple_4<W, W, X, Y>, __optional_destruct_base<tuple_4<W, W, X, Y>>>>, mut seed = self.maybe_get_random_seed_bit_gen_ref_4(prng));
            if seed.to_bool() {
                *ret.m() = tuple_4::<W, W, X, Y>::new_copy(seed.deref_mut());
                return;
            }
        }
        apply_move_6::<_, _, _, N, M>(
            ret,
            Ptr::to(&mut AggregateOfImplInitClosure::<
                tuple_4<T, T, U, V>,
                { RequireCustomCorpusType::No as i32 },
                Inner0,
                Inner0,
                Inner2,
                Inner3,
            > {
                prng: prng.p(),
                _of: PhantomData,
            }),
            self.inner.p(),
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, U: Copy, V: Copy>
    AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>
{
    #[inline]
    pub unsafe fn init(&self, mut prng: BitGenRef) -> U
    where
        DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>: MaybeGetRandomSeed<U>,
        optional<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>: ToBool + Deref<U>,
        AggregateOfImplInitClosure_4<T, REQUIRE_CUSTOM, Inner0>: CallWithInnerI32<Inner0, U>,
        Ptr<V>: fast_hash::Get<Inner0, Inner0>,
    {
        let seed = <DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>> as MaybeGetRandomSeed<
            U,
        >>::maybe_get_random_seed(self, prng);
        if <optional<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>> as ToBool>::to_bool(&seed) {
            return *<optional<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>> as Deref<U>>::deref(&seed);
        }
        apply::<_, _, _, _, Inner0, (), _>(
            Ptr::to(&mut AggregateOfImplInitClosure_4::<T, REQUIRE_CUSTOM, Inner0> {
                prng: prng.p(),
                _of: PhantomData,
            }),
            self.inner.p(),
        )
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx_aggregate_of_impl_init_traversal_context(
        &self,
        ret: Ptr<StatusOr<U>>,
        mut prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<Self>>,
    ) where
        vector<T, allocator<T>>: rt::Destroy,
        DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>:
            WithSeedsValue<vector<T, allocator<T>>, Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        Self: HasProbabilityToReturnSeed_2<T, U>,
        AggregateOfImplInitWithTraversalCtxClosure<Self>: CallWithIs<U>,
    {
        fuzztest_return_if_not_ok!(ctx, ret);
        let seed = self.maybe_get_random_seed_bit_gen_ref_2(prng);
        if seed.to_bool_2() {
            ret.construct_from_value_3(*seed.deref_move_2());
            return;
        }
        apply_index_1_2::<_, _, (), (), ()>(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>> {
                this_: self.p(),
                prng: prng.p(),
                ctx,
            },
        );
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<U>>,
        mut prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<Self>>,
    ) where
        optional<U, __optional_move_base<U, __optional_destruct_base<U>>>: rt::Destroy + ToBool + Deref_2<U>,
        vector<T, allocator<T>>: rt::Destroy,
        StatusOr<U>: ConstructInPlaceT<U>,
        AggregateOfImplInitWithTraversalCtxClosure<Self>: CallWithIs<U>,
        DomainBase<Self, T, U>: WithSeeds<T, Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        Self: HasProbabilityToReturnSeed<T, U>,
        __optional_destruct_base<U>: crate::lib::optional::Construct<U, Ptr<U>>,
    {
        fuzztest_return_if_not_ok!(ctx, ret);
        {
            rt::object!(optional<U, __optional_move_base<U, __optional_destruct_base<U>>>, mut seed = self.maybe_get_random_seed(prng));
            if <optional<U, __optional_move_base<U, __optional_destruct_base<U>>> as ToBool>::to_bool(&seed) {
                ret.construct_from_value_2(
                    <optional<U, __optional_move_base<U, __optional_destruct_base<U>>> as Deref_2<U>>::deref(&seed),
                );
                return;
            }
        }
        apply_index_1_2::<_, _, (), (), ()>(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>> {
                this_: self.p(),
                prng: prng.p(),
                ctx,
            },
        );
    }

    #[inline]
    pub unsafe fn mutate<W: Copy>(
        &self,
        val: Ptr<U>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) where
        Ptr<U>: BindAggregate<tuple_1<Ptr<W>>>,
        SwitchClosure<1, AggregateOfImplMutateClosure<Self, tuple_1<Ptr<W>>>>:
            meta::Call<T, REQUIRE_CUSTOM, Inner0, U, V, W>,
    {
        let size = rt::room!(integral_constant<i32>);
        let mut bound = <Ptr<U> as BindAggregate<tuple_1<Ptr<W>>>>::bind_aggregate(val, size);
        // Filter the tuple to only the mutable fields.
        // The const ones can't be mutated.
        // Eg in `std::pair<const int, int>` for maps.
        let offset = uniform_bit_gen_ref(prng.p(), 0, ACTUAL_SIZE as i32);
        switch::<1, _>(
            offset as usize,
            AggregateOfImplMutateClosure::<AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>, tuple_1<Ptr<W>>> {
                this_: self.p(),
                bound: bound.p(),
                prng: prng.p(),
                metadata,
                only_shrink: only_shrink.p(),
            },
        );
    }

    #[inline]
    pub unsafe fn update_memory_dictionary<W: Copy>(&self, val: Ptr<U>, mut cmp_tables: Ptr<TablesOfRecentCompares>)
    where
        Ptr<U>: BindAggregate<tuple_1<Ptr<W>>>,
    {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = <Ptr<U> as BindAggregate<tuple_1<Ptr<W>>>>::bind_aggregate(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index(UpdateMemoryDictionaryClosure::<
            AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>,
            tuple_1<Ptr<W>>,
        > {
            this_: self.p(),
            bound: bound.p(),
            cmp_tables: cmp_tables.p(),
        });
    }

    #[inline]
    pub unsafe fn get_value_tuple(&self, ret: Ptr<T>, value: Ptr<U>)
    where
        AggregateOfImplGetValueClosure<Self, U>: Call_9<T>,
    {
        apply_index_1_2(
            ret,
            AggregateOfImplGetValueClosure::<AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>, U> {
                this_: self.p(),
                value,
            },
        );
    }

    #[inline]
    pub unsafe fn from_value(
        &self,
        ret: Ptr<optional<U, __optional_move_base<U, __optional_destruct_base<U>>>>,
        value: Ptr<T>,
    ) where
        AggregateOfImplFromValueClosure<T, Self>: Call_18<U>,
    {
        apply_index_1_2(
            ret,
            AggregateOfImplFromValueClosure::<T, AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>> {
                value,
                this_: self.p(),
            },
        );
    }

    #[inline]
    pub unsafe fn parse_corpus<W: Copy, X: Copy, Y: Copy>(
        &self,
        ret: Ptr<optional<U, __optional_move_base<U, __optional_destruct_base<U>>>>,
        obj: Ptr<IRObject>,
    ) where
        ParseWithDomainTupleClosure<V>: Call_10<U, W, X, Y>,
    {
        parse_with_domain_tuple::<_, _, 1, W, X, Y>(ret, self.inner.p(), obj, 0);
    }

    #[inline]
    pub unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<U>)
    where
        Ptr<IRObject>: SerializeWithDomainTupleModuleGraphSpec<V, U>,
    {
        <Ptr<IRObject> as SerializeWithDomainTupleModuleGraphSpec<V, U>>::serialize_with_domain_tuple(
            ret,
            self.inner.p(),
            v,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, U: Copy, V: Copy>
    AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner0, TupleListList<list<U, allocator<U>>>, V>
{
    #[inline]
    pub unsafe fn init_bit_gen_ref_2(&self, ret: Ptr<TupleListList<list<U, allocator<U>>>>, mut prng: BitGenRef)
    where
        optional<
            TupleListList<list<U, allocator<U>>>,
            __optional_move_base<
                TupleListList<list<U, allocator<U>>>,
                __optional_destruct_base<TupleListList<list<U, allocator<U>>>>,
            >,
        >: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        __list_imp<U, allocator<U>>: CreateNode<U, U, Ptr<U>>,
        AggregateOfImplInitClosure_2<T, REQUIRE_CUSTOM, Inner0, Inner0>:
            CallWith2Inner<TupleListList<list<U, allocator<U>>>, Inner0, Inner0>,
        Ptr<V>: Get<Inner0, 0, Inner0, Inner0> + Get<Inner0, 1, Inner0, Inner0>,
        DomainBase<Self, T, TupleListList<list<U, allocator<U>>>>: WithSeeds<T, Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        Self: HasProbabilityToReturnSeed<T, TupleListList<list<U, allocator<U>>>>,
    {
        {
            rt::object!(optional<TupleListList<list<U, allocator<U>>>, __optional_move_base<TupleListList<list<U, allocator<U>>>, __optional_destruct_base<TupleListList<list<U, allocator<U>>>>>>, mut seed = self.maybe_get_random_seed(prng));
            if seed.to_bool() {
                ret.construct_copy(seed.deref_mut());
                return;
            }
        }
        apply_move_4(
            ret,
            Ptr::to(&mut AggregateOfImplInitClosure_2::<T, REQUIRE_CUSTOM, Inner0, Inner0> {
                prng: prng.p(),
                _of: PhantomData,
            }),
            self.inner.p(),
        );
    }
}

#[cfg(feature = "unittests")]
impl<Inner0: Copy, T: Copy, U: Copy>
    AggregateOfImpl1<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, Inner0, T, U>
{
    #[inline]
    pub unsafe fn init_bit_gen_ref_2(&self, ret: Ptr<T>, mut prng: BitGenRef)
    where
        optional<T, __optional_move_base<T, __optional_destruct_base<T>>>: rt::Destroy,
        DomainBase<
            Self,
            TupleStringBasicStringI8,
            T,
            vector<T, allocator<T>>,
            vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>,
        >: WithSeeds<TupleStringBasicStringI8, Self>,
        Self: HasProbabilityToReturnSeed_4<TupleStringBasicStringI8, T>,
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
        AggregateOfImplInitClosure_4<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, Inner0>:
            CallWithInnerModule<T, Inner0>,
        Ptr<U>: fast_hash::Get<Inner0, Inner0>,
    {
        {
            rt::object!(optional<T, __optional_move_base<T, __optional_destruct_base<T>>>, mut seed = self.maybe_get_random_seed_bit_gen_ref_4(prng));
            if seed.to_bool() {
                *ret.m() = <T as NewWithZone<Ptr<T>, false, (), (), (), false>>::new(seed.deref_mut());
                return;
            }
        }
        apply_move_2::<_, _, _, Inner0>(
            ret,
            Ptr::to(&mut AggregateOfImplInitClosure_4::<
                TupleStringBasicStringI8,
                { RequireCustomCorpusType::No as i32 },
                Inner0,
            > {
                prng: prng.p(),
                _of: PhantomData,
            }),
            self.inner.p(),
        );
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx_string(
        &self,
        ret: Ptr<StatusOr<T>>,
        mut prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<Self>>,
    ) where
        optional<T, __optional_move_base<T, __optional_destruct_base<T>>>: rt::Destroy,
        DomainBase<
            Self,
            TupleStringBasicStringI8,
            T,
            vector<T, allocator<T>>,
            vector<TupleStringBasicStringI8, allocator<TupleStringBasicStringI8>>,
        >: WithSeeds<TupleStringBasicStringI8, Self>,
        Self: HasProbabilityToReturnSeed_4<TupleStringBasicStringI8, T>,
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
        StatusOr<T>: ConstructInPlaceT<T>,
        AggregateOfImplInitWithTraversalCtxClosure<Self>: CallWithIs<T>,
    {
        fuzztest_return_if_not_ok!(ctx, ret);
        {
            rt::object!(optional<T, __optional_move_base<T, __optional_destruct_base<T>>>, mut seed = self.maybe_get_random_seed_bit_gen_ref_4(prng));
            if seed.to_bool() {
                ret.construct_from_value_2(seed.deref_move());
                return;
            }
        }
        apply_index_1_2::<_, _, (), (), ()>(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure::<
                AggregateOfImpl1<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, Inner0, T, U>,
            > {
                this_: self.p(),
                prng: prng.p(),
                ctx,
            },
        );
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, U> {
        AggregatePrinter::<
            AggregateOfImpl1<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, Inner0, T, U>,
            U,
        > {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_string_tuple_4(),
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>
{
    #[inline]
    pub unsafe fn init_bit_gen_ref(&self, mut prng: BitGenRef) -> U
    where
        DomainBase<Self, T, U>: MaybeGetRandomSeed<U>,
        optional<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>: ToBool + Deref<U>,
        AggregateOfImplInitClosure_2<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1>:
            CallWith2InnerDriverActionKind<Inner0, Inner1, U>,
        Ptr<V>: Get<Inner0, 0, Inner0, Inner1> + Get<Inner1, 1, Inner0, Inner1>,
    {
        let seed = <DomainBase<Self, T, U> as MaybeGetRandomSeed<U>>::maybe_get_random_seed(self, prng);
        if <optional<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>> as ToBool>::to_bool(&seed) {
            return *<optional<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>> as Deref<U>>::deref(&seed);
        }
        apply_move(
            Ptr::to(&mut AggregateOfImplInitClosure_2::<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1> {
                prng: prng.p(),
                _of: PhantomData,
            }),
            self.inner.p(),
        )
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx_bit_gen_ref(
        &self,
        ret: Ptr<StatusOr<U>>,
        mut prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<Self>>,
    ) where
        vector<T, allocator<T>>: rt::Destroy,
        __split_buffer<U>: rt::Destroy,
        FormatArgImpl: arg::Init<T>,
        Self: ValidateCorpusValueCopyableAny<U> + HasProbabilityToReturnSeed_2<T, U>,
        Ptr<U>: ConstructAtChunkSourceChunk<U, U, 0, 0, false>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        AggregateOfImplInitWithTraversalCtxClosure<Self>: CallWithIsAndIs<U, (), ()>,
        AggregateOfImplFromValueClosure<T, Self>: CallWithUsize_3<U>,
    {
        fuzztest_return_if_not_ok!(ctx, ret);
        let seed = self.maybe_get_random_seed_bit_gen_ref_2(prng);
        if seed.to_bool() {
            ret.construct_from_value_3(*seed.deref_move());
            return;
        }
        apply_index_2::<
            AggregateOfImplInitWithTraversalCtxClosure<
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
            >,
            StatusOr<U>,
            (),
            (),
            (),
        >(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure::<
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
            > {
                this_: self.p(),
                prng: prng.p(),
                ctx,
            },
        );
    }

    #[inline]
    pub unsafe fn from_value_2(&self, value: Ptr<T>) -> optional<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>
    where
        AggregateOfImplFromValueClosure<T, Self>: CallWithUsize_3<U>,
    {
        apply_index_2_2(AggregateOfImplFromValueClosure::<
            T,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
        > {
            value,
            this_: self.p(),
        })
    }

    #[inline]
    pub unsafe fn parse_corpus_2(
        &self,
        obj: Ptr<IRObject>,
    ) -> optional<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>
    where
        ParseWithDomainTupleClosure<V>: CallWithUsize_8<U>,
    {
        parse_with_domain_tuple_2::<_, _, 2>(self.inner.p(), obj, 0)
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplInitClosure_4<T, const REQUIRE_CUSTOM: i32, Inner0> {
    pub prng: Ptr<BitGenRef>,
    pub _of: PhantomData<(T, Inner0)>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplInitClosure_2<T, const REQUIRE_CUSTOM: i32, Inner0, Inner1> {
    pub prng: Ptr<BitGenRef>,
    pub _of: PhantomData<(T, Inner0, Inner1)>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplInitClosure_3<T, const REQUIRE_CUSTOM: i32, Inner0, Inner1, Inner2> {
    pub prng: Ptr<BitGenRef>,
    pub _of: PhantomData<(T, Inner0, Inner1, Inner2)>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplInitClosure<T, const REQUIRE_CUSTOM: i32, Inner0, Inner1, Inner2, Inner3> {
    pub prng: Ptr<BitGenRef>,
    pub _of: PhantomData<(T, Inner0, Inner1, Inner2, Inner3)>,
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    AggregateOfImplInitClosure_3<
        tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        { RequireCustomCorpusType::No as i32 },
        InGrammarImpl,
        Domain<Flags<i32, i32, i32>>,
        Domain<vector<T, allocator<T>>>,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<tuple<ASTNode, CopyableAny, CopyableAny>>,
        inner: Ptr<InGrammarImpl>,
        inner_2: Ptr<Domain<Flags<i32, i32, i32>>>,
        inner_3: Ptr<Domain<vector<T, allocator<T>>>>,
    ) {
        rt::object!(ASTNode, t = inner.init(*self.prng));
        rt::object!(CopyableAny, t_2 = inner_2.init(*self.prng));
        rt::object!(CopyableAny, t_3 = inner_3.init(*self.prng));
        ret.construct_with_3_values::<ASTNode, _, _>(t, t_2, t_3);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, U: Copy, V: Copy, W: Copy>
    AggregateOfImplInitClosure_4<
        T,
        REQUIRE_CUSTOM,
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<TupleList<list<W, allocator<W>>>>,
        inner: Ptr<SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>>,
    ) where
        list<W, allocator<W>>: rt::Destroy,
        SequenceContainerOfImplBase<vector<U, allocator<U>>, V, list<W, allocator<W>>>: Init<list<W, allocator<W>>>,
    {
        rt::object!(list<W, allocator<W>>, t => <SequenceContainerOfImplBase<vector<U, allocator<U>>, V, list<W, allocator<W>>> as Init<list<W, allocator<W>>>>::init(&inner, t, *self.prng));
        ret.construct(t);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>
{
    #[inline]
    pub unsafe fn init_with_traversal_ctx_bit_gen_ref_2<W: Copy, X: Copy>(
        &self,
        ret: Ptr<StatusOr<U>>,
        mut prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<Self>>,
    ) where
        vector<T, allocator<T>>: rt::Destroy,
        optional<U, __optional_move_base<U, __optional_destruct_base<U>>>: rt::Destroy,
        DomainBase<Self, T, U>: WithSeeds<T, Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        Self: HasProbabilityToReturnSeed<T, U>,
        __optional_destruct_base<U>: crate::lib::optional::Construct<U, Ptr<U>>,
        StatusOr<U>: ConstructInPlaceT<U>,
        AggregateOfImplInitWithTraversalCtxClosure<Self>: CallWithIsAndIs<U, W, X>,
    {
        fuzztest_return_if_not_ok!(ctx, ret);
        {
            rt::object!(optional<U, __optional_move_base<U, __optional_destruct_base<U>>>, mut seed = self.maybe_get_random_seed(prng));
            if seed.to_bool() {
                ret.construct_from_value_2(seed.deref_move());
                return;
            }
        }
        apply_index_2::<
            AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>>,
            StatusOr<U>,
            W,
            X,
            (),
        >(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>> {
                this_: self.p(),
                prng: prng.p(),
                ctx,
            },
        );
    }

    #[inline]
    pub unsafe fn mutate<W: Copy, X: Copy>(
        &self,
        val: Ptr<U>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) where
        Ptr<U>: BindAggregate<tuple_2<Ptr<W>, Ptr<X>>>,
        SwitchClosure<2, AggregateOfImplMutateClosure<Self, tuple_2<Ptr<W>, Ptr<X>>>>:
            CallWithUsize<unsafe fn(*mut AggregateOfImplMutateClosure<Self, tuple_2<Ptr<W>, Ptr<X>>>)>,
    {
        let size = rt::room!(integral_constant<i32>);
        let mut bound = <Ptr<U> as BindAggregate<tuple_2<Ptr<W>, Ptr<X>>>>::bind_aggregate(val, size);
        // Filter the tuple to only the mutable fields.
        // The const ones can't be mutated.
        // Eg in `std::pair<const int, int>` for maps.
        let offset = uniform_bit_gen_ref(prng.p(), 0, ACTUAL_SIZE_2 as i32);
        switch::<2, _>(
            offset as usize,
            AggregateOfImplMutateClosure::<
                AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>,
                tuple_2<Ptr<W>, Ptr<X>>,
            > {
                this_: self.p(),
                bound: bound.p(),
                prng: prng.p(),
                metadata,
                only_shrink: only_shrink.p(),
            },
        );
    }

    #[inline]
    pub unsafe fn update_memory_dictionary<W: Copy, X: Copy>(
        &self,
        val: Ptr<U>,
        mut cmp_tables: Ptr<TablesOfRecentCompares>,
    ) where
        Ptr<U>: BindAggregate<tuple_2<Ptr<W>, Ptr<X>>>,
    {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = <Ptr<U> as BindAggregate<tuple_2<Ptr<W>, Ptr<X>>>>::bind_aggregate(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index(UpdateMemoryDictionaryClosure::<
            AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>,
            tuple_2<Ptr<W>, Ptr<X>>,
        > {
            this_: self.p(),
            bound: bound.p(),
            cmp_tables: cmp_tables.p(),
        });
    }

    #[inline]
    pub unsafe fn get_value_2(&self, value: Ptr<U>) -> T
    where
        AggregateOfImplGetValueClosure<Self, U>: CallWithUsize_2<T>,
    {
        apply_index_2_2(AggregateOfImplGetValueClosure::<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>, U> {
            this_: self.p(),
            value,
        })
    }

    #[inline]
    pub unsafe fn get_value(&self, ret: Ptr<T>, value: Ptr<U>)
    where
        AggregateOfImplGetValueClosure<Self, U>: CallWithUsize_7<T>,
    {
        apply_index_2::<
            AggregateOfImplGetValueClosure<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>, U>,
            T,
            (),
            (),
            (),
        >(
            ret,
            AggregateOfImplGetValueClosure::<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>, U> {
                this_: self.p(),
                value,
            },
        );
    }

    #[inline]
    pub unsafe fn from_value<W: Copy, X: Copy>(
        &self,
        ret: Ptr<optional<U, __optional_move_base<U, __optional_destruct_base<U>>>>,
        value: Ptr<T>,
    ) where
        AggregateOfImplFromValueClosure<T, Self>: CallWithUsize_4<U, W, X>,
    {
        apply_index_2::<
            AggregateOfImplFromValueClosure<T, AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>>,
            optional<U, __optional_move_base<U, __optional_destruct_base<U>>>,
            W,
            X,
            (),
        >(
            ret,
            AggregateOfImplFromValueClosure::<T, AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>> {
                value,
                this_: self.p(),
            },
        );
    }

    #[inline]
    pub unsafe fn parse_corpus<W: Copy, X: Copy, Y: Copy>(
        &self,
        ret: Ptr<optional<U, __optional_move_base<U, __optional_destruct_base<U>>>>,
        obj: Ptr<IRObject>,
    ) where
        ParseWithDomainTupleClosure<V>: CallWithUsize_9<U, W, X, Y>,
    {
        parse_with_domain_tuple::<_, _, 2, W, X, Y>(ret, self.inner.p(), obj, 0);
    }

    #[inline]
    pub unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<U>)
    where
        Ptr<IRObject>: SerializeWithDomainTuple<V, U>,
    {
        <Ptr<IRObject> as SerializeWithDomainTuple<V, U>>::serialize_with_domain_tuple(ret, self.inner.p(), v);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplInitWithTraversalCtxClosure<T> {
    pub this_: Ptr<T>,
    pub prng: Ptr<BitGenRef>,
    pub ctx: Ptr<InitTraversalContext<T>>,
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, U: Copy, V: Copy>
    AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>>
{
    #[inline]
    pub unsafe fn call_with_arg_usize<W: Copy, X: Copy>(&self, ret: Ptr<StatusOr<U>>, is: integral_constant<usize>)
    where
        StatusOr<W>: rt::Destroy,
        InitTraversalContext<Inner0>: rt::Destroy,
        __optional_move_assign_base<W>: crate::lib::optional::New,
        Ptr<V>: fast_hash::Get<Inner0, Inner0>,
        DomainBase<Inner0, X, W, vector<W, allocator<W>>, vector<X, allocator<X>>>:
            InitWithTraversalCtx<W, StatusOrData<W>, InitTraversalContext<Inner0>>,
        Ptr<W>: ConstructAtChunkSourceChunk<W, W, 0, 0, false>,
        U: NewWithScopesClosure<W, W>,
    {
        let mut results = TupleOptional_2::<optional_2<W>>::new();
        rt::object!(status::Status, mut status = ok_status());
        let init_one = AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>,
            TupleOptional_2<optional_2<W>>,
        > {
            this_: self.this_,
            prng: self.prng,
            ctx: self.ctx,
            status: status.p(),
            results: results.p(),
        };
        if !init_one.call::<X>(is) {
            ret.construct_from_status(status.p());
            return;
        }
        ret.construct_from_value_3(<U as NewWithScopesClosure<W, W>>::new(
            *(*get_mut_optional_tuple_2(results.p())).deref_move(),
        ));
    }

    #[inline]
    pub unsafe fn call_with_arg<W: Copy>(&self, ret: Ptr<StatusOr<U>>, is: integral_constant<usize>)
    where
        TupleOptional<optional<W, __optional_move_base<W, __optional_destruct_base<W>>>>: rt::Destroy + New,
        U: rt::Destroy + Construct<W>,
        AggregateOfImplInitWithTraversalCtxClosure_2<
            AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>,
            TupleOptional<optional<W, __optional_move_base<W, __optional_destruct_base<W>>>>,
        >: Call_2,
        Ptr<TupleOptional<optional<W, __optional_move_base<W, __optional_destruct_base<W>>>>>: fast_hash::Get<
                optional<W, __optional_move_base<W, __optional_destruct_base<W>>>,
                optional<W, __optional_move_base<W, __optional_destruct_base<W>>>,
            >,
        optional<W, __optional_move_base<W, __optional_destruct_base<W>>>: Deref_2<W>,
        StatusOr<U>: ConstructInPlaceT<U>,
    {
        rt::scoped!(
            TupleOptional<optional<W, __optional_move_base<W, __optional_destruct_base<W>>>>,
            results = <TupleOptional<optional<W, __optional_move_base<W, __optional_destruct_base<W>>>> as New>::new()
        );
        rt::object!(status::Status, mut status = ok_status());
        let init_one = AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>,
            TupleOptional<optional<W, __optional_move_base<W, __optional_destruct_base<W>>>>,
        > {
            this_: self.this_,
            prng: self.prng,
            ctx: self.ctx,
            status: status.p(),
            results: results.p(),
        };
        if !<AggregateOfImplInitWithTraversalCtxClosure_2<
            AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>,
            TupleOptional<optional<W, __optional_move_base<W, __optional_destruct_base<W>>>>,
        > as Call_2>::call(&init_one, is)
        {
            ret.construct_from_status(status.p());
            return;
        }
        rt::object!(U, t = <U as Construct<W>>::construct(<optional<W, __optional_move_base<W, __optional_destruct_base<W>>> as Deref_2<W>>::deref(&(*<Ptr<TupleOptional<optional<W, __optional_move_base<W, __optional_destruct_base<W>>>>> as fast_hash::Get<optional<W, __optional_move_base<W, __optional_destruct_base<W>>>, optional<W, __optional_move_base<W, __optional_destruct_base<W>>>>>::get(results.p())))));
        ret.construct_from_value_2(t);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, U: Copy, V: Copy>
    AggregateOfImplInitWithTraversalCtxClosure<
        AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner0, TupleListList<list<U, allocator<U>>>, V>,
    >
{
    #[inline]
    pub unsafe fn call_with_2_args_usize<W: Copy, X: Copy>(
        &self,
        ret: Ptr<StatusOr<TupleListList<list<U, allocator<U>>>>>,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
    ) where
        TupleOptionalOptional<
            optional<
                list<U, allocator<U>>,
                __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
            >,
            optional<
                list<U, allocator<U>>,
                __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
            >,
        >: rt::Destroy,
        TupleListList<list<U, allocator<U>>>: rt::Destroy,
        AggregateOfImplInitWithTraversalCtxClosure_2<
            AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner0, TupleListList<list<U, allocator<U>>>, V>,
            TupleOptionalOptional<
                optional<
                    list<U, allocator<U>>,
                    __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                >,
                optional<
                    list<U, allocator<U>>,
                    __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                >,
            >,
        >: Call<0, W, X> + Call<1, W, X>,
    {
        rt::scoped!(
            TupleOptionalOptional<
                optional<
                    list<U, allocator<U>>,
                    __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                >,
                optional<
                    list<U, allocator<U>>,
                    __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                >,
            >,
            results = TupleOptionalOptional::<
                optional<
                    list<U, allocator<U>>,
                    __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                >,
                optional<
                    list<U, allocator<U>>,
                    __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                >,
            >::new()
        );
        rt::object!(status::Status, mut status = ok_status());
        let init_one = AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner0, TupleListList<list<U, allocator<U>>>, V>,
            TupleOptionalOptional<
                optional<
                    list<U, allocator<U>>,
                    __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                >,
                optional<
                    list<U, allocator<U>>,
                    __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                >,
            >,
        > {
            this_: self.this_,
            prng: self.prng,
            ctx: self.ctx,
            status: status.p(),
            results: results.p(),
        };
        if !(<AggregateOfImplInitWithTraversalCtxClosure_2<
            AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner0, TupleListList<list<U, allocator<U>>>, V>,
            TupleOptionalOptional<
                optional<
                    list<U, allocator<U>>,
                    __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                >,
                optional<
                    list<U, allocator<U>>,
                    __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                >,
            >,
        > as Call<0, W, X>>::call(&init_one, is)
            && <AggregateOfImplInitWithTraversalCtxClosure_2<
                AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner0, TupleListList<list<U, allocator<U>>>, V>,
                TupleOptionalOptional<
                    optional<
                        list<U, allocator<U>>,
                        __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                    >,
                    optional<
                        list<U, allocator<U>>,
                        __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                    >,
                >,
            > as Call<1, W, X>>::call(&init_one, is_2))
        {
            ret.construct_from_status(status.p());
            return;
        }
        rt::object!(
            t = TupleListList::<list<U, allocator<U>>>::construct(
                (*get_mut_optional_0(results.p())).deref_move(),
                (*get_mut_optional_1(results.p())).deref_move()
            )
        );
        ret.construct_from_value_2(t);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    AggregateOfImplInitWithTraversalCtxClosure<
        AggregateOfImpl3<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >,
    >
{
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        ret: Ptr<StatusOr<tuple<ASTNode, CopyableAny, CopyableAny>>>,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) where
        InitTraversalContext<Domain<vector<T, allocator<T>>>>: rt::Destroy,
    {
        rt::scoped!(tuple<OptionalASTNode, OptionalCopyableAny, OptionalCopyableAny>, results = tuple::<OptionalASTNode, OptionalCopyableAny, OptionalCopyableAny>::new());
        rt::object!(status::Status, mut status = ok_status());
        let init_one = AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImpl3<
                tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                { RequireCustomCorpusType::No as i32 },
                InGrammarImpl,
                Domain<Flags<i32, i32, i32>>,
                Domain<vector<T, allocator<T>>>,
                ASTNode,
            >,
            tuple<OptionalASTNode, OptionalCopyableAny, OptionalCopyableAny>,
        > {
            this_: self.this_,
            prng: self.prng,
            ctx: self.ctx,
            status: status.p(),
            results: results.p(),
        };
        if !(init_one.call(is) && (init_one.call_2(is_2) && init_one.call_3(is_3))) {
            ret.construct_from_status(status.p());
            return;
        }
        rt::object!(tuple<ASTNode, CopyableAny, CopyableAny>, t = tuple::<ASTNode, CopyableAny, CopyableAny>::construct_with_3_values::<ASTNode, Ptr<ASTNode>, Ptr<CopyableAny>>((*get_mut_0_3(results.p())).deref_move(), (*get_mut_1_3(results.p())).deref_move(), (*get_mut_2_3::<_, _, _, 72>(results.p())).deref_move()));
        ret.construct_from_value_2(t);
    }
}

#[cfg(feature = "unittests")]
impl<Inner0: Copy, T: Copy, U: Copy>
    AggregateOfImplInitWithTraversalCtxClosure<
        AggregateOfImpl1<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, Inner0, T, U>,
    >
{
    #[inline]
    pub unsafe fn call_with_arg_usize_2<V: Copy>(&self, ret: Ptr<StatusOr<T>>, is: integral_constant<usize>)
    where
        TupleOptional<optional<V, __optional_move_base<V, __optional_destruct_base<V>>>>: rt::Destroy,
        T: rt::Destroy + NewWithDynamicImportData<Ptr<V>, V, ()>,
        AggregateOfImplInitWithTraversalCtxClosure_2<
            AggregateOfImpl1<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, Inner0, T, U>,
            TupleOptional<optional<V, __optional_move_base<V, __optional_destruct_base<V>>>>,
        >: Call_2,
        StatusOr<T>: ConstructInPlaceT<T>,
    {
        rt::scoped!(
            TupleOptional<optional<V, __optional_move_base<V, __optional_destruct_base<V>>>>,
            results = TupleOptional::<optional<V, __optional_move_base<V, __optional_destruct_base<V>>>>::new()
        );
        rt::object!(status::Status, mut status = ok_status());
        let init_one = AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImpl1<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, Inner0, T, U>,
            TupleOptional<optional<V, __optional_move_base<V, __optional_destruct_base<V>>>>,
        > {
            this_: self.this_,
            prng: self.prng,
            ctx: self.ctx,
            status: status.p(),
            results: results.p(),
        };
        if !<AggregateOfImplInitWithTraversalCtxClosure_2<
            AggregateOfImpl1<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, Inner0, T, U>,
            TupleOptional<optional<V, __optional_move_base<V, __optional_destruct_base<V>>>>,
        > as Call_2>::call(&init_one, is)
        {
            ret.construct_from_status(status.p());
            return;
        }
        ret.construct_from_value_2(Ptr::to(
            &mut rt::scoped(<T as NewWithDynamicImportData<Ptr<V>, V, ()>>::new(
                (*get_mut_optional_tuple(results.p())).deref_move(),
            ))
            .0,
        ));
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>
    AggregateOfImplInitWithTraversalCtxClosure<
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
    >
{
    #[inline]
    pub unsafe fn call_with_2_args<W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        &self,
        ret: Ptr<StatusOr<U>>,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
    ) where
        StatusOr<W, Y>: rt::Destroy + Ok + Status,
        InitTraversalContext<Inner0>: rt::Destroy,
        StatusOr<X, T2>: rt::Destroy + Ok + Status,
        InitTraversalContext<Inner1>: rt::Destroy,
        __optional_move_assign_base<W>: crate::lib::optional::New,
        __optional_move_assign_base<X>: crate::lib::optional::New,
        Ptr<V>: Get<Inner0, 0, Inner0, Inner1> + Get<Inner1, 1, Inner0, Inner1>,
        DomainBase<Inner0, Z, W, vector<W, allocator<W>>, vector<Z, allocator<Z>>>:
            InitWithTraversalCtx<W, Y, InitTraversalContext<Inner0>>,
        Ptr<W>: ConstructAtChunkSourceChunk<W, W, 0, 0, false>,
        OperatorBase<W>: Deref_3<W>,
        DomainBase<Inner1, T2_2, X, vector<X, allocator<X>>, vector<T2_2, allocator<T2_2>>>:
            InitWithTraversalCtx<X, T2, InitTraversalContext<Inner1>>,
        Ptr<X>: ConstructAtChunkSourceChunk<X, X, 0, 0, false>,
        OperatorBase<X>: Deref_3<X>,
        U: NewWith2Values<W, X>,
    {
        let mut results = TupleOptionalOptional_3::<optional_2<W>, optional_2<X>>::new();
        rt::object!(status::Status, mut status = ok_status());
        let init_one = AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
            TupleOptionalOptional_3<optional_2<W>, optional_2<X>>,
        > {
            this_: self.this_,
            prng: self.prng,
            ctx: self.ctx,
            status: status.p(),
            results: results.p(),
        };
        if !(AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
            TupleOptionalOptional_3<optional_2<W>, optional_2<X>>,
        >::call_2::<
            W,
            Y,
            Inner0,
            0,
            Z,
            vector<W, allocator<W>>,
            vector<Z, allocator<Z>>,
            InitTraversalContext<Inner0>,
            optional_2<W>,
            optional_2<X>,
        >(&init_one, is)
            && AggregateOfImplInitWithTraversalCtxClosure_2::<
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
                TupleOptionalOptional_3<optional_2<W>, optional_2<X>>,
            >::call_2::<
                X,
                T2,
                Inner1,
                1,
                T2_2,
                vector<X, allocator<X>>,
                vector<T2_2, allocator<T2_2>>,
                InitTraversalContext<Inner1>,
                optional_2<W>,
                optional_2<X>,
            >(&init_one, is_2))
        {
            ret.construct_from_status(status.p());
            return;
        }
        ret.construct_from_value_3(<U as NewWith2Values<W, X>>::new(
            *(*get_mut_optional_0_3(results.p())).deref_move(),
            *(*get_mut_optional_1_3(results.p())).deref_move(),
        ));
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplInitWithTraversalCtxClosure_2<T, U> {
    pub this_: Ptr<T>,
    pub prng: Ptr<BitGenRef>,
    pub ctx: Ptr<InitTraversalContext<T>>,
    pub status: Ptr<status::Status>,
    pub results: Ptr<U>,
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
    AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>,
        tuple_4<V, W, X, Y>,
    >
{
    #[inline]
    pub unsafe fn call<
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        const N: usize,
        const M: usize,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
        const K: usize,
    >(
        &self,
        i: integral_constant<usize>,
    ) -> bool
    where
        StatusOr<Z, T2>: rt::Destroy + Ok + Status,
        T2_6: rt::Destroy + NewWithOther<AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>>,
        Ptr<tuple_4<Inner0, Inner1, Inner2, Inner3>>: GetSimd128<T2_2, N, M>,
        DomainBase<T2_2, T2_3, Z, T2_4, T2_5>: InitWithTraversalCtx<Z, T2, T2_6>,
        Ptr<tuple_4<V, W, X, Y>>: GetSimd128<optional_2<Z>, N, K>,
        Ptr<Z>: ConstructAtChunkSourceChunk<Z, Z, 0, 0, false>,
        OperatorBase<Z>: Deref_3<Z>,
    {
        rt::object!(StatusOr<Z, T2>, mut res => <DomainBase<T2_2, T2_3, Z, T2_4, T2_5> as InitWithTraversalCtx<Z, T2, T2_6>>::init_with_traversal_ctx(&<Ptr<tuple_4<Inner0, Inner1, Inner2, Inner3>> as GetSimd128<T2_2, N, M>>::get(self.this_.inner.p()).cast::<DomainBase<T2_2, T2_3, Z, T2_4, T2_5>>(), res.p(), *self.prng, Ptr::to(&mut rt::scoped(<T2_6 as NewWithOther<AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>>>::new(self.ctx)).0)));
        if !<StatusOr<Z, T2> as Ok>::ok(&res) {
            {
                rt::temp!(t, status::Status);
                self.status.assign_move({
                    <StatusOr<Z, T2> as Status>::status(&res, t.p());
                    t.live()
                });
            }
            return false;
        }
        <Ptr<tuple_4<V, W, X, Y>> as GetSimd128<optional_2<Z>, N, K>>::get(self.results)
            .emplace::<Z>(<OperatorBase<Z> as Deref_3<Z>>::deref(&(*res.p().cast::<OperatorBase<Z>>())));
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
    Inner3: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
>
    AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, Inner3, U>,
        tuple_4<optional_2<V>, optional_2<V>, W, optional_2<X>>,
    >
{
    #[inline]
    pub unsafe fn call_2<Y: Copy>(&self, i: integral_constant<usize>) -> bool
    where
        StatusOr<V>: rt::Destroy,
        InitTraversalContext<Inner1>: rt::Destroy,
        DomainBase<Inner1, Y, V, vector<V, allocator<V>>, vector<Y, allocator<Y>>>:
            InitWithTraversalCtx<V, StatusOrData<V>, InitTraversalContext<Inner1>>,
        Ptr<V>: ConstructAtChunkSourceChunk<V, V, 0, 0, false>,
    {
        rt::object!(StatusOr<V>, mut res => <DomainBase<Inner1, Y, V, vector<V, allocator<V>>, vector<Y, allocator<Y>>> as InitWithTraversalCtx<V, StatusOrData<V>, InitTraversalContext<Inner1>>>::init_with_traversal_ctx(&get_mut_1_tuple_3(self.this_.inner.p()).cast::<DomainBase<Inner1, Y, V, vector<V, allocator<V>>, vector<Y, allocator<Y>>>>(), res.p(), *self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<Inner1>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, status::Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_1_tuple(self.results).emplace::<V>((*res.p().cast::<OperatorBase<V>>()).deref_move());
        true
    }

    #[inline]
    pub unsafe fn call_3<Y: Copy, const N: usize, Z: Copy>(&self, i: integral_constant<usize>) -> bool
    where
        StatusOr<X, Y>: rt::Destroy + Ok + Status,
        InitTraversalContext<Inner3>: rt::Destroy,
        DomainBase<Inner3, X, X, Z, Z>: InitWithTraversalCtx<X, Y, InitTraversalContext<Inner3>>,
        Ptr<X>: ConstructAtChunkSourceChunk<X, X, 0, 0, false>,
        OperatorBase<X>: Deref_3<X>,
    {
        rt::object!(StatusOr<X, Y>, mut res => <DomainBase<Inner3, X, X, Z, Z> as InitWithTraversalCtx<X, Y, InitTraversalContext<Inner3>>>::init_with_traversal_ctx(&get_mut_2::<3, _, _, _, _, Inner3, N>(self.this_.inner.p()).cast::<DomainBase<Inner3, X, X, Z, Z>>(), res.p(), *self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<Inner3>::new(self.ctx)).0)));
        if !<StatusOr<X, Y> as Ok>::ok(&res) {
            {
                rt::temp!(t, status::Status);
                self.status.assign_move({
                    <StatusOr<X, Y> as Status>::status(&res, t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_3_tuple(self.results)
            .emplace::<X>(<OperatorBase<X> as Deref_3<X>>::deref(&(*res.p().cast::<OperatorBase<X>>())));
        true
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy, W: Copy>
    AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner1, ArbitraryImpl<U>, V>,
        tuple_4<optional_2<W>, optional_2<W>, optional_2<W>, optional_2<U>>,
    >
{
    #[inline]
    pub unsafe fn call_5<const N: usize, X: Copy>(&self, i: integral_constant<usize>) -> bool
    where
        StatusOr<W>: rt::Destroy,
        InitTraversalContext<Inner1>: rt::Destroy,
        DomainBase<Inner1, X, W, vector<W, allocator<W>>, vector<X, allocator<X>>>:
            InitWithTraversalCtx<W, StatusOrData<W>, InitTraversalContext<Inner1>>,
        Ptr<W>: ConstructAtChunkSourceChunk<W, W, 0, 0, false>,
    {
        rt::object!(StatusOr<W>, mut res => <DomainBase<Inner1, X, W, vector<W, allocator<W>>, vector<X, allocator<X>>> as InitWithTraversalCtx<W, StatusOrData<W>, InitTraversalContext<Inner1>>>::init_with_traversal_ctx(&get_mut_2::<2, _, _, _, _, Inner1, N>(self.this_.inner.p()).cast::<DomainBase<Inner1, X, W, vector<W, allocator<W>>, vector<X, allocator<X>>>>(), res.p(), *self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<Inner1>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, status::Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_2_tuple(self.results).emplace::<W>((*res.p().cast::<OperatorBase<W>>()).deref_move());
        true
    }
}

#[cfg(feature = "unittests")]
impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplU8InRangeImplU8, tuple_16<optional_2<u8>>> {
    #[inline]
    pub unsafe fn call<const N: usize>(&self, i: integral_constant<usize>) -> bool
    where
        Ptr<tuple_16<InRangeImpl<u8>>>: GetU8<InRangeImpl<u8>, N>,
        Ptr<tuple_16<optional_2<u8>>>: GetU8<optional_2<u8>, N>,
    {
        rt::object!(StatusOr<u8, StatusOrData_2<u8>>, mut res = <Ptr<tuple_16<InRangeImpl<u8>>> as GetU8<InRangeImpl<u8>, N>>::get(self.this_.inner.p()).init_with_traversal_ctx::<StatusOrData_2<u8>>(*self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<InRangeImpl<u8>>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, status::Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        <Ptr<tuple_16<optional_2<u8>>> as GetU8<optional_2<u8>, N>>::get(self.results)
            .emplace::<u8>((*res.p().cast::<OperatorBase<u8>>()).deref_move_2());
        true
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, Inner0, Domain<U>, V, W>,
        X,
    >
{
    #[inline]
    pub unsafe fn call_3<const N: usize, Y: Copy>(&self, i: integral_constant<usize>) -> bool
    where
        InitTraversalContext<Domain<U>>: rt::Destroy,
        Ptr<W>: Get<Domain<U>, N, Inner0, Domain<U>>,
        Domain<U>: InitWithTraversalCtxDomain,
        Ptr<X>: Get<OptionalCopyableAny, N, Y, OptionalCopyableAny>,
    {
        rt::object!(StatusOr<CopyableAny>, mut res => <Domain<U> as InitWithTraversalCtxDomain>::init_with_traversal_ctx(&<Ptr<W> as Get<Domain<U>, N, Inner0, Domain<U>>>::get(self.this_.inner.p()), res.p(), *self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<Domain<U>>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, status::Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        <Ptr<X> as Get<OptionalCopyableAny, N, Y, OptionalCopyableAny>>::get(self.results)
            .emplace_with_arg::<CopyableAny, CopyableAny, ()>(
                (*res.p().cast::<OperatorBase<CopyableAny>>()).deref_move(),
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
        tuple_4<Y, Z, T2, T2_2>,
    >
{
    #[inline]
    pub unsafe fn call_4<T2_3: Copy, const N: usize, const M: usize, const K: usize>(
        &self,
        i: integral_constant<usize>,
    ) -> bool
    where
        InitTraversalContext<Domain<T2_3>>: rt::Destroy,
        Ptr<tuple_4<Inner0, Inner1, Inner2, Inner3>>: GetSimd128<Domain<T2_3>, N, M>,
        Domain<T2_3>: InitWithTraversalCtxDomain,
        Ptr<tuple_4<Y, Z, T2, T2_2>>: GetSimd128<OptionalCopyableAny, N, K>,
    {
        rt::object!(StatusOr<CopyableAny>, mut res => <Domain<T2_3> as InitWithTraversalCtxDomain>::init_with_traversal_ctx(&<Ptr<tuple_4<Inner0, Inner1, Inner2, Inner3>> as GetSimd128<Domain<T2_3>, N, M>>::get(self.this_.inner.p()), res.p(), *self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<Domain<T2_3>>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, status::Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        <Ptr<tuple_4<Y, Z, T2, T2_2>> as GetSimd128<OptionalCopyableAny, N, K>>::get(self.results)
            .emplace_with_arg::<CopyableAny, CopyableAny, ()>(
                (*res.p().cast::<OperatorBase<CopyableAny>>()).deref_move(),
            );
        true
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy, W: Copy>
    AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>, W>
{
    #[inline]
    pub unsafe fn call<X: Copy, const N: usize, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy, T2_4: Copy>(
        &self,
        i: integral_constant<usize>,
    ) -> bool
    where
        StatusOr<X>: rt::Destroy,
        InitTraversalContext<SequenceContainerOfImpl<Y, Z, X, T2, T2_2>>: rt::Destroy,
        Ptr<V>: Get<Inner0, N, Inner0, Inner1>,
        SequenceContainerOfImplBase<Y, Z, X, T2, T2_2>: InitWithTraversalCtxU8<X, Y, Z, T2, T2_2, T2_3>,
        Ptr<W>: Get<
                optional<X, __optional_move_base<X, __optional_destruct_base<X>>>,
                N,
                optional<X, __optional_move_base<X, __optional_destruct_base<X>>>,
                T2_4,
            >,
        __optional_destruct_base<X>: Reset<()>,
        Ptr<X>: ConstructAtChunkSourceChunk<Ptr<X>, X, 0, 0, false>,
    {
        rt::object!(StatusOr<X>, mut res => <SequenceContainerOfImplBase<Y, Z, X, T2, T2_2> as InitWithTraversalCtxU8<X, Y, Z, T2, T2_2, T2_3>>::init_with_traversal_ctx(&<Ptr<V> as Get<Inner0, N, Inner0, Inner1>>::get(self.this_.inner.p()).cast::<SequenceContainerOfImplBase<Y, Z, X, T2, T2_2>>(), res.p(), *self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<SequenceContainerOfImpl<Y, Z, X, T2, T2_2>>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, status::Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        <Ptr<W> as Get<
            optional<X, __optional_move_base<X, __optional_destruct_base<X>>>,
            N,
            optional<X, __optional_move_base<X, __optional_destruct_base<X>>>,
            T2_4,
        >>::get(self.results)
        .emplace_with_arg::<X, X, ()>((*res.p().cast::<OperatorBase<X>>()).deref_move());
        true
    }

    #[inline]
    pub unsafe fn call_4<X: Copy, const N: usize, Y: Copy, Z: Copy, T2: Copy>(
        &self,
        i: integral_constant<usize>,
    ) -> bool
    where
        StatusOr<X>: rt::Destroy,
        InitTraversalContext<Inner0>: rt::Destroy,
        Ptr<V>: Get<Inner0, N, Inner0, Inner1>,
        DomainBase<Inner0, Y, X>: InitWithTraversalCtxString<X, Inner0>,
        Ptr<W>: Get<optional<X, Z>, N, optional<X, Z>, T2>,
        optional<X, Z>: Emplace<X, X, X, ()>,
    {
        rt::object!(StatusOr<X>, mut res => <DomainBase<Inner0, Y, X> as InitWithTraversalCtxString<X, Inner0>>::init_with_traversal_ctx(&<Ptr<V> as Get<Inner0, N, Inner0, Inner1>>::get(self.this_.inner.p()).cast::<DomainBase<Inner0, Y, X>>(), res.p(), *self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<Inner0>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, status::Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        <optional<X, Z> as Emplace<X, X, X, ()>>::emplace(
            &<Ptr<W> as Get<optional<X, Z>, N, optional<X, Z>, T2>>::get(self.results),
            (*res.p().cast::<OperatorBase<X>>()).deref_move(),
        );
        true
    }

    #[inline]
    pub unsafe fn call_2<
        X: Copy,
        Y: Copy,
        Z: Copy,
        const N: usize,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
    >(
        &self,
        i: integral_constant<usize>,
    ) -> bool
    where
        StatusOr<X, Y>: rt::Destroy + Ok + Status,
        T2_4: rt::Destroy + NewWithOther<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>>,
        Ptr<V>: Get<Z, N, Inner0, Inner1>,
        DomainBase<Z, T2, X, T2_2, T2_3>: InitWithTraversalCtx<X, Y, T2_4>,
        Ptr<W>: Get<optional_2<X>, N, T2_5, T2_6>,
        Ptr<X>: ConstructAtChunkSourceChunk<X, X, 0, 0, false>,
        OperatorBase<X>: Deref_3<X>,
    {
        rt::object!(StatusOr<X, Y>, mut res => <DomainBase<Z, T2, X, T2_2, T2_3> as InitWithTraversalCtx<X, Y, T2_4>>::init_with_traversal_ctx(&<Ptr<V> as Get<Z, N, Inner0, Inner1>>::get(self.this_.inner.p()).cast::<DomainBase<Z, T2, X, T2_2, T2_3>>(), res.p(), *self.prng, Ptr::to(&mut rt::scoped(<T2_4 as NewWithOther<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>>>::new(self.ctx)).0)));
        if !<StatusOr<X, Y> as Ok>::ok(&res) {
            {
                rt::temp!(t, status::Status);
                self.status.assign_move({
                    <StatusOr<X, Y> as Status>::status(&res, t.p());
                    t.live()
                });
            }
            return false;
        }
        <Ptr<W> as Get<optional_2<X>, N, T2_5, T2_6>>::get(self.results).emplace::<X>(<OperatorBase<X> as Deref_3<
            X,
        >>::deref(
            &(*res.p().cast::<OperatorBase<X>>()),
        ));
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
    AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>,
        tuple<optional_2<U>, X, Y>,
    >
{
    #[inline]
    pub unsafe fn call<Z: Copy, T2: Copy>(&self, i: integral_constant<usize>) -> bool
    where
        StatusOr<U>: rt::Destroy,
        T2: rt::Destroy + NewWithOther<AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>>,
        DomainBase<Inner0, Z, U, vector<U, allocator<U>>, vector<Z, allocator<Z>>>:
            InitWithTraversalCtx<U, StatusOrData<U>, T2>,
        Ptr<U>: ConstructAtChunkSourceChunk<U, U, 0, 0, false>,
    {
        rt::object!(StatusOr<U>, mut res => <DomainBase<Inner0, Z, U, vector<U, allocator<U>>, vector<Z, allocator<Z>>> as InitWithTraversalCtx<U, StatusOrData<U>, T2>>::init_with_traversal_ctx(&get_mut_0_3(self.this_.inner.p()).cast::<DomainBase<Inner0, Z, U, vector<U, allocator<U>>, vector<Z, allocator<Z>>>>(), res.p(), *self.prng, Ptr::to(&mut rt::scoped(<T2 as NewWithOther<AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, V, W>>>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, status::Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_0(self.results).emplace::<U>((*res.p().cast::<OperatorBase<U>>()).deref_move());
        true
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy>
    AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImpl3<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2, U, U, V>,
        tuple<optional_2<U>, optional_2<U>, W>,
    >
{
    #[inline]
    pub unsafe fn call_2<X: Copy>(&self, i: integral_constant<usize>) -> bool
    where
        StatusOr<U>: rt::Destroy,
        InitTraversalContext<Inner1>: rt::Destroy,
        DomainBase<Inner1, X, U, vector<U, allocator<U>>, vector<X, allocator<X>>>:
            InitWithTraversalCtx<U, StatusOrData<U>, InitTraversalContext<Inner1>>,
        Ptr<U>: ConstructAtChunkSourceChunk<U, U, 0, 0, false>,
    {
        rt::object!(StatusOr<U>, mut res => <DomainBase<Inner1, X, U, vector<U, allocator<U>>, vector<X, allocator<X>>> as InitWithTraversalCtx<U, StatusOrData<U>, InitTraversalContext<Inner1>>>::init_with_traversal_ctx(&get_mut_1_3(self.this_.inner.p()).cast::<DomainBase<Inner1, X, U, vector<U, allocator<U>>, vector<X, allocator<X>>>>(), res.p(), *self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<Inner1>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, status::Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_1(self.results).emplace::<U>((*res.p().cast::<OperatorBase<U>>()).deref_move());
        true
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, U: Copy, V: Copy, W: Copy>
    AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>,
        TupleOptional_2<optional_2<W>>,
    >
{
    #[inline]
    pub unsafe fn call<X: Copy>(&self, i: integral_constant<usize>) -> bool
    where
        StatusOr<W>: rt::Destroy,
        InitTraversalContext<Inner0>: rt::Destroy,
        Ptr<V>: fast_hash::Get<Inner0, Inner0>,
        DomainBase<Inner0, X, W, vector<W, allocator<W>>, vector<X, allocator<X>>>:
            InitWithTraversalCtx<W, StatusOrData<W>, InitTraversalContext<Inner0>>,
        Ptr<W>: ConstructAtChunkSourceChunk<W, W, 0, 0, false>,
    {
        rt::object!(StatusOr<W>, mut res => <DomainBase<Inner0, X, W, vector<W, allocator<W>>, vector<X, allocator<X>>> as InitWithTraversalCtx<W, StatusOrData<W>, InitTraversalContext<Inner0>>>::init_with_traversal_ctx(&<Ptr<V> as fast_hash::Get<Inner0, Inner0>>::get(self.this_.inner.p()).cast::<DomainBase<Inner0, X, W, vector<W, allocator<W>>, vector<X, allocator<X>>>>(), res.p(), *self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<Inner0>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, status::Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_optional_tuple_2(self.results).emplace::<W>((*res.p().cast::<OperatorBase<W>>()).deref_move());
        true
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImpl3<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >,
        tuple<OptionalASTNode, OptionalCopyableAny, OptionalCopyableAny>,
    >
{
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> bool {
        rt::object!(StatusOr<ASTNode>, mut res = get_mut_0_3(self.this_.inner.p()).init_with_traversal_ctx(*self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<InGrammarImpl>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, status::Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_0_3(self.results)
            .emplace_with_arg::<ASTNode, ASTNode, ()>((*res.p().cast::<OperatorBase<ASTNode>>()).deref_move());
        true
    }

    #[inline]
    pub unsafe fn call_2(&self, i: integral_constant<usize>) -> bool {
        rt::object!(StatusOr<CopyableAny>, mut res = get_mut_1_3(self.this_.inner.p()).init_with_traversal_ctx_2(*self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<Domain<Flags<i32, i32, i32>>>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, status::Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_1_3(self.results).emplace_with_arg::<CopyableAny, CopyableAny, ()>(
            (*res.p().cast::<OperatorBase<CopyableAny>>()).deref_move(),
        );
        true
    }

    #[inline]
    pub unsafe fn call_3(&self, i: integral_constant<usize>) -> bool
    where
        InitTraversalContext<Domain<vector<T, allocator<T>>>>: rt::Destroy,
    {
        rt::object!(StatusOr<CopyableAny>, mut res = get_mut_2_3::<_, _, _, 64>(self.this_.inner.p()).init_with_traversal_ctx_2(*self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<Domain<vector<T, allocator<T>>>>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, status::Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_2_3::<_, _, _, 72>(self.results).emplace_with_arg::<CopyableAny, CopyableAny, ()>(
            (*res.p().cast::<OperatorBase<CopyableAny>>()).deref_move(),
        );
        true
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, U: Copy, V: Copy, W: Copy>
    AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>,
        TupleOptional<optional<W, __optional_move_base<W, __optional_destruct_base<W>>>>,
    >
{
    #[inline]
    pub unsafe fn call<X: Copy, Y: Copy, Z: Copy, T2: Copy>(&self, i: integral_constant<usize>) -> bool
    where
        StatusOr<W>: rt::Destroy,
        InitTraversalContext<SequenceContainerOfImpl<X, Y, W, Z, T2>>: rt::Destroy,
        Ptr<V>: fast_hash::Get<Inner0, Inner0>,
        SequenceContainerOfImplBase<X, Y, W, Z, T2>: InitWithTraversalCtxU8<W, X, Y, Z, T2, ()>,
        __optional_destruct_base<W>: Reset<()>,
        Ptr<W>: ConstructAtChunkSourceChunk<Ptr<W>, W, 0, 0, false>,
    {
        rt::object!(StatusOr<W>, mut res => <SequenceContainerOfImplBase<X, Y, W, Z, T2> as InitWithTraversalCtxU8<W, X, Y, Z, T2, ()>>::init_with_traversal_ctx(&<Ptr<V> as fast_hash::Get<Inner0, Inner0>>::get(self.this_.inner.p()).cast::<SequenceContainerOfImplBase<X, Y, W, Z, T2>>(), res.p(), *self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<SequenceContainerOfImpl<X, Y, W, Z, T2>>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, status::Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_optional_tuple(self.results)
            .emplace_with_arg::<W, W, ()>((*res.p().cast::<OperatorBase<W>>()).deref_move());
        true
    }
}

#[cfg(feature = "unittests")]
impl
    AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImplWasmOpcodeElementOfImplSimd128,
        TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple,
    >
{
    #[inline]
    pub unsafe fn call_2<
        T: Copy,
        U: Copy,
        V: Copy,
        const N: usize,
        const M: usize,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const K: usize,
    >(
        &self,
        i: integral_constant<usize>,
    ) -> bool
    where
        StatusOr<T, U>: rt::Destroy + Ok + Status,
        Z: rt::Destroy + NewWithOther<AggregateOfImplWasmOpcodeElementOfImplSimd128>,
        Ptr<TupleWasmOpcodeElementOfImplSimd128>: GetWasmOpcode<V, N, M>,
        DomainBase<V, W, T, X, Y>: InitWithTraversalCtx<T, U, Z>,
        Ptr<TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple>: GetWasmOpcode<optional_2<T>, N, K>,
        Ptr<T>: ConstructAtChunkSourceChunk<T, T, 0, 0, false>,
        OperatorBase<T>: Deref_3<T>,
    {
        rt::object!(StatusOr<T, U>, mut res => <DomainBase<V, W, T, X, Y> as InitWithTraversalCtx<T, U, Z>>::init_with_traversal_ctx(&<Ptr<TupleWasmOpcodeElementOfImplSimd128> as GetWasmOpcode<V, N, M>>::get(self.this_.inner.p()).cast::<DomainBase<V, W, T, X, Y>>(), res.p(), *self.prng, Ptr::to(&mut rt::scoped(<Z as NewWithOther<AggregateOfImplWasmOpcodeElementOfImplSimd128>>::new(self.ctx)).0)));
        if !<StatusOr<T, U> as Ok>::ok(&res) {
            {
                rt::temp!(t, status::Status);
                self.status.assign_move({
                    <StatusOr<T, U> as Status>::status(&res, t.p());
                    t.live()
                });
            }
            return false;
        }
        <Ptr<TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple> as GetWasmOpcode<optional_2<T>, N, K>>::get(
            self.results,
        )
        .emplace::<T>(<OperatorBase<T> as Deref_3<T>>::deref(&(*res.p().cast::<OperatorBase<T>>())));
        true
    }

    #[inline]
    pub unsafe fn call<const N: usize, const M: usize, const K: usize>(&self, i: integral_constant<usize>) -> bool {
        rt::object!(
            StatusOr<array<u8, 16>>,
            res = get_mut::<M, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, N>(self.this_.inner.p())
                .init_with_traversal_ctx(
                    *self.prng,
                    Ptr::to(&mut rt::scoped(InitTraversalContext::<AggregateOfImplU8InRangeImplU8>::new(self.ctx)).0)
                )
        );
        if !res.ok() {
            {
                rt::temp!(t, status::Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut::<M, _, _, _, _, _, optional_3<array<u8, 16>>, K>(self.results)
            .emplace::<array<u8, 16>, _>((*res.cast::<OperatorBase<array<u8, 16>>>()).deref_move());
        true
    }
}

#[cfg(feature = "unittests")]
impl
    AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
        TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusTypeOptional,
    >
{
    #[inline]
    pub unsafe fn call<
        T: Copy,
        U: Copy,
        V: Copy,
        const N: usize,
        const M: usize,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        const K: usize,
    >(
        &self,
        i: integral_constant<usize>,
    ) -> bool
    where
        StatusOr<T, U>: rt::Destroy + Ok + Status,
        Z: rt::Destroy + NewWithOther<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode>,
        Ptr<TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl>: GetWasmOpcode_2<V, N, M>,
        DomainBase<V, W, T, X, Y>: InitWithTraversalCtx<T, U, Z>,
        Ptr<TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusTypeOptional>:
            GetWasmOpcode_2<optional_2<T>, N, K>,
        Ptr<T>: ConstructAtChunkSourceChunk<T, T, 0, 0, false>,
        OperatorBase<T>: Deref_3<T>,
    {
        rt::object!(StatusOr<T, U>, mut res => <DomainBase<V, W, T, X, Y> as InitWithTraversalCtx<T, U, Z>>::init_with_traversal_ctx(&<Ptr<TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl> as GetWasmOpcode_2<V, N, M>>::get(self.this_.inner.p()).cast::<DomainBase<V, W, T, X, Y>>(), res.p(), *self.prng, Ptr::to(&mut rt::scoped(<Z as NewWithOther<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode>>::new(self.ctx)).0)));
        if !<StatusOr<T, U> as Ok>::ok(&res) {
            {
                rt::temp!(t, status::Status);
                self.status.assign_move({
                    <StatusOr<T, U> as Status>::status(&res, t.p());
                    t.live()
                });
            }
            return false;
        }
        <Ptr<TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusTypeOptional> as GetWasmOpcode_2<
            optional_2<T>,
            N,
            K,
        >>::get(self.results)
        .emplace::<T>(<OperatorBase<T> as Deref_3<T>>::deref(&(*res.p().cast::<OperatorBase<T>>())));
        true
    }
}

#[cfg(feature = "unittests")]
impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleU8Optional> {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy, const N: usize, const M: usize, const K: usize>(
        &self,
        i: integral_constant<usize>,
    ) -> bool
    where
        StatusOr<list<T, allocator<T>>>: rt::Destroy,
        InitTraversalContext<SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<T, allocator<T>>>>: rt::Destroy,
        Ptr<TupleEdgeSpecSequenceContainerOfImpl>:
            GetEdgeSpec<SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<T, allocator<T>>>, N, M>,
        SequenceContainerOfImplBase<vector<U, allocator<U>>, V, list<T, allocator<T>>>:
            InitWithTraversalCtxU8<list<T, allocator<T>>, vector<U, allocator<U>>, V, bool, optional_2<bool>, ()>,
        Ptr<TupleU8Optional>: GetEdgeSpec<
                optional<
                    list<T, allocator<T>>,
                    __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
                >,
                N,
                K,
            >,
        __list_imp<T, allocator<T>>: DeleteNode<T, ()>,
    {
        rt::object!(StatusOr<list<T, allocator<T>>>, mut res => <SequenceContainerOfImplBase<vector<U, allocator<U>>, V, list<T, allocator<T>>> as InitWithTraversalCtxU8<list<T, allocator<T>>, vector<U, allocator<U>>, V, bool, optional_2<bool>, ()>>::init_with_traversal_ctx(&<Ptr<TupleEdgeSpecSequenceContainerOfImpl> as GetEdgeSpec<SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<T, allocator<T>>>, N, M>>::get(self.this_.inner.p()), res.p(), *self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<T, allocator<T>>>>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, status::Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        <Ptr<TupleU8Optional> as GetEdgeSpec<
            optional<
                list<T, allocator<T>>,
                __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
            >,
            N,
            K,
        >>::get(self.results)
        .emplace_with_arg::<list<T, allocator<T>>, list<T, allocator<T>>, ()>(
            (*res.p().cast::<OperatorBase<list<T, allocator<T>>>>()).deref_move(),
        );
        true
    }

    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy, V: Copy, const N: usize, const M: usize, W: Copy, const K: usize>(
        &self,
        i: integral_constant<usize>,
    ) -> bool
    where
        StatusOr<T, U>: rt::Destroy + Ok + Status,
        InitTraversalContext<V>: rt::Destroy,
        Ptr<TupleEdgeSpecSequenceContainerOfImpl>: GetEdgeSpec<V, N, M>,
        DomainBase<V, W, T, vector<T, allocator<T>>, vector<W, allocator<W>>>:
            InitWithTraversalCtx<T, U, InitTraversalContext<V>>,
        Ptr<TupleU8Optional>: GetEdgeSpec<optional_2<T>, N, K>,
        Ptr<T>: ConstructAtChunkSourceChunk<T, T, 0, 0, false>,
        OperatorBase<T>: Deref_3<T>,
    {
        rt::object!(StatusOr<T, U>, mut res => <DomainBase<V, W, T, vector<T, allocator<T>>, vector<W, allocator<W>>> as InitWithTraversalCtx<T, U, InitTraversalContext<V>>>::init_with_traversal_ctx(&<Ptr<TupleEdgeSpecSequenceContainerOfImpl> as GetEdgeSpec<V, N, M>>::get(self.this_.inner.p()).cast::<DomainBase<V, W, T, vector<T, allocator<T>>, vector<W, allocator<W>>>>(), res.p(), *self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<V>::new(self.ctx)).0)));
        if !<StatusOr<T, U> as Ok>::ok(&res) {
            {
                rt::temp!(t, status::Status);
                self.status.assign_move({
                    <StatusOr<T, U> as Status>::status(&res, t.p());
                    t.live()
                });
            }
            return false;
        }
        <Ptr<TupleU8Optional> as GetEdgeSpec<optional_2<T>, N, K>>::get(self.results)
            .emplace::<T>(<OperatorBase<T> as Deref_3<T>>::deref(&(*res.p().cast::<OperatorBase<T>>())));
        true
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplMutateClosure<T, U> {
    pub this_: Ptr<T>,
    pub bound: Ptr<U>,
    pub prng: Ptr<BitGenRef>,
    pub metadata: Ptr<MutationMetadata>,
    pub only_shrink: Ptr<bool>,
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner2: Copy, Inner3: Copy, U: Copy, V: Copy>
    AggregateOfImplMutateClosure<
        AggregateOfImpl4<
            T,
            { RequireCustomCorpusType::No as i32 },
            ArbitraryImpl<i32>,
            ArbitraryImpl<i32>,
            Inner2,
            Inner3,
        >,
        tuple_4<Ptr<i32>, Ptr<i32>, Ptr<U>, Ptr<V>>,
    >
{
    #[inline]
    pub unsafe fn call_usize(&self, i: integral_constant<usize>) {
        get_mut_0_tuple_3(self.this_.inner.p()).mutate(
            get_mut_0_tuple_2(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_usize_2(&self, i: integral_constant<usize>) {
        get_mut_1_tuple_3(self.this_.inner.p()).mutate(
            get_mut_1_tuple_2(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy, W: Copy>
    AggregateOfImplMutateClosure<
        AggregateOfImpl4<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner1, ArbitraryImpl<U>, V>,
        tuple_4<Ptr<W>, Ptr<W>, Ptr<W>, Ptr<U>>,
    >
{
    #[inline]
    pub unsafe fn call<const N: usize>(&self, i: integral_constant<usize>)
    where
        ArbitraryImpl<U>: MutateI8<U>,
    {
        <ArbitraryImpl<U> as MutateI8<U>>::mutate(
            &get_mut_2::<3, _, _, _, _, ArbitraryImpl<U>, N>(self.this_.inner.p()),
            get_mut_3_tuple_2(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

#[cfg(feature = "unittests")]
impl AggregateOfImplMutateClosure<AggregateOfImplU8InRangeImplU8, tuple_16<Ptr<u8>>> {
    #[inline]
    pub unsafe fn call<const N: usize, const M: usize, const K: usize>(&self, i: integral_constant<usize>) {
        get_mut_u8_in_range_impl::<M, N>(self.this_.inner.p()).mutate(
            get_mut_7::<M, K>(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    AggregateOfImplMutateClosure<
        AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, Inner0, Domain<U>, V, W>,
        tuple_2<Ptr<X>, Ptr<CopyableAny>>,
    >
{
    #[inline]
    pub unsafe fn call_usize<const N: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<W>: Get<Domain<U>, N, Inner0, Domain<U>>,
        Domain<U>: MutateMut,
        Ptr<tuple_2<Ptr<X>, Ptr<CopyableAny>>>: GetTuple<CopyableAny, N, Ptr<X>, Ptr<CopyableAny>>,
    {
        <Domain<U> as MutateMut>::mutate(
            &<Ptr<W> as Get<Domain<U>, N, Inner0, Domain<U>>>::get(self.this_.inner.p()),
            <Ptr<tuple_2<Ptr<X>, Ptr<CopyableAny>>> as GetTuple<CopyableAny, N, Ptr<X>, Ptr<CopyableAny>>>::get(
                self.bound,
            ),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

#[cfg(feature = "unittests")]
impl AggregateOfImplMutateClosureSimd128 {
    #[inline]
    pub unsafe fn call<const N: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<TupleSimd128DomainDomain>: GetI8<Domain<Simd128>, N, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>,
        Ptr<tuple<Ptr<CopyableAny>, Ptr<CopyableAny>, Ptr<CopyableAny>>>: GetTuple_2<CopyableAny, N>,
    {
        <Ptr<TupleSimd128DomainDomain> as GetI8<
            Domain<Simd128>,
            N,
            Domain<Simd128>,
            Domain<Simd128>,
            Domain<Simd128>,
        >>::get(self.this_.inner.p())
        .mutate_2::<ReversibleMapImplArbitrarySimdClosure, ()>(
            <Ptr<tuple<Ptr<CopyableAny>, Ptr<CopyableAny>, Ptr<CopyableAny>>> as GetTuple_2<CopyableAny, N>>::get(
                self.bound,
            ),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    AggregateOfImplMutateClosure<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner1, U, V>, tuple_2<Ptr<W>, Ptr<X>>>
{
    #[inline]
    pub unsafe fn call<const N: usize, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy, const M: bool>(
        &self,
        i: integral_constant<usize>,
    ) where
        Ptr<V>: Get<Inner0, N, Inner0, Inner1>,
        ContainerOfImplBase<Y, Z, T2, W, T2_2, T2_3>: Mutate<W, (), (), (), M, 0>,
        Ptr<tuple_2<Ptr<W>, Ptr<X>>>: GetTuple<W, N, Ptr<W>, Ptr<X>>,
    {
        <ContainerOfImplBase<Y, Z, T2, W, T2_2, T2_3> as Mutate<W, (), (), (), M, 0>>::mutate(
            &<Ptr<V> as Get<Inner0, N, Inner0, Inner1>>::get(self.this_.inner.p()).cast::<ContainerOfImplBase<
                Y,
                Z,
                T2,
                W,
                T2_2,
                T2_3,
            >>(),
            <Ptr<tuple_2<Ptr<W>, Ptr<X>>> as GetTuple<W, N, Ptr<W>, Ptr<X>>>::get(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, W: Copy, X: Copy>
    AggregateOfImplMutateClosure<
        AggregateOfImpl4<
            tuple_4<T, U, V, bool>,
            { RequireCustomCorpusType::No as i32 },
            Inner0,
            Inner1,
            Inner2,
            ArbitraryImplBool,
            tuple_4<W, X, V, bool>,
        >,
        tuple_4<Ptr<W>, Ptr<X>, Ptr<V>, Ptr<bool>>,
    >
{
    #[inline]
    pub unsafe fn call<const N: usize>(&self, i: integral_constant<usize>) {
        get_mut_2::<3, _, _, _, _, ArbitraryImplBool, N>(self.this_.inner.p()).mutate(
            get_mut_3_tuple_2(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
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
    T2: Copy,
>
    AggregateOfImplMutateClosure<
        AggregateOfImpl3<
            T,
            REQUIRE_CUSTOM,
            Inner0,
            Inner1,
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, W, X, Y>,
            Z,
            T2,
            W,
        >,
        tuple<Ptr<Z>, Ptr<T2>, Ptr<W>>,
    >
{
    #[inline]
    pub unsafe fn call<const N: usize, T2_2: Copy, T2_3: Copy, const M: bool, const K: usize>(
        &self,
        i: integral_constant<usize>,
    ) where
        ContainerOfImplBase<
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, W, X, Y>,
            vector<U, allocator<U>>,
            V,
            W,
            X,
            Y,
        >: Mutate<W, (), T2_2, T2_3, M, K>,
    {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, W, X, Y>,
            vector<U, allocator<U>>,
            V,
            W,
            X,
            Y,
        > as Mutate<W, (), T2_2, T2_3, M, K>>::mutate(
            &get_mut_2_3::<_, _, _, N>(self.this_.inner.p()),
            get_mut_2_4(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, Inner0: Copy, Inner1: Copy, V: Copy, W: Copy>
    AggregateOfImplMutateClosure<
        AggregateOfImpl4<
            tuple_4<T, U, i32, bool>,
            { RequireCustomCorpusType::No as i32 },
            Inner0,
            Inner1,
            InRangeImpl<i32>,
            ArbitraryImplBool,
            tuple_4<V, W, i32, bool>,
        >,
        tuple_4<Ptr<V>, Ptr<W>, Ptr<i32>, Ptr<bool>>,
    >
{
    #[inline]
    pub unsafe fn call_usize_3<const N: usize>(&self, i: integral_constant<usize>) {
        get_mut_2::<2, _, _, _, _, InRangeImpl<i32>, N>(self.this_.inner.p()).mutate(
            get_mut_2_tuple_2(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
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
    >
{
    #[inline]
    pub unsafe fn call_usize_2(&self, i: integral_constant<usize>) {
        get_mut_0_3(self.this_.inner.p()).mutate(get_mut_0_4(self.bound), *self.prng, self.metadata, *self.only_shrink);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, Inner0: Copy, W: Copy>
    AggregateOfImplMutateClosure<
        AggregateOfImpl3<tuple<T, U, V>, { RequireCustomCorpusType::No as i32 }, Inner0, Domain<U>, Domain<V>, W>,
        tuple<Ptr<W>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
    >
{
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>)
    where
        Domain<U>: MutateMut,
    {
        <Domain<U> as MutateMut>::mutate(
            &get_mut_1_3(self.this_.inner.p()),
            get_mut_1_4(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_usize<const N: usize>(&self, i: integral_constant<usize>)
    where
        Domain<V>: MutateMut,
    {
        <Domain<V> as MutateMut>::mutate(
            &get_mut_2_3::<_, _, _, N>(self.this_.inner.p()),
            get_mut_2_4(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, U: Copy, V: Copy, W: Copy>
    AggregateOfImplMutateClosure<AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>, tuple_1<Ptr<W>>>
{
    #[inline]
    pub unsafe fn call<X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy>(&self, i: integral_constant<usize>)
    where
        Ptr<V>: fast_hash::Get<Inner0, Inner0>,
        ContainerOfImplBase<SequenceContainerOfImpl<X, Y, W, Z, T2>, X, Y, W, Z, T2>:
            Mutate<W, (), T2_2, T2_3, false, 0>,
    {
        <ContainerOfImplBase<SequenceContainerOfImpl<X, Y, W, Z, T2>, X, Y, W, Z, T2> as Mutate<
            W,
            (),
            T2_2,
            T2_3,
            false,
            0,
        >>::mutate(
            &<Ptr<V> as fast_hash::Get<Inner0, Inner0>>::get(self.this_.inner.p()).cast::<ContainerOfImplBase<
                SequenceContainerOfImpl<X, Y, W, Z, T2>,
                X,
                Y,
                W,
                Z,
                T2,
            >>(),
            get_mut_tuple_ref_2(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, W: Copy, X: Copy, Y: Copy>
    AggregateOfImplMutateClosure<
        AggregateOfImpl4<
            tuple_4<WasmOpcode, T, U, V>,
            { RequireCustomCorpusType::No as i32 },
            ElementOfImplWasmOpcode,
            Inner1,
            Inner2,
            Inner3,
            tuple_4<ElementOfImplCorpusType, W, X, Y>,
        >,
        tuple_4<Ptr<ElementOfImplCorpusType>, Ptr<W>, Ptr<X>, Ptr<Y>>,
    >
{
    #[inline]
    pub unsafe fn call_usize(&self, i: integral_constant<usize>) {
        get_mut_0_tuple_3(self.this_.inner.p()).mutate(
            get_mut_0_tuple_2(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

#[cfg(feature = "unittests")]
impl
    AggregateOfImplMutateClosure<
        AggregateOfImplWasmOpcodeElementOfImplSimd128,
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8,
    >
{
    #[inline]
    pub unsafe fn call_usize<const N: usize, const M: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<TupleWasmOpcodeElementOfImplSimd128>: GetWasmOpcode<ElementOfImplWasmOpcode, N, M>,
        Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8>:
            GetElementOfImplCorpusType<ElementOfImplCorpusType, N>,
    {
        <Ptr<TupleWasmOpcodeElementOfImplSimd128> as GetWasmOpcode<ElementOfImplWasmOpcode, N, M>>::get(
            self.this_.inner.p(),
        )
        .mutate(
            <Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8> as GetElementOfImplCorpusType<
                ElementOfImplCorpusType,
                N,
            >>::get(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call<const N: usize, const M: usize, const K: usize>(&self, i: integral_constant<usize>) {
        get_mut::<M, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, N>(self.this_.inner.p()).mutate(
            get_mut_3::<M, _, _, array<u8, 16>, K>(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

#[cfg(feature = "unittests")]
impl
    AggregateOfImplMutateClosure<
        AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
        TupleElementOfImplCorpusTypeElementOfImplCorpusType,
    >
{
    #[inline]
    pub unsafe fn call<const N: usize, const M: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl>: GetWasmOpcode_2<ElementOfImplWasmOpcode, N, M>,
        Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusType>:
            GetElementOfImplCorpusType_2<ElementOfImplCorpusType, N>,
    {
        <Ptr<TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl> as GetWasmOpcode_2<ElementOfImplWasmOpcode, N, M>>::get(self.this_.inner.p()).mutate(<Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusType> as GetElementOfImplCorpusType_2<ElementOfImplCorpusType, N>>::get(self.bound), *self.prng, self.metadata, *self.only_shrink);
    }

    #[inline]
    pub unsafe fn call_usize<T: Copy, const N: usize, const M: usize, const K: usize>(
        &self,
        i: integral_constant<usize>,
    ) where
        InRangeImpl<T>: MutateI8_2<T>,
    {
        <InRangeImpl<T> as MutateI8_2<T>>::mutate(
            &get_mut_5::<M, _, _, _, _, _, _, InRangeImpl<T>, N>(self.this_.inner.p()),
            get_mut_6::<M, _, _, _, T, K>(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    AggregateOfImplMutateClosure<
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
        tuple_2<Ptr<W>, Ptr<X>>,
    >
{
    #[inline]
    pub unsafe fn call_usize_2<Y: Copy, Z: Copy, const N: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<V>: Get<ElementOfImpl<Y, Z>, N, Inner0, Inner1>,
        ElementOfImpl<Y, Z>: MutateElementOfImplCorpusType,
        Ptr<tuple_2<Ptr<W>, Ptr<X>>>: GetTuple<ElementOfImplCorpusType, N, Ptr<W>, Ptr<X>>,
    {
        <ElementOfImpl<Y, Z> as MutateElementOfImplCorpusType>::mutate(
            &<Ptr<V> as Get<ElementOfImpl<Y, Z>, N, Inner0, Inner1>>::get(self.this_.inner.p()),
            <Ptr<tuple_2<Ptr<W>, Ptr<X>>> as GetTuple<ElementOfImplCorpusType, N, Ptr<W>, Ptr<X>>>::get(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_usize_3<const N: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<V>: Get<ArbitraryImpl<u8>, N, Inner0, Inner1>,
        Ptr<tuple_2<Ptr<W>, Ptr<X>>>: GetTuple<u8, N, Ptr<W>, Ptr<X>>,
    {
        <Ptr<V> as Get<ArbitraryImpl<u8>, N, Inner0, Inner1>>::get(self.this_.inner.p()).mutate(
            <Ptr<tuple_2<Ptr<W>, Ptr<X>>> as GetTuple<u8, N, Ptr<W>, Ptr<X>>>::get(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

#[cfg(feature = "unittests")]
impl AggregateOfImplMutateClosure<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleU8List> {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy, const N: usize, const M: usize, W: Copy, X: Copy>(
        &self,
        i: integral_constant<usize>,
    ) where
        Ptr<TupleEdgeSpecSequenceContainerOfImpl>:
            GetEdgeSpec<SequenceContainerOfImpl<vector<T, allocator<T>>, U, list<V, allocator<V>>>, N, M>,
        __list_imp<V, allocator<V>>: DeleteNode<V, ()>,
        SequenceContainerOfImplBase<vector<T, allocator<T>>, U, list<V, allocator<V>>>:
            GrowOne<V> + MutateElement<V, W, X>,
        Ptr<TupleU8List>: GetU8Tuple<list<V, allocator<V>>, N>,
    {
        <Ptr<TupleEdgeSpecSequenceContainerOfImpl> as GetEdgeSpec<
            SequenceContainerOfImpl<vector<T, allocator<T>>, U, list<V, allocator<V>>>,
            N,
            M,
        >>::get(self.this_.inner.p())
        .mutate::<(), W, X>(
            <Ptr<TupleU8List> as GetU8Tuple<list<V, allocator<V>>, N>>::get(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpdateMemoryDictionaryClosure<T, U> {
    pub this_: Ptr<T>,
    pub bound: Ptr<U>,
    pub cmp_tables: Ptr<Ptr<TablesOfRecentCompares>>,
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    UpdateMemoryDictionaryClosure<
        AggregateOfImpl3<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >,
        tuple<Ptr<ASTNode>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
    >
{
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        get_mut_1_3(self.this_.inner.p()).update_memory_dictionary_2(get_mut_1_4(self.bound), *self.cmp_tables);
        get_mut_2_3::<_, _, _, 64>(self.this_.inner.p())
            .update_memory_dictionary_2(get_mut_2_4(self.bound), *self.cmp_tables);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    UpdateMemoryDictionaryClosure<
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
        tuple_2<Ptr<W>, Ptr<X>>,
    >
{
    #[inline]
    pub unsafe fn call_with_2_args<const N: usize>(&self, i: integral_constant<usize>, i_2: integral_constant<usize>)
    where
        Ptr<V>: Get<ArbitraryImpl<u8>, N, Inner0, Inner1>,
        Ptr<tuple_2<Ptr<W>, Ptr<X>>>: GetTuple<u8, N, Ptr<W>, Ptr<X>>,
    {
        <Ptr<V> as Get<ArbitraryImpl<u8>, N, Inner0, Inner1>>::get(self.this_.inner.p()).update_memory_dictionary(
            <Ptr<tuple_2<Ptr<W>, Ptr<X>>> as GetTuple<u8, N, Ptr<W>, Ptr<X>>>::get(self.bound),
            *self.cmp_tables,
        );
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
            optional<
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
    pub unsafe fn get_value_3(&self, ret: Ptr<T>, value: Ptr<T>)
    where
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
    {
        *ret.m() = <T as NewWithZone<Ptr<T>, false, (), (), (), false>>::new(value);
    }

    #[inline]
    pub unsafe fn from_value_tuple(
        &self,
        ret: Ptr<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>,
        value: Ptr<T>,
    ) where
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
    {
        *ret.m() = optional::<T, __optional_move_base<T, __optional_destruct_base<T>>>::from_value_2(value);
    }

    #[inline]
    pub unsafe fn parse_corpus_3<X: Copy>(
        &self,
        ret: Ptr<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>,
        obj: Ptr<IRObject>,
    ) where
        X: rt::Destroy,
        IRObjectToCorpusClosure_2<T>: CallWithUsize_11<X>,
        Ptr<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>:
            Apply<IRObjectToCorpusClosure<T>, X, Ptr<X>, 0, 0>,
    {
        obj.to_corpus_tuple::<_, 2, X>(ret);
    }

    #[inline]
    pub unsafe fn serialize_corpus_2(&self, ret: Ptr<IRObject>, v: Ptr<T>)
    where
        Ptr<IRObject>: Apply<FromCorpusClosure<T>, T, Ptr<T>, 0, 0>,
    {
        IRObject::from_corpus_2::<T>(ret, v);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, U: Copy, V: Copy>
    AggregateOfImpl1<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U, V>
{
    #[inline]
    pub unsafe fn get_value(&self, value: Ptr<U>) -> T
    where
        AggregateOfImplGetValueClosure<Self, U>: Call_14<T>,
    {
        apply_index_1(AggregateOfImplGetValueClosure::<
            AggregateOfImpl1<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U, V>,
            U,
        > {
            this_: self.p(),
            value,
        })
    }

    #[inline]
    pub unsafe fn from_value_2(&self, value: Ptr<T>) -> optional<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>
    where
        AggregateOfImplFromValueClosure<T, Self>: Call_26<U>,
    {
        apply_index_1(AggregateOfImplFromValueClosure::<
            T,
            AggregateOfImpl1<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U, V>,
        > {
            value,
            this_: self.p(),
        })
    }

    #[inline]
    pub unsafe fn parse_corpus_ir_object(
        &self,
        obj: Ptr<IRObject>,
    ) -> optional<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>
    where
        ParseWithDomainTupleClosure<V>: meta::Call_2<U>,
    {
        parse_with_domain_tuple_2::<_, _, 1>(self.inner.p(), obj, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplGetValueClosure<T, U> {
    pub this_: Ptr<T>,
    pub value: Ptr<U>,
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    AggregateOfImplGetValueClosure<
        AggregateOfImpl3<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >,
        tuple<ASTNode, CopyableAny, CopyableAny>,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) where
        vector<T, allocator<T>>: rt::Destroy,
    {
        *ret.m() = {
            rt::object!(string, t = get_copy_0_tuple_2(self.this_.inner.p()).get_value(get_copy_0_tuple_2(self.value)));
            rt::temp!(t_2, vector<T, allocator<T>>);
            tuple::<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>::with_3_values_0_flags(
                t,
                Ptr::to(
                    &mut get_copy_1_tuple_2(self.this_.inner.p())
                        .get_value_copyable_any_2(get_copy_1_tuple_2(self.value)),
                ),
                {
                    get_copy_2_3::<_, _, _, 64>(self.this_.inner.p())
                        .get_value_copyable_any(t_2.p(), get_copy_2_3::<_, _, _, 56>(self.value));
                    t_2.live()
                },
            )
        };
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplFromValueClosure<T, U> {
    pub value: Ptr<T>,
    pub this_: Ptr<U>,
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, U: Copy, V: Copy>
    AggregateOfImplFromValueClosure<
        T,
        AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner0, TupleListList<list<U, allocator<U>>>, V>,
    >
{
    #[inline]
    pub unsafe fn call<W: Copy, X: Copy>(
        &self,
        ret: Ptr<
            optional<
                TupleListList<list<U, allocator<U>>>,
                __optional_move_base<
                    TupleListList<list<U, allocator<U>>>,
                    __optional_destruct_base<TupleListList<list<U, allocator<U>>>>,
                >,
            >,
        >,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) where
        TupleListList<list<U, allocator<U>>>: rt::Destroy,
        optional<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >: rt::Destroy,
        Ptr<T>: BindAggregate<tuple_2<Ptr<W>, Ptr<W>>>,
        Ptr<V>: GetString<Inner0, 0, Inner0, Inner0> + GetString<Inner0, 1, Inner0, Inner0>,
        ContainerOfImplBase<Inner0, W, X, list<U, allocator<U>>>: FromValue<U, W>,
    {
        let mut bound = <Ptr<T> as BindAggregate<tuple_2<Ptr<W>, Ptr<W>>>>::bind_aggregate(
            self.value,
            integral_constant::<i32> { _empty: 0, _of: PhantomData },
        );
        let a = AggregateOfImplFromValueClosure1::<T, REQUIRE_CUSTOM, Inner0, Inner0> { _empty: 0, _of: PhantomData };
        rt::object!(optional<list<U, allocator<U>>, __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>>, t => <ContainerOfImplBase<Inner0, W, X, list<U, allocator<U>>> as FromValue<U, W>>::from_value(&<Ptr<V> as GetString<Inner0, 0, Inner0, Inner0>>::get(self.this_.inner.p()).cast::<ContainerOfImplBase<Inner0, W, X, list<U, allocator<U>>>>(), t, get_mut_0_2(bound.p())));
        rt::object!(optional<list<U, allocator<U>>, __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>>, t_2 => <ContainerOfImplBase<Inner0, W, X, list<U, allocator<U>>> as FromValue<U, W>>::from_value(&<Ptr<V> as GetString<Inner0, 1, Inner0, Inner0>>::get(self.this_.inner.p()).cast::<ContainerOfImplBase<Inner0, W, X, list<U, allocator<U>>>>(), t_2, get_mut_1_2(bound.p())));
        a.call_list(ret, t, t_2);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    AggregateOfImplFromValueClosure<
        tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        AggregateOfImpl3<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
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
        &self,
        ret: Ptr<OptionalASTNodeTuple>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        let mut bound = bind_aggregate_value_18(self.value, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let a = AggregateOfImplFromValueClosure0::<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
        > {
            _empty: 0,
            _of: PhantomData,
        };
        rt::object!(OptionalASTNode, t = get_copy_0_tuple_2(self.this_.inner.p()).from_value(get_mut_0_4(bound.p())));
        rt::object!(
            OptionalCopyableAny,
            t_2 = get_copy_1_tuple_2(self.this_.inner.p()).from_value_2::<unsafe fn(
                *mut TypedDomainConcept<Flags<i32, i32, i32>>,
                BitGenRef,
            ) -> Flags<i32, i32, i32>, unsafe fn(
                *const TypedDomainConcept<Flags<i32, i32, i32>>,
                *const CopyableAny,
            ) -> Flags<i32, i32, i32>>(get_mut_1_4(
                bound.p()
            ))
        );
        rt::object!(
            OptionalCopyableAny,
            t_3 = get_copy_2_3::<_, _, _, 64>(self.this_.inner.p()).from_value_2::<unsafe fn(
                *mut vector<T, allocator<T>>,
                *mut TypedDomainConcept<vector<T, allocator<T>>>,
                BitGenRef,
            ), unsafe fn(
                *mut vector<T, allocator<T>>,
                *const TypedDomainConcept<vector<T, allocator<T>>>,
                *const CopyableAny,
            )>(get_mut_2_4(bound.p()))
        );
        a.call(ret, t, t_2, t_3);
    }
}

#[cfg(feature = "unittests")]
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
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<
            optional<
                TupleList<list<W, allocator<W>>>,
                __optional_move_base<
                    TupleList<list<W, allocator<W>>>,
                    __optional_destruct_base<TupleList<list<W, allocator<W>>>>,
                >,
            >,
        >,
        i: integral_constant<usize>,
    ) where
        TupleList<list<W, allocator<W>>>: rt::Destroy,
        optional<
            list<W, allocator<W>>,
            __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
        >: rt::Destroy,
        Ptr<T>: BindAggregate<tuple_1<Ptr<vector<U, allocator<U>>>>>,
        ContainerOfImplBase<
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            vector<U, allocator<U>>,
            V,
            list<W, allocator<W>>,
        >: FromValue<W, vector<U, allocator<U>>>,
    {
        let mut bound = <Ptr<T> as BindAggregate<tuple_1<Ptr<vector<U, allocator<U>>>>>>::bind_aggregate(
            self.value,
            integral_constant::<i32> { _empty: 0, _of: PhantomData },
        );
        let a = AggregateOfImplFromValueClosure0_2::<
            T,
            REQUIRE_CUSTOM,
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
        > {
            _empty: 0,
            _of: PhantomData,
        };
        rt::object!(optional<list<W, allocator<W>>, __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>>, t => <ContainerOfImplBase<SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>, vector<U, allocator<U>>, V, list<W, allocator<W>>> as FromValue<W, vector<U, allocator<U>>>>::from_value(&get_copy_vector(self.this_.inner.p()), t, get_mut_tuple_ref_2(bound.p())));
        a.call(ret, t);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplFromValueClosure0_2<T, const REQUIRE_CUSTOM: i32, Inner0> {
    pub _empty: u8,
    pub _of: PhantomData<(T, Inner0)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplFromValueClosure0<T, const REQUIRE_CUSTOM: i32, Inner0, Inner1, Inner2> {
    pub _empty: u8,
    pub _of: PhantomData<(T, Inner0, Inner1, Inner2)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplFromValueClosure1<T, const REQUIRE_CUSTOM: i32, Inner0, Inner1> {
    pub _empty: u8,
    pub _of: PhantomData<(T, Inner0, Inner1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplFromValueClosure_2<T, const REQUIRE_CUSTOM: i32, Inner0, Inner1, Inner2, Inner3> {
    pub _empty: u8,
    pub _of: PhantomData<(T, Inner0, Inner1, Inner2, Inner3)>,
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, U: Copy>
    AggregateOfImplFromValueClosure1<T, { RequireCustomCorpusType::No as i32 }, Inner0, Domain<U>>
{
    #[inline]
    pub unsafe fn call<V: Copy, W: Copy>(
        &self,
        ret: Ptr<optional<V, __optional_move_base<V, __optional_destruct_base<V>>>>,
        optional_values: Ptr<optional<W, __optional_move_base<W, __optional_destruct_base<W>>>>,
        optional_values_2: Ptr<OptionalCopyableAny>,
    ) where
        V: rt::Destroy + NewWith2ValuesCopyableAny<W>,
        optional<V, __optional_move_base<V, __optional_destruct_base<V>>>: NewWithCopyableAny<V>,
    {
        if optional_values.cast::<__optional_storage_base<W, __optional_destruct_base<W>>>().has_value()
            && optional_values_2
                .cast::<__optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>>>()
                .has_value()
        {
            *ret.m() = {
                <optional<V, __optional_move_base<V, __optional_destruct_base<V>>> as NewWithCopyableAny<V>>::new(
                    Ptr::to(
                        &mut rt::scoped(<V as NewWith2ValuesCopyableAny<W>>::new(
                            (*optional_values).deref_move(),
                            (*optional_values_2).deref_move(),
                        ))
                        .0,
                    ),
                )
            };
        } else {
            *ret.m() = optional::from_nullopt_t(NULLOPT);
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
        &self,
        ret: Ptr<
            optional<
                TupleListList<list<U, allocator<U>>>,
                __optional_move_base<
                    TupleListList<list<U, allocator<U>>>,
                    __optional_destruct_base<TupleListList<list<U, allocator<U>>>>,
                >,
            >,
        >,
        optional_values: Ptr<
            optional<
                list<U, allocator<U>>,
                __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
            >,
        >,
        optional_values_2: Ptr<
            optional<
                list<U, allocator<U>>,
                __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
            >,
        >,
    ) where
        TupleListList<list<U, allocator<U>>>: rt::Destroy,
    {
        if optional_values.cast::<__optional_storage_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>>().has_value() && optional_values_2.cast::<__optional_storage_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>>().has_value() {
            rt::object!(t = TupleListList::<list<U, allocator<U>>>::construct((*optional_values).deref_move(), (*optional_values_2).deref_move()));
            ret.construct_from_value(t);
        } else {
            *ret.m() = optional::from_nullopt_t(NULLOPT);
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, Inner1: Copy, Inner2: Copy>
    AggregateOfImplFromValueClosure0<T, REQUIRE_CUSTOM, Inner0, Inner1, Inner2>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call<U: Copy, V: Copy, W: Copy>(
        &self,
        ret: Ptr<
            optional<tuple<U, V, W>, __optional_move_base<tuple<U, V, W>, __optional_destruct_base<tuple<U, V, W>>>>,
        >,
        optional_values: Ptr<optional<U, __optional_move_base<U, __optional_destruct_base<U>>>>,
        optional_values_2: Ptr<optional<V, __optional_move_base<V, __optional_destruct_base<V>>>>,
        optional_values_3: Ptr<optional<W, __optional_move_base<W, __optional_destruct_base<W>>>>,
    ) where
        tuple<U, V, W>: rt::Destroy,
        __tuple_impl_3<U, V, W>: ConstructForwardArgs<Ptr<U>, Ptr<V>, W, U> + ConstructMoveUsize,
    {
        if optional_values.cast::<__optional_storage_base<U, __optional_destruct_base<U>>>().has_value()
            && (optional_values_2.cast::<__optional_storage_base<V, __optional_destruct_base<V>>>().has_value()
                && optional_values_3.cast::<__optional_storage_base<W, __optional_destruct_base<W>>>().has_value())
        {
            rt::object!(tuple<U, V, W>, t = tuple::<U, V, W>::construct_with_3_values::<U, Ptr<U>, Ptr<V>>((*optional_values).deref_move(), (*optional_values_2).deref_move(), (*optional_values_3).deref_move()));
            ret.construct_from_value(t);
        } else {
            *ret.m() = optional::from_nullopt_t(NULLOPT);
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy> AggregateOfImplFromValueClosure0_2<T, REQUIRE_CUSTOM, Inner0> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call<U: Copy, V: Copy>(
        &self,
        ret: Ptr<optional<U, __optional_move_base<U, __optional_destruct_base<U>>>>,
        optional_values: Ptr<optional<V, __optional_move_base<V, __optional_destruct_base<V>>>>,
    ) where
        U: rt::Destroy + Construct<V>,
        optional<V, __optional_move_base<V, __optional_destruct_base<V>>>: Deref_2<V>,
        __optional_destruct_base<U>: crate::lib::optional::Construct<U, U>,
    {
        if optional_values.cast::<__optional_storage_base<V, __optional_destruct_base<V>>>().has_value() {
            rt::object!(
                U,
                t = <U as Construct<V>>::construct(
                    <optional<V, __optional_move_base<V, __optional_destruct_base<V>>> as Deref_2<V>>::deref(
                        &(*optional_values)
                    )
                )
            );
            ret.construct_from_value(t);
        } else {
            *ret.m() = optional::from_nullopt_t(NULLOPT);
        }
    }
}

impl<T: Copy, Inner0: Copy, Inner1: Copy>
    AggregateOfImplFromValueClosure1<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1>
{
    #[inline]
    pub unsafe fn call_optional<U: Copy, V: Copy, W: Copy>(
        &self,
        optional_values: optional_2<U>,
        optional_values_2: optional_2<V>,
    ) -> optional<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>>
    where
        W: NewWith2Values<U, V>,
    {
        if optional_values.has_value() && optional_values_2.has_value() {
            optional::<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>>::from_value(
                <W as NewWith2Values<U, V>>::new(*optional_values.deref_move(), *optional_values_2.deref_move()),
            )
        } else {
            optional::<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>>::from_nullopt_t(NULLOPT)
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner2: Copy, Inner3: Copy>
    AggregateOfImpl4<T, { RequireCustomCorpusType::No as i32 }, ArbitraryImpl<i32>, ArbitraryImpl<i32>, Inner2, Inner3>
{
    #[inline]
    pub unsafe fn serialize_corpus_2(&self, ret: Ptr<IRObject>, v: Ptr<T>)
    where
        Ptr<IRObject>: Apply<FromCorpusClosure<T>, T, Ptr<T>, 0, 0>,
    {
        IRObject::from_corpus_2::<T>(ret, v);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, U: Copy> AggregateOfImpl1<T, { RequireCustomCorpusType::No as i32 }, Inner0, T, U> {
    #[inline]
    pub unsafe fn serialize_corpus_2(&self, ret: Ptr<IRObject>, v: Ptr<T>)
    where
        Ptr<IRObject>: Apply<FromCorpusClosure<T>, T, Ptr<T>, 0, 0>,
    {
        IRObject::from_corpus_2::<T>(ret, v);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplValidateCorpusValueClosure<T, U> {
    pub result: Ptr<status::Status>,
    pub this_: Ptr<T>,
    pub corpus_value: Ptr<U>,
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, U: Copy, V: Copy>
    AggregateOfImplValidateCorpusValueClosure<AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner0, U, V>, U>
{
    #[inline]
    pub unsafe fn call_with_2_args<W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) where
        Ptr<V>: GetString<Inner0, 0, Inner0, Inner0> + GetString<Inner0, 1, Inner0, Inner0>,
        ContainerOfImplBase<Inner0, W, X, Y, Z, T2>: ValidateCorpusValue<Y>,
        Ptr<U>: Get<Y, 0, Y, Y> + Get<Y, 1, Y, Y>,
    {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(status::Status, mut s => <ContainerOfImplBase<Inner0, W, X, Y, Z, T2> as ValidateCorpusValue<Y>>::validate_corpus_value(&<Ptr<V> as GetString<Inner0, 0, Inner0, Inner0>>::get(self.this_.inner.p()).cast::<ContainerOfImplBase<Inner0, W, X, Y, Z, T2>>(), s.p(), <Ptr<U> as Get<Y, 0, Y, Y>>::get(self.corpus_value)));
            rt::temp!(t, status::Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(status::Status, mut s => <ContainerOfImplBase<Inner0, W, X, Y, Z, T2> as ValidateCorpusValue<Y>>::validate_corpus_value(&<Ptr<V> as GetString<Inner0, 1, Inner0, Inner0>>::get(self.this_.inner.p()).cast::<ContainerOfImplBase<Inner0, W, X, Y, Z, T2>>(), s.p(), <Ptr<U> as Get<Y, 1, Y, Y>>::get(self.corpus_value)));
            rt::temp!(t, status::Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    AggregateOfImplValidateCorpusValueClosure<
        AggregateOfImpl3<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >,
        tuple<ASTNode, CopyableAny, CopyableAny>,
    >
{
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(status::Status, mut s = get_copy_0_tuple_2(self.this_.inner.p()).validate_corpus_value(get_copy_0_tuple_2(self.corpus_value)));
            rt::temp!(t, status::Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(status::Status, mut s = get_copy_1_tuple_2(self.this_.inner.p()).validate_corpus_value_2(get_copy_1_tuple_2(self.corpus_value)));
            rt::temp!(t, status::Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(status::Status, mut s = get_copy_2_3::<_, _, _, 64>(self.this_.inner.p()).validate_corpus_value_2(get_copy_2_3::<_, _, _, 56>(self.corpus_value)));
            rt::temp!(t, status::Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, U: Copy, V: Copy>
    AggregateOfImplValidateCorpusValueClosure<AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, V>, U>
{
    #[inline]
    pub unsafe fn call_with_arg<W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(&self, i: integral_constant<usize>)
    where
        Ptr<V>: GetI32<Inner0>,
        ContainerOfImplBase<SequenceContainerOfImpl<W, X, Y, Z, T2>, W, X, Y, Z, T2>: ValidateCorpusValue<Y>,
        Ptr<U>: fast_hash::Get<Y, Y>,
    {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(status::Status, mut s => <ContainerOfImplBase<SequenceContainerOfImpl<W, X, Y, Z, T2>, W, X, Y, Z, T2> as ValidateCorpusValue<Y>>::validate_corpus_value(&<Ptr<V> as GetI32<Inner0>>::get(self.this_.inner.p()).cast::<ContainerOfImplBase<SequenceContainerOfImpl<W, X, Y, Z, T2>, W, X, Y, Z, T2>>(), s.p(), <Ptr<U> as fast_hash::Get<Y, Y>>::get(self.corpus_value)));
            rt::temp!(t, status::Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32 as domain_core::Construct<InRangeImpl<i32>>: construct(&self, p1: in_place_t, inner: Ptr<InRangeImpl<i32>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32Set as ConstructString<AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>, AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>>: construct(&self, p1: in_place_t, inner: Ptr<AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>>, inner_2: Ptr<AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>>) = Self::construct);

#[cfg(feature = "unittests")]
impl<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, T: Copy, const REQUIRE_CUSTOM: i32, Z: Copy>
    ConstructString<SequenceContainerOfImpl<U, V, W, X, Y>, SequenceContainerOfImpl<U, V, W, X, Y>>
    for AggregateOfImpl<
        T,
        REQUIRE_CUSTOM,
        SequenceContainerOfImpl<U, V, W, X, Y>,
        SequenceContainerOfImpl<U, V, W, X, Y>,
        Z,
        TupleSequenceContainerOfImpl<SequenceContainerOfImpl<U, V, W, X, Y>>,
    >
where
    DomainModel<Self, T>: rt::Destroy + domain_base::Construct<Self>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
    ContainerOfImplBase<SequenceContainerOfImpl<U, V, W, X, Y>, U, V, W, X, Y>: ConstructMove,
{
    #[inline(always)]
    unsafe fn construct(
        &self,
        p1: in_place_t,
        inner: Ptr<SequenceContainerOfImpl<U, V, W, X, Y>>,
        inner_2: Ptr<SequenceContainerOfImpl<U, V, W, X, Y>>,
    ) {
        AggregateOfImpl::<
            T,
            REQUIRE_CUSTOM,
            SequenceContainerOfImpl<U, V, W, X, Y>,
            SequenceContainerOfImpl<U, V, W, X, Y>,
            Z,
            TupleSequenceContainerOfImpl<SequenceContainerOfImpl<U, V, W, X, Y>>,
        >::construct(self, p1, inner, inner_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplStringStringBasicString as domain_core::Construct<ArbitraryImplString>: construct(&self, p1: in_place_t, inner: Ptr<ArbitraryImplString>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFn as domain_core::Construct<MapImplValue>: construct(&self, p1: in_place_t, inner: Ptr<MapImplValue>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32Vector as ConstructString<SequenceContainerOfImplI32, InRangeImpl<i32>>: construct(&self, p1: in_place_t, inner: Ptr<SequenceContainerOfImplI32>, inner_2: Ptr<InRangeImpl<i32>>) = Self::construct);

#[cfg(feature = "unittests")]
impl<U: Copy, V: Copy, W: Copy, T: Copy, const REQUIRE_CUSTOM: i32>
    domain_core::Construct<SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>>
    for AggregateOfImpl1<
        T,
        REQUIRE_CUSTOM,
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
        TupleList<list<W, allocator<W>>>,
    >
where
    DomainModel<Self, T>: rt::Destroy + domain_base::Construct<Self>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
        vector<U, allocator<U>>,
        V,
        list<W, allocator<W>>,
    >: ConstructMove,
{
    #[inline(always)]
    unsafe fn construct(
        &self,
        p1: in_place_t,
        inner: Ptr<SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>>,
    ) {
        <AggregateOfImpl1<
            T,
            REQUIRE_CUSTOM,
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            TupleList<list<W, allocator<W>>>,
        >>::construct(self, p1, inner)
    }
}

#[cfg(feature = "unittests")]
impl<Inner0: Copy, T: Copy, const REQUIRE_CUSTOM: i32, U: Copy> domain_core::Construct<Inner0>
    for AggregateOfImpl1<T, REQUIRE_CUSTOM, Inner0, U, TupleAggregateOfImpl<Inner0>>
where
    DomainModel<Self, T>: rt::Destroy + domain_base::Construct<Self>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
    __tuple_leaf<0, Inner0>: crate::lib::tuple::Construct<Inner0>,
{
    #[inline(always)]
    unsafe fn construct(&self, p1: in_place_t, inner: Ptr<Inner0>) {
        AggregateOfImpl1::<T, REQUIRE_CUSTOM, Inner0, U, TupleAggregateOfImpl<Inner0>>::construct(self, p1, inner)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplConstructorOfClosure as ConstructConstructorOfClosure<OneOfImplConstructorOfClosure, ArbitraryImplBool>: construct(&self, p1: in_place_t, inner: Ptr<OneOfImplConstructorOfClosure>, inner_2: Ptr<ArbitraryImplBool>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSubType as ConstructConstructorOfClosure<SequenceContainerOfImplConstructorOfClosureSubType, ElementOfImpl<bool, VectorBool>>: construct(&self, p1: in_place_t, inner: Ptr<SequenceContainerOfImplConstructorOfClosureSubType>, inner_2: Ptr<ElementOfImpl<bool, VectorBool>>) = Self::construct);

#[cfg(feature = "unittests")]
pub trait MaybeGetRandomSeed<CorpusType>: Sized {
    unsafe fn maybe_get_random_seed(
        &self,
        prng: BitGenRef,
    ) -> optional<CorpusType, OptionalMoveBaseTrue<CorpusType, __optional_copy_base<CorpusType>>>;
}

pub trait Deref<_Tp>: Sized {
    unsafe fn deref(&self) -> Ptr<_Tp>;
}

pub trait ToBool: Sized {
    unsafe fn to_bool(&self) -> bool;
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32ArbitraryImpl as Init_8<array<i32, 4>>: init(&self, prng: BitGenRef) -> array<i32, 4> = Self::init_i32);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> Init_5<T>
    for AggregateOfImpl<U, { RequireCustomCorpusType::No as i32 }, V, Domain<W>, T, X>
where
    vector<U, allocator<U>>: rt::Destroy,
    optional<T, __optional_move_base<T, __optional_destruct_base<T>>>: rt::Destroy,
    __split_buffer<T>: rt::Destroy,
    Ptr<T>: ConstructAtChunkSourceChunk<Ptr<T>, T, 0, 0, false> + DestroyAt<()>,
    Self: ValidateCorpusValueCopyableAny<T> + HasProbabilityToReturnSeed_4<U, T>,
    __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: Assign,
    T: NewWithZone<Ptr<T>, false, (), (), (), false>,
    AggregateOfImplInitClosure_2<U, { RequireCustomCorpusType::No as i32 }, V, Domain<W>>:
        CallWith2Inner<T, V, Domain<W>>,
    Ptr<X>: Get<V, 0, V, Domain<W>> + Get<Domain<W>, 1, V, Domain<W>>,
    AggregateOfImplFromValueClosure<U, Self>: CallWithUsize_4<T, (), ()>,
    AutodetectAggregatePrinter: PrintUserValue<U>,
{
    #[inline(always)]
    unsafe fn init(&self, ret: Ptr<T>, prng: BitGenRef) {
        AggregateOfImpl::<U, { RequireCustomCorpusType::No as i32 }, V, Domain<W>, T, X>::init(self, ret, prng)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplStringStringSequenceContainerOfImpl as Init_5<TupleStringBasicStringString>: init(&self, ret: Ptr<TupleStringBasicStringString>, prng: BitGenRef) = Self::init);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32Vector as Init_5<TupleI32VectorI32>: init(&self, ret: Ptr<TupleI32VectorI32>, prng: BitGenRef) = Self::init);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSimd128DomainSimd128 as Init_3<CopyableAny, CopyableAny, CopyableAny>: init(&self, ret: Ptr<tuple<CopyableAny, CopyableAny, CopyableAny>>, prng: BitGenRef) = Self::init);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8SequenceContainerOfImplI32 as Init_3<i32, i32, vector<u8, allocator<u8>>>: init(&self, ret: Ptr<TupleI32I32U8>, prng: BitGenRef) = Self::init);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFloat32 as Init_3<ElementOfImplCorpusType, CopyableAny, CopyableAny>: init(&self, ret: Ptr<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>, prng: BitGenRef) = Self::init);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, const N: usize, const M: usize>
    Init_6<T, CopyableAny, U, V, N, M>
    for AggregateOfImpl4<W, { RequireCustomCorpusType::No as i32 }, X, Domain<Y>, Z, T2, tuple_4<T, CopyableAny, U, V>>
where
    vector<W, allocator<W>>: rt::Destroy,
    optional<
        tuple_4<T, CopyableAny, U, V>,
        __optional_move_base<tuple_4<T, CopyableAny, U, V>, __optional_destruct_base<tuple_4<T, CopyableAny, U, V>>>,
    >: rt::Destroy,
    __split_buffer<tuple_4<T, CopyableAny, U, V>>: rt::Destroy,
    __policy_func<unsafe fn(*mut vector<W, allocator<W>>, *const __policy_storage)>: Assign,
    Self: HasProbabilityToReturnSeed_4<W, tuple_4<T, CopyableAny, U, V>>,
    TupleImplUsize_2<T, CopyableAny, U, V>: NewCopyUsize_2 + Destroy_3,
    Ptr<tuple_4<T, CopyableAny, U, V>>: ApplyTupleImplInitClosureSimd128<
            AggregateOfImplInitClosure<W, { RequireCustomCorpusType::No as i32 }, X, Domain<Y>, Z, T2>,
            tuple_4<X, Domain<Y>, Z, T2>,
            Ptr<tuple_4<X, Domain<Y>, Z, T2>>,
            N,
            M,
        > + ConstructAtChunkSourceChunk<Ptr<tuple_4<T, CopyableAny, U, V>>, tuple_4<T, CopyableAny, U, V>, 0, 0, false>,
    AggregateOfImplFromValueClosure<W, Self>: CallWith3Values_5<T, CopyableAny, U, V>,
    AggregateOfImplValidateCorpusValueClosure<Self, tuple_4<T, CopyableAny, U, V>>: CallWith3Values_2,
    AutodetectAggregatePrinter: PrintUserValue<W>,
{
    #[inline(always)]
    unsafe fn init(&self, ret: Ptr<tuple_4<T, CopyableAny, U, V>>, prng: BitGenRef) {
        AggregateOfImpl4::<W, { RequireCustomCorpusType::No as i32 }, X, Domain<Y>, Z, T2, tuple_4<T, CopyableAny, U, V>>::init::<N, M>(self, ret, prng)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32InRangeImplWasmOpcode as Init_6<ElementOfImplCorpusType, tuple<CopyableAny, CopyableAny, CopyableAny>, i32, bool, 0, 0>: init(&self, ret: Ptr<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>, prng: BitGenRef) = Self::init::<160, 296>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8SequenceContainerOfImplBool as Init_6<i32, i32, vector<u8, allocator<u8>>, bool, 0, 0>: init(&self, ret: Ptr<TupleI32I32U8Allocator>, prng: BitGenRef) = Self::init_bit_gen_ref::<224, 584>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSimd128DomainFuzzBinopOp as Init_6<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny, 0, 0>: init(&self, ret: Ptr<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>>, prng: BitGenRef) = Self::init_bit_gen_ref::<160, 168>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32Set as Init_5<TupleListList<list<i32, allocator<i32>>>>: init(&self, ret: Ptr<TupleListList<list<i32, allocator<i32>>>>, prng: BitGenRef) = Self::init_bit_gen_ref_2);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValType as Init_5<TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>>: init(&self, ret: Ptr<TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>>, prng: BitGenRef) = Self::init_bit_gen_ref_2);

#[cfg(feature = "unittests")]
impl<T: Copy> Init_3<ASTNode, CopyableAny, CopyableAny>
    for AggregateOfImpl3<
        tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        { RequireCustomCorpusType::No as i32 },
        InGrammarImpl,
        Domain<Flags<i32, i32, i32>>,
        Domain<vector<T, allocator<T>>>,
        ASTNode,
    >
where
    vector<
        tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        allocator<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
    >: rt::Destroy,
    __policy_func<
        unsafe fn(
            *mut vector<
                tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                allocator<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
            >,
            *const __policy_storage,
        ),
    >: Assign,
    Self: HasProbabilityToReturnSeed<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            tuple<ASTNode, CopyableAny, CopyableAny>,
        >,
    AutodetectAggregatePrinter: PrintUserValue<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
{
    #[inline(always)]
    unsafe fn init(&self, ret: Ptr<tuple<ASTNode, CopyableAny, CopyableAny>>, prng: BitGenRef) {
        <AggregateOfImpl3<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >>::init_bit_gen_ref(self, ret, prng)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplDriverActionSpec as Init_3<list<TupleU8ListU8, allocator<TupleU8ListU8>>, list<ElementOfImplCorpusType, allocator<usize>>, list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>: init(&self, ret: Ptr<TupleU8ListTupleU8>, prng: BitGenRef) = Self::init_bit_gen_ref);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplStringStringBasicString as Init_7<TupleStringBasicStringI8>: init(&self, ret: Ptr<TupleStringBasicStringI8>, prng: BitGenRef) = Self::init_bit_gen_ref_2);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFn as Init_7<TupleTuple<TupleCopyableAny>>: init(&self, ret: Ptr<TupleTuple<TupleCopyableAny>>, prng: BitGenRef) = Self::init_bit_gen_ref_2);

#[cfg(feature = "unittests")]
impl<W: Copy, T: Copy, const REQUIRE_CUSTOM: i32, U: Copy, V: Copy> Init_7<TupleList<list<W, allocator<W>>>>
    for AggregateOfImpl1<
        T,
        REQUIRE_CUSTOM,
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
        TupleList<list<W, allocator<W>>>,
    >
where
    list<W, allocator<W>>: rt::Destroy,
    optional<
        TupleList<list<W, allocator<W>>>,
        __optional_move_base<
            TupleList<list<W, allocator<W>>>,
            __optional_destruct_base<TupleList<list<W, allocator<W>>>>,
        >,
    >: rt::Destroy,
    vector<T, allocator<T>>: rt::Destroy,
    __split_buffer<TupleList<list<W, allocator<W>>>>: rt::Destroy,
    TupleList<list<W, allocator<W>>>: rt::Destroy,
    optional<
        list<W, allocator<W>>,
        __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
    >: rt::Destroy,
    __list_imp<W, allocator<W>>: CreateNode<W, W, Ptr<W>> + DeleteNode<W, ()>,
    SequenceContainerOfImplBase<vector<U, allocator<U>>, V, list<W, allocator<W>>>: Init<list<W, allocator<W>>>,
    Ptr<T>: BindAggregate<tuple_1<Ptr<vector<U, allocator<U>>>>>,
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
        vector<U, allocator<U>>,
        V,
        list<W, allocator<W>>,
    >: FromValue<W, vector<U, allocator<U>>>,
    Self: domain_base::ValidateCorpusValue<TupleList<list<W, allocator<W>>>>
        + HasProbabilityToReturnSeed<T, TupleList<list<W, allocator<W>>>>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
    AutodetectAggregatePrinter: PrintUserValue<T>,
{
    #[inline(always)]
    unsafe fn init(&self, ret: Ptr<TupleList<list<W, allocator<W>>>>, prng: BitGenRef) {
        <AggregateOfImpl1<
            T,
            REQUIRE_CUSTOM,
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            TupleList<list<W, allocator<W>>>,
        >>::init_bit_gen_ref(self, ret, prng)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplModuleGraphSpec as Init_7<TupleU8Tuple>: init(&self, ret: Ptr<TupleU8Tuple>, prng: BitGenRef) = Self::init_module_graph_spec);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplOpKind as Init_8<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>: init(&self, prng: BitGenRef) -> tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8> = Self::init_stmt_spec);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSubType as Init_5<TupleVariant>: init(&self, ret: Ptr<TupleVariant>, prng: BitGenRef) = Self::init_recursion_group);

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureFloat32 = AggregateOfImplInitClosure_2<
    TupleWasmOpcode,
    { RequireCustomCorpusType::No as i32 },
    ElementOfImplWasmOpcode,
    Domain<Float32>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureThenSettleKind = AggregateOfImplInitClosure_3<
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
pub type AggregateOfImplInitClosureStringU16 = AggregateOfImplInitClosure_3<
    TupleStringBasicStringFlagsU16,
    { RequireCustomCorpusType::No as i32 },
    InGrammarImpl,
    Domain<Flags<i32, i32, i32>>,
    Domain<vector<u16, allocator<u16>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureI32Tuple = AggregateOfImplInitClosure_3<
    TupleI32I32U8,
    { RequireCustomCorpusType::No as i32 },
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    SequenceContainerOfImplU8,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureBoolSimd128 = AggregateOfImplInitClosure<
    TupleSimd128ArraySimd128,
    { RequireCustomCorpusType::No as i32 },
    AggregateOfImplSimd128DomainSimd128Domain,
    Domain<FuzzExtMulPairwiseTree>,
    InRangeImpl<i32>,
    ArbitraryImplBool,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureI32ArbitraryImpl = AggregateOfImplInitClosure<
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
pub type AggregateOfImplInitClosureBoolI32 = AggregateOfImplInitClosure<
    TupleI32I32U8Allocator,
    { RequireCustomCorpusType::No as i32 },
    ArbitraryImpl<i32>,
    ArbitraryImpl<i32>,
    SequenceContainerOfImplU8,
    ArbitraryImplBool,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureStringU8 = AggregateOfImplInitClosure_3<
    TupleStringBasicStringFlagsU8,
    { RequireCustomCorpusType::No as i32 },
    InGrammarImpl,
    Domain<Flags<i32, i32, i32>>,
    Domain<vector<u8, allocator<u8>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureSimd128Domain = AggregateOfImplInitClosure<
    array<Simd128, 4>,
    { RequireCustomCorpusType::No as i32 },
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureWasmOpcode = AggregateOfImplInitClosure_3<
    tuple<WasmOpcode, Float32, Float32>,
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
pub type AggregateOfImplInitClosureU8ArbitraryImpl = AggregateOfImplInitClosure<
    StmtSpec,
    { RequireCustomCorpusType::Yes as i32 },
    ElementOfImpl<WrapperKind>,
    ElementOfImpl<OpKind>,
    ElementOfImpl<OpKind>,
    ArbitraryImpl<u8>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureSourceModuleSpec = AggregateOfImplInitClosure_3<
    ModuleGraphSpec,
    { RequireCustomCorpusType::Yes as i32 },
    SequenceContainerOfImplSourceModuleSpec,
    SequenceContainerOfImplSyntheticModuleKind,
    SequenceContainerOfImplDriverActionSpec,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureBoolWasmOpcode = AggregateOfImplInitClosure<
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
    AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>,
    AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureFuzzBinopOp = AggregateOfImplInitClosure<
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
    { RequireCustomCorpusType::No as i32 },
    ElementOfImplWasmOpcode,
    ElementOfImplWasmOpcode,
    Domain<Simd128>,
    FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitClosureSimd128 = AggregateOfImplInitClosure_3<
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

#[cfg(feature = "unittests")]
pub trait Init<T>: Sized {
    unsafe fn init(&self, ret: Ptr<T>, prng: BitGenRef);
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureI32ArbitraryImpl as CallWith4InnerI32<ArbitraryImpl<i32>, ArbitraryImpl<i32>, i32, array<i32, 4>>: call(&self, inner: Ptr<ArbitraryImpl<i32>>, inner_2: Ptr<ArbitraryImpl<i32>>, inner_3: Ptr<ArbitraryImpl<i32>>, inner_4: Ptr<ArbitraryImpl<i32>>) -> array<i32, 4> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosure2 as CallWith2Inner<TupleCopyableAnyCopyableAny, Domain<Simd128>, Domain<Simd128>>: call(&self, ret: Ptr<TupleCopyableAnyCopyableAny>, inner: Ptr<Domain<Simd128>>, inner_2: Ptr<Domain<Simd128>>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureSimd128 as CallWith3InnerPatternNode<CopyableAny, CopyableAny, CopyableAny, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>: call(&self, ret: Ptr<tuple<CopyableAny, CopyableAny, CopyableAny>>, inner: Ptr<Domain<Simd128>>, inner_2: Ptr<Domain<Simd128>>, inner_3: Ptr<Domain<Simd128>>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureSimd128Domain as CallWith4Inner<CopyableAny, CopyableAny, CopyableAny, CopyableAny, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>: call(&self, ret: Ptr<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>>, inner: Ptr<Domain<Simd128>>, inner_2: Ptr<Domain<Simd128>>, inner_3: Ptr<Domain<Simd128>>, inner_4: Ptr<Domain<Simd128>>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureValue as CallWith2Inner<TupleStringBasicStringCopyableAny, ArbitraryImplString, Domain<Value>>: call(&self, ret: Ptr<TupleStringBasicStringCopyableAny>, inner: Ptr<ArbitraryImplString>, inner_2: Ptr<Domain<Value>>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureBoolI32 as CallWith4Inner<i32, i32, vector<u8, allocator<u8>>, bool, ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8, ArbitraryImplBool>: call(&self, ret: Ptr<TupleI32I32U8Allocator>, inner: Ptr<ArbitraryImpl<i32>>, inner_2: Ptr<ArbitraryImpl<i32>>, inner_3: Ptr<SequenceContainerOfImplU8>, inner_4: Ptr<ArbitraryImplBool>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureI32Tuple as CallWith3InnerPatternNode<i32, i32, vector<u8, allocator<u8>>, ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8>: call(&self, ret: Ptr<TupleI32I32U8>, inner: Ptr<ArbitraryImpl<i32>>, inner_2: Ptr<ArbitraryImpl<i32>>, inner_3: Ptr<SequenceContainerOfImplU8>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosure_4<tuple_1_2, { RequireCustomCorpusType::No as i32 }, InRangeImpl<i32>> as CallWithInnerI32<InRangeImpl<i32>, tuple_1_2>: call(&self, inner: Ptr<InRangeImpl<i32>>) -> tuple_1_2 = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureBoolSimd128 as CallWith4Inner<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, CopyableAny, i32, bool, AggregateOfImplSimd128DomainSimd128Domain, Domain<FuzzExtMulPairwiseTree>, InRangeImpl<i32>, ArbitraryImplBool>: call(&self, ret: Ptr<TupleCopyableAnyTupleCopyableAny>, inner: Ptr<AggregateOfImplSimd128DomainSimd128Domain>, inner_2: Ptr<Domain<FuzzExtMulPairwiseTree>>, inner_3: Ptr<InRangeImpl<i32>>, inner_4: Ptr<ArbitraryImplBool>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureI32Set as CallWith2Inner<TupleListList<list<i32, allocator<i32>>>, AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>, AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>>: call(&self, ret: Ptr<TupleListList<list<i32, allocator<i32>>>>, inner: Ptr<AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>>, inner_2: Ptr<AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosure_2<TupleStringBasicStringString, { RequireCustomCorpusType::No as i32 }, SequenceContainerOfImplI8InRangeImpl, SequenceContainerOfImplI8InRangeImpl> as CallWith2Inner<TupleStringBasicStringString, SequenceContainerOfImplI8InRangeImpl, SequenceContainerOfImplI8InRangeImpl>: call(&self, ret: Ptr<TupleStringBasicStringString>, inner: Ptr<SequenceContainerOfImplI8InRangeImpl>, inner_2: Ptr<SequenceContainerOfImplI8InRangeImpl>) = Self::call);

#[cfg(feature = "unittests")]
impl<T: Copy>
    CallWith3InnerPatternNode<
        ASTNode,
        CopyableAny,
        CopyableAny,
        InGrammarImpl,
        Domain<Flags<i32, i32, i32>>,
        Domain<vector<T, allocator<T>>>,
    >
    for AggregateOfImplInitClosure_3<
        tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        { RequireCustomCorpusType::No as i32 },
        InGrammarImpl,
        Domain<Flags<i32, i32, i32>>,
        Domain<vector<T, allocator<T>>>,
    >
{
    #[inline(always)]
    unsafe fn call(
        &self,
        ret: Ptr<tuple<ASTNode, CopyableAny, CopyableAny>>,
        inner: Ptr<InGrammarImpl>,
        inner_2: Ptr<Domain<Flags<i32, i32, i32>>>,
        inner_3: Ptr<Domain<vector<T, allocator<T>>>>,
    ) {
        AggregateOfImplInitClosure_3::<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
        >::call(self, ret, inner, inner_2, inner_3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosure_4<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, ArbitraryImplString> as CallWithInnerModule<TupleStringBasicStringI8, ArbitraryImplString>: call(&self, ret: Ptr<TupleStringBasicStringI8>, inner: Ptr<ArbitraryImplString>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosure_4<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, MapImplValue> as CallWithInnerModule<TupleTuple<TupleCopyableAny>, MapImplValue>: call(&self, ret: Ptr<TupleTuple<TupleCopyableAny>>, inner: Ptr<MapImplValue>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureI32Vector as CallWith2Inner<TupleI32VectorI32, SequenceContainerOfImplI32, InRangeImpl<i32>>: call(&self, ret: Ptr<TupleI32VectorI32>, inner: Ptr<SequenceContainerOfImplI32>, inner_2: Ptr<InRangeImpl<i32>>) = Self::call);

#[cfg(feature = "unittests")]
impl<W: Copy, U: Copy, V: Copy, T: Copy, const REQUIRE_CUSTOM: i32>
    CallWithInnerModule<
        TupleList<list<W, allocator<W>>>,
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
    >
    for AggregateOfImplInitClosure_4<
        T,
        REQUIRE_CUSTOM,
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
    >
where
    list<W, allocator<W>>: rt::Destroy,
    SequenceContainerOfImplBase<vector<U, allocator<U>>, V, list<W, allocator<W>>>: Init<list<W, allocator<W>>>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        ret: Ptr<TupleList<list<W, allocator<W>>>>,
        inner: Ptr<SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>>,
    ) {
        AggregateOfImplInitClosure_4::<
            T,
            REQUIRE_CUSTOM,
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
        >::call(self, ret, inner)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosure_4<TupleModuleGraphSpec, { RequireCustomCorpusType::No as i32 }, AggregateOfImplDriverActionSpec> as CallWithInnerModule<TupleU8Tuple, AggregateOfImplDriverActionSpec>: call(&self, ret: Ptr<TupleU8Tuple>, inner: Ptr<AggregateOfImplDriverActionSpec>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureBoolWasmOpcode as CallWith4Inner<ElementOfImplCorpusType, tuple<CopyableAny, CopyableAny, CopyableAny>, i32, bool, ElementOfImplWasmOpcode, AggregateOfImplSimd128DomainSimd128, InRangeImpl<i32>, ArbitraryImplBool>: call(&self, ret: Ptr<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>, inner: Ptr<ElementOfImplWasmOpcode>, inner_2: Ptr<AggregateOfImplSimd128DomainSimd128>, inner_3: Ptr<InRangeImpl<i32>>, inner_4: Ptr<ArbitraryImplBool>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureWasmOpcode as CallWith3InnerPatternNode<ElementOfImplCorpusType, CopyableAny, CopyableAny, ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>>: call(&self, ret: Ptr<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>, inner: Ptr<ElementOfImplWasmOpcode>, inner_2: Ptr<Domain<Float32>>, inner_3: Ptr<Domain<Float32>>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureFloat32 as CallWith2Inner<TupleElementOfImplCorpusTypeCopyableAny, ElementOfImplWasmOpcode, Domain<Float32>>: call(&self, ret: Ptr<TupleElementOfImplCorpusTypeCopyableAny>, inner: Ptr<ElementOfImplWasmOpcode>, inner_2: Ptr<Domain<Float32>>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureFuzzBinopOp as CallWith4Inner<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny, ElementOfImplWasmOpcode, ElementOfImplWasmOpcode, Domain<Simd128>, FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>>: call(&self, ret: Ptr<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>>, inner: Ptr<ElementOfImplWasmOpcode>, inner_2: Ptr<ElementOfImplWasmOpcode>, inner_3: Ptr<Domain<Simd128>>, inner_4: Ptr<FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureU8 as CallWith2InnerDriverActionKind<ElementOfImpl<DriverActionKind>, ArbitraryImpl<u8>, TupleElementOfImplCorpusTypeU8>: call(&self, inner: Ptr<ElementOfImpl<DriverActionKind>>, inner_2: Ptr<ArbitraryImpl<u8>>) -> TupleElementOfImplCorpusTypeU8 = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureVoid as CallWith2InnerDriverActionKind<ArbitraryImpl<u8>, ElementOfImpl<EdgeKind>, TupleU8ElementOfImplCorpusType>: call(&self, inner: Ptr<ArbitraryImpl<u8>>, inner_2: Ptr<ElementOfImpl<EdgeKind>>) -> TupleU8ElementOfImplCorpusType = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureSourceModuleSpec as CallWith3InnerPatternNode<list<TupleU8ListU8, allocator<TupleU8ListU8>>, list<ElementOfImplCorpusType, allocator<usize>>, list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>, SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplDriverActionSpec>: call(&self, ret: Ptr<TupleU8ListTupleU8>, inner: Ptr<SequenceContainerOfImplSourceModuleSpec>, inner_2: Ptr<SequenceContainerOfImplSyntheticModuleKind>, inner_3: Ptr<SequenceContainerOfImplDriverActionSpec>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureU8ArbitraryImpl as CallWith4InnerI32<ElementOfImpl<WrapperKind>, ElementOfImpl<OpKind>, u8, tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>: call(&self, inner: Ptr<ElementOfImpl<WrapperKind>>, inner_2: Ptr<ElementOfImpl<OpKind>>, inner_3: Ptr<ElementOfImpl<OpKind>>, inner_4: Ptr<ArbitraryImpl<u8>>) -> tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosure_4<ArrayType, { RequireCustomCorpusType::Yes as i32 }, AggregateOfImplConstructorOfClosure> as CallWithInnerI32<AggregateOfImplConstructorOfClosure, TupleElementOfImplCorpusTypeTuple>: call(&self, inner: Ptr<AggregateOfImplConstructorOfClosure>) -> TupleElementOfImplCorpusTypeTuple = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosure_2<FieldType, { RequireCustomCorpusType::Yes as i32 }, OneOfImplConstructorOfClosure, ArbitraryImplBool> as CallWith2InnerDriverActionKind<OneOfImplConstructorOfClosure, ArbitraryImplBool, TupleElementOfImplCorpusTypeVariantVariant>: call(&self, inner: Ptr<OneOfImplConstructorOfClosure>, inner_2: Ptr<ArbitraryImplBool>) -> TupleElementOfImplCorpusTypeVariantVariant = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosure_2<FunctionType, { RequireCustomCorpusType::Yes as i32 }, SequenceContainerOfImplConstructorOfClosureValType, SequenceContainerOfImplConstructorOfClosureValType> as CallWith2Inner<TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>, SequenceContainerOfImplConstructorOfClosureValType, SequenceContainerOfImplConstructorOfClosureValType>: call(&self, ret: Ptr<TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>>, inner: Ptr<SequenceContainerOfImplConstructorOfClosureValType>, inner_2: Ptr<SequenceContainerOfImplConstructorOfClosureValType>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosure_4<NumType, { RequireCustomCorpusType::Yes as i32 }, ElementOfImpl<ValueType>> as CallWithInnerI32<ElementOfImpl<ValueType>, tuple_1_3>: call(&self, inner: Ptr<ElementOfImpl<ValueType>>) -> tuple_1_3 = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitClosureConstructorOfClosure as CallWith2Inner<TupleVariant, SequenceContainerOfImplConstructorOfClosureSubType, ElementOfImpl<bool, VectorBool>>: call(&self, ret: Ptr<TupleVariant>, inner: Ptr<SequenceContainerOfImplConstructorOfClosureSubType>, inner_2: Ptr<ElementOfImpl<bool, VectorBool>>) = Self::call);

pub trait Deref_2<_Tp>: Sized {
    unsafe fn deref(&self) -> Ptr<_Tp>;
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplDriverActionKind as container_of_impl::InitWithTraversalCtx<TupleElementOfImplCorpusTypeU8>: init_with_traversal_ctx(&self, ret: Ptr<StatusOr<TupleElementOfImplCorpusTypeU8>>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<AggregateOfImplDriverActionKind>>) = Self::init_with_traversal_ctx_bit_gen_ref);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8 as container_of_impl::InitWithTraversalCtx<TupleU8ElementOfImplCorpusType>: init_with_traversal_ctx(&self, ret: Ptr<StatusOr<TupleU8ElementOfImplCorpusType>>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<AggregateOfImplU8>>) = Self::init_with_traversal_ctx_bit_gen_ref);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplConstructorOfClosure as container_of_impl::InitWithTraversalCtx<TupleElementOfImplCorpusTypeVariantVariant>: init_with_traversal_ctx(&self, ret: Ptr<StatusOr<TupleElementOfImplCorpusTypeVariantVariant>>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<AggregateOfImplConstructorOfClosure>>) = Self::init_with_traversal_ctx_field_type);

pub trait Call<const N: usize, T, U>: Sized {
    unsafe fn call(&self, i: integral_constant<usize>) -> bool;
}

pub trait Call_2: Sized {
    unsafe fn call(&self, i: integral_constant<usize>) -> bool;
}

pub trait NewWithDynamicImportData<T, _Deleter, U>: Sized {
    unsafe fn new(__p: T) -> Self;
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

pub trait NewWithScopesClosure<_Tp0, _Up0>: Sized {
    unsafe fn new(__u: _Tp0) -> Self;
}

pub trait NewWith2Values<_Tp0, _Tp1>: Sized {
    unsafe fn new(__u: _Tp0, __u_2: _Tp1) -> Self;
}

pub trait Construct<_Tp0>: Sized {
    unsafe fn construct(&self, __u: Ptr<_Tp0>);
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplI32ArbitraryImpl> as CallWithIsAnd3Is_2<array<i32, 4>>: call(&self, ret: Ptr<StatusOr<array<i32, 4>>>, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = Self::call_with_4_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplSimd128> as CallWithIsAndIs<TupleCopyableAnyCopyableAny, (), ()>: call(&self, ret: Ptr<StatusOr<TupleCopyableAnyCopyableAny>>, is: integral_constant<usize>, is_2: integral_constant<usize>) = Self::call_with_2_args_simd128);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplSimd128DomainSimd128> as CallWithIsAnd2Is_2<CopyableAny, CopyableAny, CopyableAny>: call(&self, ret: Ptr<StatusOr<tuple<CopyableAny, CopyableAny, CopyableAny>>>, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>) = Self::call_with_3_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplSimd128DomainSimd128Domain> as CallWithIsAnd3Is_2<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>>: call(&self, ret: Ptr<StatusOrCopyableAnyTuple>, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = Self::call_with_4_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplStringValue> as CallWithIsAndIs<TupleStringBasicStringCopyableAny, (), ()>: call(&self, ret: Ptr<StatusOr<TupleStringBasicStringCopyableAny>>, is: integral_constant<usize>, is_2: integral_constant<usize>) = Self::call_with_2_args_string_pair);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplU8SequenceContainerOfImplBool> as CallWithIsAnd3Is_2<TupleI32I32U8Allocator>: call(&self, ret: Ptr<StatusOr<TupleI32I32U8Allocator>>, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = Self::call_with_4_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplU8SequenceContainerOfImplI32> as CallWithIsAnd2Is_2<i32, i32, vector<u8, allocator<u8>>>: call(&self, ret: Ptr<StatusOr<TupleI32I32U8>>, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>) = Self::call_with_3_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplI32> as CallWithIs<tuple_1_2>: call(&self, ret: Ptr<StatusOr<tuple_1_2>>, is: integral_constant<usize>) = Self::call_with_arg_usize::<i32, i32>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImpl_2> as CallWithIs<tuple_1_3>: call(&self, ret: Ptr<StatusOr<tuple_1_3>>, is: integral_constant<usize>) = Self::call_with_arg_usize::<ElementOfImplCorpusType, ValueType>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplI32InRangeImplSimd128> as CallWithIsAnd3Is_2<TupleCopyableAnyTupleCopyableAny>: call(&self, ret: Ptr<StatusOr<TupleCopyableAnyTupleCopyableAny>>, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = Self::call_with_4_args);

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, V: Copy, W: Copy, X: Copy>
    CallWithIsAndIs<TupleListList<list<U, allocator<U>>>, W, X>
    for AggregateOfImplInitWithTraversalCtxClosure<
        AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner0, TupleListList<list<U, allocator<U>>>, V>,
    >
where
    TupleOptionalOptional<
        optional<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >,
        optional<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >,
    >: rt::Destroy,
    TupleListList<list<U, allocator<U>>>: rt::Destroy,
    AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner0, TupleListList<list<U, allocator<U>>>, V>,
        TupleOptionalOptional<
            optional<
                list<U, allocator<U>>,
                __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
            >,
            optional<
                list<U, allocator<U>>,
                __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
            >,
        >,
    >: Call<0, W, X> + Call<1, W, X>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        ret: Ptr<StatusOr<TupleListList<list<U, allocator<U>>>>>,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
    ) {
        AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner0, TupleListList<list<U, allocator<U>>>, V>,
        >::call_with_2_args_usize::<W, X>(self, ret, is, is_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplStringStringSequenceContainerOfImpl> as CallWithIsAndIs<TupleStringBasicStringString, (), ()>: call(&self, ret: Ptr<StatusOr<TupleStringBasicStringString>>, is: integral_constant<usize>, is_2: integral_constant<usize>) = Self::call_with_2_args_string_tuple);

#[cfg(feature = "unittests")]
impl<T: Copy> CallWithIsAnd2Is_2<ASTNode, CopyableAny, CopyableAny>
    for AggregateOfImplInitWithTraversalCtxClosure<
        AggregateOfImpl3<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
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
        &self,
        ret: Ptr<StatusOr<tuple<ASTNode, CopyableAny, CopyableAny>>>,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImpl3<
                tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                { RequireCustomCorpusType::No as i32 },
                InGrammarImpl,
                Domain<Flags<i32, i32, i32>>,
                Domain<vector<T, allocator<T>>>,
                ASTNode,
            >,
        >::call_with_3_args(self, ret, is, is_2, is_3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplStringStringBasicString> as CallWithIs<TupleStringBasicStringI8>: call(&self, ret: Ptr<StatusOr<TupleStringBasicStringI8>>, is: integral_constant<usize>) = Self::call_with_arg_usize_2::<string>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplFn> as CallWithIs<TupleTuple<TupleCopyableAny>>: call(&self, ret: Ptr<StatusOr<TupleTuple<TupleCopyableAny>>>, is: integral_constant<usize>) = Self::call_with_arg_usize_2::<TupleCopyableAny>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplI32Vector> as CallWithIsAndIs<TupleI32VectorI32, (), ()>: call(&self, ret: Ptr<StatusOr<TupleI32VectorI32>>, is: integral_constant<usize>, is_2: integral_constant<usize>) = Self::call_with_2_args_i32);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, const N: i32, V: Copy, W: Copy> CallWithIs<TupleList<list<T, allocator<T>>>>
    for AggregateOfImplInitWithTraversalCtxClosure<
        AggregateOfImpl1<
            U,
            N,
            SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<T, allocator<T>>>,
            TupleList<list<T, allocator<T>>>,
        >,
    >
where
    TupleOptional<
        optional<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >,
    >: rt::Destroy,
    TupleList<list<T, allocator<T>>>: rt::Destroy,
    StatusOr<list<T, allocator<T>>>: rt::Destroy,
    InitTraversalContext<SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<T, allocator<T>>>>: rt::Destroy,
    SequenceContainerOfImplBase<vector<V, allocator<V>>, W, list<T, allocator<T>>>:
        InitWithTraversalCtxU8<list<T, allocator<T>>, vector<V, allocator<V>>, W, bool, optional_2<bool>, ()>,
    __list_imp<T, allocator<T>>: DeleteNode<T, ()>,
{
    #[inline(always)]
    unsafe fn call(&self, ret: Ptr<StatusOr<TupleList<list<T, allocator<T>>>>>, is: integral_constant<usize>) {
        AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImpl1<
                U,
                N,
                SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<T, allocator<T>>>,
                TupleList<list<T, allocator<T>>>,
            >,
        >::call_with_arg::<list<T, allocator<T>>>(self, ret, is)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplModuleGraphSpec> as CallWithIs<TupleU8Tuple>: call(&self, ret: Ptr<StatusOr<TupleU8Tuple>>, is: integral_constant<usize>) = Self::call_with_arg::<TupleU8ListTupleU8>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplI32InRangeImplWasmOpcode> as CallWithIsAnd3Is_2<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>: call(&self, ret: Ptr<StatusOr<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>>, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = Self::call_with_4_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplFloat32> as CallWithIsAnd2Is_2<ElementOfImplCorpusType, CopyableAny, CopyableAny>: call(&self, ret: Ptr<StatusOr<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>>, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>) = Self::call_with_3_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplWasmOpcode> as CallWithIsAndIs<TupleElementOfImplCorpusTypeCopyableAny, (), ()>: call(&self, ret: Ptr<StatusOr<TupleElementOfImplCorpusTypeCopyableAny>>, is: integral_constant<usize>, is_2: integral_constant<usize>) = Self::call_with_2_args_wasm_opcode);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplSimd128DomainFuzzBinopOp> as CallWithIsAnd3Is_2<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>>: call(&self, ret: Ptr<StatusOrElementOfImplCorpusTypeTupleCopyableAny>, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = Self::call_with_4_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplDriverActionKind> as CallWithIsAndIs<TupleElementOfImplCorpusTypeU8, (), ()>: call(&self, ret: Ptr<StatusOr<TupleElementOfImplCorpusTypeU8>>, is: integral_constant<usize>, is_2: integral_constant<usize>) = Self::call_with_2_args::<ElementOfImplCorpusType, u8, StatusOrData<usize>, DriverActionKind, StatusOrData_2<u8>, u8>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplU8> as CallWithIsAndIs<TupleU8ElementOfImplCorpusType, (), ()>: call(&self, ret: Ptr<StatusOr<TupleU8ElementOfImplCorpusType>>, is: integral_constant<usize>, is_2: integral_constant<usize>) = Self::call_with_2_args::<u8, ElementOfImplCorpusType, StatusOrData_2<u8>, u8, StatusOrData<usize>, EdgeKind>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplDriverActionSpec> as CallWithIsAnd2Is_2<list<TupleU8ListU8, allocator<TupleU8ListU8>>, list<ElementOfImplCorpusType, allocator<usize>>, list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>: call(&self, ret: Ptr<StatusOr<TupleU8ListTupleU8>>, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>) = Self::call_with_3_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplOpKind> as CallWithIsAnd3Is_2<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>: call(&self, ret: Ptr<StatusOrElementOfImplCorpusTypeTupleElementOfImplCorpusType>, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>, is_4: integral_constant<usize>) = Self::call_with_4_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplU8ArbitraryImpl> as CallWithIsAnd2Is_2<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>: call(&self, ret: Ptr<StatusOr<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>>, is: integral_constant<usize>, is_2: integral_constant<usize>, is_3: integral_constant<usize>) = Self::call_with_3_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplYes> as CallWithIs<TupleElementOfImplCorpusTypeTuple>: call(&self, ret: Ptr<StatusOr<TupleElementOfImplCorpusTypeTuple>>, is: integral_constant<usize>) = Self::call_with_arg_array_type);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplConstructorOfClosure> as CallWithIsAndIs<TupleElementOfImplCorpusTypeVariantVariant, (), ()>: call(&self, ret: Ptr<StatusOr<TupleElementOfImplCorpusTypeVariantVariant>>, is: integral_constant<usize>, is_2: integral_constant<usize>) = Self::call_with_2_args_field_type);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplSubType> as CallWithIsAndIs<TupleVariant, (), ()>: call(&self, ret: Ptr<StatusOr<TupleVariant>>, is: integral_constant<usize>, is_2: integral_constant<usize>) = Self::call_with_2_args_recursion_group);

pub trait Deref_3<T>: Sized {
    unsafe fn deref(&self) -> Ptr<T>;
}

pub trait Ok: Sized {
    unsafe fn ok(&self) -> bool;
}

pub trait Status: Sized {
    unsafe fn status(&self, ret: Ptr<status::Status>);
}

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitWithTraversalCtxClosureEdgeKind = AggregateOfImplInitWithTraversalCtxClosure_2<
    AggregateOfImplU8,
    TupleOptionalOptional_3<optional_2<u8>, optional_2<usize>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitWithTraversalCtxClosureNo = AggregateOfImplInitWithTraversalCtxClosure_2<
    AggregateOfImplSimd128DomainSimd128Domain,
    tuple_4<OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitWithTraversalCtxClosureSimd128 = AggregateOfImplInitWithTraversalCtxClosure_2<
    AggregateOfImplSimd128DomainSimd128,
    tuple<OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitWithTraversalCtxClosureBool = AggregateOfImplInitWithTraversalCtxClosure_2<
    AggregateOfImplSubType,
    TupleOptionalOptional_2<OptionalVariantTuple, optional_2<usize>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitWithTraversalCtxClosurePatternNodeU16 = AggregateOfImplInitWithTraversalCtxClosure_2<
    AggregateOfImplU16,
    tuple<OptionalASTNode, OptionalCopyableAny, OptionalCopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitWithTraversalCtxClosureWasmOpcode = AggregateOfImplInitWithTraversalCtxClosure_2<
    AggregateOfImplFloat32,
    tuple<optional_2<usize>, OptionalCopyableAny, OptionalCopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitWithTraversalCtxClosureSourceModuleSpec = AggregateOfImplInitWithTraversalCtxClosure_2<
    AggregateOfImplDriverActionSpec,
    tuple<OptionalU8ListTuple, OptionalElementOfImplCorpusTypeList, OptionalElementOfImplCorpusTypeListU8>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitWithTraversalCtxClosureU8 = AggregateOfImplInitWithTraversalCtxClosure_2<
    AggregateOfImplDriverActionKind,
    TupleOptionalOptional_3<optional_2<usize>, optional_2<u8>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitWithTraversalCtxClosureI32 = AggregateOfImplInitWithTraversalCtxClosure_2<
    AggregateOfImplI32Vector,
    TupleOptionalOptional_2<OptionalI32Vector, optional_2<i32>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplInitWithTraversalCtxClosurePatternNodeU8 = AggregateOfImplInitWithTraversalCtxClosure_2<
    AggregateOfImplU8Domain,
    tuple<OptionalASTNode, OptionalCopyableAny, OptionalCopyableAny>,
>;

#[cfg(feature = "unittests")]
pub trait InitWithTraversalCtxU8<T, T_2, InnerDomain, U, V, W>: Sized {
    unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<T>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<SequenceContainerOfImpl<T_2, InnerDomain, T, U, V>>>,
    );
}

#[cfg(feature = "unittests")]
pub trait InitWithTraversalCtxDomain: Sized {
    unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<CopyableAny>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<Self>>,
    );
}

#[cfg(feature = "unittests")]
pub trait InitWithTraversalCtx<CorpusType, T, U>: Sized {
    unsafe fn init_with_traversal_ctx(&self, ret: Ptr<StatusOr<CorpusType, T>>, prng: BitGenRef, ctx: Ptr<U>);
}

#[cfg(feature = "unittests")]
pub trait InitWithTraversalCtxString<CorpusType, Derived>: Sized {
    unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<CorpusType>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<Derived>>,
    );
}

#[cfg(feature = "unittests")]
pub trait NewWithOther<OtherDomain>: Sized {
    unsafe fn new(other: Ptr<InitTraversalContext<OtherDomain>>) -> Self;
}

pub trait Emplace<T, _Tp, _Args0, U>: Sized {
    unsafe fn emplace(&self, __args: Ptr<T>) -> Ptr<_Tp>;
}

pub trait GetSimd128<T, const IP: usize, const N: usize>: Sized {
    unsafe fn get(__t: Self) -> Ptr<T>;
}

pub trait Get<T, const IP: usize, _Tp0, _Tp1>: Sized {
    unsafe fn get(__t: Self) -> Ptr<T>;
}

pub trait GetWasmOpcode<T, const IP: usize, const N: usize>: Sized {
    unsafe fn get(__t: Self) -> Ptr<T>;
}

pub trait GetWasmOpcode_2<T, const IP: usize, const N: usize>: Sized {
    unsafe fn get(__t: Self) -> Ptr<T>;
}

pub trait GetU8<_Tp0, const IP: usize>: Sized {
    unsafe fn get(__t: Self) -> Ptr<_Tp0>;
}

pub trait GetEdgeSpec<T, const IP: usize, const N: usize>: Sized {
    unsafe fn get(__t: Self) -> Ptr<T>;
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplStringValue, TupleOptionalOptional<OptionalStringBasicString, OptionalCopyableAny>> as Call<0, (), ()>: call(&self, i: integral_constant<usize>) -> bool = Self::call::<string, 0, string, ArbitraryImpl<i8>, ContainerDictionary<string>, optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>, (), OptionalCopyableAny>);

#[cfg(feature = "unittests")]
impl<
    T: Copy,
    const N: i32,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
    const M: usize,
    T2_4: Copy,
    T2_5: Copy,
> Call<M, T2_4, T2_5>
    for AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImpl<T, N, SequenceContainerOfImpl<U, V, W, X, Y>, Z, T2, T2_2>,
        T2_3,
    >
where
    StatusOr<W>: rt::Destroy,
    InitTraversalContext<SequenceContainerOfImpl<U, V, W, X, Y>>: rt::Destroy,
    Ptr<T2_2>: Get<SequenceContainerOfImpl<U, V, W, X, Y>, M, SequenceContainerOfImpl<U, V, W, X, Y>, Z>,
    SequenceContainerOfImplBase<U, V, W, X, Y>: InitWithTraversalCtxU8<W, U, V, X, Y, T2_4>,
    Ptr<T2_3>: Get<
            optional<W, __optional_move_base<W, __optional_destruct_base<W>>>,
            M,
            optional<W, __optional_move_base<W, __optional_destruct_base<W>>>,
            T2_5,
        >,
    __optional_destruct_base<W>: Reset<()>,
    Ptr<W>: ConstructAtChunkSourceChunk<Ptr<W>, W, 0, 0, false>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) -> bool {
        AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImpl<T, N, SequenceContainerOfImpl<U, V, W, X, Y>, Z, T2, T2_2>,
            T2_3,
        >::call::<W, M, U, V, X, Y, T2_4, T2_5>(self, i)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> Call<N, (), ()>
    for AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImplI32Set,
        TupleOptionalOptional<OptionalI32List, OptionalI32List>,
    >
where
    Ptr<TupleI32SetAssociativeContainerOfImpl>: Get<
            AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>,
            N,
            AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>,
            AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>,
        >,
    Ptr<TupleOptionalOptional<OptionalI32List, OptionalI32List>>:
        Get<OptionalI32List, N, OptionalI32List, OptionalI32List>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) -> bool {
        AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImplI32Set,
            TupleOptionalOptional<OptionalI32List, OptionalI32List>,
        >::call_4::<list<i32, allocator<i32>>, N, SetI32AllocatorI32, OptionalMoveBaseI32List, OptionalI32List>(
            self, i
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplConstructorOfClosure, TupleElementOfImplCorpusTypeOptionalTuple> as Call<0, (), ()>: call(&self, i: integral_constant<usize>) -> bool = Self::call_4::<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>, 0, ValType, OptionalMoveBaseElementOfImplCorpusTypeVariantVariant, optional_2<bool>>);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplStringStringBasicString, TupleOptional<OptionalStringBasicString>> as Call_2: call(&self, i: integral_constant<usize>) -> bool = Self::call::<string, ArbitraryImpl<i8>, ContainerDictionary<string>, optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>>);

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy> Call_2
    for AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImpl1<
            T,
            N,
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            TupleList<list<W, allocator<W>>>,
        >,
        TupleOptional<
            optional<
                list<W, allocator<W>>,
                __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
            >,
        >,
    >
where
    StatusOr<list<W, allocator<W>>>: rt::Destroy,
    InitTraversalContext<SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>>: rt::Destroy,
    SequenceContainerOfImplBase<vector<U, allocator<U>>, V, list<W, allocator<W>>>:
        InitWithTraversalCtxU8<list<W, allocator<W>>, vector<U, allocator<U>>, V, bool, optional_2<bool>, ()>,
    __list_imp<W, allocator<W>>: DeleteNode<W, ()>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) -> bool {
        AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImpl1<
                T,
                N,
                SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
                TupleList<list<W, allocator<W>>>,
            >,
            TupleOptional<
                optional<
                    list<W, allocator<W>>,
                    __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
                >,
            >,
        >::call::<vector<U, allocator<U>>, V, bool, optional_2<bool>>(self, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplFn, TupleOptional<OptionalCopyableAnyTuple>> as Call_2: call(&self, i: integral_constant<usize>) -> bool = Self::call_fn);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplModuleGraphSpec, TupleOptional<OptionalU8TupleList>> as Call_2: call(&self, i: integral_constant<usize>) -> bool = Self::call_module_graph_spec);

pub trait BindAggregate<T>: Sized {
    unsafe fn bind_aggregate(value: Self, p2: integral_constant<i32>) -> T;
}

#[cfg(feature = "unittests")]
pub type AggregateOfImplMutateClosureModule =
    AggregateOfImplMutateClosure<AggregateOfImplModule, tuple_1<Ptr<list<CopyableAny, allocator<CopyableAny>>>>>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplMutateClosureSimd128Domain = AggregateOfImplMutateClosure<
    AggregateOfImplSimd128DomainSimd128Domain,
    tuple_4<Ptr<CopyableAny>, Ptr<CopyableAny>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplMutateClosureThenSettleKind =
    AggregateOfImplMutateClosure<AggregateOfImplU8ArbitraryImpl, tuple<Ptr<usize>, Ptr<usize>, Ptr<u8>>>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplMutateClosureSimd128 = AggregateOfImplMutateClosure<
    AggregateOfImplSimd128DomainSimd128,
    tuple<Ptr<CopyableAny>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplMutateClosureRecursionGroup = AggregateOfImplMutateClosure<
    AggregateOfImplRecursionGroup,
    tuple_1<Ptr<list<VariantVariant, allocator<VariantVariant>>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplMutateClosureConstructorOfClosure = AggregateOfImplMutateClosure<
    AggregateOfImplConstructorOfClosure,
    tuple_2<Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>, Ptr<bool>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplMutateClosureStringU16 =
    AggregateOfImplMutateClosure<AggregateOfImplU16, tuple<Ptr<ASTNode>, Ptr<CopyableAny>, Ptr<CopyableAny>>>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplMutateClosureU8 =
    AggregateOfImplMutateClosure<AggregateOfImplOpKind, tuple_4<Ptr<usize>, Ptr<usize>, Ptr<usize>, Ptr<u8>>>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplMutateClosureFuzzBinopOp = AggregateOfImplMutateClosure<
    AggregateOfImplSimd128DomainFuzzBinopOp,
    tuple_4<Ptr<usize>, Ptr<usize>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplMutateClosureWasmOpcode =
    AggregateOfImplMutateClosure<AggregateOfImplFloat32, tuple<Ptr<usize>, Ptr<CopyableAny>, Ptr<CopyableAny>>>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplMutateClosureI32 =
    AggregateOfImplMutateClosure<AggregateOfImplI32ArbitraryImpl, tuple_4<Ptr<i32>, Ptr<i32>, Ptr<i32>, Ptr<i32>>>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplMutateClosureFieldType = AggregateOfImplMutateClosure<
    AggregateOfImplFieldType,
    tuple_1<
        Ptr<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplMutateClosureStringU8 =
    AggregateOfImplMutateClosure<AggregateOfImplU8Domain, tuple<Ptr<ASTNode>, Ptr<CopyableAny>, Ptr<CopyableAny>>>;

#[cfg(feature = "unittests")]
pub trait MutateI8<T>: Sized {
    unsafe fn mutate(&self, val: Ptr<T>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool);
}

#[cfg(feature = "unittests")]
pub trait Mutate<T, U, V, W, const N: bool, const M: usize>: Sized {
    unsafe fn mutate(&self, val: Ptr<T>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool);
}

#[cfg(feature = "unittests")]
pub trait MutateMut: Sized {
    unsafe fn mutate(&self, val: Ptr<CopyableAny>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool);
}

#[cfg(feature = "unittests")]
pub trait MutateElementOfImplCorpusType: Sized {
    unsafe fn mutate(
        &self,
        val: Ptr<ElementOfImplCorpusType>,
        prng: BitGenRef,
        p3: Ptr<MutationMetadata>,
        only_shrink: bool,
    );
}

#[cfg(feature = "unittests")]
pub trait MutateI8_2<T>: Sized {
    unsafe fn mutate(&self, val: Ptr<T>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool);
}

pub trait GetTuple_2<T, const IP: usize>: Sized {
    unsafe fn get(__t: Self) -> Ptr<T>;
}

pub trait GetTuple<T, const IP: usize, _Tp0, _Tp1>: Sized {
    unsafe fn get(__t: Self) -> Ptr<T>;
}

pub trait GetElementOfImplCorpusType_2<T, const IP: usize>: Sized {
    unsafe fn get(__t: Self) -> Ptr<T>;
}

pub trait GetElementOfImplCorpusType<T, const IP: usize>: Sized {
    unsafe fn get(__t: Self) -> Ptr<T>;
}

pub trait GetU8Tuple<T, const IP: usize>: Sized {
    unsafe fn get(__t: Self) -> Ptr<T>;
}

#[cfg(feature = "unittests")]
impl<T: Copy, Inner2: Copy, Inner3: Copy, U: Copy, V: Copy> Call_22
    for AggregateOfImplMutateClosure<
        AggregateOfImpl4<
            T,
            { RequireCustomCorpusType::No as i32 },
            ArbitraryImpl<i32>,
            ArbitraryImpl<i32>,
            Inner2,
            Inner3,
        >,
        tuple_4<Ptr<i32>, Ptr<i32>, Ptr<U>, Ptr<V>>,
    >
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        AggregateOfImplMutateClosure::<
            AggregateOfImpl4<
                T,
                { RequireCustomCorpusType::No as i32 },
                ArbitraryImpl<i32>,
                ArbitraryImpl<i32>,
                Inner2,
                Inner3,
            >,
            tuple_4<Ptr<i32>, Ptr<i32>, Ptr<U>, Ptr<V>>,
        >::call_usize(self, i)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> Call_27<N, (), (), false, 0> for AggregateOfImplMutateClosureSimd128
where
    Ptr<TupleSimd128DomainDomain>: GetI8<Domain<Simd128>, N, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>,
    Ptr<tuple<Ptr<CopyableAny>, Ptr<CopyableAny>, Ptr<CopyableAny>>>: GetTuple_2<CopyableAny, N>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) { AggregateOfImplMutateClosureSimd128::call::<N>(self, i) }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplMutateClosureSimd128Domain as Call_22: call(&self, i: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplMutateClosure<AggregateOfImplStringValue, tuple_2<Ptr<string>, Ptr<CopyableAny>>> as Call_23<0>: call(&self, i: integral_constant<usize>) = Self::call::<0, SequenceContainerOfImplI8ArbitraryImpl, string, ArbitraryImpl<i8>, ContainerDictionary<string>, optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>, false>);

#[cfg(feature = "unittests")]
impl<const N: usize> Call_23<N> for AggregateOfImplMutateClosure<AggregateOfImplI32Set, TupleI32List>
where
    Ptr<TupleI32SetAssociativeContainerOfImpl>: Get<
            AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>,
            N,
            AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>,
            AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>,
        >,
    Ptr<TupleI32List>:
        GetTuple<list<i32, allocator<i32>>, N, Ptr<list<i32, allocator<i32>>>, Ptr<list<i32, allocator<i32>>>>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        AggregateOfImplMutateClosure::<AggregateOfImplI32Set, TupleI32List>::call::<
            N,
            AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>,
            SetI32AllocatorI32,
            InRangeImpl<i32>,
            bool,
            optional_2<bool>,
            { ContainerOfImplBaseI32Allocator::CONTAINER_HAS_MEMORY_DICT },
        >(self, i)
    }
}

#[cfg(feature = "unittests")]
impl<
    T: Copy,
    const N: i32,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
    const M: usize,
> Call_23<M>
    for AggregateOfImplMutateClosure<
        AggregateOfImpl<T, N, SequenceContainerOfImpl<U, V, W, X, Y>, Z, T2, T2_2>,
        tuple_2<Ptr<W>, Ptr<T2_3>>,
    >
where
    Ptr<T2_2>: Get<SequenceContainerOfImpl<U, V, W, X, Y>, M, SequenceContainerOfImpl<U, V, W, X, Y>, Z>,
    ContainerOfImplBase<SequenceContainerOfImpl<U, V, W, X, Y>, U, V, W, X, Y>: Mutate<W, (), (), (), false, 0>,
    Ptr<tuple_2<Ptr<W>, Ptr<T2_3>>>: GetTuple<W, M, Ptr<W>, Ptr<T2_3>>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        AggregateOfImplMutateClosure::<
            AggregateOfImpl<T, N, SequenceContainerOfImpl<U, V, W, X, Y>, Z, T2, T2_2>,
            tuple_2<Ptr<W>, Ptr<T2_3>>,
        >::call::<M, SequenceContainerOfImpl<U, V, W, X, Y>, U, V, X, Y, false>(self, i)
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
    T2: Copy,
    const N: usize,
    T2_2: Copy,
    T2_3: Copy,
    const M: bool,
    const K: usize,
> Call_27<N, T2_2, T2_3, M, K>
    for AggregateOfImplMutateClosure<
        AggregateOfImpl3<
            T,
            REQUIRE_CUSTOM,
            Inner0,
            Inner1,
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, W, X, Y>,
            Z,
            T2,
            W,
        >,
        tuple<Ptr<Z>, Ptr<T2>, Ptr<W>>,
    >
where
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, W, X, Y>,
        vector<U, allocator<U>>,
        V,
        W,
        X,
        Y,
    >: Mutate<W, (), T2_2, T2_3, M, K>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        AggregateOfImplMutateClosure::<
            AggregateOfImpl3<
                T,
                REQUIRE_CUSTOM,
                Inner0,
                Inner1,
                SequenceContainerOfImpl<vector<U, allocator<U>>, V, W, X, Y>,
                Z,
                T2,
                W,
            >,
            tuple<Ptr<Z>, Ptr<T2>, Ptr<W>>,
        >::call::<N, T2_2, T2_3, M, K>(self, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplMutateClosure<AggregateOfImplI32, tuple_1<Ptr<i32>>> as Call_12<(), ()>: call(&self, i: integral_constant<usize>) = Self::call_usize);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplMutateClosure<AggregateOfImplI32InRangeImplSimd128, TupleCopyableAnyTuple> as Call_22: call(&self, i: integral_constant<usize>) = Self::call_bool_simd128_2);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, Inner0: Copy, W: Copy> Call_27<0, (), (), false, 0>
    for AggregateOfImplMutateClosure<
        AggregateOfImpl3<tuple<T, U, V>, { RequireCustomCorpusType::No as i32 }, Inner0, Domain<U>, Domain<V>, W>,
        tuple<Ptr<W>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
    >
where
    Domain<U>: MutateMut,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        AggregateOfImplMutateClosure::<
            AggregateOfImpl3<tuple<T, U, V>, { RequireCustomCorpusType::No as i32 }, Inner0, Domain<U>, Domain<V>, W>,
            tuple<Ptr<W>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
        >::call(self, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplMutateClosure<AggregateOfImplStringStringBasicString, tuple_1<Ptr<string>>> as Call_12<(), ()>: call(&self, i: integral_constant<usize>) = Self::call::<string, ArbitraryImpl<i8>, ContainerDictionary<string>, optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>, (), ()>);

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> Call_12<X, Y>
    for AggregateOfImplMutateClosure<
        AggregateOfImpl1<
            T,
            N,
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            TupleList<list<W, allocator<W>>>,
        >,
        tuple_1<Ptr<list<W, allocator<W>>>>,
    >
where
    __list_imp<W, allocator<W>>: DeleteNode<W, ()>,
    SequenceContainerOfImplBase<vector<U, allocator<U>>, V, list<W, allocator<W>>>: GrowOne<W> + MutateElement<W, X, Y>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        AggregateOfImplMutateClosure::<
            AggregateOfImpl1<
                T,
                N,
                SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
                TupleList<list<W, allocator<W>>>,
            >,
            tuple_1<Ptr<list<W, allocator<W>>>>,
        >::call::<vector<U, allocator<U>>, V, bool, optional_2<bool>, X, Y>(self, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplMutateClosure<AggregateOfImplFn, tuple_1<Ptr<TupleCopyableAny>>> as Call_12<(), ()>: call(&self, i: integral_constant<usize>) = Self::call_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplMutateClosure<AggregateOfImplModuleGraphSpec, tuple_1<Ptr<TupleU8ListTupleU8>>> as Call_12<(), ()>: call(&self, i: integral_constant<usize>) = Self::call_yes);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplMutateClosureFuzzBinopOp as Call_22: call(&self, i: integral_constant<usize>) = Self::call_fuzz_binop_op);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplMutateClosure<AggregateOfImplYes, tuple_1<Ptr<TupleElementOfImplCorpusTypeVariantVariant>>> as Call_12<(), ()>: call(&self, i: integral_constant<usize>) = Self::call_constructor_of_closure_one_of_impl);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplMutateClosureConstructorOfClosure as Call_23<0>: call(&self, i: integral_constant<usize>) = Self::call_constructor_of_closure);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplMutateClosure<AggregateOfImpl_2, tuple_1<Ptr<usize>>> as Call_12<(), ()>: call(&self, i: integral_constant<usize>) = Self::call_num_type);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSimd128 as UpdateMemoryDictionary<TupleCopyableAnyCopyableAny>: update_memory_dictionary(&self, val: Ptr<TupleCopyableAnyCopyableAny>, cmp_tables: Ptr<TablesOfRecentCompares>) = Self::update_memory_dictionary_simd128);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplStringValue as UpdateMemoryDictionary<TupleStringBasicStringCopyableAny>: update_memory_dictionary(&self, val: Ptr<TupleStringBasicStringCopyableAny>, cmp_tables: Ptr<TablesOfRecentCompares>) = Self::update_memory_dictionary_string_pair);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplStringStringSequenceContainerOfImpl as UpdateMemoryDictionary<TupleStringBasicStringString>: update_memory_dictionary(&self, val: Ptr<TupleStringBasicStringString>, cmp_tables: Ptr<TablesOfRecentCompares>) = Self::update_memory_dictionary_string_tuple);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32Vector as UpdateMemoryDictionary<TupleI32VectorI32>: update_memory_dictionary(&self, val: Ptr<TupleI32VectorI32>, cmp_tables: Ptr<TablesOfRecentCompares>) = Self::update_memory_dictionary_i32);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplWasmOpcode as UpdateMemoryDictionary<TupleElementOfImplCorpusTypeCopyableAny>: update_memory_dictionary(&self, val: Ptr<TupleElementOfImplCorpusTypeCopyableAny>, cmp_tables: Ptr<TablesOfRecentCompares>) = Self::update_memory_dictionary_wasm_opcode);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplDriverActionKind as UpdateMemoryDictionary<TupleElementOfImplCorpusTypeU8>: update_memory_dictionary(&self, val: Ptr<TupleElementOfImplCorpusTypeU8>, cmp_tables: Ptr<TablesOfRecentCompares>) = Self::update_memory_dictionary_driver_action_spec);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8 as UpdateMemoryDictionary<TupleU8ElementOfImplCorpusType>: update_memory_dictionary(&self, val: Ptr<TupleU8ElementOfImplCorpusType>, cmp_tables: Ptr<TablesOfRecentCompares>) = Self::update_memory_dictionary_edge_spec);

#[cfg(feature = "unittests")]
pub type UpdateMemoryDictionaryClosureModule =
    UpdateMemoryDictionaryClosure<AggregateOfImplModule, tuple_1<Ptr<list<CopyableAny, allocator<CopyableAny>>>>>;

#[cfg(feature = "unittests")]
pub type UpdateMemoryDictionaryClosureSimd128Domain = UpdateMemoryDictionaryClosure<
    AggregateOfImplSimd128DomainSimd128Domain,
    tuple_4<Ptr<CopyableAny>, Ptr<CopyableAny>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type UpdateMemoryDictionaryClosureThenSettleKind =
    UpdateMemoryDictionaryClosure<AggregateOfImplU8ArbitraryImpl, tuple<Ptr<usize>, Ptr<usize>, Ptr<u8>>>;

#[cfg(feature = "unittests")]
pub type UpdateMemoryDictionaryClosureSimd128 = UpdateMemoryDictionaryClosure<
    AggregateOfImplSimd128DomainSimd128,
    tuple<Ptr<CopyableAny>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type UpdateMemoryDictionaryClosureRecursionGroup = UpdateMemoryDictionaryClosure<
    AggregateOfImplRecursionGroup,
    tuple_1<Ptr<list<VariantVariant, allocator<VariantVariant>>>>,
>;

#[cfg(feature = "unittests")]
pub type UpdateMemoryDictionaryClosureConstructorOfClosure = UpdateMemoryDictionaryClosure<
    AggregateOfImplConstructorOfClosure,
    tuple_2<Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>, Ptr<bool>>,
>;

#[cfg(feature = "unittests")]
pub type UpdateMemoryDictionaryClosureStringU16 =
    UpdateMemoryDictionaryClosure<AggregateOfImplU16, tuple<Ptr<ASTNode>, Ptr<CopyableAny>, Ptr<CopyableAny>>>;

#[cfg(feature = "unittests")]
pub type UpdateMemoryDictionaryClosureU8 =
    UpdateMemoryDictionaryClosure<AggregateOfImplOpKind, tuple_4<Ptr<usize>, Ptr<usize>, Ptr<usize>, Ptr<u8>>>;

#[cfg(feature = "unittests")]
pub type UpdateMemoryDictionaryClosureFuzzBinopOp = UpdateMemoryDictionaryClosure<
    AggregateOfImplSimd128DomainFuzzBinopOp,
    tuple_4<Ptr<usize>, Ptr<usize>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type UpdateMemoryDictionaryClosureWasmOpcode =
    UpdateMemoryDictionaryClosure<AggregateOfImplFloat32, tuple<Ptr<usize>, Ptr<CopyableAny>, Ptr<CopyableAny>>>;

#[cfg(feature = "unittests")]
pub type UpdateMemoryDictionaryClosureI32 =
    UpdateMemoryDictionaryClosure<AggregateOfImplI32ArbitraryImpl, tuple_4<Ptr<i32>, Ptr<i32>, Ptr<i32>, Ptr<i32>>>;

#[cfg(feature = "unittests")]
pub type UpdateMemoryDictionaryClosureFieldType = UpdateMemoryDictionaryClosure<
    AggregateOfImplFieldType,
    tuple_1<
        Ptr<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type UpdateMemoryDictionaryClosureStringU8 =
    UpdateMemoryDictionaryClosure<AggregateOfImplU8Domain, tuple<Ptr<ASTNode>, Ptr<CopyableAny>, Ptr<CopyableAny>>>;

#[cfg(feature = "unittests")]
rt::forward!(UpdateMemoryDictionaryClosureI32 as CallWith3Values_4: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call_with_4_args);
#[cfg(feature = "unittests")]
rt::forward!(UpdateMemoryDictionaryClosure<AggregateOfImplSimd128, tuple_2<Ptr<CopyableAny>, Ptr<CopyableAny>>> as CallWithUsize_10<0>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call_with_2_args_simd128);
#[cfg(feature = "unittests")]
rt::forward!(UpdateMemoryDictionaryClosureSimd128 as CallWith2Values_7: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call_with_3_args);
#[cfg(feature = "unittests")]
rt::forward!(UpdateMemoryDictionaryClosureSimd128Domain as CallWith3Values_4: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call_with_4_args);
#[cfg(feature = "unittests")]
rt::forward!(UpdateMemoryDictionaryClosure<AggregateOfImplStringValue, tuple_2<Ptr<string>, Ptr<CopyableAny>>> as CallWithUsize_10<0>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call_with_2_args_string_pair);
#[cfg(feature = "unittests")]
rt::forward!(UpdateMemoryDictionaryClosure<AggregateOfImplU8SequenceContainerOfImplBool, TupleI32I32> as CallWith3Values_4: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call_with_4_args);
#[cfg(feature = "unittests")]
rt::forward!(UpdateMemoryDictionaryClosure<AggregateOfImplU8SequenceContainerOfImplI32, TupleI32I32_2> as CallWith2Values_7: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call_with_3_args);
#[cfg(feature = "unittests")]
rt::forward!(UpdateMemoryDictionaryClosure<AggregateOfImplI32, tuple_1<Ptr<i32>>> as Call_25: call(&self, i: integral_constant<usize>) = Self::call_with_arg);
#[cfg(feature = "unittests")]
rt::forward!(UpdateMemoryDictionaryClosure<AggregateOfImplI32InRangeImplSimd128, TupleCopyableAnyTuple> as CallWith3Values_4: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call_with_4_args);
#[cfg(feature = "unittests")]
rt::forward!(UpdateMemoryDictionaryClosure<AggregateOfImplStringStringSequenceContainerOfImpl, tuple_2<Ptr<string>, Ptr<string>>> as CallWithUsize_10<0>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call_with_2_args_string_tuple);

#[cfg(feature = "unittests")]
impl<T: Copy> CallWith2Values_7
    for UpdateMemoryDictionaryClosure<
        AggregateOfImpl3<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >,
        tuple<Ptr<ASTNode>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
    >
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) {
        UpdateMemoryDictionaryClosure::<
            AggregateOfImpl3<
                tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                { RequireCustomCorpusType::No as i32 },
                InGrammarImpl,
                Domain<Flags<i32, i32, i32>>,
                Domain<vector<T, allocator<T>>>,
                ASTNode,
            >,
            tuple<Ptr<ASTNode>, Ptr<CopyableAny>, Ptr<CopyableAny>>,
        >::call_with_3_args(self, i, i_2, i_3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UpdateMemoryDictionaryClosure<AggregateOfImplStringStringBasicString, tuple_1<Ptr<string>>> as Call_25: call(&self, i: integral_constant<usize>) = Self::call_with_arg);
#[cfg(feature = "unittests")]
rt::forward!(UpdateMemoryDictionaryClosure<AggregateOfImplI32Vector, TupleI32Vector> as CallWithUsize_10<0>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call_with_2_args_i32);
#[cfg(feature = "unittests")]
rt::forward!(UpdateMemoryDictionaryClosure<AggregateOfImplModuleGraphSpec, tuple_1<Ptr<TupleU8ListTupleU8>>> as Call_25: call(&self, i: integral_constant<usize>) = Self::call_with_arg);
#[cfg(feature = "unittests")]
rt::forward!(UpdateMemoryDictionaryClosure<AggregateOfImplI32InRangeImplWasmOpcode, TupleElementOfImplCorpusTypeCopyableAnyTuple> as CallWith3Values_4: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call_with_4_args);
#[cfg(feature = "unittests")]
rt::forward!(UpdateMemoryDictionaryClosureWasmOpcode as CallWith2Values_7: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call_with_3_args);
#[cfg(feature = "unittests")]
rt::forward!(UpdateMemoryDictionaryClosure<AggregateOfImplWasmOpcode, tuple_2<Ptr<usize>, Ptr<CopyableAny>>> as CallWithUsize_10<0>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call_with_2_args_wasm_opcode);
#[cfg(feature = "unittests")]
rt::forward!(UpdateMemoryDictionaryClosureFuzzBinopOp as CallWith3Values_4: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call_with_4_args);

#[cfg(feature = "unittests")]
impl<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const N: usize> CallWithUsize_10<N>
    for UpdateMemoryDictionaryClosure<
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
        tuple_2<Ptr<W>, Ptr<X>>,
    >
where
    Ptr<V>: Get<ArbitraryImpl<u8>, N, Inner0, Inner1>,
    Ptr<tuple_2<Ptr<W>, Ptr<X>>>: GetTuple<u8, N, Ptr<W>, Ptr<X>>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        UpdateMemoryDictionaryClosure::<
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
            tuple_2<Ptr<W>, Ptr<X>>,
        >::call_with_2_args::<N>(self, i, i_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UpdateMemoryDictionaryClosureU8 as CallWith3Values_4: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call_with_4_args);
#[cfg(feature = "unittests")]
rt::forward!(UpdateMemoryDictionaryClosureThenSettleKind as CallWith2Values_7: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call_with_3_args);
#[cfg(feature = "unittests")]
rt::forward!(UpdateMemoryDictionaryClosure<AggregateOfImplYes, tuple_1<Ptr<TupleElementOfImplCorpusTypeVariantVariant>>> as Call_25: call(&self, i: integral_constant<usize>) = Self::call_with_arg);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32ArbitraryImpl as GetPrinter_3<ArbitraryImpl<i32>, ArbitraryImpl<i32>, ArbitraryImpl<i32>, ArbitraryImpl<i32>>: get_printer(&self) -> AggregatePrinter<AggregateOfImplI32ArbitraryImpl, TupleI32ArbitraryImplI32ArbitraryImpl> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSimd128 as GetPrinter<TupleSimd128Domain>: get_printer(&self) -> AggregatePrinter<AggregateOfImplSimd128, TupleSimd128Domain> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSimd128DomainSimd128 as GetPrinter_4<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>: get_printer(&self) -> AggregatePrinter<AggregateOfImplSimd128DomainSimd128, TupleSimd128DomainDomain> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSimd128DomainSimd128Domain as GetPrinter_3<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>: get_printer(&self) -> AggregatePrinter<AggregateOfImplSimd128DomainSimd128Domain, TupleSimd128DomainDomainDomain> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplStringValue as GetPrinter<TupleStringArbitraryImplValue>: get_printer(&self) -> AggregatePrinter<AggregateOfImplStringValue, TupleStringArbitraryImplValue> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8SequenceContainerOfImplBool as GetPrinter_3<ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8, ArbitraryImplBool>: get_printer(&self) -> AggregatePrinter<AggregateOfImplU8SequenceContainerOfImplBool, TupleI32ArbitraryImplBool> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8SequenceContainerOfImplI32 as GetPrinter_4<ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8>: get_printer(&self) -> AggregatePrinter<AggregateOfImplU8SequenceContainerOfImplI32, TupleI32ArbitraryImplI32> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32 as GetPrinter_2<TupleInRangeImpl<InRangeImpl<i32>>>: get_printer(&self) -> AggregatePrinter<AggregateOfImplI32, TupleInRangeImpl<InRangeImpl<i32>>> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32InRangeImplSimd128 as GetPrinter_3<AggregateOfImplSimd128DomainSimd128Domain, Domain<FuzzExtMulPairwiseTree>, InRangeImpl<i32>, ArbitraryImplBool>: get_printer(&self) -> AggregatePrinter<AggregateOfImplI32InRangeImplSimd128, TupleSimd128AggregateOfImpl> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32Set as GetPrinter<TupleI32SetAssociativeContainerOfImpl>: get_printer(&self) -> AggregatePrinter<AggregateOfImplI32Set, TupleI32SetAssociativeContainerOfImpl> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplStringStringSequenceContainerOfImpl as GetPrinter<TupleSequenceContainerOfImpl<SequenceContainerOfImplI8InRangeImpl>>: get_printer(&self) -> AggregatePrinter<AggregateOfImplStringStringSequenceContainerOfImpl, TupleSequenceContainerOfImpl<SequenceContainerOfImplI8InRangeImpl>> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8Domain as GetPrinter_4<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<u8, allocator<u8>>>>: get_printer(&self) -> AggregatePrinter<AggregateOfImplU8Domain, TuplePatternNodeU8> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU16 as GetPrinter_4<InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<u16, allocator<u16>>>>: get_printer(&self) -> AggregatePrinter<AggregateOfImplU16, TuplePatternNodeU16> = Self::get_printer);

#[cfg(feature = "unittests")]
impl<U: Copy, Inner0: Copy, T: Copy> GetPrinter_2<U>
    for AggregateOfImpl1<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, Inner0, T, U>
{
    #[inline(always)]
    unsafe fn get_printer(
        &self,
    ) -> AggregatePrinter<
        AggregateOfImpl1<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, Inner0, T, U>,
        U,
    > {
        AggregateOfImpl1::<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, Inner0, T, U>::get_printer(
            self,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32Vector as GetPrinter<TupleI32VectorSequenceContainerOfImpl>: get_printer(&self) -> AggregatePrinter<AggregateOfImplI32Vector, TupleI32VectorSequenceContainerOfImpl> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplModule as GetPrinter_2<TupleVector<SequenceContainerOfImplModule>>: get_printer(&self) -> AggregatePrinter<AggregateOfImplModule, TupleVector<SequenceContainerOfImplModule>> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplModuleGraphSpec as GetPrinter_2<TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>>: get_printer(&self) -> AggregatePrinter<AggregateOfImplModuleGraphSpec, TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32InRangeImplWasmOpcode as GetPrinter_3<ElementOfImplWasmOpcode, AggregateOfImplSimd128DomainSimd128, InRangeImpl<i32>, ArbitraryImplBool>: get_printer(&self) -> AggregatePrinter<AggregateOfImplI32InRangeImplWasmOpcode, TupleWasmOpcodeElementOfImplBool> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFloat32 as GetPrinter_4<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>>: get_printer(&self) -> AggregatePrinter<AggregateOfImplFloat32, TupleWasmOpcodeElementOfImplWasmOpcode> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplWasmOpcode as GetPrinter<TupleWasmOpcodeElementOfImplFloat32>: get_printer(&self) -> AggregatePrinter<AggregateOfImplWasmOpcode, TupleWasmOpcodeElementOfImplFloat32> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSimd128DomainFuzzBinopOp as GetPrinter_3<ElementOfImplWasmOpcode, ElementOfImplWasmOpcode, Domain<Simd128>, FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>>: get_printer(&self) -> AggregatePrinter<AggregateOfImplSimd128DomainFuzzBinopOp, TupleWasmOpcodeElementOfImplFuzzBinopOp> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplDriverActionKind as GetPrinter<TupleElementOfImplArbitraryImpl<ElementOfImpl<DriverActionKind>, ArbitraryImpl<u8>>>: get_printer(&self) -> AggregatePrinterDriverActionSpec = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8 as GetPrinter<TupleU8ArbitraryImpl>: get_printer(&self) -> AggregatePrinter<AggregateOfImplU8, TupleU8ArbitraryImpl> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplDriverActionSpec as GetPrinter_4<SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplDriverActionSpec>: get_printer(&self) -> AggregatePrinterModuleGraphSpec = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplOpKind as GetPrinter_3<ElementOfImpl<WrapperKind>, ElementOfImpl<OpKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>>: get_printer(&self) -> AggregatePrinter<AggregateOfImplOpKind, TupleWrapperKind> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8ArbitraryImpl as GetPrinter_4<ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>>: get_printer(&self) -> AggregatePrinter<AggregateOfImplU8ArbitraryImpl, TupleThenSettleKind> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplYes as GetPrinter_2<TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>>: get_printer(&self) -> AggregatePrinter<AggregateOfImplYes, TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplConstructorOfClosure as GetPrinter<TupleConstructorOfClosureOneOfImpl>: get_printer(&self) -> AggregatePrinter<AggregateOfImplConstructorOfClosure, TupleConstructorOfClosureOneOfImpl> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValType as GetPrinter<TupleSequenceContainerOfImpl<SequenceContainerOfImplConstructorOfClosureValType>>: get_printer(&self) -> AggregatePrinter<AggregateOfImplValType, TupleSequenceContainerOfImpl<SequenceContainerOfImplConstructorOfClosureValType>> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplRecursionGroup as GetPrinter_2<TupleVector<SequenceContainerOfImplRecursionGroup>>: get_printer(&self) -> AggregatePrinter<AggregateOfImplRecursionGroup, TupleVector<SequenceContainerOfImplRecursionGroup>> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImpl_2 as GetPrinter_2<TupleValueTypeElementOfImpl>: get_printer(&self) -> AggregatePrinter<AggregateOfImpl_2, TupleValueTypeElementOfImpl> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSubType as GetPrinter<TupleSubTypeSequenceContainerOfImpl>: get_printer(&self) -> AggregatePrinter<AggregateOfImplSubType, TupleSubTypeSequenceContainerOfImpl> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFieldType as GetPrinter_2<TupleVector<SequenceContainerOfImplFieldType>>: get_printer(&self) -> AggregatePrinter<AggregateOfImplFieldType, TupleVector<SequenceContainerOfImplFieldType>> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplStringValue as GetValueString<pair<string, Value>, TupleStringBasicStringCopyableAny>: get_value(&self, ret: Ptr<pair<string, Value>>, value: Ptr<TupleStringBasicStringCopyableAny>) = Self::get_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32Set as GetValueString<TupleI32Set, TupleListList<list<i32, allocator<i32>>>>: get_value(&self, ret: Ptr<TupleI32Set>, value: Ptr<TupleListList<list<i32, allocator<i32>>>>) = Self::get_value);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy> GetValueString<T, U>
    for AggregateOfImpl<
        T,
        { RequireCustomCorpusType::Yes as i32 },
        SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<X, allocator<X>>>,
        Y,
        U,
        Z,
    >
where
    AggregateOfImplGetValueClosure<Self, U>: CallWithUsize_7<T>,
{
    #[inline(always)]
    unsafe fn get_value(&self, ret: Ptr<T>, value: Ptr<U>) {
        AggregateOfImpl::<
            T,
            { RequireCustomCorpusType::Yes as i32 },
            SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<X, allocator<X>>>,
            Y,
            U,
            Z,
        >::get_value(self, ret, value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8SequenceContainerOfImplBool as GetValueI32<i32, vector<u8, allocator<u8>>, bool, i32, vector<u8, allocator<u8>>, bool>: get_value(&self, ret: Ptr<TupleI32I32U8Allocator>, value: Ptr<TupleI32I32U8Allocator>) = Self::get_value_i32_tuple);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8SequenceContainerOfImplI32 as GetValueAstNode<TupleI32I32U8, i32, i32, vector<u8, allocator<u8>>>: get_value(&self, ret: Ptr<TupleI32I32U8>, value: Ptr<TupleI32I32U8>) = Self::get_value_i32);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, Inner1: Copy, W: Copy> GetValueString<T, T>
    for AggregateOfImpl<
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
        Inner1,
        T,
        W,
    >
where
    T: NewWithZone<Ptr<T>, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn get_value(&self, ret: Ptr<T>, value: Ptr<T>) {
        AggregateOfImpl::<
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
            Inner1,
            T,
            W,
        >::get_value_3(self, ret, value)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    GetValueAstNode<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>, ASTNode, CopyableAny, CopyableAny>
    for AggregateOfImpl3<
        tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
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
        &self,
        ret: Ptr<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
        value: Ptr<tuple<ASTNode, CopyableAny, CopyableAny>>,
    ) {
        <AggregateOfImpl3<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >>::get_value_tuple(self, ret, value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplDriverActionSpec as GetValueAstNode<ModuleGraphSpec, list<TupleU8ListU8, allocator<TupleU8ListU8>>, list<ElementOfImplCorpusType, allocator<usize>>, list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>: get_value(&self, ret: Ptr<ModuleGraphSpec>, value: Ptr<TupleU8ListTupleU8>) = Self::get_value_tuple);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplStringStringBasicString as GetValueCopyableAny<TupleStringBasicStringI8, TupleStringBasicStringI8>: get_value(&self, ret: Ptr<TupleStringBasicStringI8>, value: Ptr<TupleStringBasicStringI8>) = Self::get_value_string);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFn as GetValueCopyableAny<TupleStringBasicStringI8, TupleTuple<TupleCopyableAny>>: get_value(&self, ret: Ptr<TupleStringBasicStringI8>, value: Ptr<TupleTuple<TupleCopyableAny>>) = Self::get_value_tuple);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, const N: i32, V: Copy, W: Copy> GetValueCopyableAny<T, TupleList<list<U, allocator<U>>>>
    for AggregateOfImpl1<
        T,
        N,
        SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<U, allocator<U>>>,
        TupleList<list<U, allocator<U>>>,
    >
where
    AggregateOfImplGetValueClosure<Self, TupleList<list<U, allocator<U>>>>: Call_9<T>,
{
    #[inline(always)]
    unsafe fn get_value(&self, ret: Ptr<T>, value: Ptr<TupleList<list<U, allocator<U>>>>) {
        <AggregateOfImpl1<
            T,
            N,
            SequenceContainerOfImpl<vector<V, allocator<V>>, W, list<U, allocator<U>>>,
            TupleList<list<U, allocator<U>>>,
        >>::get_value_tuple(self, ret, value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplModuleGraphSpec as GetValueCopyableAny<TupleModuleGraphSpec, TupleU8Tuple>: get_value(&self, ret: Ptr<TupleModuleGraphSpec>, value: Ptr<TupleU8Tuple>) = Self::get_value_tuple);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSimd128DomainFuzzBinopOp as GetValueI32<WasmOpcode, Simd128, vector<FuzzBinopOp, allocator<FuzzBinopOp>>, ElementOfImplCorpusType, CopyableAny, CopyableAny>: get_value(&self, ret: Ptr<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>, value: Ptr<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>>) = Self::get_value_wasm_opcode);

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
    tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplGetValueClosureSimd128 =
    AggregateOfImplGetValueClosure<AggregateOfImplSimd128DomainSimd128, tuple<CopyableAny, CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplGetValueClosureRecursionGroup = AggregateOfImplGetValueClosure<
    AggregateOfImplRecursionGroup,
    TupleList<list<VariantVariant, allocator<VariantVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplGetValueClosureU16 =
    AggregateOfImplGetValueClosure<AggregateOfImplU16, tuple<ASTNode, CopyableAny, CopyableAny>>;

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
pub type AggregateOfImplGetValueClosureFloat32 =
    AggregateOfImplGetValueClosure<AggregateOfImplFloat32, tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplGetValueClosureFieldType = AggregateOfImplGetValueClosure<
    AggregateOfImplFieldType,
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplGetValueClosureU8Vector =
    AggregateOfImplGetValueClosure<AggregateOfImplU8Domain, tuple<ASTNode, CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplGetValueClosureI32 =
    AggregateOfImplGetValueClosure<AggregateOfImplI32Set, TupleListList<list<i32, allocator<i32>>>>;

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure<AggregateOfImplSimd128, TupleCopyableAnyCopyableAny> as CallWithUsize_2<array<Simd128, 2>>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) -> array<Simd128, 2> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosureSimd128 as CallWith2Values_6<array<Simd128, 3>>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) -> array<Simd128, 3> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure4 as CallWith3Values_6<array<Simd128, 4>>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) -> array<Simd128, 4> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure<AggregateOfImplStringValue, TupleStringBasicStringCopyableAny> as CallWithUsize_7<pair<string, Value>>: call(&self, ret: Ptr<pair<string, Value>>, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure<AggregateOfImplI32InRangeImplSimd128, TupleCopyableAnyTupleCopyableAny> as CallWith3Values_6<TupleSimd128ArraySimd128>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) -> TupleSimd128ArraySimd128 = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosureI32 as CallWithUsize_7<TupleI32Set>: call(&self, ret: Ptr<TupleI32Set>, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call);

#[cfg(feature = "unittests")]
impl<T: Copy> CallWith2Values_17<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>
    for AggregateOfImplGetValueClosure<
        AggregateOfImpl3<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >,
        tuple<ASTNode, CopyableAny, CopyableAny>,
    >
where
    vector<T, allocator<T>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        ret: Ptr<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        AggregateOfImplGetValueClosure::<
            AggregateOfImpl3<
                tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                { RequireCustomCorpusType::No as i32 },
                InGrammarImpl,
                Domain<Flags<i32, i32, i32>>,
                Domain<vector<T, allocator<T>>>,
                ASTNode,
            >,
            tuple<ASTNode, CopyableAny, CopyableAny>,
        >::call(self, ret, i, i_2, i_3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure<AggregateOfImplFn, TupleTuple<TupleCopyableAny>> as Call_9<TupleStringBasicStringI8>: call(&self, ret: Ptr<TupleStringBasicStringI8>, i: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosureModule as Call_9<TupleModule>: call(&self, ret: Ptr<TupleModule>, i: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure<AggregateOfImplModuleGraphSpec, TupleU8Tuple> as Call_9<TupleModuleGraphSpec>: call(&self, ret: Ptr<TupleModuleGraphSpec>, i: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure<AggregateOfImplI32InRangeImplWasmOpcode, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny> as CallWith3Values_6<TupleWasmOpcodeBoolSimd128>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) -> TupleWasmOpcodeBoolSimd128 = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosureFloat32 as CallWith2Values_6<tuple<WasmOpcode, Float32, Float32>>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) -> tuple<WasmOpcode, Float32, Float32> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure<AggregateOfImplWasmOpcode, TupleElementOfImplCorpusTypeCopyableAny> as CallWithUsize_2<TupleWasmOpcode>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) -> TupleWasmOpcode = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure<AggregateOfImplDriverActionKind, TupleElementOfImplCorpusTypeU8> as CallWithUsize_2<DriverActionSpec>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) -> DriverActionSpec = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure<AggregateOfImplU8, TupleU8ElementOfImplCorpusType> as CallWithUsize_2<EdgeSpec>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) -> EdgeSpec = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure<AggregateOfImplDriverActionSpec, TupleU8ListTupleU8> as CallWith2Values_17<ModuleGraphSpec>: call(&self, ret: Ptr<ModuleGraphSpec>, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosureOpKind as CallWith3Values_6<StmtSpec>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) -> StmtSpec = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosureU8 as CallWith2Values_6<ThenExportSpec>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) -> ThenExportSpec = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure<AggregateOfImplYes, TupleElementOfImplCorpusTypeTuple> as Call_14<ArrayType>: call(&self, i: integral_constant<usize>) -> ArrayType = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure<AggregateOfImplConstructorOfClosure, TupleElementOfImplCorpusTypeVariantVariant> as CallWithUsize_2<FieldType>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) -> FieldType = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosureConstructorOfClosure as CallWithUsize_7<FunctionType>: call(&self, ret: Ptr<FunctionType>, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosureRecursionGroup as Call_9<Module>: call(&self, ret: Ptr<Module>, i: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure<AggregateOfImpl_2, tuple_1_3> as Call_14<NumType>: call(&self, i: integral_constant<usize>) -> NumType = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosure<AggregateOfImplSubType, TupleVariant> as CallWithUsize_7<RecursionGroup>: call(&self, ret: Ptr<RecursionGroup>, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplGetValueClosureFieldType as Call_9<StructType>: call(&self, ret: Ptr<StructType>, i: integral_constant<usize>) = Self::call);

#[cfg(feature = "unittests")]
pub type AggregateOfImplFromValueClosureWasmOpcode =
    AggregateOfImplFromValueClosure<tuple<WasmOpcode, Float32, Float32>, AggregateOfImplFloat32>;

pub trait FromValue<T, T_2>: Sized {
    unsafe fn from_value(
        &self,
        ret: Ptr<
            optional<
                list<T, allocator<T>>,
                __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
            >,
        >,
        value: Ptr<T_2>,
    );
}

pub trait GetString<T, const IP: usize, _Tp0, _Tp1>: Sized {
    unsafe fn get(__t: Self) -> Ptr<T>;
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<array<Simd128, 2>, AggregateOfImplSimd128> as CallWithUsize_4<TupleCopyableAnyCopyableAny, (), ()>: call(&self, ret: Ptr<OptionalCopyableAnyTupleCopyableAny>, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<array<Simd128, 3>, AggregateOfImplSimd128DomainSimd128> as CallWith2Values_4<CopyableAny, CopyableAny, CopyableAny>: call(&self, ret: Ptr<OptionalCopyableAnyTupleCopyableAnyCopyableAny_2>, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<array<Simd128, 4>, AggregateOfImplSimd128DomainSimd128Domain> as CallWith3Values_5<CopyableAny, CopyableAny, CopyableAny, CopyableAny>: call(&self, ret: Ptr<OptionalCopyableAnyTupleCopyableAnyCopyableAny>, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<pair<string, Value>, AggregateOfImplStringValue> as CallWithUsize_4<TupleStringBasicStringCopyableAny, (), ()>: call(&self, ret: Ptr<OptionalStringTupleCopyableAny>, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<TupleSimd128ArraySimd128, AggregateOfImplI32InRangeImplSimd128> as CallWith3Values_5<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, CopyableAny, i32, bool>: call(&self, ret: Ptr<OptionalCopyableAnyTupleTuple>, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call);

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy, const REQUIRE_CUSTOM: i32, Inner0: Copy, V: Copy, W: Copy, X: Copy>
    CallWithUsize_4<TupleListList<list<U, allocator<U>>>, W, X>
    for AggregateOfImplFromValueClosure<
        T,
        AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner0, TupleListList<list<U, allocator<U>>>, V>,
    >
where
    TupleListList<list<U, allocator<U>>>: rt::Destroy,
    optional<
        list<U, allocator<U>>,
        __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
    >: rt::Destroy,
    Ptr<T>: BindAggregate<tuple_2<Ptr<W>, Ptr<W>>>,
    Ptr<V>: GetString<Inner0, 0, Inner0, Inner0> + GetString<Inner0, 1, Inner0, Inner0>,
    ContainerOfImplBase<Inner0, W, X, list<U, allocator<U>>>: FromValue<U, W>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        ret: Ptr<
            optional<
                TupleListList<list<U, allocator<U>>>,
                __optional_move_base<
                    TupleListList<list<U, allocator<U>>>,
                    __optional_destruct_base<TupleListList<list<U, allocator<U>>>>,
                >,
            >,
        >,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        AggregateOfImplFromValueClosure::<
            T,
            AggregateOfImpl<T, REQUIRE_CUSTOM, Inner0, Inner0, TupleListList<list<U, allocator<U>>>, V>,
        >::call::<W, X>(self, ret, i, i_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CallWith2Values_4<ASTNode, CopyableAny, CopyableAny>
    for AggregateOfImplFromValueClosure<
        tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        AggregateOfImpl3<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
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
        &self,
        ret: Ptr<OptionalASTNodeTuple>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        AggregateOfImplFromValueClosure::<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            AggregateOfImpl3<
                tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                { RequireCustomCorpusType::No as i32 },
                InGrammarImpl,
                Domain<Flags<i32, i32, i32>>,
                Domain<vector<T, allocator<T>>>,
                ASTNode,
            >,
        >::call(self, ret, i, i_2, i_3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<TupleStringBasicStringI8, AggregateOfImplFn> as Call_18<TupleTuple<TupleCopyableAny>>: call(&self, ret: Ptr<optional<TupleTuple<TupleCopyableAny>, OptionalMoveBaseCopyableAnyTupleTuple>>, i: integral_constant<usize>) = Self::call);

#[cfg(feature = "unittests")]
impl<W: Copy, T: Copy, const REQUIRE_CUSTOM: i32, U: Copy, V: Copy> Call_18<TupleList<list<W, allocator<W>>>>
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
    optional<
        list<W, allocator<W>>,
        __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
    >: rt::Destroy,
    Ptr<T>: BindAggregate<tuple_1<Ptr<vector<U, allocator<U>>>>>,
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
        vector<U, allocator<U>>,
        V,
        list<W, allocator<W>>,
    >: FromValue<W, vector<U, allocator<U>>>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        ret: Ptr<
            optional<
                TupleList<list<W, allocator<W>>>,
                __optional_move_base<
                    TupleList<list<W, allocator<W>>>,
                    __optional_destruct_base<TupleList<list<W, allocator<W>>>>,
                >,
            >,
        >,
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
        >::call(self, ret, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<TupleModuleGraphSpec, AggregateOfImplModuleGraphSpec> as Call_18<TupleU8Tuple>: call(&self, ret: Ptr<OptionalU8TupleTuple>, i: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<TupleWasmOpcodeBoolSimd128, AggregateOfImplI32InRangeImplWasmOpcode> as CallWith3Values_5<ElementOfImplCorpusType, tuple<CopyableAny, CopyableAny, CopyableAny>, i32, bool>: call(&self, ret: Ptr<OptionalElementOfImplCorpusTypeTupleBool>, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosureWasmOpcode as CallWith2Values_4<ElementOfImplCorpusType, CopyableAny, CopyableAny>: call(&self, ret: Ptr<OptionalElementOfImplCorpusTypeTupleCopyableAny>, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<TupleWasmOpcode, AggregateOfImplWasmOpcode> as CallWithUsize_4<TupleElementOfImplCorpusTypeCopyableAny, (), ()>: call(&self, ret: Ptr<OptionalElementOfImplCorpusTypeTupleCopyableAny_2>, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, AggregateOfImplSimd128DomainFuzzBinopOp> as CallWith3Values_5<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>: call(&self, ret: Ptr<OptionalElementOfImplCorpusTypeTupleCopyableAny_3>, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<DriverActionSpec, AggregateOfImplDriverActionKind> as CallWithUsize_3<TupleElementOfImplCorpusTypeU8>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) -> OptionalElementOfImplCorpusTypeTupleU8 = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<EdgeSpec, AggregateOfImplU8> as CallWithUsize_3<TupleU8ElementOfImplCorpusType>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) -> OptionalU8Tuple = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<ModuleGraphSpec, AggregateOfImplDriverActionSpec> as CallWith2Values_4<list<TupleU8ListU8, allocator<TupleU8ListU8>>, list<ElementOfImplCorpusType, allocator<usize>>, list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>: call(&self, ret: Ptr<OptionalU8TupleList>, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<ArrayType, AggregateOfImplYes> as Call_26<TupleElementOfImplCorpusTypeTuple>: call(&self, i: integral_constant<usize>) -> OptionalElementOfImplCorpusTypeVariantTuple = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<FieldType, AggregateOfImplConstructorOfClosure> as CallWithUsize_3<TupleElementOfImplCorpusTypeVariantVariant>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) -> OptionalElementOfImplCorpusTypeVariant_4 = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<NumType, AggregateOfImpl_2> as Call_26<tuple_1_3>: call(&self, i: integral_constant<usize>) -> OptionalElementOfImplCorpusTypeTuple = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFromValueClosure<RecursionGroup, AggregateOfImplSubType> as CallWithUsize_4<TupleVariant, (), ()>: call(&self, ret: Ptr<OptionalTupleList>, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call);

#[cfg(feature = "unittests")]
pub type AggregateOfImplFromValueClosureThenSettleKind = AggregateOfImplFromValueClosure0<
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
    AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>,
    AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplFromValueClosureSourceModuleSpecVector = AggregateOfImplFromValueClosure0<
    ModuleGraphSpec,
    { RequireCustomCorpusType::Yes as i32 },
    SequenceContainerOfImplSourceModuleSpec,
    SequenceContainerOfImplSyntheticModuleKind,
    SequenceContainerOfImplDriverActionSpec,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplFromValueClosurePatternNodeU8 = AggregateOfImplFromValueClosure0<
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
pub type AggregateOfImplFromValueClosurePatternNodeU16 = AggregateOfImplFromValueClosure0<
    TupleStringBasicStringFlagsU16,
    { RequireCustomCorpusType::No as i32 },
    InGrammarImpl,
    Domain<Flags<i32, i32, i32>>,
    Domain<vector<u16, allocator<u16>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplFromValueClosureWasmOpcodeElementOfImpl = AggregateOfImplFromValueClosure0<
    tuple<WasmOpcode, Float32, Float32>,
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
pub type AggregateOfImplFromValueClosureSimd128Usize = AggregateOfImplFromValueClosure0<
    array<Simd128, 3>,
    { RequireCustomCorpusType::No as i32 },
    Domain<Simd128>,
    Domain<Simd128>,
    Domain<Simd128>,
>;

pub trait NewWithCopyableAny<_Tp>: Sized {
    unsafe fn new(__v: Ptr<_Tp>) -> Self;
}

#[cfg(feature = "unittests")]
pub trait NewWith2ValuesCopyableAny<_Tp0>: Sized {
    unsafe fn new(__u: Ptr<_Tp0>, __u_2: Ptr<CopyableAny>) -> Self;
}

#[cfg(feature = "unittests")]
pub trait SerializeWithDomainTuple<T, U>: Sized {
    unsafe fn serialize_with_domain_tuple(ret: Ptr<IRObject>, domains: Ptr<T>, corpus: Ptr<U>);
}

#[cfg(feature = "unittests")]
pub trait SerializeWithDomainTupleModuleGraphSpec<T, U>: Sized {
    unsafe fn serialize_with_domain_tuple(ret: Ptr<IRObject>, domains: Ptr<T>, corpus: Ptr<U>);
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSimd128 as ValidateCorpusValueCopyableAny<TupleCopyableAnyCopyableAny>: validate_corpus_value(&self, ret: Ptr<status::Status>, corpus_value: Ptr<TupleCopyableAnyCopyableAny>) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplStringValue as ValidateCorpusValueCopyableAny<TupleStringBasicStringCopyableAny>: validate_corpus_value(&self, ret: Ptr<status::Status>, corpus_value: Ptr<TupleStringBasicStringCopyableAny>) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32 as domain_base::ValidateCorpusValue<tuple_1_2>: validate_corpus_value(&self, ret: Ptr<status::Status>, corpus_value: Ptr<tuple_1_2>) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32Set as ValidateCorpusValueCopyableAny<TupleListList<list<i32, allocator<i32>>>>: validate_corpus_value(&self, ret: Ptr<status::Status>, corpus_value: Ptr<TupleListList<list<i32, allocator<i32>>>>) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplStringStringSequenceContainerOfImpl as ValidateCorpusValueCopyableAny<TupleStringBasicStringString>: validate_corpus_value(&self, ret: Ptr<status::Status>, corpus_value: Ptr<TupleStringBasicStringString>) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplStringStringBasicString as domain_base::ValidateCorpusValue<TupleStringBasicStringI8>: validate_corpus_value(&self, ret: Ptr<status::Status>, corpus_value: Ptr<TupleStringBasicStringI8>) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFn as domain_base::ValidateCorpusValue<TupleTuple<TupleCopyableAny>>: validate_corpus_value(&self, ret: Ptr<status::Status>, corpus_value: Ptr<TupleTuple<TupleCopyableAny>>) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplI32Vector as ValidateCorpusValueCopyableAny<TupleI32VectorI32>: validate_corpus_value(&self, ret: Ptr<status::Status>, corpus_value: Ptr<TupleI32VectorI32>) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplModule as domain_base::ValidateCorpusValue<TupleList<list<CopyableAny, allocator<CopyableAny>>>>: validate_corpus_value(&self, ret: Ptr<status::Status>, corpus_value: Ptr<TupleList<list<CopyableAny, allocator<CopyableAny>>>>) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplModuleGraphSpec as domain_base::ValidateCorpusValue<TupleU8Tuple>: validate_corpus_value(&self, ret: Ptr<status::Status>, corpus_value: Ptr<TupleU8Tuple>) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplWasmOpcode as ValidateCorpusValueCopyableAny<TupleElementOfImplCorpusTypeCopyableAny>: validate_corpus_value(&self, ret: Ptr<status::Status>, corpus_value: Ptr<TupleElementOfImplCorpusTypeCopyableAny>) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplDriverActionKind as ValidateCorpusValueCopyableAny<TupleElementOfImplCorpusTypeU8>: validate_corpus_value(&self, ret: Ptr<status::Status>, corpus_value: Ptr<TupleElementOfImplCorpusTypeU8>) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplU8 as ValidateCorpusValueCopyableAny<TupleU8ElementOfImplCorpusType>: validate_corpus_value(&self, ret: Ptr<status::Status>, corpus_value: Ptr<TupleU8ElementOfImplCorpusType>) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplYes as domain_base::ValidateCorpusValue<TupleElementOfImplCorpusTypeTuple>: validate_corpus_value(&self, ret: Ptr<status::Status>, corpus_value: Ptr<TupleElementOfImplCorpusTypeTuple>) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplConstructorOfClosure as ValidateCorpusValueCopyableAny<TupleElementOfImplCorpusTypeVariantVariant>: validate_corpus_value(&self, ret: Ptr<status::Status>, corpus_value: Ptr<TupleElementOfImplCorpusTypeVariantVariant>) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValType as ValidateCorpusValueCopyableAny<TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>>: validate_corpus_value(&self, ret: Ptr<status::Status>, corpus_value: Ptr<TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>>) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplRecursionGroup as domain_base::ValidateCorpusValue<TupleList<list<VariantVariant, allocator<VariantVariant>>>>: validate_corpus_value(&self, ret: Ptr<status::Status>, corpus_value: Ptr<TupleList<list<VariantVariant, allocator<VariantVariant>>>>) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImpl_2 as domain_base::ValidateCorpusValue<tuple_1_3>: validate_corpus_value(&self, ret: Ptr<status::Status>, corpus_value: Ptr<tuple_1_3>) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplSubType as ValidateCorpusValueCopyableAny<TupleVariant>: validate_corpus_value(&self, ret: Ptr<status::Status>, corpus_value: Ptr<TupleVariant>) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplFieldType as domain_base::ValidateCorpusValue<TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>>: validate_corpus_value(&self, ret: Ptr<status::Status>, corpus_value: Ptr<TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>>) = Self::validate_corpus_value);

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
    tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplValidateCorpusValueClosureSimd128 = AggregateOfImplValidateCorpusValueClosure<
    AggregateOfImplSimd128DomainSimd128,
    tuple<CopyableAny, CopyableAny, CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplValidateCorpusValueClosureRecursionGroup = AggregateOfImplValidateCorpusValueClosure<
    AggregateOfImplRecursionGroup,
    TupleList<list<VariantVariant, allocator<VariantVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplValidateCorpusValueClosureU16 =
    AggregateOfImplValidateCorpusValueClosure<AggregateOfImplU16, tuple<ASTNode, CopyableAny, CopyableAny>>;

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
    tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplValidateCorpusValueClosureFieldType = AggregateOfImplValidateCorpusValueClosure<
    AggregateOfImplFieldType,
    TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>,
>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplValidateCorpusValueClosureU8Vector =
    AggregateOfImplValidateCorpusValueClosure<AggregateOfImplU8Domain, tuple<ASTNode, CopyableAny, CopyableAny>>;

#[cfg(feature = "unittests")]
pub type AggregateOfImplValidateCorpusValueClosureI32 =
    AggregateOfImplValidateCorpusValueClosure<AggregateOfImplI32Set, TupleListList<list<i32, allocator<i32>>>>;

pub trait ValidateCorpusValue<T>: Sized {
    unsafe fn validate_corpus_value(&self, ret: Ptr<status::Status>, corpus_value: Ptr<T>);
}

pub trait GetI32<_Tp0>: Sized {
    unsafe fn get(__t: Self) -> Ptr<_Tp0>;
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosure<AggregateOfImplI32ArbitraryImpl, array<i32, 4>> as CallWith3Values_2: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call_with_4_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosure<AggregateOfImplSimd128, TupleCopyableAnyCopyableAny> as CallWithUsize_5: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call_with_2_args_simd128);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosureSimd128 as CallWith2Values_2: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call_with_3_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosure4 as CallWith3Values_2: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call_with_4_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosure<AggregateOfImplStringValue, TupleStringBasicStringCopyableAny> as CallWithUsize_5: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call_with_2_args_string);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosure<AggregateOfImplU8SequenceContainerOfImplBool, TupleI32I32U8Allocator> as CallWith3Values_2: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call_with_4_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosure<AggregateOfImplU8SequenceContainerOfImplI32, TupleI32I32U8> as CallWith2Values_2: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call_with_3_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosure<AggregateOfImplI32, tuple_1_2> as Call_13: call(&self, i: integral_constant<usize>) = Self::call_with_arg_i32);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosure<AggregateOfImplI32InRangeImplSimd128, TupleCopyableAnyTupleCopyableAny> as CallWith3Values_2: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call_with_4_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosureI32 as CallWithUsize_5: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call_with_2_args::<SetI32AllocatorI32, InRangeImpl<i32>, list<i32, allocator<i32>>, bool, optional_2<bool>>);

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy> CallWithUsize_5
    for AggregateOfImplValidateCorpusValueClosure<
        AggregateOfImpl<
            T,
            N,
            SequenceContainerOfImpl<U, V, W, X, Y>,
            SequenceContainerOfImpl<U, V, W, X, Y>,
            Z,
            TupleSequenceContainerOfImpl<SequenceContainerOfImpl<U, V, W, X, Y>>,
        >,
        Z,
    >
where
    ContainerOfImplBase<SequenceContainerOfImpl<U, V, W, X, Y>, U, V, W, X, Y>: ValidateCorpusValue<W>,
    Ptr<Z>: Get<W, 0, W, W> + Get<W, 1, W, W>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        AggregateOfImplValidateCorpusValueClosure::<
            AggregateOfImpl<
                T,
                N,
                SequenceContainerOfImpl<U, V, W, X, Y>,
                SequenceContainerOfImpl<U, V, W, X, Y>,
                Z,
                TupleSequenceContainerOfImpl<SequenceContainerOfImpl<U, V, W, X, Y>>,
            >,
            Z,
        >::call_with_2_args::<U, V, W, X, Y>(self, i, i_2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CallWith2Values_2
    for AggregateOfImplValidateCorpusValueClosure<
        AggregateOfImpl3<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >,
        tuple<ASTNode, CopyableAny, CopyableAny>,
    >
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) {
        AggregateOfImplValidateCorpusValueClosure::<
            AggregateOfImpl3<
                tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                { RequireCustomCorpusType::No as i32 },
                InGrammarImpl,
                Domain<Flags<i32, i32, i32>>,
                Domain<vector<T, allocator<T>>>,
                ASTNode,
            >,
            tuple<ASTNode, CopyableAny, CopyableAny>,
        >::call_with_3_args(self, i, i_2, i_3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosure<AggregateOfImplStringStringBasicString, TupleStringBasicStringI8> as Call_13: call(&self, i: integral_constant<usize>) = Self::call_with_arg::<string, ArbitraryImpl<i8>, string, ContainerDictionary<string>, optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>>);

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, U: Copy, V: Copy, W: Copy> Call_13
    for AggregateOfImplValidateCorpusValueClosure<
        AggregateOfImpl1<
            T,
            N,
            SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
            TupleList<list<W, allocator<W>>>,
        >,
        TupleList<list<W, allocator<W>>>,
    >
where
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
        vector<U, allocator<U>>,
        V,
        list<W, allocator<W>>,
    >: ValidateCorpusValue<list<W, allocator<W>>>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        AggregateOfImplValidateCorpusValueClosure::<
            AggregateOfImpl1<
                T,
                N,
                SequenceContainerOfImpl<vector<U, allocator<U>>, V, list<W, allocator<W>>>,
                TupleList<list<W, allocator<W>>>,
            >,
            TupleList<list<W, allocator<W>>>,
        >::call_with_arg::<vector<U, allocator<U>>, V, list<W, allocator<W>>, bool, optional_2<bool>>(self, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosure<AggregateOfImplFn, TupleTuple<TupleCopyableAny>> as Call_13: call(&self, i: integral_constant<usize>) = Self::call_with_arg_string);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosure<AggregateOfImplI32Vector, TupleI32VectorI32> as CallWithUsize_5: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call_with_2_args_i32);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosure<AggregateOfImplModuleGraphSpec, TupleU8Tuple> as Call_13: call(&self, i: integral_constant<usize>) = Self::call_with_arg_module_graph_spec);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosure<AggregateOfImplI32InRangeImplWasmOpcode, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny> as CallWith3Values_2: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call_with_4_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosureFloat32 as CallWith2Values_2: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call_with_3_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosure<AggregateOfImplWasmOpcode, TupleElementOfImplCorpusTypeCopyableAny> as CallWithUsize_5: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call_with_2_args_wasm_opcode);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosureWasmOpcode as CallWith3Values_2: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call_with_4_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosure<AggregateOfImplDriverActionKind, TupleElementOfImplCorpusTypeU8> as CallWithUsize_5: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call_with_2_args_driver_action_spec);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosure<AggregateOfImplU8, TupleU8ElementOfImplCorpusType> as CallWithUsize_5: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call_with_2_args_edge_spec);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosure<AggregateOfImplDriverActionSpec, TupleU8ListTupleU8> as CallWith2Values_2: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call_with_3_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosureOpKind as CallWith3Values_2: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call_with_4_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosureU8 as CallWith2Values_2: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call_with_3_args);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosure<AggregateOfImplYes, TupleElementOfImplCorpusTypeTuple> as Call_13: call(&self, i: integral_constant<usize>) = Self::call_with_arg_array_type);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosure<AggregateOfImplConstructorOfClosure, TupleElementOfImplCorpusTypeVariantVariant> as CallWithUsize_5: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call_with_2_args_field_type);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosure<AggregateOfImpl_2, tuple_1_3> as Call_13: call(&self, i: integral_constant<usize>) = Self::call_with_arg_num_type);
#[cfg(feature = "unittests")]
rt::forward!(AggregateOfImplValidateCorpusValueClosure<AggregateOfImplSubType, TupleVariant> as CallWithUsize_5: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call_with_2_args_recursion_group);
