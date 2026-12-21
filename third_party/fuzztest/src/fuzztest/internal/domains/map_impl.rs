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
// From third_party/fuzztest/src/fuzztest/internal/domains/map_impl.h

use std::marker::PhantomData;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::{functional, tuple};
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::array::array;
use crate::lib::functional::{Assign, Destroy, NewCopy, __policy_func, __policy_storage, invoke};
use crate::lib::json::value::Value;
use crate::lib::list::{CreateNode, DeleteNode, __list_imp, list};
use crate::lib::map::MapValueString;
use crate::lib::memory::{ConstructAtChunkSourceChunk, allocator};
use crate::lib::optional::{
    NULLOPT, OptionalElementOfImplCorpusTypeTupleU8U8, OptionalI32Array, OptionalMoveBaseStringDictionaryEntry,
    OptionalMoveBaseTrue, OptionalStorageBaseI32Array, OptionalStorageBaseI32TupleArray, OptionalTupleVariantList_2,
    OptionalU32Tuple, __optional_copy_base, __optional_destruct_base, __optional_move_base, optional, optional_2,
};
use crate::lib::split_buffer::__split_buffer;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    ConstructCopy, ConstructCopyUsize, ConstructForwardArgs, ConstructMove, ConstructMoveUsize, Destroy_2,
    TupleAggregateOfImpl, TupleArray, TupleElementOfImplCorpusTypeVariantList, TupleFlagVariant, TupleI8Variant,
    TupleInRangeImpl, TupleList, TupleListList, TupleOneOfImpl, TupleOptional_2, TupleTuple, TupleVariant, TupleVector,
    __tuple_impl_3, __tuple_leaf, apply, apply_init_closure, apply_move_2, apply_move_5, get_copy, get_copy_0_7,
    get_copy_0_tuple, get_copy_0_tuple_2, get_copy_1_6, get_copy_1_tuple, get_copy_1_tuple_2, get_copy_2_2,
    get_copy_2_3, get_copy_aggregate_of_impl, get_copy_array, get_copy_in_range_impl, get_copy_list_tuple,
    get_copy_one_of_impl, get_copy_tuple_3, get_copy_tuple_6, get_copy_tuple_tuple, get_copy_variant, get_mut_0,
    get_mut_0_12, get_mut_0_3, get_mut_1, get_mut_1_13, get_mut_1_3, get_mut_2_2, get_mut_2_3, get_mut_4,
    get_mut_aggregate_of_impl, get_mut_array, get_mut_in_range_impl, get_mut_one_of_impl, get_mut_optional_tuple_2,
    get_mut_tuple_ref_3, get_mut_variant, tuple_13, tuple_1_2, tuple_1_3, tuple_1_4,
};
use crate::lib::type_traits::{CallWith3Inner, CallWithInner, CallWithInnerString, CallWithInnerU32, integral_constant};
use crate::lib::variant::{
    CopyAssignmentArrayType, UnionAvailable, UnionAvailable_2, UnionAvailable_3, UnionElementOfImplCorpusTypeU32,
    VariantElementOfImplCorpusType, __copy_assignment, __copy_constructor, __traits_2, __traits_3, variant_2,
    variant_3,
};
use crate::lib::vector::{VectorConstructTransaction, vector};
use crate::src::base::flags::Flags;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::turboshaft::fast_hash::Get;
use crate::src::copies::lib::tuple::{TupleBool, get_copy_bool_bool, get_mut_bool_0_bool};
use crate::src::copies::lib::vector::VectorBool;
use crate::src::regexp::regexp_bytecode_generator::GetStr;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::Nullability;
use crate::test_::unittests::copies::lib::tuple::{
    TupleBoolArbitraryImpl, TupleCopyableAny, TupleElementOfImplCorpusTypeTuple, TupleElementOfImplCorpusTypeVariant,
    TupleElementOfImplCorpusTypeVariantVariant, TupleF64, TupleF64ArbitraryImpl, TupleI32Array, TupleI8,
    TupleNumTypeVariant, TupleStringArbitraryImplString, TupleStringBasicStringCopyableAny, TupleStringBasicStringI8,
    TupleStringMap, TupleU32ArbitraryImpl, TupleValueDomain, apply_wasm_opcode_element_of_impl_3, get_copy_bool_tuple,
    get_copy_copyable_any_tuple, get_copy_element_of_impl_corpus_type_tuple, get_copy_f64_arbitrary_impl,
    get_copy_f64_tuple, get_copy_i8_tuple, get_copy_num_type, get_copy_string_arbitrary_impl, get_copy_string_tuple,
    get_copy_u32_arbitrary_impl, get_copy_value_tuple, get_mut_bool_ref, get_mut_copyable_any_tuple,
    get_mut_element_of_impl_corpus_type_tuple, get_mut_element_of_impl_corpus_type_variant, get_mut_f64_arbitrary_impl,
    get_mut_f64_tuple, get_mut_i32_ref, get_mut_num_type, get_mut_u32_arbitrary_impl, get_mut_value_tuple,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplWasmOpcode;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplFlag, OneOfImplI8, OneOfImplU32,
};
use crate::test_::unittests::json::json_unittest::ArbitraryJsonPrimitiveClosure;
use crate::test_::unittests::regexp::regexp_fuzzer::{ArbitraryBytesClosure, ArbitraryFlagsClosure_2};
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::{
    ArbitraryFloat32Closure, ArbitraryFloat32Closure_2,
};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    ArbitraryBinopStructureClosure, ArbitrarySimdClosure, ArbitrarySimdClosure_2, ExtMulPairwiseTreeClosure,
    FuzzBinopOp, FuzzExtMulPairwiseTree,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{RefType, SubType, ValType};
use crate::third_party::abseil_cpp::absl::status::status::{Status, ok_status};
use crate::third_party::fuzztest::src::fuzztest::domain_core;
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    ConstructWithMapper, ConstructorOfClosure, ConstructorOfClosureFuzzBinopOp, ConstructorOfClosureRefType,
    ConstructorOfClosureValType, Ctor,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{
    aggregate_of_impl, container_of_impl, domain_base, domain_type_erasure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplI32ArbitraryImpl, AggregateOfImplStringValue, AggregateOfImpl_2, Deref, GetI32, MaybeGetRandomSeed,
    Mutate, MutateI8_2, NewWithScopesClosure, ToBool,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplF64, ArbitraryImplString,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, CONTAINER_HAS_MEMORY_DICT, ConstructCopyArbitraryFlagsClosure, ContainerOfImplBase,
    ContainerOfImplBaseI8CharTraits, Destroy_4, SequenceContainerOfImplBaseI8CharTraits,
    SequenceContainerOfImplBaseValue, SequenceContainerOfImplI8ArbitraryImpl, SequenceContainerOfImplValue,
    ValidateCorpusValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseArbitrarySimdClosure, DomainBaseConstructorOfClosure, DomainBaseExtMulPairwiseTreeClosure,
    DomainBaseFnCopyableAny, DomainBaseFnString, GetValue, HasProbabilityToReturnSeed, HasProbabilityToReturnSeed_2,
    HasProbabilityToReturnSeed_4, Init_2, Init_4, ValidateCorpusValueI8, WithSeeds, WithSeedsValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    Destroy_5, Destroy_7, DomainModel,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers::{
    ParseWithDomainTupleClosure, SerializeWithDomainTupleClosure, parse_with_domain_tuple, parse_with_domain_tuple_2,
    serialize_with_domain_tuple,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImplFunctionType, VariantOfImplGenericKind, VariantOfImplNumType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    CallWith2Values_16, CallWith2Values_3, CallWith2Values_5, CallWith2Values_8, CallWith2Values_9, Call_10, Call_11,
    Call_2, Call_31, Call_4, Call_49, Call_5, Call_50, Call_6, Call_7, apply_index_1, apply_index_13, apply_index_13_2,
    apply_index_1_2, apply_index_3, apply_index_3_2, apply_index_3_3, apply_index_mutate_closure_1_55,
    apply_index_mutate_closure_1_56, apply_index_mutate_closure_1_57, apply_index_mutate_closure_1_58,
    apply_index_mutate_closure_1_59, apply_index_mutate_closure_1_60, apply_index_mutate_closure_1_61,
    apply_index_mutate_closure_1_62, apply_index_mutate_closure_1_63, apply_index_mutate_closure_1_64,
    apply_index_mutate_closure_1_65, apply_index_mutate_closure_1_66, apply_index_mutate_closure_1_67,
    apply_index_mutate_closure_1_68, apply_index_mutate_closure_1_69, apply_index_mutate_closure_1_70,
    apply_index_validate_corpus_value_closure_1_37, apply_index_validate_corpus_value_closure_1_38,
    apply_index_validate_corpus_value_closure_1_39, apply_index_validate_corpus_value_closure_1_40,
    apply_index_validate_corpus_value_closure_1_41, apply_index_validate_corpus_value_closure_1_42,
    apply_index_validate_corpus_value_closure_1_43, apply_index_validate_corpus_value_closure_1_44,
    apply_index_validate_corpus_value_closure_1_45, apply_index_validate_corpus_value_closure_1_46,
    apply_index_validate_corpus_value_closure_1_47, apply_index_validate_corpus_value_closure_1_48,
    apply_index_validate_corpus_value_closure_1_49, apply_index_validate_corpus_value_closure_1_50,
    apply_index_validate_corpus_value_closure_1_51, apply_index_validate_corpus_value_closure_1_52,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::status::prefix;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    MappedPrinter, MappedPrinterExtMulPairwiseTreeClosure,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl<Mapper, Inner0, T, U, V, W = vector<T, allocator<T>>> {
    pub base: DomainBase<MapImpl<Mapper, Inner0, T, U, V, W>, T, U, vector<U, allocator<U>>, W>,
    pub mapper: Mapper,
    pub inner: V,
    pub map_function_name: string_view,
    pub _of: PhantomData<(Inner0, T)>,
}

rt::derives!([Mapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy, W: Copy] MapImpl<Mapper, Inner0, T, U, V, W>, base: DomainBase<MapImpl<Mapper, Inner0, T, U, V, W>, T, U, vector<U, allocator<U>>, W>);

pub type MapImplBool =
    MapImpl<ArbitraryJsonPrimitiveClosure<bool>, ArbitraryImplBool, Value, TupleBool, TupleBoolArbitraryImpl>;

impl<T: Copy, Inner0: Copy, U: Copy, V: Copy> MapImpl<ArbitraryJsonPrimitiveClosure<T>, Inner0, Value, U, V> {
    #[inline]
    pub unsafe fn construct_move_arbitrary_json_primitive_closure(&self, other: Ptr<Self>)
    where
        V: NewMove,
    {
        *self.p().cast::<DomainBase<Self, Value, U>>().m() = DomainBase::new_move(other.cast());
        self.m().inner = <V as NewMove>::new_move(other.inner.p());
        self.m().map_function_name = other.map_function_name;
    }

    #[inline]
    pub unsafe fn construct(&self, mapper: ArbitraryJsonPrimitiveClosure<T>, inner: Ptr<Inner0>)
    where
        DomainModel<Self, Value>: rt::Destroy + domain_base::Construct<Self>,
        V: New<Inner0>,
    {
        *self.p().cast::<DomainBase<Self, Value, U>>().m() =
            <DomainBase<MapImpl<ArbitraryJsonPrimitiveClosure<T>, Inner0, Value, U, V>, Value, U>>::new();
        self.m().inner = <V as New<Inner0>>::new(inner);
        self.m().map_function_name = string_view::new();
    }
}

impl MapImplBool {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, Value, TupleBool>>().m() = DomainBase::new_copy_domain_base_2(other.cast());
        self.inner.construct_copy(other.inner.p());
        self.m().map_function_name = other.map_function_name;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        <DomainBase<Self, Value, TupleBool>>::destroy_2(self);
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<TupleBool>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_1_58(MapImplMutateClosure::<Self, TupleBool> {
            this_: self.p(),
            val,
            prng: prng.p(),
            metadata,
            only_shrink: only_shrink.p(),
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleBool>) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_40(MapImplValidateCorpusValueClosure::<Self, TupleBool> {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

pub type MapImplF64 =
    MapImpl<ArbitraryJsonPrimitiveClosure<f64>, ArbitraryImplF64, Value, TupleF64, TupleF64ArbitraryImpl>;

impl MapImplF64 {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, Value, TupleF64>>().m() = DomainBase::new_copy_domain_base_2(other.cast());
        self.m().inner = TupleF64ArbitraryImpl::new_copy(other.inner.p());
        self.m().map_function_name = other.map_function_name;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        <DomainBase<Self, Value, TupleF64>>::destroy_2(self);
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<TupleF64>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_1_59(MapImplMutateClosure::<Self, TupleF64> {
            this_: self.p(),
            val,
            prng: prng.p(),
            metadata,
            only_shrink: only_shrink.p(),
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleF64>) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_41(MapImplValidateCorpusValueClosure::<Self, TupleF64> {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

pub type MapImplStringBasicString = MapImpl<
    ArbitraryJsonPrimitiveClosure<string>,
    ArbitraryImplString,
    Value,
    TupleStringBasicStringI8,
    TupleStringArbitraryImplString,
>;

impl MapImplStringBasicString {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, Value, TupleStringBasicStringI8>>().m() = DomainBase::new_copy(other.cast());
        self.inner.construct_copy(other.inner.p());
        self.m().map_function_name = other.map_function_name;
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, Value, TupleStringBasicStringI8>>().m() = DomainBase::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
        self.m().map_function_name = other.map_function_name;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        <DomainBase<Self, Value, TupleStringBasicStringI8>>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_string(
        &self,
        mapper: ArbitraryJsonPrimitiveClosure<string>,
        inner: Ptr<ArbitraryImplString>,
    ) {
        *self.p().cast::<DomainBase<Self, Value, TupleStringBasicStringI8>>().m() = DomainBase::new();
        self.inner.construct(inner);
        self.m().map_function_name = string_view::new();
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<TupleStringBasicStringI8>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_1_65(MapImplMutateClosure::<Self, TupleStringBasicStringI8> {
            this_: self.p(),
            val,
            prng: prng.p(),
            metadata,
            only_shrink: only_shrink.p(),
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleStringBasicStringI8>) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_47(MapImplValidateCorpusValueClosure::<
            Self,
            TupleStringBasicStringI8,
        > {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

pub type MapImplFlag = MapImpl<
    ArbitraryFlagsClosure_2,
    OneOfImplFlag,
    Flags<i32, i32, i32>,
    TupleFlagVariant,
    TupleOneOfImpl<OneOfImplFlag>,
>;

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    MapImpl<
        Mapper,
        Inner0,
        T,
        TupleVariant<variant_3<__traits_2<U, V>, W>>,
        TupleOneOfImpl<Inner0>,
        vector<T, allocator<T>>,
    >
{
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        VectorConstructTransaction<
            TupleVariant<variant_3<__traits_2<U, V>, W>>,
            allocator<TupleVariant<variant_3<__traits_2<U, V>, W>>>,
            vector<
                TupleVariant<variant_3<__traits_2<U, V>, W>>,
                allocator<TupleVariant<variant_3<__traits_2<U, V>, W>>>,
            >,
        >: rt::Destroy,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
        __tuple_leaf<0, Inner0>: ConstructCopy,
    {
        *self
            .p()
            .cast::<DomainBase<
                Self,
                T,
                TupleVariant<variant_3<__traits_2<U, V>, W>>,
                vector<
                    TupleVariant<variant_3<__traits_2<U, V>, W>>,
                    allocator<TupleVariant<variant_3<__traits_2<U, V>, W>>>,
                >,
                vector<T, allocator<T>>,
            >>()
            .m() = DomainBase::<
            MapImpl<
                Mapper,
                Inner0,
                T,
                TupleVariant<variant_3<__traits_2<U, V>, W>>,
                TupleOneOfImpl<Inner0>,
                vector<T, allocator<T>>,
            >,
            T,
            TupleVariant<variant_3<__traits_2<U, V>, W>>,
            vector<
                TupleVariant<variant_3<__traits_2<U, V>, W>>,
                allocator<TupleVariant<variant_3<__traits_2<U, V>, W>>>,
            >,
            vector<T, allocator<T>>,
        >::new_copy_domain_base_2(other.cast());
        self.inner.construct_copy(other.inner.p());
        self.m().map_function_name = other.map_function_name;
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::NewMove,
        __tuple_leaf<0, Inner0>: ConstructMove,
    {
        *self
            .p()
            .cast::<DomainBase<
                Self,
                T,
                TupleVariant<variant_3<__traits_2<U, V>, W>>,
                vector<
                    TupleVariant<variant_3<__traits_2<U, V>, W>>,
                    allocator<TupleVariant<variant_3<__traits_2<U, V>, W>>>,
                >,
                vector<T, allocator<T>>,
            >>()
            .m() = DomainBase::<
            MapImpl<
                Mapper,
                Inner0,
                T,
                TupleVariant<variant_3<__traits_2<U, V>, W>>,
                TupleOneOfImpl<Inner0>,
                vector<T, allocator<T>>,
            >,
            T,
            TupleVariant<variant_3<__traits_2<U, V>, W>>,
            vector<
                TupleVariant<variant_3<__traits_2<U, V>, W>>,
                allocator<TupleVariant<variant_3<__traits_2<U, V>, W>>>,
            >,
            vector<T, allocator<T>>,
        >::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
        self.m().map_function_name = other.map_function_name;
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Destroy,
        __tuple_leaf<0, Inner0>: tuple::Destroy<()>,
    {
        self.inner.destroy();
        DomainBase::<
            MapImpl<
                Mapper,
                Inner0,
                T,
                TupleVariant<variant_3<__traits_2<U, V>, W>>,
                TupleOneOfImpl<Inner0>,
                vector<T, allocator<T>>,
            >,
            T,
            TupleVariant<variant_3<__traits_2<U, V>, W>>,
            vector<
                TupleVariant<variant_3<__traits_2<U, V>, W>>,
                allocator<TupleVariant<variant_3<__traits_2<U, V>, W>>>,
            >,
            vector<T, allocator<T>>,
        >::destroy_2(self);
    }

    #[inline]
    pub unsafe fn construct_one_of_impl(&self, mapper: Mapper, inner: Ptr<Inner0>)
    where
        DomainModel<Self, T>: rt::Destroy + domain_base::Construct<Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
        __tuple_leaf<0, Inner0>: tuple::Construct<Inner0>,
    {
        *self
            .p()
            .cast::<DomainBase<
                Self,
                T,
                TupleVariant<variant_3<__traits_2<U, V>, W>>,
                vector<
                    TupleVariant<variant_3<__traits_2<U, V>, W>>,
                    allocator<TupleVariant<variant_3<__traits_2<U, V>, W>>>,
                >,
                vector<T, allocator<T>>,
            >>()
            .m() = DomainBase::<
            MapImpl<
                Mapper,
                Inner0,
                T,
                TupleVariant<variant_3<__traits_2<U, V>, W>>,
                TupleOneOfImpl<Inner0>,
                vector<T, allocator<T>>,
            >,
            T,
            TupleVariant<variant_3<__traits_2<U, V>, W>>,
            vector<
                TupleVariant<variant_3<__traits_2<U, V>, W>>,
                allocator<TupleVariant<variant_3<__traits_2<U, V>, W>>>,
            >,
            vector<T, allocator<T>>,
        >::new();
        self.inner.construct(inner);
        self.m().map_function_name = string_view::new();
    }
}

pub type MapImplI8 = MapImpl<
    ArbitraryBytesClosure<u8>,
    InRangeImpl<i8>,
    u8,
    TupleI8,
    TupleInRangeImpl<InRangeImpl<i8>>,
    vector<u8, allocator<u8>>,
>;

pub type MapImplI8_2 =
    MapImpl<ArbitraryBytesClosure<u16>, InRangeImpl<i8>, u16, TupleI8, TupleInRangeImpl<InRangeImpl<i8>>>;

impl<Mapper: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    MapImpl<Mapper, InRangeImpl<T>, U, V, TupleInRangeImpl<InRangeImpl<T>>, W>
{
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        VectorConstructTransaction<V, allocator<V>, vector<V, allocator<V>>>: rt::Destroy,
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        Ptr<V>: ConstructAtChunkSourceChunk<V, Ptr<V>, 0, 0, false>,
        __policy_func<unsafe fn(*mut W, *const __policy_storage)>: NewCopy,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    {
        *self.p().cast::<DomainBase<Self, U, V, vector<V, allocator<V>>, W>>().m() =
            DomainBase::<
                MapImpl<Mapper, InRangeImpl<T>, U, V, TupleInRangeImpl<InRangeImpl<T>>, W>,
                U,
                V,
                vector<V, allocator<V>>,
                W,
            >::new_copy_domain_base_2(other.cast());
        self.inner.construct_copy(other.inner.p());
        self.m().map_function_name = other.map_function_name;
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        __policy_func<unsafe fn(*mut W, *const __policy_storage)>: functional::NewMove,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::NewMove,
    {
        *self.p().cast::<DomainBase<Self, U, V, vector<V, allocator<V>>, W>>().m() = DomainBase::<
            MapImpl<Mapper, InRangeImpl<T>, U, V, TupleInRangeImpl<InRangeImpl<T>>, W>,
            U,
            V,
            vector<V, allocator<V>>,
            W,
        >::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
        self.m().map_function_name = other.map_function_name;
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*mut W, *const __policy_storage)>: Destroy,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Destroy,
    {
        self.inner.destroy();
        DomainBase::<
            MapImpl<Mapper, InRangeImpl<T>, U, V, TupleInRangeImpl<InRangeImpl<T>>, W>,
            U,
            V,
            vector<V, allocator<V>>,
            W,
        >::destroy_2(self);
    }

    #[inline]
    pub unsafe fn construct_in_range_impl(&self, mapper: Mapper, inner: Ptr<InRangeImpl<T>>)
    where
        DomainModel<Self, U>: rt::Destroy + domain_base::Construct<Self>,
        __policy_func<unsafe fn(*mut W, *const __policy_storage)>: functional::New,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::NewMove,
    {
        *self.p().cast::<DomainBase<Self, U, V, vector<V, allocator<V>>, W>>().m() = DomainBase::<
            MapImpl<Mapper, InRangeImpl<T>, U, V, TupleInRangeImpl<InRangeImpl<T>>, W>,
            U,
            V,
            vector<V, allocator<V>>,
            W,
        >::new();
        self.inner.construct(inner);
        self.m().map_function_name = string_view::new();
    }
}

pub type MapImplI8InRangeImpl = MapImpl<
    ArbitraryBytesClosure<u8>,
    OneOfImplI8,
    u8,
    TupleI8Variant,
    TupleOneOfImpl<OneOfImplI8>,
    vector<u8, allocator<u8>>,
>;

pub type MapImplI8InRangeImpl_2 =
    MapImpl<ArbitraryBytesClosure<u16>, OneOfImplI8, u16, TupleI8Variant, TupleOneOfImpl<OneOfImplI8>>;

pub type MapImplI32 = MapImpl<
    ArbitraryBinopStructureClosure,
    InRangeImpl<i32>,
    bool,
    tuple_1_2,
    TupleInRangeImpl<InRangeImpl<i32>>,
    VectorBool,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImplWasmOpcode {
    pub base: DomainBaseExtMulPairwiseTreeClosure,
    pub mapper: ExtMulPairwiseTreeClosure,
    pub inner: tuple_13<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>,
    pub map_function_name: string_view,
}

rt::derives!(MapImplWasmOpcode, base: DomainBaseExtMulPairwiseTreeClosure);

impl MapImplWasmOpcode {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseExtMulPairwiseTreeClosure>().m() =
            DomainBaseExtMulPairwiseTreeClosure::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
        self.m().map_function_name = other.map_function_name;
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseExtMulPairwiseTreeClosure>().m() =
            DomainBaseExtMulPairwiseTreeClosure::new_copy(other.cast());
        self.inner.construct_copy(other.inner.p());
        self.m().map_function_name = other.map_function_name;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        DomainBaseExtMulPairwiseTreeClosure::destroy_2(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        mapper: ExtMulPairwiseTreeClosure,
        inner: Ptr<ElementOfImplWasmOpcode>,
        inner_2: Ptr<ElementOfImplWasmOpcode>,
        inner_3: Ptr<InRangeImpl<u8>>,
        inner_4: Ptr<InRangeImpl<u8>>,
        inner_5: Ptr<ElementOfImplWasmOpcode>,
        inner_6: Ptr<ElementOfImplWasmOpcode>,
        inner_7: Ptr<InRangeImpl<u8>>,
        inner_8: Ptr<InRangeImpl<u8>>,
        inner_9: Ptr<ElementOfImplWasmOpcode>,
        inner_10: Ptr<InRangeImpl<u8>>,
        inner_11: Ptr<ArbitraryImplBool>,
        inner_12: Ptr<ElementOfImplWasmOpcode>,
        inner_13: Ptr<ArbitraryImplBool>,
    ) {
        *self.p().cast::<DomainBaseExtMulPairwiseTreeClosure>().m() = DomainBaseExtMulPairwiseTreeClosure::new();
        self.inner.construct(
            inner, inner_2, inner_3, inner_4, inner_5, inner_6, inner_7, inner_8, inner_9, inner_10, inner_11,
            inner_12, inner_13,
        );
        self.m().map_function_name = string_view::new();
    }

    #[inline]
    pub unsafe fn init(&self, mut prng: BitGenRef) -> tuple_13<ElementOfImplCorpusType, u8, bool> {
        let seed = self.maybe_get_random_seed_bit_gen_ref(prng);
        if seed.to_bool_3() {
            return *seed.deref_mut_3();
        }
        apply_wasm_opcode_element_of_impl_3(Ptr::to(&mut MapImplInitClosureU8 { prng: prng.p() }), self.inner.p())
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<tuple_13<ElementOfImplCorpusType, u8, bool>>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) {
        apply_index_13(MapImplMutateClosureWasmOpcode {
            this_: self.p(),
            val,
            prng: prng.p(),
            metadata,
            only_shrink: only_shrink.p(),
        });
    }

    #[inline]
    pub unsafe fn get_value(&self, v: Ptr<tuple_13<ElementOfImplCorpusType, u8, bool>>) -> FuzzExtMulPairwiseTree {
        apply_index_13_2(MapImplGetValueClosureWasmOpcode { this_: self.p(), v })
    }

    #[inline]
    pub unsafe fn from_value(&self, p1: Ptr<FuzzExtMulPairwiseTree>) -> OptionalElementOfImplCorpusTypeTupleU8U8 {
        OptionalElementOfImplCorpusTypeTupleU8U8::from_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> MappedPrinterExtMulPairwiseTreeClosure {
        MappedPrinterExtMulPairwiseTreeClosure {
            mapper: self.mapper.p(),
            inner: self.inner.p(),
            map_fn_name: self.map_function_name,
        }
    }

    #[inline]
    pub unsafe fn parse_corpus(&self, obj: Ptr<IRObject>) -> OptionalElementOfImplCorpusTypeTupleU8U8 {
        parse_with_domain_tuple_2::<_, _, 13>(self.inner.p(), obj, 0)
    }

    #[inline]
    pub unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<tuple_13<ElementOfImplCorpusType, u8, bool>>) {
        serialize_with_domain_tuple::<_, _, 13>(ret, self.inner.p(), v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        &self,
        ret: Ptr<Status>,
        corpus_value: Ptr<tuple_13<ElementOfImplCorpusType, u8, bool>>,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_13(MapImplValidateCorpusValueClosureWasmOpcode { result: ret, this_: self.p(), corpus_value });
        core::mem::forget(_result);
    }
}

pub type MapImplNumType = MapImpl<
    ConstructorOfClosureValType<AggregateOfImpl_2>,
    AggregateOfImpl_2,
    ValType,
    TupleTuple<tuple_1_3>,
    TupleAggregateOfImpl<AggregateOfImpl_2>,
>;

impl MapImplNumType {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, ValType, TupleTuple<tuple_1_3>>>().m() = DomainBase::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
        self.m().map_function_name = other.map_function_name;
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, ValType, TupleTuple<tuple_1_3>>>().m() =
            DomainBase::new_copy_domain_base_2(other.cast());
        self.inner.construct_copy(other.inner.p());
        self.m().map_function_name = other.map_function_name;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        <DomainBase<Self, ValType, TupleTuple<tuple_1_3>>>::destroy_2(self);
    }

    #[inline]
    pub unsafe fn construct_with_map_function_name(
        &self,
        map_function_name: string_view,
        mapper: ConstructorOfClosureValType<AggregateOfImpl_2>,
        inner: Ptr<AggregateOfImpl_2>,
    ) {
        *self.p().cast::<DomainBase<Self, ValType, TupleTuple<tuple_1_3>>>().m() = DomainBase::new();
        self.inner.construct(inner);
        self.m().map_function_name = map_function_name;
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<TupleTuple<tuple_1_3>>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_1_68(MapImplMutateClosure::<Self, TupleTuple<tuple_1_3>> {
            this_: self.p(),
            val,
            prng: prng.p(),
            metadata,
            only_shrink: only_shrink.p(),
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleTuple<tuple_1_3>>) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_50(MapImplValidateCorpusValueClosure::<
            Self,
            TupleTuple<tuple_1_3>,
        > {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImplConstructorOfClosure<
    Inner0,
    Inner1,
    Inner2,
    T,
    U = variant_2<
        8,
        __copy_assignment<
            __traits_3<
                TupleListList<
                    list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
                >,
                TupleList<
                    list<
                        TupleElementOfImplCorpusTypeVariantVariant,
                        allocator<TupleElementOfImplCorpusTypeVariantVariant>,
                    >,
                >,
                TupleElementOfImplCorpusTypeTuple,
            >,
            __copy_constructor<
                __traits_3<
                    TupleListList<
                        list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
                    >,
                    TupleList<
                        list<
                            TupleElementOfImplCorpusTypeVariantVariant,
                            allocator<TupleElementOfImplCorpusTypeVariantVariant>,
                        >,
                    >,
                    TupleElementOfImplCorpusTypeTuple,
                >,
                UnionAvailable_2<
                    9,
                    0,
                    TupleListList<
                        list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
                    >,
                    UnionAvailable<
                        UnionAvailable_3<2, TupleElementOfImplCorpusTypeTuple, 3>,
                        1,
                        TupleList<
                            list<
                                TupleElementOfImplCorpusTypeVariantVariant,
                                allocator<TupleElementOfImplCorpusTypeVariantVariant>,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >,
    V = ElementOfImplCorpusType,
    W = tuple_1_2,
> {
    pub base: DomainBase<MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>, T, tuple::tuple<U, V, W>>,
    pub mapper: ConstructorOfClosure<T, Inner0, Inner1, Inner2>,
    pub inner: tuple::tuple<Inner0, Inner1, Inner2>,
    pub map_function_name: string_view,
    pub _of: PhantomData<(T, U, V, W)>,
}

rt::derives!([Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy] MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>, base: DomainBase<MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>, T, tuple::tuple<U, V, W>>);

pub type MapImplI32InRangeImpl =
    MapImplConstructorOfClosure<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32, FuzzBinopOp, i32, i32>;

impl MapImplI32InRangeImpl {
    #[inline]
    pub unsafe fn construct_copy_constructor_of_closure(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseConstructorOfClosure>().m() =
            DomainBaseConstructorOfClosure::new_copy_domain_base_2(other.cast());
        self.inner.construct_copy(other.inner.p());
        self.m().map_function_name = other.map_function_name;
    }
}

impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>
{
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::NewMove,
        __tuple_impl_3<Inner0, Inner1, Inner2>: ConstructMoveUsize,
    {
        *self.p().cast::<DomainBase<Self, T, tuple::tuple<U, V, W>>>().m() = <DomainBase<
            MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>,
            T,
            tuple::tuple<U, V, W>,
        >>::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
        self.m().map_function_name = other.map_function_name;
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        __tuple_impl_3<Inner0, Inner1, Inner2>: Destroy_2,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Destroy,
    {
        self.inner.destroy();
        <DomainBase<MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>, T, tuple::tuple<U, V, W>>>::destroy_2(self);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        VectorConstructTransaction<
            tuple::tuple<U, V, W>,
            allocator<tuple::tuple<U, V, W>>,
            vector<tuple::tuple<U, V, W>, allocator<tuple::tuple<U, V, W>>>,
        >: rt::Destroy,
        Ptr<tuple::tuple<U, V, W>>:
            ConstructAtChunkSourceChunk<Ptr<tuple::tuple<U, V, W>>, Ptr<tuple::tuple<U, V, W>>, 0, 0, false>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
        __tuple_impl_3<Inner0, Inner1, Inner2>: ConstructCopyUsize,
    {
        *self.p().cast::<DomainBase<Self, T, tuple::tuple<U, V, W>>>().m() = <DomainBase<
            MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>,
            T,
            tuple::tuple<U, V, W>,
        >>::new_copy(other.cast());
        self.inner.construct_copy(other.inner.p());
        self.m().map_function_name = other.map_function_name;
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        map_function_name: string_view,
        mapper: ConstructorOfClosure<T, Inner0, Inner1, Inner2>,
        inner: Ptr<Inner0>,
        inner_2: Ptr<Inner1>,
        inner_3: Ptr<Inner2>,
    ) where
        DomainModel<Self, T>: rt::Destroy + domain_base::Construct<Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
        __tuple_impl_3<Inner0, Inner1, Inner2>: ConstructForwardArgs<Ptr<Inner0>, Ptr<Inner1>, Inner2, Inner0>,
    {
        *self.p().cast::<DomainBase<Self, T, tuple::tuple<U, V, W>>>().m() = <DomainBase<
            MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>,
            T,
            tuple::tuple<U, V, W>,
        >>::new();
        self.inner.construct_with_3_values::<Inner0, Ptr<Inner0>, Ptr<Inner1>>(inner, inner_2, inner_3);
        self.m().map_function_name = map_function_name;
    }

    #[inline]
    pub unsafe fn init<const N: usize>(&self, mut prng: BitGenRef) -> tuple::tuple<U, V, W>
    where
        DomainBase<Self, T, tuple::tuple<U, V, W>>: MaybeGetRandomSeed<tuple::tuple<U, V, W>>,
        optional<
            tuple::tuple<U, V, W>,
            OptionalMoveBaseTrue<tuple::tuple<U, V, W>, __optional_copy_base<tuple::tuple<U, V, W>>>,
        >: ToBool + Deref<tuple::tuple<U, V, W>>,
        MapImplInitClosure_2<ConstructorOfClosure<T, Inner0, Inner1, Inner2>, Inner0, Inner1, Inner2>:
            CallWith3Inner<Inner0, Inner1, Inner2, U, V, W>,
    {
        let seed = <DomainBase<Self, T, tuple::tuple<U, V, W>> as MaybeGetRandomSeed<tuple::tuple<U, V, W>>>::maybe_get_random_seed(self, prng);
        if <optional<
            tuple::tuple<U, V, W>,
            OptionalMoveBaseTrue<tuple::tuple<U, V, W>, __optional_copy_base<tuple::tuple<U, V, W>>>,
        > as ToBool>::to_bool(&seed)
        {
            return *<optional<
                tuple::tuple<U, V, W>,
                OptionalMoveBaseTrue<tuple::tuple<U, V, W>, __optional_copy_base<tuple::tuple<U, V, W>>>,
            > as Deref<tuple::tuple<U, V, W>>>::deref(&seed);
        }
        apply_init_closure::<_, _, _, _, _, _, _, N>(
            Ptr::to(&mut MapImplInitClosure_2::<
                ConstructorOfClosure<T, Inner0, Inner1, Inner2>,
                Inner0,
                Inner1,
                Inner2,
            > {
                prng: prng.p(),
                _of: PhantomData,
            }),
            self.inner.p(),
        )
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<tuple::tuple<U, V, W>>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) where
        MapImplMutateClosure<Self, tuple::tuple<U, V, W>>: CallWith2Values_5,
    {
        apply_index_3(MapImplMutateClosure::<
            MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>,
            tuple::tuple<U, V, W>,
        > {
            this_: self.p(),
            val,
            prng: prng.p(),
            metadata,
            only_shrink: only_shrink.p(),
        });
    }

    #[inline]
    pub unsafe fn get_value(&self, v: Ptr<tuple::tuple<U, V, W>>) -> T
    where
        MapImplGetValueClosure<Self, tuple::tuple<U, V, W>>: CallWith2Values_8<T>,
    {
        apply_index_3_3(MapImplGetValueClosure::<
            MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>,
            tuple::tuple<U, V, W>,
        > {
            this_: self.p(),
            v,
        })
    }

    #[inline]
    pub unsafe fn from_value(
        &self,
        p1: Ptr<T>,
    ) -> optional<
        tuple::tuple<U, V, W>,
        OptionalMoveBaseTrue<tuple::tuple<U, V, W>, __optional_copy_base<tuple::tuple<U, V, W>>>,
    > {
        optional::from_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn get_printer(
        &self,
    ) -> MappedPrinter<ConstructorOfClosure<T, Inner0, Inner1, Inner2>, tuple::tuple<Inner0, Inner1, Inner2>> {
        MappedPrinter::<ConstructorOfClosure<T, Inner0, Inner1, Inner2>, tuple::tuple<Inner0, Inner1, Inner2>> {
            mapper: self.mapper.p(),
            inner: self.inner.p(),
            map_fn_name: self.map_function_name,
        }
    }

    #[inline]
    pub unsafe fn parse_corpus(
        &self,
        obj: Ptr<IRObject>,
    ) -> optional<
        tuple::tuple<U, V, W>,
        OptionalMoveBaseTrue<tuple::tuple<U, V, W>, __optional_copy_base<tuple::tuple<U, V, W>>>,
    >
    where
        ParseWithDomainTupleClosure<tuple::tuple<Inner0, Inner1, Inner2>>: CallWith2Values_16<U, V, W>,
    {
        parse_with_domain_tuple_2::<_, _, 3>(self.inner.p(), obj, 0)
    }

    #[inline]
    pub unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<tuple::tuple<U, V, W>>)
    where
        SerializeWithDomainTupleClosure<tuple::tuple<Inner0, Inner1, Inner2>, tuple::tuple<U, V, W>>: CallWith2Values_3,
    {
        serialize_with_domain_tuple::<_, _, 3>(ret, self.inner.p(), v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<tuple::tuple<U, V, W>>)
    where
        MapImplValidateCorpusValueClosure<Self, tuple::tuple<U, V, W>>: CallWith2Values_9,
    {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_3(MapImplValidateCorpusValueClosure::<
            MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>,
            tuple::tuple<U, V, W>,
        > {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

pub type MapImplSharedFlag = MapImplConstructorOfClosure<
    VariantOfImplGenericKind,
    ElementOfImpl<SharedFlag>,
    ElementOfImpl<Nullability>,
    RefType,
    variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
>;

pub type MapImplBoolArbitraryImpl = MapImplConstructorOfClosure<
    VariantOfImplFunctionType,
    ArbitraryImplBool,
    OneOfImplU32,
    SubType,
    VariantElementOfImplCorpusType,
    bool,
    variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

impl MapImplBoolArbitraryImpl {
    #[inline]
    pub unsafe fn destroy_constructor_of_closure(&self) {
        self.inner.destroy();
        <DomainBase<Self, SubType, TupleElementOfImplCorpusTypeVariantList>>::destroy(self);
    }

    #[inline]
    pub unsafe fn init_constructor_of_closure(
        &self,
        ret: Ptr<TupleElementOfImplCorpusTypeVariantList>,
        mut prng: BitGenRef,
    ) {
        {
            rt::object!(OptionalTupleVariantList_2, seed => <DomainBase<Self, SubType, TupleElementOfImplCorpusTypeVariantList>>::maybe_get_random_seed(self, seed, prng));
            if seed.to_bool_2() {
                ret.construct_copy((*seed).deref_mut_2());
                return;
            }
        }
        apply_move_5(ret, Ptr::to(&mut MapImplInitClosureU32 { prng: prng.p(), _of: PhantomData }), self.inner.p());
    }

    #[inline]
    pub unsafe fn get_value_constructor_of_closure(
        &self,
        ret: Ptr<SubType>,
        v: Ptr<TupleElementOfImplCorpusTypeVariantList>,
    ) {
        apply_index_3_2(
            ret,
            MapImplGetValueClosure::<Self, TupleElementOfImplCorpusTypeVariantList> { this_: self.p(), v },
        );
    }

    #[inline]
    pub unsafe fn from_value_constructor_of_closure(&self, ret: Ptr<OptionalTupleVariantList_2>, p1: Ptr<SubType>) {
        *ret.m() = OptionalTupleVariantList_2::from_nullopt_t(NULLOPT);
    }

    #[inline]
    pub unsafe fn parse_corpus_constructor_of_closure(&self, ret: Ptr<OptionalTupleVariantList_2>, obj: Ptr<IRObject>) {
        parse_with_domain_tuple::<_, _, 3, _, _, _>(ret, self.inner.p(), obj, 0);
    }
}

pub type MapImplNumTypeVariant = MapImpl<
    ConstructorOfClosureValType<VariantOfImplNumType>,
    VariantOfImplNumType,
    ValType,
    TupleElementOfImplCorpusTypeVariant,
    TupleNumTypeVariant,
>;

impl MapImplNumTypeVariant {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, ValType, TupleElementOfImplCorpusTypeVariant>>().m() =
            DomainBase::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
        self.m().map_function_name = other.map_function_name;
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, ValType, TupleElementOfImplCorpusTypeVariant>>().m() =
            DomainBase::new_copy(other.cast());
        self.inner.construct_copy(other.inner.p());
        self.m().map_function_name = other.map_function_name;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        <DomainBase<Self, ValType, TupleElementOfImplCorpusTypeVariant>>::destroy_2(self);
    }

    #[inline]
    pub unsafe fn construct_with_map_function_name(
        &self,
        map_function_name: string_view,
        mapper: ConstructorOfClosureValType<VariantOfImplNumType>,
        inner: Ptr<VariantOfImplNumType>,
    ) {
        *self.p().cast::<DomainBase<Self, ValType, TupleElementOfImplCorpusTypeVariant>>().m() = DomainBase::new();
        self.inner.construct(inner);
        self.m().map_function_name = map_function_name;
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<TupleElementOfImplCorpusTypeVariant>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_1_70(MapImplMutateClosure::<Self, TupleElementOfImplCorpusTypeVariant> {
            this_: self.p(),
            val,
            prng: prng.p(),
            metadata,
            only_shrink: only_shrink.p(),
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        &self,
        ret: Ptr<Status>,
        corpus_value: Ptr<TupleElementOfImplCorpusTypeVariant>,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_52(MapImplValidateCorpusValueClosure::<
            Self,
            TupleElementOfImplCorpusTypeVariant,
        > {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

pub type MapImplStringMap = MapImpl<
    Option<unsafe fn(*mut Value, *const MapValueString)>,
    AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>,
    Value,
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
    TupleStringMap,
>;

impl MapImplStringMap {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseFnString>().m() = DomainBaseFnString::new_move(other.cast());
        self.m().mapper = other.mapper;
        self.inner.construct_move(other.inner.p());
        self.m().map_function_name = other.map_function_name;
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseFnString>().m() = DomainBaseFnString::new_copy(other.cast());
        self.m().mapper = other.mapper;
        self.inner.construct_copy(other.inner.p());
        self.m().map_function_name = other.map_function_name;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        DomainBaseFnString::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        mapper: Option<unsafe fn(*mut Value, *const MapValueString)>,
        inner: Ptr<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>,
    ) {
        *self.p().cast::<DomainBaseFnString>().m() = DomainBaseFnString::new();
        self.m().mapper = mapper;
        self.inner.construct(inner);
        self.m().map_function_name = string_view::new();
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_1_69(MapImplMutateClosureString {
            this_: self.p(),
            val,
            prng: prng.p(),
            metadata,
            only_shrink: only_shrink.p(),
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        &self,
        ret: Ptr<Status>,
        corpus_value: Ptr<
            TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
        >,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_51(MapImplValidateCorpusValueClosureString {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

pub type MapImplValueVector = MapImpl<
    Option<unsafe fn(*mut Value, *const vector<Value, allocator<Value>>)>,
    SequenceContainerOfImplValue,
    Value,
    TupleList<list<CopyableAny, allocator<CopyableAny>>>,
    TupleVector<SequenceContainerOfImplValue>,
>;

impl MapImplValueVector {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseFnCopyableAny>().m() = DomainBaseFnCopyableAny::new_copy(other.cast());
        self.m().mapper = other.mapper;
        self.inner.construct_copy(other.inner.p());
        self.m().map_function_name = other.map_function_name;
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseFnCopyableAny>().m() = DomainBaseFnCopyableAny::new_move(other.cast());
        self.m().mapper = other.mapper;
        self.inner.construct_move(other.inner.p());
        self.m().map_function_name = other.map_function_name;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        DomainBaseFnCopyableAny::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        mapper: Option<unsafe fn(*mut Value, *const vector<Value, allocator<Value>>)>,
        inner: Ptr<SequenceContainerOfImplValue>,
    ) {
        *self.p().cast::<DomainBaseFnCopyableAny>().m() = DomainBaseFnCopyableAny::new();
        self.m().mapper = mapper;
        self.inner.construct(inner);
        self.m().map_function_name = string_view::new();
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<TupleList<list<CopyableAny, allocator<CopyableAny>>>>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_1_63(MapImplMutateClosureValue {
            this_: self.p(),
            val,
            prng: prng.p(),
            metadata,
            only_shrink: only_shrink.p(),
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        &self,
        ret: Ptr<Status>,
        corpus_value: Ptr<TupleList<list<CopyableAny, allocator<CopyableAny>>>>,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_45(MapImplValidateCorpusValueClosureValue {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

pub type MapImplValue =
    MapImpl<Option<unsafe fn(*mut string, *const Value)>, Domain<Value>, string, TupleCopyableAny, TupleValueDomain>;

impl MapImplValue {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, string, TupleCopyableAny>>().m() = DomainBase::new_move(other.cast());
        self.m().mapper = other.mapper;
        self.inner.construct_move(other.inner.p());
        self.m().map_function_name = other.map_function_name;
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, string, TupleCopyableAny>>().m() = DomainBase::new_copy(other.cast());
        self.m().mapper = other.mapper;
        self.inner.construct_copy(other.inner.p());
        self.m().map_function_name = other.map_function_name;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        <DomainBase<Self, string, TupleCopyableAny>>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, mapper: Option<unsafe fn(*mut string, *const Value)>, inner: Ptr<Domain<Value>>) {
        *self.p().cast::<DomainBase<Self, string, TupleCopyableAny>>().m() = DomainBase::new();
        self.m().mapper = mapper;
        self.inner.construct(inner);
        self.m().map_function_name = string_view::new();
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<TupleCopyableAny>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_1_60(MapImplMutateClosure::<Self, TupleCopyableAny> {
            this_: self.p(),
            val,
            prng: prng.p(),
            metadata,
            only_shrink: only_shrink.p(),
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleCopyableAny>) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_42(MapImplValidateCorpusValueClosure::<Self, TupleCopyableAny> {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

pub trait NewMove: Sized {
    unsafe fn new_move(other: Ptr<Self>) -> Self;
}

rt::forward!(MapImplBool as Destroy_4: destroy(&self) = Self::destroy);
rt::forward!(MapImplF64 as Destroy_4: destroy(&self) = Self::destroy);
rt::forward!(MapImplStringBasicString as Destroy_4: destroy(&self) = Self::destroy);

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy, W: Copy> ConstructCopyArbitraryFlagsClosure
    for MapImpl<
        Mapper,
        Inner0,
        T,
        TupleVariant<variant_3<__traits_2<U, V>, W>>,
        TupleOneOfImpl<Inner0>,
        vector<T, allocator<T>>,
    >
where
    VectorConstructTransaction<
        TupleVariant<variant_3<__traits_2<U, V>, W>>,
        allocator<TupleVariant<variant_3<__traits_2<U, V>, W>>>,
        vector<TupleVariant<variant_3<__traits_2<U, V>, W>>, allocator<TupleVariant<variant_3<__traits_2<U, V>, W>>>>,
    >: rt::Destroy,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    __tuple_leaf<0, Inner0>: ConstructCopy,
{
    #[inline(always)]
    unsafe fn construct_copy(
        &self,
        other: Ptr<
            MapImpl<
                Mapper,
                Inner0,
                T,
                TupleVariant<variant_3<__traits_2<U, V>, W>>,
                TupleOneOfImpl<Inner0>,
                vector<T, allocator<T>>,
            >,
        >,
    ) {
        MapImpl::<
            Mapper,
            Inner0,
            T,
            TupleVariant<variant_3<__traits_2<U, V>, W>>,
            TupleOneOfImpl<Inner0>,
            vector<T, allocator<T>>,
        >::construct_copy(self, other)
    }
}

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>
    for MapImpl<
        Mapper,
        Inner0,
        T,
        TupleVariant<variant_3<__traits_2<U, V>, W>>,
        TupleOneOfImpl<Inner0>,
        vector<T, allocator<T>>,
    >
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::NewMove,
    __tuple_leaf<0, Inner0>: ConstructMove,
{
    #[inline(always)]
    unsafe fn ctor(
        &self,
        other: Ptr<
            MapImpl<
                Mapper,
                Inner0,
                T,
                TupleVariant<variant_3<__traits_2<U, V>, W>>,
                TupleOneOfImpl<Inner0>,
                vector<T, allocator<T>>,
            >,
        >,
    ) {
        MapImpl::<
            Mapper,
            Inner0,
            T,
            TupleVariant<variant_3<__traits_2<U, V>, W>>,
            TupleOneOfImpl<Inner0>,
            vector<T, allocator<T>>,
        >::construct_move(self, other)
    }
}

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy, W: Copy> Destroy_4
    for MapImpl<
        Mapper,
        Inner0,
        T,
        TupleVariant<variant_3<__traits_2<U, V>, W>>,
        TupleOneOfImpl<Inner0>,
        vector<T, allocator<T>>,
    >
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Destroy,
    __tuple_leaf<0, Inner0>: tuple::Destroy<()>,
{
    #[inline(always)]
    unsafe fn destroy(&self) {
        MapImpl::<
            Mapper,
            Inner0,
            T,
            TupleVariant<variant_3<__traits_2<U, V>, W>>,
            TupleOneOfImpl<Inner0>,
            vector<T, allocator<T>>,
        >::destroy(self)
    }
}

impl<Mapper: Copy, T: Copy, U: Copy, V: Copy, W: Copy> ConstructCopyArbitraryFlagsClosure
    for MapImpl<Mapper, InRangeImpl<T>, U, V, TupleInRangeImpl<InRangeImpl<T>>, W>
where
    VectorConstructTransaction<V, allocator<V>, vector<V, allocator<V>>>: rt::Destroy,
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    Ptr<V>: ConstructAtChunkSourceChunk<V, Ptr<V>, 0, 0, false>,
    __policy_func<unsafe fn(*mut W, *const __policy_storage)>: NewCopy,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
{
    #[inline(always)]
    unsafe fn construct_copy(
        &self,
        other: Ptr<MapImpl<Mapper, InRangeImpl<T>, U, V, TupleInRangeImpl<InRangeImpl<T>>, W>>,
    ) {
        MapImpl::<Mapper, InRangeImpl<T>, U, V, TupleInRangeImpl<InRangeImpl<T>>, W>::construct_copy(self, other)
    }
}

impl<Mapper: Copy, T: Copy, U: Copy, V: Copy, W: Copy> Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>
    for MapImpl<Mapper, InRangeImpl<T>, U, V, TupleInRangeImpl<InRangeImpl<T>>, W>
where
    __policy_func<unsafe fn(*mut W, *const __policy_storage)>: functional::NewMove,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::NewMove,
{
    #[inline(always)]
    unsafe fn ctor(&self, other: Ptr<MapImpl<Mapper, InRangeImpl<T>, U, V, TupleInRangeImpl<InRangeImpl<T>>, W>>) {
        MapImpl::<Mapper, InRangeImpl<T>, U, V, TupleInRangeImpl<InRangeImpl<T>>, W>::construct_move(self, other)
    }
}

impl<Mapper: Copy, T: Copy, U: Copy, V: Copy, W: Copy> Destroy_4
    for MapImpl<Mapper, InRangeImpl<T>, U, V, TupleInRangeImpl<InRangeImpl<T>>, W>
where
    __policy_func<unsafe fn(*mut W, *const __policy_storage)>: Destroy,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(&self) {
        MapImpl::<Mapper, InRangeImpl<T>, U, V, TupleInRangeImpl<InRangeImpl<T>>, W>::destroy(self)
    }
}

rt::forward!(MapImplNumType as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>: ctor(&self, other: Ptr<MapImplNumType>) = Self::construct_move);
rt::forward!(MapImplNumType as ConstructCopyArbitraryFlagsClosure: construct_copy(&self, other: Ptr<MapImplNumType>) = Self::construct_copy);
rt::forward!(MapImplNumType as Destroy_4: destroy(&self) = Self::destroy);

impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>
    for MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::NewMove,
    __tuple_impl_3<Inner0, Inner1, Inner2>: ConstructMoveUsize,
{
    #[inline(always)]
    unsafe fn ctor(&self, other: Ptr<MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>>) {
        MapImplConstructorOfClosure::<Inner0, Inner1, Inner2, T, U, V, W>::construct_move(self, other)
    }
}

rt::forward!(MapImplI32InRangeImpl as Destroy_5: destroy(&self) = Self::destroy);
rt::forward!(MapImplSharedFlag as Destroy_5: destroy(&self) = Self::destroy);
rt::forward!(MapImplBoolArbitraryImpl as Destroy_5: destroy(&self) = Self::destroy_constructor_of_closure);
rt::forward!(MapImplNumTypeVariant as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>: ctor(&self, other: Ptr<MapImplNumTypeVariant>) = Self::construct_move);
rt::forward!(MapImplNumTypeVariant as ConstructCopyArbitraryFlagsClosure: construct_copy(&self, other: Ptr<MapImplNumTypeVariant>) = Self::construct_copy);
rt::forward!(MapImplNumTypeVariant as Destroy_4: destroy(&self) = Self::destroy);
rt::forward!(MapImplStringMap as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>: ctor(&self, other: Ptr<MapImplStringMap>) = Self::construct_move);
rt::forward!(MapImplStringMap as ConstructCopyArbitraryFlagsClosure: construct_copy(&self, other: Ptr<MapImplStringMap>) = Self::construct_copy);
rt::forward!(MapImplStringMap as Destroy_4: destroy(&self) = Self::destroy);
rt::forward!(MapImplValueVector as ConstructCopyArbitraryFlagsClosure: construct_copy(&self, other: Ptr<MapImplValueVector>) = Self::construct_copy);
rt::forward!(MapImplValueVector as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>: ctor(&self, other: Ptr<MapImplValueVector>) = Self::construct_move);
rt::forward!(MapImplValueVector as Destroy_4: destroy(&self) = Self::destroy);
rt::forward!(MapImplValue as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>: ctor(&self, other: Ptr<MapImplValue>) = Self::construct_move);
rt::forward!(MapImplValue as ConstructCopyArbitraryFlagsClosure: construct_copy(&self, other: Ptr<MapImplValue>) = Self::construct_copy);
rt::forward!(MapImplValue as Destroy_4: destroy(&self) = Self::destroy);

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy, W: Copy> MapImpl<Mapper, Inner0, T, U, V, W> {
    #[inline]
    pub unsafe fn init(&self, mut prng: BitGenRef) -> U
    where
        DomainBase<Self, T, U, vector<U, allocator<U>>, W>: MaybeGetRandomSeed<U>,
        optional<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>: ToBool + Deref<U>,
        MapImplInitClosure<Mapper, Inner0>: CallWithInner<Inner0, U>,
        Ptr<V>: Get<Inner0, Inner0>,
    {
        let seed = <DomainBase<Self, T, U, vector<U, allocator<U>>, W> as MaybeGetRandomSeed<U>>::maybe_get_random_seed(
            self, prng,
        );
        if <optional<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>> as ToBool>::to_bool(&seed) {
            return *<optional<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>> as Deref<U>>::deref(&seed);
        }
        apply::<_, _, _, _, Inner0, (), _>(
            Ptr::to(&mut MapImplInitClosure::<Mapper, Inner0> { prng: prng.p(), _of: PhantomData }),
            self.inner.p(),
        )
    }

    #[inline]
    pub unsafe fn get_value(&self, v: Ptr<U>) -> T
    where
        MapImplGetValueClosure<Self, U>: Call_4<T>,
    {
        apply_index_1(MapImplGetValueClosure::<MapImpl<Mapper, Inner0, T, U, V, W>, U> { this_: self.p(), v })
    }

    #[inline]
    pub unsafe fn from_value(&self, p1: Ptr<T>) -> optional<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>> {
        optional::from_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> MappedPrinter<Mapper, V> {
        MappedPrinter::<Mapper, V> {
            mapper: self.mapper.p(),
            inner: self.inner.p(),
            map_fn_name: self.map_function_name,
        }
    }

    #[inline]
    pub unsafe fn parse_corpus(
        &self,
        obj: Ptr<IRObject>,
    ) -> optional<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>
    where
        ParseWithDomainTupleClosure<V>: Call_2<U>,
    {
        parse_with_domain_tuple_2::<_, _, 1>(self.inner.p(), obj, 0)
    }

    #[inline]
    pub unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<U>)
    where
        Ptr<IRObject>: SerializeWithDomainTuple<V, U>,
    {
        <Ptr<IRObject> as SerializeWithDomainTuple<V, U>>::serialize_with_domain_tuple(ret, self.inner.p(), v);
    }
}

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy> MapImpl<Mapper, Inner0, T, U, V> {
    #[inline]
    pub unsafe fn init_3(&self, ret: Ptr<U>, mut prng: BitGenRef)
    where
        vector<T, allocator<T>>: rt::Destroy,
        optional<U, __optional_move_base<U, __optional_destruct_base<U>>>: rt::Destroy,
        DomainBase<Self, T, U>: WithSeeds<T, Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        Self: HasProbabilityToReturnSeed_4<T, U>,
        U: NewWithZone<Ptr<U>, false, (), (), (), false>,
        MapImplInitClosure<Mapper, Inner0>: CallWithInnerString<U, Inner0>,
        Ptr<V>: Get<Inner0, Inner0>,
    {
        {
            rt::object!(optional<U, __optional_move_base<U, __optional_destruct_base<U>>>, mut seed = self.maybe_get_random_seed_bit_gen_ref_4(prng));
            if seed.to_bool() {
                *ret.m() = <U as NewWithZone<Ptr<U>, false, (), (), (), false>>::new(seed.deref_mut());
                return;
            }
        }
        apply_move_2(
            ret,
            Ptr::to(&mut MapImplInitClosure::<Mapper, Inner0> { prng: prng.p(), _of: PhantomData }),
            self.inner.p(),
        );
    }

    #[inline]
    pub unsafe fn get_value_2<W: Copy>(&self, ret: Ptr<T>, v: Ptr<U>)
    where
        MapImplGetValueClosure<Self, U>: Call_7<T, W>,
    {
        apply_index_1_2::<_, _, W, (), ()>(
            ret,
            MapImplGetValueClosure::<MapImpl<Mapper, Inner0, T, U, V>, U> { this_: self.p(), v },
        );
    }

    #[inline]
    pub unsafe fn from_value_2(
        &self,
        ret: Ptr<optional<U, __optional_move_base<U, __optional_destruct_base<U>>>>,
        p1: Ptr<T>,
    ) {
        *ret.m() = optional::from_nullopt_t(NULLOPT);
    }

    #[inline]
    pub unsafe fn parse_corpus_2<W: Copy, X: Copy, Y: Copy>(
        &self,
        ret: Ptr<optional<U, __optional_move_base<U, __optional_destruct_base<U>>>>,
        obj: Ptr<IRObject>,
    ) where
        ParseWithDomainTupleClosure<V>: Call_10<U, W, X, Y>,
    {
        parse_with_domain_tuple::<_, _, 1, W, X, Y>(ret, self.inner.p(), obj, 0);
    }
}

impl<T: Copy, Inner0: Copy, U: Copy, V: Copy>
    MapImpl<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, TupleList<list<U, allocator<U>>>, V>
{
    #[inline]
    pub unsafe fn init_2(&self, ret: Ptr<TupleList<list<U, allocator<U>>>>, mut prng: BitGenRef)
    where
        optional<
            TupleList<list<U, allocator<U>>>,
            __optional_move_base<
                TupleList<list<U, allocator<U>>>,
                __optional_destruct_base<TupleList<list<U, allocator<U>>>>,
            >,
        >: rt::Destroy,
        __split_buffer<TupleList<list<U, allocator<U>>>>: rt::Destroy,
        __list_imp<U, allocator<U>>: CreateNode<U, U, Ptr<U>> + DeleteNode<U, ()>,
        MapImplInitClosure<Option<unsafe fn(*mut Value, *const T)>, Inner0>:
            CallWithInnerString<TupleList<list<U, allocator<U>>>, Inner0>,
        Ptr<V>: Get<Inner0, Inner0>,
        Self: ValidateCorpusValue<TupleList<list<U, allocator<U>>>>
            + HasProbabilityToReturnSeed<Value, TupleList<list<U, allocator<U>>>>,
    {
        {
            rt::object!(optional<TupleList<list<U, allocator<U>>>, __optional_move_base<TupleList<list<U, allocator<U>>>, __optional_destruct_base<TupleList<list<U, allocator<U>>>>>>, mut seed = self.maybe_get_random_seed(prng));
            if seed.to_bool() {
                ret.construct_copy(seed.deref_mut());
                return;
            }
        }
        apply_move_2(
            ret,
            Ptr::to(&mut MapImplInitClosure::<Option<unsafe fn(*mut Value, *const T)>, Inner0> {
                prng: prng.p(),
                _of: PhantomData,
            }),
            self.inner.p(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImplInitClosure<Mapper, Inner0> {
    pub prng: Ptr<BitGenRef>,
    pub _of: PhantomData<(Mapper, Inner0)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImplInitClosure_2<Mapper, Inner0, Inner1, Inner2> {
    pub prng: Ptr<BitGenRef>,
    pub _of: PhantomData<(Mapper, Inner0, Inner1, Inner2)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImplInitClosureU8 {
    pub prng: Ptr<BitGenRef>,
}

impl MapImplInitClosure<ArbitraryJsonPrimitiveClosure<bool>, ArbitraryImplBool> {
    #[inline]
    pub unsafe fn call(&self, inner: Ptr<ArbitraryImplBool>) -> TupleBool { TupleBool::new(inner.init(*self.prng)) }
}

impl MapImplInitClosure<ArbitraryJsonPrimitiveClosure<f64>, ArbitraryImplF64> {
    #[inline]
    pub unsafe fn call(&self, inner: Ptr<ArbitraryImplF64>) -> TupleF64 { TupleF64::from_value(inner.init(*self.prng)) }
}

impl MapImplInitClosure<ArbitraryJsonPrimitiveClosure<string>, ArbitraryImplString> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<TupleStringBasicStringI8>, inner: Ptr<ArbitraryImplString>) {
        *ret.m() = {
            rt::object!(string, t => SequenceContainerOfImplBaseI8CharTraits::init(&*inner, t, *self.prng));
            TupleStringBasicStringI8::new(t)
        };
    }
}

impl MapImplInitClosure<ArbitraryFlagsClosure_2, OneOfImplFlag> {
    #[inline]
    pub unsafe fn call(&self, inner: Ptr<OneOfImplFlag>) -> TupleFlagVariant {
        TupleFlagVariant::new(inner.init(*self.prng))
    }
}

impl<Mapper: Copy, T: Copy> MapImplInitClosure<Mapper, InRangeImpl<T>> {
    #[inline]
    pub unsafe fn call<U: Copy>(&self, inner: Ptr<InRangeImpl<T>>) -> U
    where
        U: NewWithScopesClosure<T, T>,
        InRangeImpl<T>: Init_2<T>,
    {
        <U as NewWithScopesClosure<T, T>>::new(<InRangeImpl<T> as Init_2<T>>::init(&inner, *self.prng))
    }
}

impl<T: Copy> MapImplInitClosure<ArbitraryBytesClosure<T>, OneOfImplI8> {
    #[inline]
    pub unsafe fn call(&self, inner: Ptr<OneOfImplI8>) -> TupleI8Variant { TupleI8Variant::new(inner.init(*self.prng)) }
}

impl MapImplInitClosureU8 {
    #[inline]
    pub unsafe fn call(
        &self,
        inner: Ptr<ElementOfImplWasmOpcode>,
        inner_2: Ptr<ElementOfImplWasmOpcode>,
        inner_3: Ptr<InRangeImpl<u8>>,
        inner_4: Ptr<InRangeImpl<u8>>,
        inner_5: Ptr<ElementOfImplWasmOpcode>,
        inner_6: Ptr<ElementOfImplWasmOpcode>,
        inner_7: Ptr<InRangeImpl<u8>>,
        inner_8: Ptr<InRangeImpl<u8>>,
        inner_9: Ptr<ElementOfImplWasmOpcode>,
        inner_10: Ptr<InRangeImpl<u8>>,
        inner_11: Ptr<ArbitraryImplBool>,
        inner_12: Ptr<ElementOfImplWasmOpcode>,
        inner_13: Ptr<ArbitraryImplBool>,
    ) -> tuple_13<ElementOfImplCorpusType, u8, bool> {
        tuple_13::<ElementOfImplCorpusType, u8, bool>::new(
            inner.init(*self.prng),
            inner_2.init(*self.prng),
            inner_3.init(*self.prng),
            inner_4.init(*self.prng),
            inner_5.init(*self.prng),
            inner_6.init(*self.prng),
            inner_7.init(*self.prng),
            inner_8.init(*self.prng),
            inner_9.init(*self.prng),
            inner_10.init(*self.prng),
            inner_11.init(*self.prng),
            inner_12.init(*self.prng),
            inner_13.init(*self.prng),
        )
    }
}

impl MapImplInitClosure<ConstructorOfClosureValType<AggregateOfImpl_2>, AggregateOfImpl_2> {
    #[inline]
    pub unsafe fn call(&self, inner: Ptr<AggregateOfImpl_2>) -> TupleTuple<tuple_1_3> {
        TupleTuple::<tuple_1_3>::new(inner.init(*self.prng))
    }
}

impl MapImplInitClosureArbitraryBinopStructureClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        inner: Ptr<InRangeImpl<i32>>,
        inner_2: Ptr<InRangeImpl<i32>>,
        inner_3: Ptr<MapImplI32>,
    ) -> tuple::tuple<i32, i32, tuple_1_2> {
        tuple::tuple::with_3_values_0(inner.init(*self.prng), inner_2.init(*self.prng), inner_3.init(*self.prng))
    }
}

impl MapImplInitClosureNullability {
    #[inline]
    pub unsafe fn call(
        &self,
        inner: Ptr<VariantOfImplGenericKind>,
        inner_2: Ptr<ElementOfImpl<SharedFlag>>,
        inner_3: Ptr<ElementOfImpl<Nullability>>,
    ) -> tuple::TupleElementOfImplCorpusTypeVariant {
        tuple::TupleElementOfImplCorpusTypeVariant::with_3_values_0(
            inner.init(*self.prng),
            inner_2.init_2(*self.prng),
            inner_3.init(*self.prng),
        )
    }
}

impl MapImplInitClosureU32 {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<TupleElementOfImplCorpusTypeVariantList>,
        inner: Ptr<VariantOfImplFunctionType>,
        inner_2: Ptr<ArbitraryImplBool>,
        inner_3: Ptr<OneOfImplU32>,
    ) {
        rt::object!(VariantElementOfImplCorpusType, t = inner.init(*self.prng));
        ret.construct_with_3_values::<VariantElementOfImplCorpusType, _, Ptr<bool>>(
            t,
            Ptr::to(&mut inner_2.init(*self.prng)),
            Ptr::to(&mut inner_3.init(*self.prng)),
        );
    }
}

impl MapImplInitClosure<ConstructorOfClosureValType<VariantOfImplNumType>, VariantOfImplNumType> {
    #[inline]
    pub unsafe fn call(&self, inner: Ptr<VariantOfImplNumType>) -> TupleElementOfImplCorpusTypeVariant {
        TupleElementOfImplCorpusTypeVariant::new(Ptr::to(&mut inner.init(*self.prng)))
    }
}

impl MapImplInitClosureString {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>,
        inner: Ptr<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>,
    ) {
        rt::object!(list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>, t = inner.init(*self.prng));
        ret.construct(t);
    }
}

impl MapImplInitClosureValue {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<TupleList<list<CopyableAny, allocator<CopyableAny>>>>,
        inner: Ptr<SequenceContainerOfImplValue>,
    ) {
        rt::object!(list<CopyableAny, allocator<CopyableAny>>, t => SequenceContainerOfImplBaseValue::init(&*inner, t, *self.prng));
        ret.construct(t);
    }
}

impl MapImplInitClosure<Option<unsafe fn(*mut string, *const Value)>, Domain<Value>> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<TupleCopyableAny>, inner: Ptr<Domain<Value>>) {
        *ret.m() = {
            rt::object!(CopyableAny, t = inner.init(*self.prng));
            TupleCopyableAny::new(t)
        };
    }
}

impl MapImplFlag {
    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<TupleFlagVariant>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_1_64(MapImplMutateClosure::<Self, TupleFlagVariant> {
            this_: self.p(),
            val,
            prng: prng.p(),
            metadata,
            only_shrink: only_shrink.p(),
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleFlagVariant>) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_46(MapImplValidateCorpusValueClosure::<Self, TupleFlagVariant> {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl MapImplI8_2 {
    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<TupleI8>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_1_62(MapImplMutateClosure::<Self, TupleI8> {
            this_: self.p(),
            val,
            prng: prng.p(),
            metadata,
            only_shrink: only_shrink.p(),
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleI8>) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_44(MapImplValidateCorpusValueClosure::<Self, TupleI8> {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl MapImplI8 {
    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<TupleI8>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_1_61(MapImplMutateClosure::<Self, TupleI8> {
            this_: self.p(),
            val,
            prng: prng.p(),
            metadata,
            only_shrink: only_shrink.p(),
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleI8>) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_43(MapImplValidateCorpusValueClosure::<Self, TupleI8> {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl MapImplI8InRangeImpl {
    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<TupleI8Variant>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_1_66(MapImplMutateClosure::<Self, TupleI8Variant> {
            this_: self.p(),
            val,
            prng: prng.p(),
            metadata,
            only_shrink: only_shrink.p(),
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleI8Variant>) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_48(MapImplValidateCorpusValueClosure::<Self, TupleI8Variant> {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl MapImplI8InRangeImpl_2 {
    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<TupleI8Variant>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_1_67(MapImplMutateClosure::<Self, TupleI8Variant> {
            this_: self.p(),
            val,
            prng: prng.p(),
            metadata,
            only_shrink: only_shrink.p(),
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleI8Variant>) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_49(MapImplValidateCorpusValueClosure::<Self, TupleI8Variant> {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl MapImplI32 {
    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<tuple_1_2>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_1_57(MapImplMutateClosure::<Self, tuple_1_2> {
            this_: self.p(),
            val,
            prng: prng.p(),
            metadata,
            only_shrink: only_shrink.p(),
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<tuple_1_2>) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_39(MapImplValidateCorpusValueClosure::<Self, tuple_1_2> {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImplMutateClosure<T, U> {
    pub this_: Ptr<T>,
    pub val: Ptr<U>,
    pub prng: Ptr<BitGenRef>,
    pub metadata: Ptr<MutationMetadata>,
    pub only_shrink: Ptr<bool>,
}

impl MapImplMutateClosure<MapImplBool, TupleBool> {
    #[inline]
    pub unsafe fn call_with_arg_bool(&self, i: integral_constant<usize>) {
        get_mut_bool_ref(self.this_.inner.p()).mutate(
            get_mut_bool_0_bool(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl MapImplMutateClosure<MapImplF64, TupleF64> {
    #[inline]
    pub unsafe fn call_with_arg_f64(&self, i: integral_constant<usize>) {
        get_mut_f64_arbitrary_impl(self.this_.inner.p()).mutate(
            get_mut_f64_tuple(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy> MapImplMutateClosure<MapImpl<Mapper, Inner0, Value, T, U>, T> {
    #[inline]
    pub unsafe fn call_with_arg<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, const N: bool>(
        &self,
        i: integral_constant<usize>,
    ) where
        Ptr<U>: Get<Inner0, Inner0>,
        ContainerOfImplBase<V, W, X, Y, Z, T2>: Mutate<Y, (), (), (), N, 0>,
        Ptr<T>: GetStr<Y>,
    {
        <ContainerOfImplBase<V, W, X, Y, Z, T2> as Mutate<Y, (), (), (), N, 0>>::mutate(
            &<Ptr<U> as Get<Inner0, Inner0>>::get(self.this_.inner.p())
                .cast::<ContainerOfImplBase<V, W, X, Y, Z, T2>>(),
            <Ptr<T> as GetStr<Y>>::get(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl MapImplMutateClosure<MapImplFlag, TupleFlagVariant> {
    #[inline]
    pub unsafe fn call_with_arg(&self, i: integral_constant<usize>) {
        get_mut_one_of_impl(self.this_.inner.p()).mutate(
            get_mut_variant(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl<Mapper: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    MapImplMutateClosure<MapImpl<Mapper, InRangeImpl<T>, U, V, TupleInRangeImpl<InRangeImpl<T>>, W>, V>
{
    #[inline]
    pub unsafe fn call_with_arg_2(&self, i: integral_constant<usize>)
    where
        InRangeImpl<T>: MutateI8_2<T>,
        Ptr<V>: GetStr<T>,
    {
        <InRangeImpl<T> as MutateI8_2<T>>::mutate(
            &get_mut_in_range_impl(self.this_.inner.p()),
            <Ptr<V> as GetStr<T>>::get(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl<T: Copy>
    MapImplMutateClosure<
        MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >,
        TupleI8Variant,
    >
{
    #[inline]
    pub unsafe fn call_with_arg_2(&self, i: integral_constant<usize>) {
        get_mut_one_of_impl(self.this_.inner.p()).mutate(
            get_mut_variant(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl MapImplMutateClosureWasmOpcode {
    #[inline]
    pub unsafe fn call_with_13_args(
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
    ) {
        get_mut_0_12(self.this_.inner.p()).mutate(get_mut_0_12(self.val), *self.prng, self.metadata, *self.only_shrink);
        get_mut_1_13(self.this_.inner.p()).mutate(get_mut_1_13(self.val), *self.prng, self.metadata, *self.only_shrink);
        get_mut_4::<2, _, _, _, InRangeImpl<u8>, 160>(self.this_.inner.p()).mutate(
            get_mut_4::<2, _, _, _, u8, 16>(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
        get_mut_4::<3, _, _, _, InRangeImpl<u8>, 296>(self.this_.inner.p()).mutate(
            get_mut_4::<3, _, _, _, u8, 17>(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
        get_mut_4::<4, _, _, _, ElementOfImplWasmOpcode, 432>(self.this_.inner.p()).mutate(
            get_mut_4::<4, _, _, _, ElementOfImplCorpusType, 24>(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
        get_mut_4::<5, _, _, _, ElementOfImplWasmOpcode, 512>(self.this_.inner.p()).mutate(
            get_mut_4::<5, _, _, _, ElementOfImplCorpusType, 32>(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
        get_mut_4::<6, _, _, _, InRangeImpl<u8>, 592>(self.this_.inner.p()).mutate(
            get_mut_4::<6, _, _, _, u8, 40>(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
        get_mut_4::<7, _, _, _, InRangeImpl<u8>, 728>(self.this_.inner.p()).mutate(
            get_mut_4::<7, _, _, _, u8, 41>(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
        get_mut_4::<8, _, _, _, ElementOfImplWasmOpcode, 864>(self.this_.inner.p()).mutate(
            get_mut_4::<8, _, _, _, ElementOfImplCorpusType, 48>(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
        get_mut_4::<9, _, _, _, InRangeImpl<u8>, 944>(self.this_.inner.p()).mutate(
            get_mut_4::<9, _, _, _, u8, 56>(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
        get_mut_4::<10, _, _, _, ArbitraryImplBool, 1080>(self.this_.inner.p()).mutate(
            get_mut_4::<10, _, _, _, bool, 57>(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
        get_mut_4::<11, _, _, _, ElementOfImplWasmOpcode, 1136>(self.this_.inner.p()).mutate(
            get_mut_4::<11, _, _, _, ElementOfImplCorpusType, 64>(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
        get_mut_4::<12, _, _, _, ArbitraryImplBool, 1216>(self.this_.inner.p()).mutate(
            get_mut_4::<12, _, _, _, bool, 72>(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl MapImplMutateClosure<MapImplNumType, TupleTuple<tuple_1_3>> {
    #[inline]
    pub unsafe fn call_with_arg(&self, i: integral_constant<usize>) {
        get_mut_aggregate_of_impl(self.this_.inner.p()).mutate::<ElementOfImplCorpusType>(
            get_mut_element_of_impl_corpus_type_tuple(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl MapImplMutateClosureI32 {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        get_mut_0_3(self.this_.inner.p()).mutate(get_mut_0(self.val), *self.prng, self.metadata, *self.only_shrink);
        get_mut_1_3(self.this_.inner.p()).mutate(get_mut_1(self.val), *self.prng, self.metadata, *self.only_shrink);
        get_mut_2_3::<_, _, _, 272>(self.this_.inner.p()).mutate(
            get_mut_2_2(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl MapImplMutateClosure<MapImplSharedFlag, tuple::TupleElementOfImplCorpusTypeVariant> {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        get_mut_0_3(self.this_.inner.p()).mutate(get_mut_0(self.val), *self.prng, self.metadata, *self.only_shrink);
        get_mut_1_3(self.this_.inner.p()).mutate(get_mut_1(self.val), *self.prng, self.metadata, *self.only_shrink);
        get_mut_2_3::<_, _, _, 352>(self.this_.inner.p()).mutate(
            get_mut_2_2(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl MapImplMutateClosure<MapImplBoolArbitraryImpl, TupleElementOfImplCorpusTypeVariantList> {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        get_mut_0_3(self.this_.inner.p()).mutate(get_mut_0_3(self.val), *self.prng, self.metadata, *self.only_shrink);
        get_mut_1_3(self.this_.inner.p()).mutate(get_mut_1_3(self.val), *self.prng, self.metadata, *self.only_shrink);
        get_mut_2_3::<_, _, _, 4592>(self.this_.inner.p()).mutate(
            get_mut_2_3::<_, _, _, 96>(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl MapImplMutateClosure<MapImplNumTypeVariant, TupleElementOfImplCorpusTypeVariant> {
    #[inline]
    pub unsafe fn call_with_arg(&self, i: integral_constant<usize>) {
        get_mut_num_type(self.this_.inner.p()).mutate(
            get_mut_element_of_impl_corpus_type_variant(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl MapImplMutateClosure<MapImplValue, TupleCopyableAny> {
    #[inline]
    pub unsafe fn call_with_arg(&self, i: integral_constant<usize>) {
        get_mut_value_tuple(self.this_.inner.p()).mutate(
            get_mut_copyable_any_tuple(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImplGetValueClosure<T, U> {
    pub this_: Ptr<T>,
    pub v: Ptr<U>,
}

impl MapImplGetValueClosure<MapImplBool, TupleBool> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<Value>, i: integral_constant<usize>) {
        self.this_.mapper.call(ret, get_copy_bool_tuple(self.this_.inner.p()).get_value(*get_copy_bool_bool(self.v)));
    }
}

impl MapImplGetValueClosure<MapImplF64, TupleF64> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<Value>, i: integral_constant<usize>) {
        self.this_
            .mapper
            .call(ret, get_copy_f64_arbitrary_impl(self.this_.inner.p()).get_value(*get_copy_f64_tuple(self.v)));
    }
}

impl MapImplGetValueClosure<MapImplStringBasicString, TupleStringBasicStringI8> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<Value>, i: integral_constant<usize>) {
        rt::temp!(t, string);
        self.this_.mapper.call(ret, {
            ContainerOfImplBaseI8CharTraits::get_value(
                &*get_copy_string_arbitrary_impl(self.this_.inner.p()),
                t.p(),
                get_copy_string_tuple(self.v),
            );
            t.live()
        });
    }
}

impl MapImplGetValueClosure<MapImplFlag, TupleFlagVariant> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> Flags<i32, i32, i32> {
        self.this_.mapper.call(get_copy_one_of_impl(self.this_.inner.p()).get_value(get_copy_variant(self.v)))
    }
}

impl<T: Copy>
    MapImplGetValueClosure<
        MapImpl<
            ArbitraryBytesClosure<T>,
            InRangeImpl<i8>,
            T,
            TupleI8,
            TupleInRangeImpl<InRangeImpl<i8>>,
            vector<T, allocator<T>>,
        >,
        TupleI8,
    >
{
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> T
    where
        ArbitraryBytesClosure<T>: Call<T>,
    {
        <ArbitraryBytesClosure<T> as Call<T>>::call(
            &self.this_.mapper,
            get_copy_in_range_impl(self.this_.inner.p()).get_value(*get_copy_i8_tuple(self.v)),
        )
    }
}

impl<T: Copy>
    MapImplGetValueClosure<
        MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >,
        TupleI8Variant,
    >
{
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> T
    where
        ArbitraryBytesClosure<T>: Call<T>,
    {
        <ArbitraryBytesClosure<T> as Call<T>>::call(
            &self.this_.mapper,
            get_copy_one_of_impl(self.this_.inner.p()).get_value(get_copy_variant(self.v)),
        )
    }
}

impl MapImplGetValueClosure<MapImplI32, tuple_1_2> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> bool {
        self.this_.mapper.call(get_copy_in_range_impl(self.this_.inner.p()).get_value(*get_copy_tuple_6(self.v)))
    }
}

impl MapImplGetValueClosureWasmOpcode {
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
            get_copy_0_7(self.this_.inner.p()).get_value(*get_copy_0_7(self.v)),
            get_copy_1_6(self.this_.inner.p()).get_value(*get_copy_1_6(self.v)),
            get_copy::<2, _, _, _, InRangeImpl<u8>, 160>(self.this_.inner.p())
                .get_value(*get_copy::<2, _, _, _, u8, 16>(self.v)),
            get_copy::<3, _, _, _, InRangeImpl<u8>, 296>(self.this_.inner.p())
                .get_value(*get_copy::<3, _, _, _, u8, 17>(self.v)),
            get_copy::<4, _, _, _, ElementOfImplWasmOpcode, 432>(self.this_.inner.p()).get_value(*get_copy::<
                4,
                _,
                _,
                _,
                ElementOfImplCorpusType,
                24,
            >(self.v)),
            get_copy::<5, _, _, _, ElementOfImplWasmOpcode, 512>(self.this_.inner.p()).get_value(*get_copy::<
                5,
                _,
                _,
                _,
                ElementOfImplCorpusType,
                32,
            >(self.v)),
            get_copy::<6, _, _, _, InRangeImpl<u8>, 592>(self.this_.inner.p())
                .get_value(*get_copy::<6, _, _, _, u8, 40>(self.v)),
            get_copy::<7, _, _, _, InRangeImpl<u8>, 728>(self.this_.inner.p())
                .get_value(*get_copy::<7, _, _, _, u8, 41>(self.v)),
            get_copy::<8, _, _, _, ElementOfImplWasmOpcode, 864>(self.this_.inner.p()).get_value(*get_copy::<
                8,
                _,
                _,
                _,
                ElementOfImplCorpusType,
                48,
            >(self.v)),
            get_copy::<9, _, _, _, InRangeImpl<u8>, 944>(self.this_.inner.p())
                .get_value(*get_copy::<9, _, _, _, u8, 56>(self.v)),
            get_copy::<10, _, _, _, ArbitraryImplBool, 1080>(self.this_.inner.p()).get_value(*get_copy::<
                10,
                _,
                _,
                _,
                bool,
                57,
            >(self.v)),
            get_copy::<11, _, _, _, ElementOfImplWasmOpcode, 1136>(self.this_.inner.p()).get_value(*get_copy::<
                11,
                _,
                _,
                _,
                ElementOfImplCorpusType,
                64,
            >(
                self.v
            )),
            get_copy::<12, _, _, _, ArbitraryImplBool, 1216>(self.this_.inner.p()).get_value(*get_copy::<
                12,
                _,
                _,
                _,
                bool,
                72,
            >(self.v)),
        )
    }
}

impl MapImplGetValueClosure<MapImplNumType, TupleTuple<tuple_1_3>> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> ValType {
        self.this_.mapper.call(get_copy_aggregate_of_impl(self.this_.inner.p()).get_value(get_copy_tuple_tuple(self.v)))
    }
}

impl MapImplGetValueClosureI32 {
    #[inline]
    pub unsafe fn call(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> FuzzBinopOp {
        self.this_.mapper.call(
            get_copy_0_tuple_2(self.this_.inner.p()).get_value(*get_copy_0_tuple(self.v)),
            get_copy_1_tuple_2(self.this_.inner.p()).get_value(*get_copy_1_tuple(self.v)),
            get_copy_2_3::<_, _, _, 272>(self.this_.inner.p()).get_value(get_copy_2_2(self.v)),
        )
    }
}

impl MapImplGetValueClosure<MapImplSharedFlag, tuple::TupleElementOfImplCorpusTypeVariant> {
    #[inline]
    pub unsafe fn call(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> RefType {
        self.this_.mapper.call(
            get_copy_0_tuple_2(self.this_.inner.p()).get_value(get_copy_0_tuple(self.v)),
            get_copy_1_tuple_2(self.this_.inner.p()).get_value(*get_copy_1_tuple(self.v)),
            get_copy_2_3::<_, _, _, 352>(self.this_.inner.p()).get_value(*get_copy_2_2(self.v)),
        )
    }
}

impl MapImplGetValueClosure<MapImplBoolArbitraryImpl, TupleElementOfImplCorpusTypeVariantList> {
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
                get_copy_0_tuple_2(self.this_.inner.p()).get_value(t.p(), get_copy_0_tuple_2(self.v));
                t.live()
            },
            Ptr::to(&mut get_copy_1_tuple_2(self.this_.inner.p()).get_value(*get_copy_1_tuple_2(self.v))),
            Ptr::to(
                &mut get_copy_2_3::<_, _, _, 4592>(self.this_.inner.p()).get_value(get_copy_2_3::<_, _, _, 96>(self.v)),
            ),
        );
    }
}

impl MapImplGetValueClosure<MapImplNumTypeVariant, TupleElementOfImplCorpusTypeVariant> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> ValType {
        self.this_.mapper.call(Ptr::to(
            &mut get_copy_num_type(self.this_.inner.p()).get_value(get_copy_element_of_impl_corpus_type_tuple(self.v)),
        ))
    }
}

impl<T: Copy, Inner0: Copy, U: Copy, V: Copy>
    MapImplGetValueClosure<
        MapImpl<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, TupleList<list<U, allocator<U>>>, V>,
        TupleList<list<U, allocator<U>>>,
    >
{
    #[inline]
    pub unsafe fn call<W: Copy>(&self, ret: Ptr<Value>, i: integral_constant<usize>)
    where
        T: rt::Destroy,
        Ptr<V>: GetI32<Inner0>,
        ContainerOfImplBase<Inner0, T, W, list<U, allocator<U>>>: GetValue<T, list<U, allocator<U>>>,
    {
        let a = rt::known(self.this_.mapper);
        rt::object!(T, t => <ContainerOfImplBase<Inner0, T, W, list<U, allocator<U>>> as GetValue<T, list<U, allocator<U>>>>::get_value(&<Ptr<V> as GetI32<Inner0>>::get(self.this_.inner.p()).cast::<ContainerOfImplBase<Inner0, T, W, list<U, allocator<U>>>>(), t, get_copy_list_tuple(self.v)));
        a(ret.raw(), t.raw());
    }
}

impl MapImplGetValueClosure<MapImplValue, TupleCopyableAny> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<string>, i: integral_constant<usize>) {
        let a = rt::known(self.this_.mapper);
        rt::object!(
            Value,
            t = get_copy_value_tuple(self.this_.inner.p()).get_value_copyable_any(get_copy_copyable_any_tuple(self.v))
        );
        a(ret.raw(), t.raw());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImplValidateCorpusValueClosure<T, U> {
    pub result: Ptr<Status>,
    pub this_: Ptr<T>,
    pub corpus_value: Ptr<U>,
}

impl MapImplValidateCorpusValueClosure<MapImplBool, TupleBool> {
    #[inline]
    pub unsafe fn call_with_arg_bool(&self, i: integral_constant<usize>) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_bool_tuple(self.this_.inner.p()).validate_corpus_value(get_copy_bool_bool(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
    }
}

impl MapImplValidateCorpusValueClosure<MapImplF64, TupleF64> {
    #[inline]
    pub unsafe fn call_with_arg_f64(&self, i: integral_constant<usize>) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_f64_arbitrary_impl(self.this_.inner.p()).validate_corpus_value(get_copy_f64_tuple(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
    }
}

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy>
    MapImplValidateCorpusValueClosure<MapImpl<Mapper, Inner0, Value, T, U>, T>
{
    #[inline]
    pub unsafe fn call_with_arg<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        &self,
        i: integral_constant<usize>,
    ) where
        Ptr<U>: GetI32<Inner0>,
        ContainerOfImplBase<V, W, X, Y, Z, T2>: aggregate_of_impl::ValidateCorpusValue<Y>,
        Ptr<T>: Get<Y, Y>,
    {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s => <ContainerOfImplBase<V, W, X, Y, Z, T2> as aggregate_of_impl::ValidateCorpusValue<Y>>::validate_corpus_value(&<Ptr<U> as GetI32<Inner0>>::get(self.this_.inner.p()).cast::<ContainerOfImplBase<V, W, X, Y, Z, T2>>(), s.p(), <Ptr<T> as Get<Y, Y>>::get(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
    }
}

impl MapImplValidateCorpusValueClosure<MapImplFlag, TupleFlagVariant> {
    #[inline]
    pub unsafe fn call_with_arg(&self, i: integral_constant<usize>) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_one_of_impl(self.this_.inner.p()).validate_corpus_value(get_copy_variant(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
    }
}

impl<Mapper: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    MapImplValidateCorpusValueClosure<MapImpl<Mapper, InRangeImpl<T>, U, V, TupleInRangeImpl<InRangeImpl<T>>, W>, V>
{
    #[inline]
    pub unsafe fn call_with_arg_2(&self, i: integral_constant<usize>)
    where
        InRangeImpl<T>: ValidateCorpusValueI8<T>,
        Ptr<V>: Get<T, T>,
    {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s => <InRangeImpl<T> as ValidateCorpusValueI8<T>>::validate_corpus_value(&get_copy_in_range_impl(self.this_.inner.p()), s.p(), <Ptr<V> as Get<T, T>>::get(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
    }
}

impl<T: Copy>
    MapImplValidateCorpusValueClosure<
        MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >,
        TupleI8Variant,
    >
{
    #[inline]
    pub unsafe fn call_with_arg_2(&self, i: integral_constant<usize>) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_one_of_impl(self.this_.inner.p()).validate_corpus_value(get_copy_variant(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
    }
}

impl MapImplValidateCorpusValueClosureWasmOpcode {
    #[inline]
    pub unsafe fn call_with_13_args(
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
    ) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_0_7(self.this_.inner.p()).validate_corpus_value(*get_copy_0_7(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_1_6(self.this_.inner.p()).validate_corpus_value(*get_copy_1_6(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy::<2, _, _, _, InRangeImpl<u8>, 160>(self.this_.inner.p()).validate_corpus_value(get_copy::<2, _, _, _, u8, 16>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy::<3, _, _, _, InRangeImpl<u8>, 296>(self.this_.inner.p()).validate_corpus_value(get_copy::<3, _, _, _, u8, 17>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy::<4, _, _, _, ElementOfImplWasmOpcode, 432>(self.this_.inner.p()).validate_corpus_value(*get_copy::<4, _, _, _, ElementOfImplCorpusType, 24>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy::<5, _, _, _, ElementOfImplWasmOpcode, 512>(self.this_.inner.p()).validate_corpus_value(*get_copy::<5, _, _, _, ElementOfImplCorpusType, 32>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy::<6, _, _, _, InRangeImpl<u8>, 592>(self.this_.inner.p()).validate_corpus_value(get_copy::<6, _, _, _, u8, 40>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy::<7, _, _, _, InRangeImpl<u8>, 728>(self.this_.inner.p()).validate_corpus_value(get_copy::<7, _, _, _, u8, 41>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy::<8, _, _, _, ElementOfImplWasmOpcode, 864>(self.this_.inner.p()).validate_corpus_value(*get_copy::<8, _, _, _, ElementOfImplCorpusType, 48>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy::<9, _, _, _, InRangeImpl<u8>, 944>(self.this_.inner.p()).validate_corpus_value(get_copy::<9, _, _, _, u8, 56>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy::<10, _, _, _, ArbitraryImplBool, 1080>(self.this_.inner.p()).validate_corpus_value(get_copy::<10, _, _, _, bool, 57>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy::<11, _, _, _, ElementOfImplWasmOpcode, 1136>(self.this_.inner.p()).validate_corpus_value(*get_copy::<11, _, _, _, ElementOfImplCorpusType, 64>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy::<12, _, _, _, ArbitraryImplBool, 1216>(self.this_.inner.p()).validate_corpus_value(get_copy::<12, _, _, _, bool, 72>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
    }
}

impl MapImplValidateCorpusValueClosure<MapImplNumType, TupleTuple<tuple_1_3>> {
    #[inline]
    pub unsafe fn call_with_arg(&self, i: integral_constant<usize>) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_aggregate_of_impl(self.this_.inner.p()).validate_corpus_value(get_copy_tuple_tuple(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
    }
}

impl MapImplValidateCorpusValueClosureI32 {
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
            rt::object!(Status, mut s = get_copy_0_tuple_2(self.this_.inner.p()).validate_corpus_value(get_copy_0_tuple(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_1_tuple_2(self.this_.inner.p()).validate_corpus_value(get_copy_1_tuple(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_2_3::<_, _, _, 272>(self.this_.inner.p()).validate_corpus_value(get_copy_2_2(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
    }
}

impl MapImplValidateCorpusValueClosure<MapImplSharedFlag, tuple::TupleElementOfImplCorpusTypeVariant> {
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
            rt::object!(Status, mut s = get_copy_0_tuple_2(self.this_.inner.p()).validate_corpus_value(get_copy_0_tuple(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_1_tuple_2(self.this_.inner.p()).validate_corpus_value(*get_copy_1_tuple(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_2_3::<_, _, _, 352>(self.this_.inner.p()).validate_corpus_value(*get_copy_2_2(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
    }
}

impl MapImplValidateCorpusValueClosure<MapImplBoolArbitraryImpl, TupleElementOfImplCorpusTypeVariantList> {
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
            rt::object!(Status, mut s = get_copy_0_tuple_2(self.this_.inner.p()).validate_corpus_value(get_copy_0_tuple_2(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_1_tuple_2(self.this_.inner.p()).validate_corpus_value(get_copy_1_tuple_2(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_2_3::<_, _, _, 4592>(self.this_.inner.p()).validate_corpus_value(get_copy_2_3::<_, _, _, 96>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
    }
}

impl MapImplValidateCorpusValueClosure<MapImplNumTypeVariant, TupleElementOfImplCorpusTypeVariant> {
    #[inline]
    pub unsafe fn call_with_arg(&self, i: integral_constant<usize>) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_num_type(self.this_.inner.p()).validate_corpus_value(get_copy_element_of_impl_corpus_type_tuple(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
    }
}

impl MapImplValidateCorpusValueClosure<MapImplValue, TupleCopyableAny> {
    #[inline]
    pub unsafe fn call_with_arg(&self, i: integral_constant<usize>) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_value_tuple(self.this_.inner.p()).validate_corpus_value_2(get_copy_copyable_any_tuple(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value for Map()-ed domain"));
                t.live()
            });
        }
    }
}

impl rt::Destroy for MapImplBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplBool) { MapImplBool::destroy(&*this) }
}

impl rt::Destroy for MapImplF64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplF64) { MapImplF64::destroy(&*this) }
}

impl rt::Destroy for MapImplStringBasicString {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplStringBasicString) { MapImplStringBasicString::destroy(&*this) }
}

impl rt::Destroy for MapImplFlag {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplFlag) { MapImplFlag::destroy(&*this) }
}

impl rt::Destroy for MapImplI8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplI8) { MapImplI8::destroy(&*this) }
}

impl rt::Destroy for MapImplI8_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplI8_2) { MapImplI8_2::destroy(&*this) }
}

impl rt::Destroy for MapImplI8InRangeImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplI8InRangeImpl) { MapImplI8InRangeImpl::destroy(&*this) }
}

impl rt::Destroy for MapImplI8InRangeImpl_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplI8InRangeImpl_2) { MapImplI8InRangeImpl_2::destroy(&*this) }
}

impl rt::Destroy for MapImplI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplI32) { MapImplI32::destroy(&*this) }
}

impl rt::Destroy for MapImplWasmOpcode {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplWasmOpcode) { MapImplWasmOpcode::destroy(&*this) }
}

impl rt::Destroy for MapImplNumType {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplNumType) { MapImplNumType::destroy(&*this) }
}

impl rt::Destroy for MapImplI32InRangeImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplI32InRangeImpl) { MapImplI32InRangeImpl::destroy(&*this) }
}

impl rt::Destroy for MapImplSharedFlag {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplSharedFlag) { MapImplSharedFlag::destroy(&*this) }
}

impl rt::Destroy for MapImplBoolArbitraryImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplBoolArbitraryImpl) {
        MapImplBoolArbitraryImpl::destroy_constructor_of_closure(&*this)
    }
}

impl rt::Destroy for MapImplNumTypeVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplNumTypeVariant) { MapImplNumTypeVariant::destroy(&*this) }
}

impl rt::Destroy for MapImplStringMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplStringMap) { MapImplStringMap::destroy(&*this) }
}

impl rt::Destroy for MapImplValueVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplValueVector) { MapImplValueVector::destroy(&*this) }
}

impl rt::Destroy for MapImplValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplValue) { MapImplValue::destroy(&*this) }
}

pub trait New<_Tp0>: Sized {
    unsafe fn new(__u: Ptr<_Tp0>) -> Self;
}

rt::forward!(MapImplStringBasicString as ConstructWithMapper<ArbitraryJsonPrimitiveClosure<string>, ArbitraryImplString>: construct(&self, mapper: ArbitraryJsonPrimitiveClosure<string>, inner: Ptr<ArbitraryImplString>) = Self::construct_string);

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy, W: Copy> ConstructWithMapper<Mapper, Inner0>
    for MapImpl<
        Mapper,
        Inner0,
        T,
        TupleVariant<variant_3<__traits_2<U, V>, W>>,
        TupleOneOfImpl<Inner0>,
        vector<T, allocator<T>>,
    >
where
    DomainModel<Self, T>: rt::Destroy + domain_base::Construct<Self>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
    __tuple_leaf<0, Inner0>: tuple::Construct<Inner0>,
{
    #[inline(always)]
    unsafe fn construct(&self, mapper: Mapper, inner: Ptr<Inner0>) {
        MapImpl::<
            Mapper,
            Inner0,
            T,
            TupleVariant<variant_3<__traits_2<U, V>, W>>,
            TupleOneOfImpl<Inner0>,
            vector<T, allocator<T>>,
        >::construct_one_of_impl(self, mapper, inner)
    }
}

impl<Mapper: Copy, T: Copy, U: Copy, V: Copy, W: Copy> ConstructWithMapper<Mapper, InRangeImpl<T>>
    for MapImpl<Mapper, InRangeImpl<T>, U, V, TupleInRangeImpl<InRangeImpl<T>>, W>
where
    DomainModel<Self, U>: rt::Destroy + domain_base::Construct<Self>,
    __policy_func<unsafe fn(*mut W, *const __policy_storage)>: functional::New,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::NewMove,
{
    #[inline(always)]
    unsafe fn construct(&self, mapper: Mapper, inner: Ptr<InRangeImpl<T>>) {
        MapImpl::<Mapper, InRangeImpl<T>, U, V, TupleInRangeImpl<InRangeImpl<T>>, W>::construct_in_range_impl(
            self, mapper, inner,
        )
    }
}

rt::forward!(MapImplStringMap as ConstructWithMapper<Option<unsafe fn(*mut Value, *const MapValueString)>, AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>: construct(&self, mapper: Option<unsafe fn(*mut Value, *const MapValueString)>, inner: Ptr<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>) = Self::construct);
rt::forward!(MapImplValueVector as ConstructWithMapper<Option<unsafe fn(*mut Value, *const vector<Value, allocator<Value>>)>, SequenceContainerOfImplValue>: construct(&self, mapper: Option<unsafe fn(*mut Value, *const vector<Value, allocator<Value>>)>, inner: Ptr<SequenceContainerOfImplValue>) = Self::construct);
rt::forward!(MapImplValue as ConstructWithMapper<Option<unsafe fn(*mut string, *const Value)>, Domain<Value>>: construct(&self, mapper: Option<unsafe fn(*mut string, *const Value)>, inner: Ptr<Domain<Value>>) = Self::construct);
rt::forward!(MapImplNumType as Construct<AggregateOfImpl_2>: construct(&self, map_function_name: string_view, mapper: ConstructorOfClosureValType<AggregateOfImpl_2>, inner: Ptr<AggregateOfImpl_2>) = Self::construct_with_map_function_name);
rt::forward!(MapImplNumTypeVariant as Construct<VariantOfImplNumType>: construct(&self, map_function_name: string_view, mapper: ConstructorOfClosureValType<VariantOfImplNumType>, inner: Ptr<VariantOfImplNumType>) = Self::construct_with_map_function_name);
rt::forward!(MapImplStringBasicString as Init_4<TupleStringBasicStringI8>: init(&self, ret: Ptr<TupleStringBasicStringI8>, prng: BitGenRef) = Self::init_3);
rt::forward!(MapImplValue as Init_4<TupleCopyableAny>: init(&self, ret: Ptr<TupleCopyableAny>, prng: BitGenRef) = Self::init_3);

impl<U: Copy, T: Copy, Inner0: Copy, V: Copy> Init_4<TupleList<list<U, allocator<U>>>>
    for MapImpl<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, TupleList<list<U, allocator<U>>>, V>
where
    optional<
        TupleList<list<U, allocator<U>>>,
        __optional_move_base<
            TupleList<list<U, allocator<U>>>,
            __optional_destruct_base<TupleList<list<U, allocator<U>>>>,
        >,
    >: rt::Destroy,
    __split_buffer<TupleList<list<U, allocator<U>>>>: rt::Destroy,
    __list_imp<U, allocator<U>>: CreateNode<U, U, Ptr<U>> + DeleteNode<U, ()>,
    MapImplInitClosure<Option<unsafe fn(*mut Value, *const T)>, Inner0>:
        CallWithInnerString<TupleList<list<U, allocator<U>>>, Inner0>,
    Ptr<V>: Get<Inner0, Inner0>,
    Self: ValidateCorpusValue<TupleList<list<U, allocator<U>>>>
        + HasProbabilityToReturnSeed<Value, TupleList<list<U, allocator<U>>>>,
{
    #[inline(always)]
    unsafe fn init(&self, ret: Ptr<TupleList<list<U, allocator<U>>>>, prng: BitGenRef) {
        <MapImpl<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, TupleList<list<U, allocator<U>>>, V>>::init_2(
            self, ret, prng,
        )
    }
}

pub type MapImplInitClosureString = MapImplInitClosure<
    Option<unsafe fn(*mut Value, *const MapValueString)>,
    AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>,
>;

pub type MapImplInitClosureArbitraryBinopStructureClosure =
    MapImplInitClosure_2<ConstructorOfClosureFuzzBinopOp, InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>;

pub type MapImplInitClosureNullability = MapImplInitClosure_2<
    ConstructorOfClosureRefType,
    VariantOfImplGenericKind,
    ElementOfImpl<SharedFlag>,
    ElementOfImpl<Nullability>,
>;

pub type MapImplInitClosureU32 = MapImplInitClosure_2<
    ConstructorOfClosure<SubType, VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>,
    VariantOfImplFunctionType,
    ArbitraryImplBool,
    OneOfImplU32,
>;

pub type MapImplInitClosureValue = MapImplInitClosure<
    Option<unsafe fn(*mut Value, *const vector<Value, allocator<Value>>)>,
    SequenceContainerOfImplValue,
>;

rt::forward!(MapImplInitClosure<ArbitraryJsonPrimitiveClosure<bool>, ArbitraryImplBool> as CallWithInner<ArbitraryImplBool, TupleBool>: call(&self, inner: Ptr<ArbitraryImplBool>) -> TupleBool = Self::call);
rt::forward!(MapImplInitClosure<ArbitraryJsonPrimitiveClosure<f64>, ArbitraryImplF64> as CallWithInner<ArbitraryImplF64, TupleF64>: call(&self, inner: Ptr<ArbitraryImplF64>) -> TupleF64 = Self::call);
rt::forward!(MapImplInitClosure<ArbitraryJsonPrimitiveClosure<string>, ArbitraryImplString> as CallWithInnerString<TupleStringBasicStringI8, ArbitraryImplString>: call(&self, ret: Ptr<TupleStringBasicStringI8>, inner: Ptr<ArbitraryImplString>) = Self::call);
rt::forward!(MapImplInitClosure<ArbitraryFlagsClosure_2, OneOfImplFlag> as CallWithInner<OneOfImplFlag, TupleFlagVariant>: call(&self, inner: Ptr<OneOfImplFlag>) -> TupleFlagVariant = Self::call);

impl<T: Copy, U: Copy, Mapper: Copy> CallWithInner<InRangeImpl<T>, U> for MapImplInitClosure<Mapper, InRangeImpl<T>>
where
    U: NewWithScopesClosure<T, T>,
    InRangeImpl<T>: Init_2<T>,
{
    #[inline(always)]
    unsafe fn call(&self, inner: Ptr<InRangeImpl<T>>) -> U {
        MapImplInitClosure::<Mapper, InRangeImpl<T>>::call::<U>(self, inner)
    }
}

impl<T: Copy> CallWithInner<OneOfImplI8, TupleI8Variant> for MapImplInitClosure<ArbitraryBytesClosure<T>, OneOfImplI8> {
    #[inline(always)]
    unsafe fn call(&self, inner: Ptr<OneOfImplI8>) -> TupleI8Variant {
        MapImplInitClosure::<ArbitraryBytesClosure<T>, OneOfImplI8>::call(self, inner)
    }
}

rt::forward!(MapImplInitClosure<ConstructorOfClosureValType<AggregateOfImpl_2>, AggregateOfImpl_2> as CallWithInner<AggregateOfImpl_2, TupleTuple<tuple_1_3>>: call(&self, inner: Ptr<AggregateOfImpl_2>) -> TupleTuple<tuple_1_3> = Self::call);
rt::forward!(MapImplInitClosureArbitraryBinopStructureClosure as CallWith3Inner<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32, i32, i32, tuple_1_2>: call(&self, inner: Ptr<InRangeImpl<i32>>, inner_2: Ptr<InRangeImpl<i32>>, inner_3: Ptr<MapImplI32>) -> tuple::tuple<i32, i32, tuple_1_2> = Self::call);
rt::forward!(MapImplInitClosureNullability as CallWith3Inner<VariantOfImplGenericKind, ElementOfImpl<SharedFlag>, ElementOfImpl<Nullability>, variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>, ElementOfImplCorpusType, ElementOfImplCorpusType>: call(&self, inner: Ptr<VariantOfImplGenericKind>, inner_2: Ptr<ElementOfImpl<SharedFlag>>, inner_3: Ptr<ElementOfImpl<Nullability>>) -> tuple::TupleElementOfImplCorpusTypeVariant = Self::call);
rt::forward!(MapImplInitClosure<ConstructorOfClosureValType<VariantOfImplNumType>, VariantOfImplNumType> as CallWithInner<VariantOfImplNumType, TupleElementOfImplCorpusTypeVariant>: call(&self, inner: Ptr<VariantOfImplNumType>) -> TupleElementOfImplCorpusTypeVariant = Self::call);
rt::forward!(MapImplInitClosureString as CallWithInnerString<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>, AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>: call(&self, ret: Ptr<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>, inner: Ptr<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>) = Self::call);
rt::forward!(MapImplInitClosureValue as CallWithInnerString<TupleList<list<CopyableAny, allocator<CopyableAny>>>, SequenceContainerOfImplValue>: call(&self, ret: Ptr<TupleList<list<CopyableAny, allocator<CopyableAny>>>>, inner: Ptr<SequenceContainerOfImplValue>) = Self::call);
rt::forward!(MapImplInitClosure<Option<unsafe fn(*mut string, *const Value)>, Domain<Value>> as CallWithInnerString<TupleCopyableAny, Domain<Value>>: call(&self, ret: Ptr<TupleCopyableAny>, inner: Ptr<Domain<Value>>) = Self::call);
rt::forward!(MapImplBool as container_of_impl::Mutate<TupleBool>: mutate(&self, val: Ptr<TupleBool>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);
rt::forward!(MapImplF64 as container_of_impl::Mutate<TupleF64>: mutate(&self, val: Ptr<TupleF64>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);
rt::forward!(MapImplStringBasicString as container_of_impl::Mutate<TupleStringBasicStringI8>: mutate(&self, val: Ptr<TupleStringBasicStringI8>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);
rt::forward!(MapImplFlag as container_of_impl::Mutate<TupleFlagVariant>: mutate(&self, val: Ptr<TupleFlagVariant>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);
rt::forward!(MapImplI8_2 as container_of_impl::Mutate<TupleI8>: mutate(&self, val: Ptr<TupleI8>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);
rt::forward!(MapImplI8 as container_of_impl::Mutate<TupleI8>: mutate(&self, val: Ptr<TupleI8>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);
rt::forward!(MapImplI8InRangeImpl as container_of_impl::Mutate<TupleI8Variant>: mutate(&self, val: Ptr<TupleI8Variant>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);
rt::forward!(MapImplI8InRangeImpl_2 as container_of_impl::Mutate<TupleI8Variant>: mutate(&self, val: Ptr<TupleI8Variant>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);
rt::forward!(MapImplI32 as container_of_impl::Mutate<tuple_1_2>: mutate(&self, val: Ptr<tuple_1_2>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);
rt::forward!(MapImplNumType as container_of_impl::Mutate<TupleTuple<tuple_1_3>>: mutate(&self, val: Ptr<TupleTuple<tuple_1_3>>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);
rt::forward!(MapImplNumTypeVariant as container_of_impl::Mutate<TupleElementOfImplCorpusTypeVariant>: mutate(&self, val: Ptr<TupleElementOfImplCorpusTypeVariant>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);
rt::forward!(MapImplStringMap as container_of_impl::Mutate<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>: mutate(&self, val: Ptr<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);
rt::forward!(MapImplValueVector as container_of_impl::Mutate<TupleList<list<CopyableAny, allocator<CopyableAny>>>>: mutate(&self, val: Ptr<TupleList<list<CopyableAny, allocator<CopyableAny>>>>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);
rt::forward!(MapImplValue as container_of_impl::Mutate<TupleCopyableAny>: mutate(&self, val: Ptr<TupleCopyableAny>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);

pub type MapImplMutateClosureI32 = MapImplMutateClosure<MapImplI32InRangeImpl, tuple::tuple<i32, i32, tuple_1_2>>;

pub type MapImplMutateClosureWasmOpcode =
    MapImplMutateClosure<MapImplWasmOpcode, tuple_13<ElementOfImplCorpusType, u8, bool>>;

pub type MapImplMutateClosureValue =
    MapImplMutateClosure<MapImplValueVector, TupleList<list<CopyableAny, allocator<CopyableAny>>>>;

pub type MapImplMutateClosureString = MapImplMutateClosure<
    MapImplStringMap,
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
>;

rt::forward!(MapImplMutateClosure<MapImplBool, TupleBool> as Call_5: call(&self, i: integral_constant<usize>) = Self::call_with_arg_bool);
rt::forward!(MapImplMutateClosure<MapImplF64, TupleF64> as Call_5: call(&self, i: integral_constant<usize>) = Self::call_with_arg_f64);
rt::forward!(MapImplMutateClosure<MapImplStringBasicString, TupleStringBasicStringI8> as Call_5: call(&self, i: integral_constant<usize>) = Self::call_with_arg::<SequenceContainerOfImplI8ArbitraryImpl, string, ArbitraryImpl<i8>, string, ContainerDictionary<string>, optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>, false>);
rt::forward!(MapImplMutateClosureString as Call_5: call(&self, i: integral_constant<usize>) = Self::call_with_arg::<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>, MapValueString, AggregateOfImplStringValue, list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>, bool, optional_2<bool>, { CONTAINER_HAS_MEMORY_DICT }>);
rt::forward!(MapImplMutateClosureValue as Call_5: call(&self, i: integral_constant<usize>) = Self::call_with_arg::<SequenceContainerOfImplValue, vector<Value, allocator<Value>>, Domain<Value>, list<CopyableAny, allocator<CopyableAny>>, bool, optional_2<bool>, false>);
rt::forward!(MapImplMutateClosure<MapImplFlag, TupleFlagVariant> as Call_5: call(&self, i: integral_constant<usize>) = Self::call_with_arg);

impl<Mapper: Copy, T: Copy, U: Copy, V: Copy, W: Copy> Call_5
    for MapImplMutateClosure<MapImpl<Mapper, InRangeImpl<T>, U, V, TupleInRangeImpl<InRangeImpl<T>>, W>, V>
where
    InRangeImpl<T>: MutateI8_2<T>,
    Ptr<V>: GetStr<T>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        MapImplMutateClosure::<MapImpl<Mapper, InRangeImpl<T>, U, V, TupleInRangeImpl<InRangeImpl<T>>, W>, V>::call_with_arg_2(self, i)
    }
}

impl<T: Copy> Call_5
    for MapImplMutateClosure<
        MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >,
        TupleI8Variant,
    >
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        MapImplMutateClosure::<
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                TupleI8Variant,
                TupleOneOfImpl<OneOfImplI8>,
                vector<T, allocator<T>>,
            >,
            TupleI8Variant,
        >::call_with_arg_2(self, i)
    }
}

rt::forward!(MapImplMutateClosure<MapImplNumType, TupleTuple<tuple_1_3>> as Call_5: call(&self, i: integral_constant<usize>) = Self::call_with_arg);
rt::forward!(MapImplMutateClosureI32 as CallWith2Values_5: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call_with_3_args);
rt::forward!(MapImplMutateClosure<MapImplSharedFlag, tuple::TupleElementOfImplCorpusTypeVariant> as CallWith2Values_5: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call_with_3_args);
rt::forward!(MapImplMutateClosure<MapImplBoolArbitraryImpl, TupleElementOfImplCorpusTypeVariantList> as CallWith2Values_5: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call_with_3_args);
rt::forward!(MapImplMutateClosure<MapImplNumTypeVariant, TupleElementOfImplCorpusTypeVariant> as Call_5: call(&self, i: integral_constant<usize>) = Self::call_with_arg);
rt::forward!(MapImplMutateClosure<MapImplValue, TupleCopyableAny> as Call_5: call(&self, i: integral_constant<usize>) = Self::call_with_arg);

pub trait Call<T>: Sized {
    unsafe fn call(&self, cr: i8) -> T;
}

pub type MapImplGetValueClosureI32 = MapImplGetValueClosure<MapImplI32InRangeImpl, tuple::tuple<i32, i32, tuple_1_2>>;

pub type MapImplGetValueClosureWasmOpcode =
    MapImplGetValueClosure<MapImplWasmOpcode, tuple_13<ElementOfImplCorpusType, u8, bool>>;

pub type MapImplGetValueClosureValue =
    MapImplGetValueClosure<MapImplValueVector, TupleList<list<CopyableAny, allocator<CopyableAny>>>>;

pub type MapImplGetValueClosureString = MapImplGetValueClosure<
    MapImplStringMap,
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
>;

rt::forward!(MapImplGetValueClosure<MapImplBool, TupleBool> as Call_7<Value, ()>: call(&self, ret: Ptr<Value>, i: integral_constant<usize>) = Self::call);
rt::forward!(MapImplGetValueClosure<MapImplF64, TupleF64> as Call_7<Value, ()>: call(&self, ret: Ptr<Value>, i: integral_constant<usize>) = Self::call);
rt::forward!(MapImplGetValueClosure<MapImplStringBasicString, TupleStringBasicStringI8> as Call_7<Value, ()>: call(&self, ret: Ptr<Value>, i: integral_constant<usize>) = Self::call);
rt::forward!(MapImplGetValueClosure<MapImplFlag, TupleFlagVariant> as Call_4<Flags<i32, i32, i32>>: call(&self, i: integral_constant<usize>) -> Flags<i32, i32, i32> = Self::call);

impl<T: Copy> Call_4<T>
    for MapImplGetValueClosure<
        MapImpl<
            ArbitraryBytesClosure<T>,
            InRangeImpl<i8>,
            T,
            TupleI8,
            TupleInRangeImpl<InRangeImpl<i8>>,
            vector<T, allocator<T>>,
        >,
        TupleI8,
    >
where
    ArbitraryBytesClosure<T>: Call<T>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) -> T {
        MapImplGetValueClosure::<
            MapImpl<
                ArbitraryBytesClosure<T>,
                InRangeImpl<i8>,
                T,
                TupleI8,
                TupleInRangeImpl<InRangeImpl<i8>>,
                vector<T, allocator<T>>,
            >,
            TupleI8,
        >::call(self, i)
    }
}

impl<T: Copy> Call_4<T>
    for MapImplGetValueClosure<
        MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >,
        TupleI8Variant,
    >
where
    ArbitraryBytesClosure<T>: Call<T>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) -> T {
        MapImplGetValueClosure::<
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                TupleI8Variant,
                TupleOneOfImpl<OneOfImplI8>,
                vector<T, allocator<T>>,
            >,
            TupleI8Variant,
        >::call(self, i)
    }
}

rt::forward!(MapImplGetValueClosure<MapImplI32, tuple_1_2> as Call_4<bool>: call(&self, i: integral_constant<usize>) -> bool = Self::call);
rt::forward!(MapImplGetValueClosure<MapImplNumType, TupleTuple<tuple_1_3>> as Call_4<ValType>: call(&self, i: integral_constant<usize>) -> ValType = Self::call);
rt::forward!(MapImplGetValueClosureI32 as CallWith2Values_8<FuzzBinopOp>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) -> FuzzBinopOp = Self::call);
rt::forward!(MapImplGetValueClosure<MapImplSharedFlag, tuple::TupleElementOfImplCorpusTypeVariant> as CallWith2Values_8<RefType>: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) -> RefType = Self::call);
rt::forward!(MapImplGetValueClosure<MapImplNumTypeVariant, TupleElementOfImplCorpusTypeVariant> as Call_4<ValType>: call(&self, i: integral_constant<usize>) -> ValType = Self::call);

impl<T: Copy, Inner0: Copy, U: Copy, V: Copy, W: Copy> Call_7<Value, W>
    for MapImplGetValueClosure<
        MapImpl<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, TupleList<list<U, allocator<U>>>, V>,
        TupleList<list<U, allocator<U>>>,
    >
where
    T: rt::Destroy,
    Ptr<V>: GetI32<Inner0>,
    ContainerOfImplBase<Inner0, T, W, list<U, allocator<U>>>: GetValue<T, list<U, allocator<U>>>,
{
    #[inline(always)]
    unsafe fn call(&self, ret: Ptr<Value>, i: integral_constant<usize>) {
        MapImplGetValueClosure::<
            MapImpl<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, TupleList<list<U, allocator<U>>>, V>,
            TupleList<list<U, allocator<U>>>,
        >::call::<W>(self, ret, i)
    }
}

rt::forward!(MapImplGetValueClosure<MapImplValue, TupleCopyableAny> as Call_7<string, ()>: call(&self, ret: Ptr<string>, i: integral_constant<usize>) = Self::call);

pub trait SerializeWithDomainTuple<T, U>: Sized {
    unsafe fn serialize_with_domain_tuple(ret: Ptr<IRObject>, domains: Ptr<T>, corpus: Ptr<U>);
}

rt::forward!(MapImplBool as ValidateCorpusValue<TupleBool>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleBool>) = Self::validate_corpus_value);
rt::forward!(MapImplF64 as ValidateCorpusValue<TupleF64>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleF64>) = Self::validate_corpus_value);
rt::forward!(MapImplStringBasicString as ValidateCorpusValue<TupleStringBasicStringI8>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleStringBasicStringI8>) = Self::validate_corpus_value);
rt::forward!(MapImplFlag as ValidateCorpusValue<TupleFlagVariant>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleFlagVariant>) = Self::validate_corpus_value);
rt::forward!(MapImplI8 as ValidateCorpusValue<TupleI8>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleI8>) = Self::validate_corpus_value);
rt::forward!(MapImplI8_2 as ValidateCorpusValue<TupleI8>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleI8>) = Self::validate_corpus_value);
rt::forward!(MapImplI8InRangeImpl_2 as ValidateCorpusValue<TupleI8Variant>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleI8Variant>) = Self::validate_corpus_value);
rt::forward!(MapImplI8InRangeImpl as ValidateCorpusValue<TupleI8Variant>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleI8Variant>) = Self::validate_corpus_value);
rt::forward!(MapImplI32 as ValidateCorpusValue<tuple_1_2>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<tuple_1_2>) = Self::validate_corpus_value);
rt::forward!(MapImplNumType as ValidateCorpusValue<TupleTuple<tuple_1_3>>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleTuple<tuple_1_3>>) = Self::validate_corpus_value);
rt::forward!(MapImplNumTypeVariant as ValidateCorpusValue<TupleElementOfImplCorpusTypeVariant>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleElementOfImplCorpusTypeVariant>) = Self::validate_corpus_value);
rt::forward!(MapImplStringMap as ValidateCorpusValue<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>) = Self::validate_corpus_value);
rt::forward!(MapImplValueVector as ValidateCorpusValue<TupleList<list<CopyableAny, allocator<CopyableAny>>>>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleList<list<CopyableAny, allocator<CopyableAny>>>>) = Self::validate_corpus_value);
rt::forward!(MapImplValue as ValidateCorpusValue<TupleCopyableAny>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleCopyableAny>) = Self::validate_corpus_value);

pub type MapImplValidateCorpusValueClosureI32 =
    MapImplValidateCorpusValueClosure<MapImplI32InRangeImpl, tuple::tuple<i32, i32, tuple_1_2>>;

pub type MapImplValidateCorpusValueClosureWasmOpcode =
    MapImplValidateCorpusValueClosure<MapImplWasmOpcode, tuple_13<ElementOfImplCorpusType, u8, bool>>;

pub type MapImplValidateCorpusValueClosureValue =
    MapImplValidateCorpusValueClosure<MapImplValueVector, TupleList<list<CopyableAny, allocator<CopyableAny>>>>;

pub type MapImplValidateCorpusValueClosureString = MapImplValidateCorpusValueClosure<
    MapImplStringMap,
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
>;

rt::forward!(MapImplValidateCorpusValueClosure<MapImplBool, TupleBool> as Call_6: call(&self, i: integral_constant<usize>) = Self::call_with_arg_bool);
rt::forward!(MapImplValidateCorpusValueClosure<MapImplF64, TupleF64> as Call_6: call(&self, i: integral_constant<usize>) = Self::call_with_arg_f64);
rt::forward!(MapImplValidateCorpusValueClosure<MapImplStringBasicString, TupleStringBasicStringI8> as Call_6: call(&self, i: integral_constant<usize>) = Self::call_with_arg::<SequenceContainerOfImplI8ArbitraryImpl, string, ArbitraryImpl<i8>, string, ContainerDictionary<string>, optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>>);
rt::forward!(MapImplValidateCorpusValueClosureString as Call_6: call(&self, i: integral_constant<usize>) = Self::call_with_arg::<AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>, MapValueString, AggregateOfImplStringValue, list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>, bool, optional_2<bool>>);
rt::forward!(MapImplValidateCorpusValueClosureValue as Call_6: call(&self, i: integral_constant<usize>) = Self::call_with_arg::<SequenceContainerOfImplValue, vector<Value, allocator<Value>>, Domain<Value>, list<CopyableAny, allocator<CopyableAny>>, bool, optional_2<bool>>);
rt::forward!(MapImplValidateCorpusValueClosure<MapImplFlag, TupleFlagVariant> as Call_6: call(&self, i: integral_constant<usize>) = Self::call_with_arg);

impl<Mapper: Copy, T: Copy, U: Copy, V: Copy, W: Copy> Call_6
    for MapImplValidateCorpusValueClosure<MapImpl<Mapper, InRangeImpl<T>, U, V, TupleInRangeImpl<InRangeImpl<T>>, W>, V>
where
    InRangeImpl<T>: ValidateCorpusValueI8<T>,
    Ptr<V>: Get<T, T>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        MapImplValidateCorpusValueClosure::<MapImpl<Mapper, InRangeImpl<T>, U, V, TupleInRangeImpl<InRangeImpl<T>>, W>, V>::call_with_arg_2(self, i)
    }
}

impl<T: Copy> Call_6
    for MapImplValidateCorpusValueClosure<
        MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >,
        TupleI8Variant,
    >
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        MapImplValidateCorpusValueClosure::<
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                TupleI8Variant,
                TupleOneOfImpl<OneOfImplI8>,
                vector<T, allocator<T>>,
            >,
            TupleI8Variant,
        >::call_with_arg_2(self, i)
    }
}

rt::forward!(MapImplValidateCorpusValueClosure<MapImplNumType, TupleTuple<tuple_1_3>> as Call_6: call(&self, i: integral_constant<usize>) = Self::call_with_arg);
rt::forward!(MapImplValidateCorpusValueClosureI32 as CallWith2Values_9: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call_with_3_args);
rt::forward!(MapImplValidateCorpusValueClosure<MapImplSharedFlag, tuple::TupleElementOfImplCorpusTypeVariant> as CallWith2Values_9: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call_with_3_args);
rt::forward!(MapImplValidateCorpusValueClosure<MapImplBoolArbitraryImpl, TupleElementOfImplCorpusTypeVariantList> as CallWith2Values_9: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = Self::call_with_3_args);
rt::forward!(MapImplValidateCorpusValueClosure<MapImplNumTypeVariant, TupleElementOfImplCorpusTypeVariant> as Call_6: call(&self, i: integral_constant<usize>) = Self::call_with_arg);
rt::forward!(MapImplValidateCorpusValueClosure<MapImplValue, TupleCopyableAny> as Call_6: call(&self, i: integral_constant<usize>) = Self::call_with_arg);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImpl<Mapper, InvMapper, Inner0, T = Float32, U = tuple_1_4, V = TupleAggregateOfImpl<Inner0>> {
    pub base: DomainBase<ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U, V>, T, U>,
    pub mapper: Mapper,
    pub inv_mapper: InvMapper,
    pub inner: V,
    pub _of: PhantomData<(Inner0, T, U)>,
}

rt::derives!([Mapper: Copy, InvMapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy] ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U, V>, base: DomainBase<ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U, V>, T, U>);

pub type ReversibleMapImplArbitraryFloat32Closure = ReversibleMapImpl<
    ArbitraryFloat32Closure,
    ArbitraryFloat32Closure_2,
    ArbitraryImpl<u32>,
    Float32,
    tuple_1_4,
    TupleU32ArbitraryImpl,
>;

impl ReversibleMapImplArbitraryFloat32Closure {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, Float32, tuple_1_4>>().m() = DomainBase::new_copy_domain_base_2(other.cast());
        self.m().inner = TupleU32ArbitraryImpl::new_copy(other.inner.p());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, Float32, tuple_1_4>>().m() = DomainBase::new_move(other.cast());
        self.m().inner = TupleU32ArbitraryImpl::new_move(other.inner.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        <DomainBase<Self, Float32, tuple_1_4>>::destroy_2(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        mapper: ArbitraryFloat32Closure,
        inv_mapper: ArbitraryFloat32Closure_2,
        inner: Ptr<ArbitraryImpl<u32>>,
    ) {
        *self.p().cast::<DomainBase<Self, Float32, tuple_1_4>>().m() = DomainBase::new();
        self.m().inner = TupleU32ArbitraryImpl::new(inner);
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<tuple_1_4>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_1_55(ReversibleMapImplMutateClosureArbitraryFloat32Closure {
            this_: self.p(),
            val,
            prng: prng.p(),
            metadata,
            only_shrink: only_shrink.p(),
            _of: PhantomData,
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<tuple_1_4>) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_37(
            ReversibleMapImplValidateCorpusValueClosureArbitraryFloat32Closure {
                result: ret,
                this_: self.p(),
                corpus_value,
                _of: PhantomData,
            },
        );
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_value(&self, v: Float32) -> OptionalU32Tuple {
        let mut inner_v = invoke(self.inv_mapper.p(), v);
        if !inner_v.base.base.base.base.base.has_value() {
            return OptionalU32Tuple::from_nullopt_t(NULLOPT);
        }
        apply_index_1(ReversibleMapImplFromValueClosureArbitraryFloat32Closure {
            this_: self.p(),
            inner_v: inner_v.p(),
            _of: PhantomData,
        })
    }
}

pub type ReversibleMapImplArbitrarySimdClosure = ReversibleMapImpl<
    ArbitrarySimdClosure,
    ArbitrarySimdClosure_2,
    AggregateOfImplI32ArbitraryImpl,
    Simd128,
    TupleArray<array<i32, 4>>,
>;

impl ReversibleMapImplArbitrarySimdClosure {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseArbitrarySimdClosure>().m() = DomainBaseArbitrarySimdClosure::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseArbitrarySimdClosure>().m() =
            DomainBaseArbitrarySimdClosure::new_copy_domain_base_2(other.cast());
        self.inner.construct_copy(other.inner.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        DomainBaseArbitrarySimdClosure::destroy_2(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        mapper: ArbitrarySimdClosure,
        inv_mapper: ArbitrarySimdClosure_2,
        inner: Ptr<AggregateOfImplI32ArbitraryImpl>,
    ) {
        *self.p().cast::<DomainBaseArbitrarySimdClosure>().m() = DomainBaseArbitrarySimdClosure::new();
        self.inner.construct(inner);
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<TupleArray<array<i32, 4>>>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_1_56(ReversibleMapImplMutateClosureArbitrarySimdClosure {
            this_: self.p(),
            val,
            prng: prng.p(),
            metadata,
            only_shrink: only_shrink.p(),
            _of: PhantomData,
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleArray<array<i32, 4>>>) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_38(
            ReversibleMapImplValidateCorpusValueClosureArbitrarySimdClosure {
                result: ret,
                this_: self.p(),
                corpus_value,
                _of: PhantomData,
            },
        );
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_value(&self, v: Simd128) -> OptionalI32Array {
        let mut inner_v = invoke(self.inv_mapper.p(), v);
        if !OptionalStorageBaseI32TupleArray::has_value_2(&inner_v.base) {
            return OptionalI32Array::from_nullopt_t(NULLOPT);
        }
        apply_index_1(ReversibleMapImplFromValueClosureArbitrarySimdClosure {
            this_: self.p(),
            inner_v: inner_v.p(),
            _of: PhantomData,
        })
    }
}

rt::forward!(ReversibleMapImplArbitraryFloat32Closure as Destroy_7: destroy(&self) = Self::destroy);
rt::forward!(ReversibleMapImplArbitrarySimdClosure as Destroy_7: destroy(&self) = Self::destroy);

impl<Mapper: Copy, InvMapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy>
    ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U, V>
{
    #[inline]
    pub unsafe fn init(&self, mut prng: BitGenRef) -> U
    where
        vector<T, allocator<T>>: rt::Destroy,
        DomainBase<Self, T, U>: WithSeedsValue<vector<T, allocator<T>>, Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        Self: HasProbabilityToReturnSeed_2<T, U>,
        optional<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>: ToBool + Deref<U>,
        ReversibleMapImplInitClosure<Mapper, InvMapper, Inner0>: CallWithInnerU32<Inner0, U>,
        Ptr<V>: Get<Inner0, Inner0>,
    {
        let seed = self.maybe_get_random_seed_bit_gen_ref_2(prng);
        if <optional<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>> as ToBool>::to_bool(&seed) {
            return *<optional<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>> as Deref<U>>::deref(&seed);
        }
        apply::<_, _, _, _, Inner0, (), _>(
            Ptr::to(&mut ReversibleMapImplInitClosure::<Mapper, InvMapper, Inner0> {
                prng: prng.p(),
                _of: PhantomData,
            }),
            self.inner.p(),
        )
    }

    #[inline]
    pub unsafe fn get_value(&self, v: Ptr<U>) -> T
    where
        ReversibleMapImplGetValueClosure<Mapper, InvMapper, Inner0, T, U, V>: Call_11<T>,
    {
        apply_index_1(ReversibleMapImplGetValueClosure::<Mapper, InvMapper, Inner0, T, U, V> {
            this_: self.p(),
            v,
            _of: PhantomData,
        })
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> MappedPrinter<Mapper, V> {
        MappedPrinter::<Mapper, V> { mapper: self.mapper.p(), inner: self.inner.p(), map_fn_name: string_view::new() }
    }

    #[inline]
    pub unsafe fn parse_corpus(
        &self,
        obj: Ptr<IRObject>,
    ) -> optional<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>
    where
        ParseWithDomainTupleClosure<V>: Call_2<U>,
    {
        parse_with_domain_tuple_2::<_, _, 1>(self.inner.p(), obj, 0)
    }

    #[inline]
    pub unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<U>)
    where
        Ptr<IRObject>: SerializeWithDomainTupleI32<V, U>,
    {
        <Ptr<IRObject> as SerializeWithDomainTupleI32<V, U>>::serialize_with_domain_tuple(ret, self.inner.p(), v);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImplInitClosure<Mapper, InvMapper, Inner0> {
    pub prng: Ptr<BitGenRef>,
    pub _of: PhantomData<(Mapper, InvMapper, Inner0)>,
}

impl ReversibleMapImplInitClosure<ArbitraryFloat32Closure, ArbitraryFloat32Closure_2, ArbitraryImpl<u32>> {
    #[inline]
    pub unsafe fn call(&self, inner: Ptr<ArbitraryImpl<u32>>) -> tuple_1_4 { tuple_1_4::new(inner.init(*self.prng)) }
}

impl ReversibleMapImplInitClosure<ArbitrarySimdClosure, ArbitrarySimdClosure_2, AggregateOfImplI32ArbitraryImpl> {
    #[inline]
    pub unsafe fn call(&self, inner: Ptr<AggregateOfImplI32ArbitraryImpl>) -> TupleArray<array<i32, 4>> {
        TupleArray::<array<i32, 4>>::from_i32(inner.init_i32(*self.prng))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImplMutateClosure<
    Mapper,
    InvMapper,
    Inner0,
    T = Float32,
    U = tuple_1_4,
    V = TupleAggregateOfImpl<Inner0>,
> {
    pub this_: Ptr<ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U, V>>,
    pub val: Ptr<U>,
    pub prng: Ptr<BitGenRef>,
    pub metadata: Ptr<MutationMetadata>,
    pub only_shrink: Ptr<bool>,
    pub _of: PhantomData<(Inner0, T)>,
}

impl ReversibleMapImplMutateClosureArbitraryFloat32Closure {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) {
        get_mut_u32_arbitrary_impl(self.this_.inner.p()).mutate(
            get_mut_tuple_ref_3(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl ReversibleMapImplMutateClosureArbitrarySimdClosure {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) {
        get_mut_aggregate_of_impl(self.this_.inner.p()).mutate::<i32, i32, i32, i32>(
            get_mut_array(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImplGetValueClosure<
    Mapper,
    InvMapper,
    Inner0,
    T = Float32,
    U = tuple_1_4,
    V = TupleAggregateOfImpl<Inner0>,
> {
    pub this_: Ptr<ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U, V>>,
    pub v: Ptr<U>,
    pub _of: PhantomData<(Inner0, T)>,
}

impl ReversibleMapImplGetValueClosureArbitraryFloat32Closure {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> Float32 {
        self.this_.mapper.call(get_copy_u32_arbitrary_impl(self.this_.inner.p()).get_value(*get_copy_tuple_3(self.v)))
    }
}

impl ReversibleMapImplGetValueClosureArbitrarySimdClosure {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> Simd128 {
        self.this_
            .mapper
            .call(get_copy_aggregate_of_impl(self.this_.inner.p()).get_value_i32_array(*get_copy_array(self.v)))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImplValidateCorpusValueClosure<
    Mapper,
    InvMapper,
    Inner0,
    T = Float32,
    U = tuple_1_4,
    V = TupleAggregateOfImpl<Inner0>,
> {
    pub result: Ptr<Status>,
    pub this_: Ptr<ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U, V>>,
    pub corpus_value: Ptr<U>,
    pub _of: PhantomData<(Inner0, T)>,
}

impl ReversibleMapImplValidateCorpusValueClosureArbitraryFloat32Closure {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_u32_arbitrary_impl(self.this_.inner.p()).validate_corpus_value(get_copy_tuple_3(self.corpus_value)));
            if !s.ok() {
                rt::temp!(t, Status);
                self.result.assign_move({
                    prefix(t.p(), s.p(), string_view::of(c"Invalid value for ReversibleMap()-ed domain"));
                    t.live()
                });
            }
        }
    }
}

impl ReversibleMapImplValidateCorpusValueClosureArbitrarySimdClosure {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_aggregate_of_impl(self.this_.inner.p()).validate_corpus_value(get_copy_array(self.corpus_value)));
            if !s.ok() {
                rt::temp!(t, Status);
                self.result.assign_move({
                    prefix(t.p(), s.p(), string_view::of(c"Invalid value for ReversibleMap()-ed domain"));
                    t.live()
                });
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImplFromValueClosure<
    Mapper,
    InvMapper,
    Inner0,
    T = Float32,
    U = tuple_1_4,
    V = TupleAggregateOfImpl<Inner0>,
> {
    pub this_: Ptr<ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U, V>>,
    pub inner_v: Ptr<optional<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>>,
    pub _of: PhantomData<(Inner0, T)>,
}

impl ReversibleMapImplFromValueClosureArbitraryFloat32Closure {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> OptionalU32Tuple {
        let mut inner_corpus_vals = TupleOptional_2::from_optional(
            get_copy_u32_arbitrary_impl(self.this_.inner.p())
                .from_value(*get_mut_tuple_ref_3((*self.inner_v).deref_mut())),
        );
        let has_nullopt = !get_mut_optional_tuple_2(inner_corpus_vals.p()).has_value();
        if has_nullopt {
            return OptionalU32Tuple::from_nullopt_t(NULLOPT);
        }
        OptionalU32Tuple::from_value(tuple_1_4::new(*(*get_mut_optional_tuple_2(inner_corpus_vals.p())).deref_move()))
    }
}

impl ReversibleMapImplFromValueClosureArbitrarySimdClosure {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> OptionalI32Array {
        let mut inner_corpus_vals = TupleI32Array::new(Ptr::to(
            &mut get_copy_aggregate_of_impl(self.this_.inner.p())
                .from_value_i32_array(*get_mut_array((*self.inner_v).deref_mut_2())),
        ));
        let has_nullopt = !get_mut_i32_ref(inner_corpus_vals.p()).cast::<OptionalStorageBaseI32Array>().has_value_2();
        if has_nullopt {
            return OptionalI32Array::from_nullopt_t(NULLOPT);
        }
        OptionalI32Array::from_value(TupleArray::<array<i32, 4>>::from_i32(
            *(*get_mut_i32_ref(inner_corpus_vals.p())).deref_move(),
        ))
    }
}

impl rt::Destroy for ReversibleMapImplArbitraryFloat32Closure {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReversibleMapImplArbitraryFloat32Closure) {
        ReversibleMapImplArbitraryFloat32Closure::destroy(&*this)
    }
}

impl rt::Destroy for ReversibleMapImplArbitrarySimdClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReversibleMapImplArbitrarySimdClosure) {
        ReversibleMapImplArbitrarySimdClosure::destroy(&*this)
    }
}

rt::forward!(ReversibleMapImplInitClosure<ArbitraryFloat32Closure, ArbitraryFloat32Closure_2, ArbitraryImpl<u32>> as CallWithInnerU32<ArbitraryImpl<u32>, tuple_1_4>: call(&self, inner: Ptr<ArbitraryImpl<u32>>) -> tuple_1_4 = Self::call);
rt::forward!(ReversibleMapImplInitClosure<ArbitrarySimdClosure, ArbitrarySimdClosure_2, AggregateOfImplI32ArbitraryImpl> as CallWithInnerU32<AggregateOfImplI32ArbitraryImpl, TupleArray<array<i32, 4>>>: call(&self, inner: Ptr<AggregateOfImplI32ArbitraryImpl>) -> TupleArray<array<i32, 4>> = Self::call);
rt::forward!(ReversibleMapImplArbitraryFloat32Closure as domain_base::Mutate<tuple_1_4>: mutate(&self, val: Ptr<tuple_1_4>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);
rt::forward!(ReversibleMapImplArbitrarySimdClosure as domain_base::Mutate<TupleArray<array<i32, 4>>>: mutate(&self, val: Ptr<TupleArray<array<i32, 4>>>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);

pub type ReversibleMapImplMutateClosureArbitraryFloat32Closure = ReversibleMapImplMutateClosure<
    ArbitraryFloat32Closure,
    ArbitraryFloat32Closure_2,
    ArbitraryImpl<u32>,
    Float32,
    tuple_1_4,
    TupleU32ArbitraryImpl,
>;

pub type ReversibleMapImplMutateClosureArbitrarySimdClosure = ReversibleMapImplMutateClosure<
    ArbitrarySimdClosure,
    ArbitrarySimdClosure_2,
    AggregateOfImplI32ArbitraryImpl,
    Simd128,
    TupleArray<array<i32, 4>>,
>;

rt::forward!(ReversibleMapImplMutateClosureArbitraryFloat32Closure as Call_49: call(&self, i: integral_constant<usize>) = Self::call);
rt::forward!(ReversibleMapImplMutateClosureArbitrarySimdClosure as Call_49: call(&self, i: integral_constant<usize>) = Self::call);

pub type ReversibleMapImplGetValueClosureArbitraryFloat32Closure = ReversibleMapImplGetValueClosure<
    ArbitraryFloat32Closure,
    ArbitraryFloat32Closure_2,
    ArbitraryImpl<u32>,
    Float32,
    tuple_1_4,
    TupleU32ArbitraryImpl,
>;

pub type ReversibleMapImplGetValueClosureArbitrarySimdClosure = ReversibleMapImplGetValueClosure<
    ArbitrarySimdClosure,
    ArbitrarySimdClosure_2,
    AggregateOfImplI32ArbitraryImpl,
    Simd128,
    TupleArray<array<i32, 4>>,
>;

rt::forward!(ReversibleMapImplGetValueClosureArbitraryFloat32Closure as Call_11<Float32>: call(&self, i: integral_constant<usize>) -> Float32 = Self::call);
rt::forward!(ReversibleMapImplGetValueClosureArbitrarySimdClosure as Call_11<Simd128>: call(&self, i: integral_constant<usize>) -> Simd128 = Self::call);

pub trait SerializeWithDomainTupleI32<T, U>: Sized {
    unsafe fn serialize_with_domain_tuple(ret: Ptr<IRObject>, domains: Ptr<T>, corpus: Ptr<U>);
}

rt::forward!(ReversibleMapImplArbitraryFloat32Closure as domain_type_erasure::ValidateCorpusValue<tuple_1_4>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<tuple_1_4>) = Self::validate_corpus_value);
rt::forward!(ReversibleMapImplArbitrarySimdClosure as domain_type_erasure::ValidateCorpusValue<TupleArray<array<i32, 4>>>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleArray<array<i32, 4>>>) = Self::validate_corpus_value);

pub type ReversibleMapImplValidateCorpusValueClosureArbitraryFloat32Closure =
    ReversibleMapImplValidateCorpusValueClosure<
        ArbitraryFloat32Closure,
        ArbitraryFloat32Closure_2,
        ArbitraryImpl<u32>,
        Float32,
        tuple_1_4,
        TupleU32ArbitraryImpl,
    >;

pub type ReversibleMapImplValidateCorpusValueClosureArbitrarySimdClosure = ReversibleMapImplValidateCorpusValueClosure<
    ArbitrarySimdClosure,
    ArbitrarySimdClosure_2,
    AggregateOfImplI32ArbitraryImpl,
    Simd128,
    TupleArray<array<i32, 4>>,
>;

rt::forward!(ReversibleMapImplValidateCorpusValueClosureArbitraryFloat32Closure as Call_50: call(&self, i: integral_constant<usize>) = Self::call);
rt::forward!(ReversibleMapImplValidateCorpusValueClosureArbitrarySimdClosure as Call_50: call(&self, i: integral_constant<usize>) = Self::call);

pub type ReversibleMapImplFromValueClosureArbitraryFloat32Closure = ReversibleMapImplFromValueClosure<
    ArbitraryFloat32Closure,
    ArbitraryFloat32Closure_2,
    ArbitraryImpl<u32>,
    Float32,
    tuple_1_4,
    TupleU32ArbitraryImpl,
>;

pub type ReversibleMapImplFromValueClosureArbitrarySimdClosure = ReversibleMapImplFromValueClosure<
    ArbitrarySimdClosure,
    ArbitrarySimdClosure_2,
    AggregateOfImplI32ArbitraryImpl,
    Simd128,
    TupleArray<array<i32, 4>>,
>;

rt::forward!(ReversibleMapImplFromValueClosureArbitraryFloat32Closure as Call_31<tuple_1_4>: call(&self, i: integral_constant<usize>) -> OptionalU32Tuple = Self::call);
rt::forward!(ReversibleMapImplFromValueClosureArbitrarySimdClosure as Call_31<TupleArray<array<i32, 4>>>: call(&self, i: integral_constant<usize>) -> OptionalI32Array = Self::call);

pub trait Construct<Inner0>: Sized {
    unsafe fn construct(
        &self,
        map_function_name: string_view,
        mapper: ConstructorOfClosureValType<Inner0>,
        inner: Ptr<Inner0>,
    );
}

pub unsafe fn named_map<Inner0: Copy, T: Copy, U: Copy>(
    ret: Ptr<MapImpl<ConstructorOfClosureValType<Inner0>, Inner0, ValType, T, U>>,
    name: string_view,
    mapper: ConstructorOfClosureValType<Inner0>,
    inner: Ptr<Inner0>,
) where
    Inner0: rt::Destroy + domain_core::ConstructMove,
    MapImpl<ConstructorOfClosureValType<Inner0>, Inner0, ValType, T, U>: Construct<Inner0>,
{
    rt::object!(Inner0, t = <Inner0 as domain_core::ConstructMove>::construct_move(inner));
    <MapImpl<ConstructorOfClosureValType<Inner0>, Inner0, ValType, T, U> as Construct<Inner0>>::construct(
        &ret, name, mapper, t,
    );
}

pub unsafe fn named_map_i32(
    ret: Ptr<MapImplI32InRangeImpl>,
    name: string_view,
    mapper: ConstructorOfClosureFuzzBinopOp,
    inner: Ptr<InRangeImpl<i32>>,
    inner_2: Ptr<InRangeImpl<i32>>,
    inner_3: Ptr<MapImplI32>,
) {
    rt::object!(t = InRangeImpl::<i32>::construct_move(inner));
    rt::object!(t_2 = InRangeImpl::<i32>::construct_move(inner_2));
    rt::object!(t_3 = MapImplI32::construct_move(inner_3));
    ret.construct(name, mapper, t, t_2, t_3);
}

pub unsafe fn named_map_generic_kind(
    ret: Ptr<MapImplSharedFlag>,
    name: string_view,
    mapper: ConstructorOfClosureRefType,
    inner: Ptr<VariantOfImplGenericKind>,
    inner_2: Ptr<ElementOfImpl<SharedFlag>>,
    inner_3: Ptr<ElementOfImpl<Nullability>>,
) {
    rt::object!(t = VariantOfImplGenericKind::construct_move(inner));
    rt::scoped!(ElementOfImpl<SharedFlag>, t_2 = ElementOfImpl::new_move(inner_2));
    rt::scoped!(ElementOfImpl<Nullability>, t_3 = ElementOfImpl::new_move(inner_3));
    ret.construct(name, mapper, t, t_2.p(), t_3.p());
}

pub unsafe fn named_map_function_type(
    ret: Ptr<MapImplBoolArbitraryImpl>,
    name: string_view,
    mapper: ConstructorOfClosure<SubType, VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>,
    inner: Ptr<VariantOfImplFunctionType>,
    inner_2: Ptr<ArbitraryImplBool>,
    inner_3: Ptr<OneOfImplU32>,
) {
    rt::object!(t = VariantOfImplFunctionType::construct_move(inner));
    rt::scoped!(ArbitraryImplBool, t_3 = ArbitraryImplBool::new_move(inner_2));
    rt::object!(t_2 = OneOfImplU32::construct_move(inner_3));
    ret.construct(name, mapper, t, t_3.p(), t_2);
}
