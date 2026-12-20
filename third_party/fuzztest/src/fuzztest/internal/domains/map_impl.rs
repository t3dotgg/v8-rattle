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

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::functional;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::array::array;
use crate::lib::functional::{Assign, New, NewCopy, NewMove, __policy_func, __policy_storage, invoke_4};
use crate::lib::json::value::Value;
use crate::lib::list::{ListCopyableAny, ListString, list};
use crate::lib::map::MapValueString;
use crate::lib::memory::allocator;
use crate::lib::optional::{
    NULLOPT, OptionalCopyableAnyTuple, OptionalElementOfImplCorpusTypeTupleTuple,
    OptionalElementOfImplCorpusTypeTupleVariantTuple, OptionalFlag, OptionalI32Array, OptionalI32Tuple,
    OptionalI8VariantTuple, OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8,
    OptionalMoveBaseElementOfImplCorpusTypeTupleVariant, OptionalMoveBaseElementOfImplCorpusTypeVariantTuple,
    OptionalMoveBaseI32ArrayTuple, OptionalMoveBaseI32TupleI32, OptionalMoveBaseTrue,
    OptionalMoveBaseTupleVariantTupleListTupleVariantTuple, OptionalStorageBaseI32Array,
    OptionalStorageBaseI32ArrayTuple, OptionalStringDictionaryEntry, OptionalU32Tuple, __optional_copy_base,
    __optional_destruct_base, __optional_move_base, optional, optional_2,
};
use crate::lib::split_buffer::__split_buffer;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{
    Get, Get_7, TupleBoolArbitraryImpl, TupleBoolElementOfImplCorpusType, TupleCopyableAnyStringBasicString,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeU8U8, TupleI32Array,
    TupleI32I32Tuple, TupleSharedFlagElementOfImpl, TupleWasmOpcodeElementOfImplU8, apply_init_closure, apply_move,
    apply_move_11, apply_move_4, apply_move_9, get, get_0_10, get_0_3, get_10_tuple_ref, get_11_tuple_ref,
    get_12_tuple_ref, get_1_2, get_1_9, get_2_2, get_2_9, get_3_6, get_4_6, get_5_tuple_ref, get_6_tuple_ref,
    get_7_tuple_ref, get_8_tuple_ref, get_9_tuple_ref, get_t, get_t_0_2, get_t_0_7, get_t_1, get_t_10, get_t_11,
    get_t_12, get_t_1_6, get_t_2_2, get_t_2_7, get_t_3_6, get_t_4_4, get_t_5_4, get_t_6_2, get_t_7_2, get_t_8_2,
    get_t_9, tuple, tuple_3,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::variant::{
    UnionTriviallyAvailable, VariantElementOfImplCorpusTypeI8, VariantFlag, VariantStructType,
    VariantTupleVariantTupleVariantTupleListTuple, VariantU32ElementOfImplCorpusType, variant_2,
};
use crate::lib::vector::{
    VectorF64Allocator, VectorI8TupleAllocator, VectorI8VariantTupleAllocator, VectorU32Allocator,
    VectorValueAllocator, VectorWasmType, vector,
};
use crate::opaque::SharedFlagTag;
use crate::src::base::container_utils;
use crate::src::base::flags::FlagsPropertyHandlerFlags;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::turboshaft::assembler;
use crate::src::copies::lib::vector::VectorBoolAllocator;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::Nullability;
use crate::test_::unittests::copies::lib::tuple::apply_wasm_opcode_element_of_impl_tuple_ref_3;
use crate::test_::unittests::copies::lib::variant::VariantElementOfImplCorpusTypeVariantTuple;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplWasmOpcode;
use crate::test_::unittests::json::json_unittest;
use crate::test_::unittests::json::json_unittest::ArbitraryJsonPrimitiveClosure;
use crate::test_::unittests::regexp::regexp_fuzzer;
use crate::test_::unittests::regexp::regexp_fuzzer::{ArbitraryBytesClosure, ArbitraryFlagsClosure};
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
    ConstructorOfClosure, ConstructorOfClosureFuzzBinopOp, ConstructorOfClosureRefType, ConstructorOfClosureSubType,
    ConstructorOfClosureValType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{
    aggregate_of_impl, container_of_impl, serialization_helpers,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplI32ArbitraryImplI32, AggregateOfImplStringArbitraryImplStringPair, AggregateOfImplValueType, Call_5,
    Call_6, Call_8, FromValue, FromValue_2, FromValue_5, GetValue, Init, ParseCorpus, ParseCorpus_2,
    ValidateCorpusValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplF64, ArbitraryImplString,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, ContainerOfImplBase, ContainerOfImplBaseI8CharTraits, Mutate,
    SequenceContainerOfImplBase, SequenceContainerOfImplI8ArbitraryImpl, SequenceContainerOfImplValue, SerializeCorpus,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseArbitraryBinopStructureClosure, DomainBaseArbitraryFlagsClosure,
    DomainBaseArbitraryFloat32Closure, DomainBaseArbitrarySimdClosure, DomainBaseBoolArbitraryImpl,
    DomainBaseConstructorOfClosureMapImplElementOfImplCorpusTypeTupleTuple,
    DomainBaseConstructorOfClosureMapImplElementOfImplCorpusTypeTupleVariantTuple,
    DomainBaseConstructorOfClosureMapImplElementOfImplCorpusTypeVariantTuple, DomainBaseConstructorOfClosureMapImplI32,
    DomainBaseConstructorOfClosureMapImplTuple, DomainBaseExtMulPairwiseTreeClosure, DomainBaseFnCopyableAnyListTuple,
    DomainBaseFnCopyableAnyTuple, DomainBaseI32InRangeImpl, DomainBaseU32ArbitraryImpl, DomainBaseU8InRangeImpl,
    ReportBadSeedAndExit, WithSeeds,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{Construct, DomainModel};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType, ElementOfImplSharedFlag,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImpl, OneOfImplFlag, OneOfImplI8, OneOfImplU32,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers::{
    ParseWithDomainTuple, ParseWithDomainTupleClosureUsize_2, ParseWithDomainTupleClosure_3,
    SerializeWithDomainTupleClosure, SerializeWithDomainTuple_3, parse_with_domain_tuple_num_type,
    parse_with_domain_tuple_tuple, parse_with_domain_tuple_tuple_2, parse_with_domain_tuple_tuple_4,
    parse_with_domain_tuple_tuple_5, parse_with_domain_tuple_tuple_6, parse_with_domain_tuple_wasm_opcode_u8,
    serialize_with_domain_tuple, serialize_with_domain_tuple_tuple, serialize_with_domain_tuple_tuple_2,
    serialize_with_domain_tuple_u8_in_range_impl_wasm_opcode,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImplFunctionType, VariantOfImplGenericKind, VariantOfImplNumType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    ApplyIndex_13, ApplyIndex_14, ApplyIndex_3, ApplyIndex_4, ApplyIndex_7, apply_index_1, apply_index_13,
    apply_index_13_2, apply_index_1_2, apply_index_3, apply_index_3_2, apply_index_get_value_closure,
    apply_index_get_value_closure_2, apply_index_mutate_closure_1_67, apply_index_mutate_closure_3_21,
    apply_index_mutate_closure_3_22, apply_index_mutate_closure_3_23, apply_index_validate_corpus_value_closure_1_42,
    apply_index_validate_corpus_value_closure_3_18, apply_index_validate_corpus_value_closure_3_19,
    apply_index_validate_corpus_value_closure_3_20,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::{IRObject, ToCorpus};
use crate::third_party::fuzztest::src::fuzztest::internal::status::prefix;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::ContainerDictionary;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    MappedPrinter, MappedPrinterConstructorOfClosure, MappedPrinterU8,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl<Mapper, Inner0, T, U, V = vector<T, allocator<T>>> {
    pub base: DomainBase<MapImpl<Mapper, Inner0, T, U, V>, T, tuple<U>, vector<tuple<U>, allocator<tuple<U>>>, V>,
    pub mapper: Mapper,
    pub inner: tuple<Inner0>,
    pub map_function_name: basic_string_view<i8, CharTraitsI8>,
    pub _of: std::marker::PhantomData<T>,
}

pub type MapImplBool = MapImpl<ArbitraryJsonPrimitiveClosure<bool>, ArbitraryImplBool, Value, bool>;

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy> MapImpl<Mapper, Inner0, T, U, V> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        vector<tuple<U>, allocator<tuple<U>>>:
            ConstructCopy<*const vector<tuple<U>, allocator<tuple<U>>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        __policy_func<unsafe fn(*mut V, *const __policy_storage)>: NewCopy,
        Inner0: ConstructCopy<*const Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        DomainBase::<MapImpl<Mapper, Inner0, T, U, V>, T, tuple<U>, vector<tuple<U>, allocator<tuple<U>>>, V>::construct_copy(this as *mut DomainBase<Self, T, tuple<U>, vector<tuple<U>, allocator<tuple<U>>>, V>, p1 as *const DomainBase<Self, T, tuple<U>, vector<tuple<U>, allocator<tuple<U>>>, V>);
        tuple::<Inner0>::construct_copy(&raw mut (*this).inner, &raw const (*p1).inner);
        (*this).map_function_name = (*p1).map_function_name;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Inner0: Destroy<(), (), (), 0, 0, 0>,
        __policy_func<unsafe fn(*mut V, *const __policy_storage)>: functional::Destroy,
    {
        tuple::<Inner0>::destroy(&raw mut (*this).inner);
        DomainBase::<MapImpl<Mapper, Inner0, T, U, V>, T, tuple<U>, vector<tuple<U>, allocator<tuple<U>>>, V>::destroy(
            this as *mut DomainBase<Self, T, tuple<U>, vector<tuple<U>, allocator<tuple<U>>>, V>,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self)
    where
        __policy_func<unsafe fn(*mut V, *const __policy_storage)>: NewMove,
        Inner0: ConstructCopy<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        *(this as *mut DomainBase<Self, T, tuple<U>, vector<tuple<U>, allocator<tuple<U>>>, V>) = DomainBase::<
            MapImpl<Mapper, Inner0, T, U, V>,
            T,
            tuple<U>,
            vector<tuple<U>, allocator<tuple<U>>>,
            V,
        >::new_move(
            p1 as *mut DomainBase<Self, T, tuple<U>, vector<tuple<U>, allocator<tuple<U>>>, V>,
        );
        tuple::<Inner0>::construct_move(&raw mut (*this).inner, &raw mut (*p1).inner);
        (*this).map_function_name = (*p1).map_function_name;
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mapper: Mapper, inner: *mut Inner0)
    where
        DomainModel<Self, T>: rt::Destroy + Construct<Self>,
        __policy_func<unsafe fn(*mut V, *const __policy_storage)>: New,
        Inner0: ConstructCopy<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        *(this as *mut DomainBase<Self, T, tuple<U>, vector<tuple<U>, allocator<tuple<U>>>, V>) =
            DomainBase::<MapImpl<Mapper, Inner0, T, U, V>, T, tuple<U>, vector<tuple<U>, allocator<tuple<U>>>, V>::new(
            );
        tuple::<Inner0>::construct_from_move(&raw mut (*this).inner, inner);
        (*this).map_function_name = basic_string_view::<i8, CharTraitsI8>::new();
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut tuple<U>,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) where
        MapImplMutateClosure<Mapper, Inner0, T, U, V>: ApplyIndex_4,
    {
        <MapImplMutateClosure<Mapper, Inner0, T, U, V> as ApplyIndex_4>::apply_index(MapImplMutateClosure::<
            Mapper,
            Inner0,
            T,
            U,
            V,
        > {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
            _of: std::marker::PhantomData,
        });
    }

    #[inline]
    pub unsafe fn get_value(this: *const Self, v: *const tuple<U>) -> T
    where
        MapImplGetValueClosure<Mapper, Inner0, T, U, V>: Call_5<T, (), ()>,
    {
        apply_index_1::<MapImplGetValueClosure<Mapper, Inner0, T, U, V>, T, (), ()>(MapImplGetValueClosure::<
            Mapper,
            Inner0,
            T,
            U,
            V,
        > {
            this_: this,
            v,
            _of: std::marker::PhantomData,
        })
    }

    #[inline]
    pub unsafe fn from_value(
        this: *const Self,
        p1: *const T,
    ) -> optional_2<tuple<U>, OptionalMoveBaseTrue<tuple<U>, __optional_copy_base<tuple<U>>>> {
        optional_2::<tuple<U>, OptionalMoveBaseTrue<tuple<U>, __optional_copy_base<tuple<U>>>>::from_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> MappedPrinter<Mapper, Inner0> {
        MappedPrinter::<Mapper, Inner0> {
            mapper: &raw const (*this).mapper,
            inner: &raw const (*this).inner,
            map_fn_name: (*this).map_function_name,
        }
    }

    #[inline]
    pub unsafe fn parse_corpus<W: Copy>(
        this: *const Self,
        obj: *const IRObject,
    ) -> optional_2<tuple<U>, OptionalMoveBaseTrue<tuple<U>, __optional_copy_base<tuple<U>>>>
    where
        IRObject: ToCorpus<U>,
    {
        parse_with_domain_tuple_tuple_6::<Inner0, U, W>(&raw const (*this).inner, obj, 0)
    }

    #[inline]
    pub unsafe fn serialize_corpus_2<W: Copy>(ret: *mut IRObject, this: *const Self, v: *const tuple<U>)
    where
        IRObject: serialization::New<U>,
    {
        serialize_with_domain_tuple_tuple::<Inner0, U, W>(ret, &raw const (*this).inner, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const tuple<U>)
    where
        MapImplValidateCorpusValueClosure<Mapper, Inner0, T, U, V>: ApplyIndex_3,
    {
        ok_status(ret);
        let _result = rt::guard(ret);
        <MapImplValidateCorpusValueClosure<Mapper, Inner0, T, U, V> as ApplyIndex_3>::apply_index(
            MapImplValidateCorpusValueClosure::<Mapper, Inner0, T, U, V> {
                result: ret,
                this_: this,
                corpus_value,
                _of: std::marker::PhantomData,
            },
        );
        core::mem::forget(_result);
    }
}

impl<T: Copy, Inner0: Copy> MapImpl<ArbitraryJsonPrimitiveClosure<T>, Inner0, Value, T> {
    #[inline]
    pub unsafe fn construct_move_arbitrary_json_primitive_closure(this: *mut Self, p1: *mut Self)
    where
        Inner0: modules_fuzztest::New<*mut Inner0, false, (), (), (), false>,
    {
        *(this as *mut DomainBase<Self, Value, tuple<T>>) =
            <DomainBase<MapImpl<ArbitraryJsonPrimitiveClosure<T>, Inner0, Value, T>, Value, tuple<T>>>::new_move(
                p1 as *mut DomainBase<Self, Value, tuple<T>>,
            );
        (*this).inner = tuple::<Inner0>::new_move(&raw mut (*p1).inner);
        (*this).map_function_name = (*p1).map_function_name;
    }

    #[inline]
    pub unsafe fn construct_arbitrary_json_primitive_closure(
        this: *mut Self,
        mapper: ArbitraryJsonPrimitiveClosure<T>,
        inner: *mut Inner0,
    ) where
        DomainModel<Self, Value>: rt::Destroy + Construct<Self>,
        Inner0: modules_fuzztest::New<*mut Inner0, false, (), (), (), false>,
    {
        *(this as *mut DomainBase<Self, Value, tuple<T>>) =
            <DomainBase<MapImpl<ArbitraryJsonPrimitiveClosure<T>, Inner0, Value, T>, Value, tuple<T>>>::new();
        (*this).inner = tuple::<Inner0>::from_u_3::<*mut Inner0>(inner);
        (*this).map_function_name = basic_string_view::<i8, CharTraitsI8>::new();
    }
}

pub type MapImplF64 = MapImpl<ArbitraryJsonPrimitiveClosure<f64>, ArbitraryImplF64, Value, f64>;

pub type MapImplStringBasicString =
    MapImpl<ArbitraryJsonPrimitiveClosure<basic_string<i8>>, ArbitraryImplString, Value, basic_string<i8>>;

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy> MapImpl<Mapper, Inner0, T, U> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        Inner0: Destroy<(), (), (), 0, 0, 0>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
        U: Destroy<(), (), (), 0, 0, 0>,
    {
        tuple::<Inner0>::destroy(&raw mut (*this).inner);
        <DomainBase<MapImpl<Mapper, Inner0, T, U>, T, tuple<U>>>::destroy_2(this as *mut DomainBase<Self, T, tuple<U>>);
    }

    #[inline]
    pub unsafe fn init_bit_gen_ref_2(this: *mut Self, mut prng: BitGenRef) -> tuple<U>
    where
        __split_buffer<tuple<U>>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        DomainBase<Self, T, tuple<U>>: ReportBadSeedAndExit<T>,
        Self: ValidateCorpusValue<tuple<U>, (), (), (), (), ()>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        Inner0: Init<U>,
    {
        let mut seed = <DomainBase<MapImpl<Mapper, Inner0, T, U>, T, tuple<U>>>::maybe_get_random_seed_bit_gen_ref_7::<
            (),
            (),
        >(this as *mut DomainBase<Self, T, tuple<U>>, prng);
        if seed.to_bool_3() {
            return *optional_2::<tuple<U>, OptionalMoveBaseTrue<tuple<U>, __optional_copy_base<tuple<U>>>>::deref_mut_3(&raw mut seed);
        }
        apply_move::<MapImplInitClosure<Mapper, Inner0>, *mut tuple<Inner0>, tuple<U>, *mut Inner0, Inner0>(
            &mut MapImplInitClosure::<Mapper, Inner0> { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner,
        )
    }

    #[inline]
    pub unsafe fn get_value_tuple<V: Copy>(ret: *mut T, this: *const Self, v: *const tuple<U>)
    where
        MapImplGetValueClosure<Mapper, Inner0, T, U>: Call_6<T, V, (), (), ()>,
    {
        apply_index_1_2::<T, MapImplGetValueClosure<Mapper, Inner0, T, U>, V, (), (), ()>(
            ret,
            MapImplGetValueClosure::<Mapper, Inner0, T, U, vector<T, allocator<T>>> {
                this_: this,
                v,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn get_value_tuple_2<V: Copy>(this: *const Self, v: *const tuple<U>) -> T
    where
        Mapper: regexp_fuzzer::Call_2<V, T>,
        Inner0: GetValue<U, V, ()>,
    {
        apply_index_get_value_closure::<Mapper, Inner0, T, U, V>(MapImplGetValueClosure::<
            Mapper,
            Inner0,
            T,
            U,
            vector<T, allocator<T>>,
        > {
            this_: this,
            v,
            _of: std::marker::PhantomData,
        })
    }

    #[inline]
    pub unsafe fn from_value_2(
        ret: *mut optional_2<tuple<U>, __optional_move_base<tuple<U>, __optional_destruct_base<tuple<U>>>>,
        this: *const Self,
        p1: *const T,
    ) {
        *ret =
            optional_2::<tuple<U>, __optional_move_base<tuple<U>, __optional_destruct_base<tuple<U>>>>::from_nullopt_t(
                NULLOPT,
            );
    }

    #[inline]
    pub unsafe fn parse_corpus_ir_object(
        ret: *mut optional_2<tuple<U>, __optional_move_base<tuple<U>, __optional_destruct_base<tuple<U>>>>,
        this: *const Self,
        obj: *const IRObject,
    ) where
        *mut optional_2<tuple<U>, __optional_move_base<tuple<U>, __optional_destruct_base<tuple<U>>>>:
            ParseWithDomainTuple<Inner0>,
    {
        <*mut optional_2<tuple<U>, __optional_move_base<tuple<U>, __optional_destruct_base<tuple<U>>>> as ParseWithDomainTuple<Inner0>>::parse_with_domain_tuple(ret, &raw const (*this).inner, obj, 0);
    }

    #[inline]
    pub unsafe fn parse_corpus_ir_object_2<V: Copy>(
        this: *const Self,
        obj: *const IRObject,
    ) -> optional_2<tuple<U>, OptionalMoveBaseTrue<tuple<U>, __optional_copy_base<tuple<U>>>>
    where
        ParseWithDomainTupleClosureUsize_2<Inner0>: serialization_helpers::Call<V, U>,
        Inner0: ParseCorpus_2<V>,
    {
        parse_with_domain_tuple_tuple_5::<Inner0, U, V>(&raw const (*this).inner, obj, 0)
    }
}

pub type MapImplFlag = MapImpl<ArbitraryFlagsClosure, OneOfImplFlag, FlagsPropertyHandlerFlags, VariantFlag>;

impl MapImplFlag {
    #[inline]
    pub unsafe fn destroy_arbitrary_flags_closure(this: *mut Self) {
        tuple::<OneOfImplFlag>::destroy_flag(&raw mut (*this).inner);
        DomainBaseArbitraryFlagsClosure::destroy(this as *mut DomainBaseArbitraryFlagsClosure);
    }
}

pub type MapImplI8 = MapImpl<ArbitraryBytesClosure<u8>, InRangeImpl<i8>, u8, i8, VectorWasmType>;

pub type MapImplI8_2 = MapImpl<ArbitraryBytesClosure<u16>, InRangeImpl<i8>, u16, i8>;

pub type MapImplI8InRangeImpl =
    MapImpl<ArbitraryBytesClosure<u8>, OneOfImplI8, u8, VariantElementOfImplCorpusTypeI8, VectorWasmType>;

pub type MapImplI8InRangeImpl_2 =
    MapImpl<ArbitraryBytesClosure<u16>, OneOfImplI8, u16, VariantElementOfImplCorpusTypeI8>;

pub type MapImplI32 = MapImpl<ArbitraryBinopStructureClosure, InRangeImpl<i32>, bool, i32, VectorBoolAllocator>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImplU8 {
    pub base: DomainBaseExtMulPairwiseTreeClosure,
    pub mapper: ExtMulPairwiseTreeClosure,
    pub inner: TupleWasmOpcodeElementOfImplU8,
    pub map_function_name: basic_string_view<i8, CharTraitsI8>,
}

impl MapImplU8 {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        DomainBaseExtMulPairwiseTreeClosure::construct_copy(
            this as *mut DomainBaseExtMulPairwiseTreeClosure,
            p1 as *const DomainBaseExtMulPairwiseTreeClosure,
        );
        TupleWasmOpcodeElementOfImplU8::construct_copy(&raw mut (*this).inner, &raw const (*p1).inner);
        (*this).map_function_name = (*p1).map_function_name;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBaseExtMulPairwiseTreeClosure) =
            DomainBaseExtMulPairwiseTreeClosure::new_move(p1 as *mut DomainBaseExtMulPairwiseTreeClosure);
        TupleWasmOpcodeElementOfImplU8::construct_move(&raw mut (*this).inner, &raw mut (*p1).inner);
        (*this).map_function_name = (*p1).map_function_name;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleWasmOpcodeElementOfImplU8::destroy(&raw mut (*this).inner);
        DomainBaseExtMulPairwiseTreeClosure::destroy(this as *mut DomainBaseExtMulPairwiseTreeClosure);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        mapper: ExtMulPairwiseTreeClosure,
        inner: *mut ElementOfImplWasmOpcode,
        inner_3: *mut ElementOfImplWasmOpcode,
        inner_4: *mut InRangeImpl<u8>,
        inner_5: *mut InRangeImpl<u8>,
        inner_6: *mut ElementOfImplWasmOpcode,
        inner_7: *mut ElementOfImplWasmOpcode,
        inner_8: *mut InRangeImpl<u8>,
        inner_9: *mut InRangeImpl<u8>,
        inner_10: *mut ElementOfImplWasmOpcode,
        inner_11: *mut InRangeImpl<u8>,
        inner_12: *mut ArbitraryImplBool,
        inner_13: *mut ElementOfImplWasmOpcode,
        inner_14: *mut ArbitraryImplBool,
    ) {
        *(this as *mut DomainBaseExtMulPairwiseTreeClosure) = DomainBaseExtMulPairwiseTreeClosure::new();
        TupleWasmOpcodeElementOfImplU8::construct(
            &raw mut (*this).inner,
            inner,
            inner_3,
            inner_4,
            inner_5,
            inner_6,
            inner_7,
            inner_8,
            inner_9,
            inner_10,
            inner_11,
            inner_12,
            inner_13,
            inner_14,
        );
        (*this).map_function_name = basic_string_view::<i8, CharTraitsI8>::new();
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> TupleElementOfImplCorpusTypeU8U8 {
        let mut seed = DomainBaseExtMulPairwiseTreeClosure::maybe_get_random_seed_bit_gen_ref_6::<(), ()>(
            this as *mut DomainBaseExtMulPairwiseTreeClosure,
            prng,
        );
        if optional_2::<TupleElementOfImplCorpusTypeU8U8, OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8>::to_bool_5(
            &raw const seed,
        ) {
            return *optional_2::<TupleElementOfImplCorpusTypeU8U8, OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8>::deref_mut_5(&raw mut seed);
        }
        apply_wasm_opcode_element_of_impl_tuple_ref_3(
            &mut MapImplInitClosureWasmOpcode { prng: &raw mut prng },
            &raw mut (*this).inner,
        )
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut TupleElementOfImplCorpusTypeU8U8,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        apply_index_13::<MapImplMutateClosureWasmOpcode>(MapImplMutateClosureWasmOpcode {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }

    #[inline]
    pub unsafe fn get_value(this: *const Self, v: *const TupleElementOfImplCorpusTypeU8U8) -> FuzzExtMulPairwiseTree {
        apply_index_13_2::<MapImplGetValueClosureWasmOpcode, FuzzExtMulPairwiseTree>(MapImplGetValueClosureWasmOpcode {
            this_: this,
            v,
        })
    }

    #[inline]
    pub unsafe fn from_value(
        this: *const Self,
        p1: *const FuzzExtMulPairwiseTree,
    ) -> optional_2<TupleElementOfImplCorpusTypeU8U8, OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8> {
        optional_2::<TupleElementOfImplCorpusTypeU8U8, OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8>::from_nullopt_t(
            NULLOPT,
        )
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> MappedPrinterU8 {
        MappedPrinterU8 {
            mapper: &raw const (*this).mapper,
            inner: &raw const (*this).inner,
            map_fn_name: (*this).map_function_name,
        }
    }

    #[inline]
    pub unsafe fn parse_corpus(
        this: *const Self,
        obj: *const IRObject,
    ) -> optional_2<TupleElementOfImplCorpusTypeU8U8, OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8> {
        parse_with_domain_tuple_wasm_opcode_u8(&raw const (*this).inner, obj, 0)
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const TupleElementOfImplCorpusTypeU8U8) {
        serialize_with_domain_tuple_u8_in_range_impl_wasm_opcode(ret, &raw const (*this).inner, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const TupleElementOfImplCorpusTypeU8U8,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_13::<MapImplValidateCorpusValueClosureWasmOpcode>(MapImplValidateCorpusValueClosureWasmOpcode {
            result: ret,
            this_: this,
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

pub type MapImplNumType =
    MapImpl<ConstructorOfClosureValType<AggregateOfImplValueType>, AggregateOfImplValueType, ValType, tuple<usize>>;

impl MapImplNumType {
    #[inline]
    pub unsafe fn destroy_constructor_of_closure(this: *mut Self) {
        tuple::<AggregateOfImplValueType>::destroy_num_type(&raw mut (*this).inner);
        DomainBaseConstructorOfClosureMapImplElementOfImplCorpusTypeTupleTuple::destroy(
            this as *mut DomainBaseConstructorOfClosureMapImplElementOfImplCorpusTypeTupleTuple,
        );
    }

    #[inline]
    pub unsafe fn parse_corpus_constructor_of_closure(
        this: *const Self,
        obj: *const IRObject,
    ) -> OptionalElementOfImplCorpusTypeTupleTuple {
        parse_with_domain_tuple_num_type(&raw const (*this).inner, obj, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImplConstructorOfClosure<
    Inner0,
    Inner1,
    Inner2,
    T,
    U = variant_2<ElementOfImplCorpusType, u32, UnionTriviallyAvailable<0, ElementOfImplCorpusType, u32, 1, 2>>,
    V = ElementOfImplCorpusType,
    W = variant_2<ElementOfImplCorpusType, u32, UnionTriviallyAvailable<0, ElementOfImplCorpusType, u32, 1, 2>>,
> {
    pub base: DomainBase<MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>, T, tuple_3<U, V, W>>,
    pub mapper: ConstructorOfClosure<T, Inner0, Inner1, Inner2>,
    pub inner: tuple_3<Inner0, Inner1, Inner2>,
    pub map_function_name: basic_string_view<i8, CharTraitsI8>,
    pub _of: std::marker::PhantomData<(T, U, V, W)>,
}

pub type MapImplArbitraryBinopStructureClosure =
    MapImplConstructorOfClosure<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32, FuzzBinopOp, i32, i32, tuple<i32>>;

impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>
{
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        vector<tuple_3<U, V, W>, allocator<tuple_3<U, V, W>>>: ConstructCopy<
                *const vector<tuple_3<U, V, W>, allocator<tuple_3<U, V, W>>>,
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
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
        Inner0: ConstructCopy<*const Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        Inner1: ConstructCopy<*const Inner1, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        Inner2: ConstructCopy<*const Inner2, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <DomainBase<MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>, T, tuple_3<U, V, W>>>::construct_copy(this as *mut DomainBase<Self, T, tuple_3<U, V, W>>, p1 as *const DomainBase<Self, T, tuple_3<U, V, W>>);
        tuple_3::<Inner0, Inner1, Inner2>::construct_copy(&raw mut (*this).inner, &raw const (*p1).inner);
        (*this).map_function_name = (*p1).map_function_name;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        tuple_3<Inner0, Inner1, Inner2>:
            ConstructCopy<*mut tuple_3<Inner0, Inner1, Inner2>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        *(this as *mut DomainBase<Self, T, tuple_3<U, V, W>>) = <DomainBase<
            MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>,
            T,
            tuple_3<U, V, W>,
        >>::new_move(
            p1 as *mut DomainBase<Self, T, tuple_3<U, V, W>>
        );
        <tuple_3<Inner0, Inner1, Inner2> as ConstructCopy<
            *mut tuple_3<Inner0, Inner1, Inner2>,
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
        >>::construct_copy(&raw mut (*this).inner, &raw mut (*p1).inner);
        (*this).map_function_name = (*p1).map_function_name;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Inner2: Destroy<(), (), (), 0, 0, 0>,
        Inner1: Destroy<(), (), (), 0, 0, 0>,
        Inner0: Destroy<(), (), (), 0, 0, 0>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    {
        tuple_3::<Inner0, Inner1, Inner2>::destroy(&raw mut (*this).inner);
        <DomainBase<MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>, T, tuple_3<U, V, W>>>::destroy(
            this as *mut DomainBase<Self, T, tuple_3<U, V, W>>,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        map_function_name: basic_string_view<i8, CharTraitsI8>,
        mapper: ConstructorOfClosure<T, Inner0, Inner1, Inner2>,
        inner: *mut Inner0,
        inner_4: *mut Inner1,
        inner_5: *mut Inner2,
    ) where
        DomainModel<Self, T>: rt::Destroy + Construct<Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: New,
        tuple_3<Inner0, Inner1, Inner2>: crate::lib::tuple::Construct<*mut Inner0, *mut Inner1, Inner2>,
    {
        *(this as *mut DomainBase<Self, T, tuple_3<U, V, W>>) =
            <DomainBase<MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>, T, tuple_3<U, V, W>>>::new();
        <tuple_3<Inner0, Inner1, Inner2> as crate::lib::tuple::Construct<*mut Inner0, *mut Inner1, Inner2>>::construct(
            &raw mut (*this).inner,
            inner,
            inner_4,
            inner_5,
        );
        (*this).map_function_name = map_function_name;
    }

    #[inline]
    pub unsafe fn get_value(this: *const Self, v: *const tuple_3<U, V, W>) -> T
    where
        MapImplGetValueClosureConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>: aggregate_of_impl::Call_2<T>,
    {
        apply_index_3_2::<MapImplGetValueClosureConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>, T>(
            MapImplGetValueClosureConstructorOfClosure::<Inner0, Inner1, Inner2, T, U, V, W> {
                this_: this,
                v,
                _of: std::marker::PhantomData,
            },
        )
    }

    #[inline]
    pub unsafe fn from_value(
        this: *const Self,
        p1: *const T,
    ) -> optional_2<tuple_3<U, V, W>, OptionalMoveBaseTrue<tuple_3<U, V, W>, __optional_copy_base<tuple_3<U, V, W>>>>
    {
        optional_2::<tuple_3<U, V, W>, OptionalMoveBaseTrue<tuple_3<U, V, W>, __optional_copy_base<tuple_3<U, V, W>>>>::from_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn get_printer(
        this: *const Self,
    ) -> MappedPrinterConstructorOfClosure<ConstructorOfClosure<T, Inner0, Inner1, Inner2>, Inner0, Inner1, Inner2>
    {
        MappedPrinterConstructorOfClosure::<ConstructorOfClosure<T, Inner0, Inner1, Inner2>, Inner0, Inner1, Inner2> {
            mapper: &raw const (*this).mapper,
            inner: &raw const (*this).inner,
            map_fn_name: (*this).map_function_name,
        }
    }

    #[inline]
    pub unsafe fn parse_corpus(
        this: *const Self,
        obj: *const IRObject,
    ) -> optional_2<tuple_3<U, V, W>, OptionalMoveBaseTrue<tuple_3<U, V, W>, __optional_copy_base<tuple_3<U, V, W>>>>
    where
        ParseWithDomainTupleClosure_3<Inner0, Inner1, Inner2>: aggregate_of_impl::Call_2<
                optional_2<
                    tuple_3<U, V, W>,
                    OptionalMoveBaseTrue<tuple_3<U, V, W>, __optional_copy_base<tuple_3<U, V, W>>>,
                >,
            >,
    {
        parse_with_domain_tuple_tuple_2::<Inner0, Inner1, Inner2, U, V, W>(&raw const (*this).inner, obj, 0)
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const tuple_3<U, V, W>)
    where
        *mut IRObject: SerializeWithDomainTuple_3<Inner0, Inner1, Inner2, U, V, W>,
    {
        <*mut IRObject as SerializeWithDomainTuple_3<Inner0, Inner1, Inner2, U, V, W>>::serialize_with_domain_tuple(
            ret,
            &raw const (*this).inner,
            v,
        );
    }
}

pub type MapImplNullability = MapImplConstructorOfClosure<
    VariantOfImplGenericKind,
    ElementOfImplSharedFlag,
    ElementOfImpl<Nullability>,
    RefType,
    VariantU32ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
>;

pub type MapImplU32 = MapImplConstructorOfClosure<
    VariantOfImplFunctionType,
    ArbitraryImplBool,
    OneOfImplU32,
    SubType,
    VariantTupleVariantTupleVariantTupleListTuple,
    bool,
>;

impl MapImplU32 {
    #[inline]
    pub unsafe fn destroy_constructor_of_closure(this: *mut Self) {
        TupleBoolArbitraryImpl::destroy(&raw mut (*this).inner);
        DomainBaseConstructorOfClosureMapImplTuple::destroy_function_type(
            this as *mut DomainBaseConstructorOfClosureMapImplTuple,
        );
    }

    #[inline]
    pub unsafe fn init(ret: *mut TupleBoolElementOfImplCorpusType, this: *mut Self, mut prng: BitGenRef) {
        {
            rt::object!(optional_2<TupleBoolElementOfImplCorpusType, OptionalMoveBaseTupleVariantTupleListTupleVariantTuple>, seed = DomainBaseConstructorOfClosureMapImplTuple::maybe_get_random_seed::<(), (), ()>(this as *mut DomainBaseConstructorOfClosureMapImplTuple, prng));
            if optional_2::<TupleBoolElementOfImplCorpusType, OptionalMoveBaseTupleVariantTupleListTupleVariantTuple>::to_bool_2(seed) {
                TupleBoolElementOfImplCorpusType::construct_copy_element_of_impl_corpus_type(ret, optional_2::<TupleBoolElementOfImplCorpusType, OptionalMoveBaseTupleVariantTupleListTupleVariantTuple>::deref_mut_2(seed));
                return;
            }
        }
        apply_move_9::<
            TupleBoolElementOfImplCorpusType,
            MapImplInitClosureBoolArbitraryImpl,
            *mut TupleBoolArbitraryImpl,
            *mut VariantOfImplFunctionType,
            *mut ArbitraryImplBool,
            *mut OneOfImplU32,
            VariantOfImplFunctionType,
            ArbitraryImplBool,
            OneOfImplU32,
        >(
            ret,
            &mut MapImplInitClosureBoolArbitraryImpl { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner,
        );
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut TupleBoolElementOfImplCorpusType,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_3_23(MapImplMutateClosureBoolArbitraryImpl {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
            _of: std::marker::PhantomData,
        });
    }

    #[inline]
    pub unsafe fn get_value_constructor_of_closure(
        ret: *mut SubType,
        this: *const Self,
        v: *const TupleBoolElementOfImplCorpusType,
    ) {
        apply_index_3::<SubType, MapImplGetValueClosureBoolArbitraryImpl, ()>(
            ret,
            MapImplGetValueClosureBoolArbitraryImpl { this_: this, v, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn from_value_constructor_of_closure(
        ret: *mut optional_2<TupleBoolElementOfImplCorpusType, OptionalMoveBaseTupleVariantTupleListTupleVariantTuple>,
        this: *const Self,
        p1: *const SubType,
    ) {
        *ret = optional_2::<TupleBoolElementOfImplCorpusType, OptionalMoveBaseTupleVariantTupleListTupleVariantTuple>::from_nullopt_t(NULLOPT);
    }

    #[inline]
    pub unsafe fn parse_corpus_constructor_of_closure(
        ret: *mut optional_2<TupleBoolElementOfImplCorpusType, OptionalMoveBaseTupleVariantTupleListTupleVariantTuple>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        parse_with_domain_tuple_tuple::<
            VariantTupleVariantTupleVariantTupleListTuple,
            bool,
            VariantU32ElementOfImplCorpusType,
            VariantOfImplFunctionType,
            ArbitraryImplBool,
            OneOfImplU32,
        >(ret, &raw const (*this).inner, obj, 0);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const TupleBoolElementOfImplCorpusType,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_3_20(
            MapImplValidateCorpusValueClosureBoolArbitraryImplConstructorOfClosure {
                result: ret,
                this_: this,
                corpus_value,
                _of: std::marker::PhantomData,
            },
        );
        core::mem::forget(_result);
    }
}

pub type MapImplNumTypeVariant = MapImpl<
    ConstructorOfClosureValType<VariantOfImplNumType>,
    VariantOfImplNumType,
    ValType,
    VariantElementOfImplCorpusTypeVariantTuple,
>;

pub type MapImplStringMap = MapImpl<
    Option<unsafe fn(*mut Value, *const MapValueString)>,
    AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
    Value,
    ListString,
>;

impl<T: Copy, U: Copy, Inner0: Copy, V: Copy> MapImpl<Option<unsafe fn(*mut T, *const U)>, Inner0, T, V> {
    #[inline]
    pub unsafe fn construct_copy_fn(this: *mut Self, p1: *const Self)
    where
        vector<tuple<V>, allocator<tuple<V>>>:
            ConstructCopy<*const vector<tuple<V>, allocator<tuple<V>>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
        Inner0: ConstructCopy<*const Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <DomainBase<MapImpl<Option<unsafe fn(*mut T, *const U)>, Inner0, T, V>, T, tuple<V>>>::construct_copy(
            this as *mut DomainBase<Self, T, tuple<V>>,
            p1 as *const DomainBase<Self, T, tuple<V>>,
        );
        (*this).mapper = (*p1).mapper;
        tuple::<Inner0>::construct_copy(&raw mut (*this).inner, &raw const (*p1).inner);
        (*this).map_function_name = (*p1).map_function_name;
    }

    #[inline]
    pub unsafe fn construct_move_fn(this: *mut Self, p1: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        tuple<Inner0>: ConstructCopy<*mut tuple<Inner0>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        *(this as *mut DomainBase<Self, T, tuple<V>>) =
            <DomainBase<MapImpl<Option<unsafe fn(*mut T, *const U)>, Inner0, T, V>, T, tuple<V>>>::new_move(
                p1 as *mut DomainBase<Self, T, tuple<V>>,
            );
        (*this).mapper = (*p1).mapper;
        <tuple<Inner0> as ConstructCopy<*mut tuple<Inner0>, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(&raw mut (*this).inner, &raw mut (*p1).inner);
        (*this).map_function_name = (*p1).map_function_name;
    }
}

pub type MapImplValueVector = MapImpl<
    Option<unsafe fn(*mut Value, *const VectorValueAllocator)>,
    SequenceContainerOfImplValue,
    Value,
    ListCopyableAny,
>;

impl MapImplValueVector {
    #[inline]
    pub unsafe fn destroy_fn(this: *mut Self) {
        tuple::<SequenceContainerOfImplValue>::destroy_2(&raw mut (*this).inner);
        DomainBaseFnCopyableAnyListTuple::destroy_2(this as *mut DomainBaseFnCopyableAnyListTuple);
    }
}

pub type MapImplValue =
    MapImpl<Option<unsafe fn(*mut basic_string<i8>, *const Value)>, Domain<Value>, basic_string<i8>, CopyableAny>;

impl<T: Copy, U: Copy>
    ConstructCopy<
        *const MapImpl<ArbitraryJsonPrimitiveClosure<T>, U, Value, T>,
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
    > for MapImpl<ArbitraryJsonPrimitiveClosure<T>, U, Value, T>
where
    vector<tuple<T>, allocator<tuple<T>>>:
        ConstructCopy<*const vector<tuple<T>, allocator<tuple<T>>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    U: ConstructCopy<*const U, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <MapImpl<ArbitraryJsonPrimitiveClosure<T>, U, Value, T>>::construct_copy(this, p1)
    }
}

impl ConstructCopy<*const MapImplFlag, 0, (), (), (), (), (), (), (), (), (), (), 0> for MapImplFlag {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { MapImplFlag::construct_copy(this, p1) }
}

impl<T: Copy, U: Copy, V: Copy>
    ConstructCopy<
        *const MapImpl<ArbitraryBytesClosure<T>, U, T, V, vector<T, allocator<T>>>,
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
    > for MapImpl<ArbitraryBytesClosure<T>, U, T, V, vector<T, allocator<T>>>
where
    vector<tuple<V>, allocator<tuple<V>>>:
        ConstructCopy<*const vector<tuple<V>, allocator<tuple<V>>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    U: ConstructCopy<*const U, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        MapImpl::<ArbitraryBytesClosure<T>, U, T, V, vector<T, allocator<T>>>::construct_copy(this, p1)
    }
}

impl ConstructCopy<*const MapImplI32, 0, (), (), (), (), (), (), (), (), (), (), 0> for MapImplI32 {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { MapImplI32::construct_copy(this, p1) }
}

impl<T: Copy, U: Copy>
    ConstructCopy<
        *const MapImpl<ConstructorOfClosureValType<T>, T, ValType, U>,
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
    > for MapImpl<ConstructorOfClosureValType<T>, T, ValType, U>
where
    vector<tuple<U>, allocator<tuple<U>>>:
        ConstructCopy<*const vector<tuple<U>, allocator<tuple<U>>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    T: ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <MapImpl<ConstructorOfClosureValType<T>, T, ValType, U>>::construct_copy(this, p1)
    }
}

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy> Destroy<(), (), (), 0, 0, 0>
    for MapImpl<Mapper, Inner0, T, U, V>
where
    Inner0: Destroy<(), (), (), 0, 0, 0>,
    __policy_func<unsafe fn(*mut V, *const __policy_storage)>: functional::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MapImpl::<Mapper, Inner0, T, U, V>::destroy(this) }
}

impl ConstructCopy<*mut MapImplStringBasicString, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for MapImplStringBasicString
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { MapImplStringBasicString::construct_move(this, p1) }
}

impl ConstructCopy<*mut MapImplFlag, 0, (), (), (), (), (), (), (), (), (), (), 0> for MapImplFlag {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { MapImplFlag::construct_move(this, p1) }
}

impl<T: Copy, U: Copy, V: Copy>
    ConstructCopy<
        *mut MapImpl<ArbitraryBytesClosure<T>, U, T, V, vector<T, allocator<T>>>,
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
    > for MapImpl<ArbitraryBytesClosure<T>, U, T, V, vector<T, allocator<T>>>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    U: ConstructCopy<*mut U, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        MapImpl::<ArbitraryBytesClosure<T>, U, T, V, vector<T, allocator<T>>>::construct_move(this, p1)
    }
}

impl ConstructCopy<*mut MapImplI32, 0, (), (), (), (), (), (), (), (), (), (), 0> for MapImplI32 {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { MapImplI32::construct_move(this, p1) }
}

impl<T: Copy, U: Copy>
    ConstructCopy<
        *mut MapImpl<ConstructorOfClosureValType<T>, T, ValType, U>,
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
    > for MapImpl<ConstructorOfClosureValType<T>, T, ValType, U>
where
    T: ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        <MapImpl<ConstructorOfClosureValType<T>, T, ValType, U>>::construct_move(this, p1)
    }
}

impl ConstructCopy<*const MapImplU8, 0, (), (), (), (), (), (), (), (), (), (), 0> for MapImplU8 {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { MapImplU8::construct_copy(this, p1) }
}

impl ConstructCopy<*mut MapImplU8, 0, (), (), (), (), (), (), (), (), (), (), 0> for MapImplU8 {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { MapImplU8::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for MapImplU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MapImplU8::destroy(this) }
}

impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ConstructCopy<
        *const MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>,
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
    > for MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>
where
    vector<tuple_3<U, V, W>, allocator<tuple_3<U, V, W>>>: ConstructCopy<
            *const vector<tuple_3<U, V, W>, allocator<tuple_3<U, V, W>>>,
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
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    Inner0: ConstructCopy<*const Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    Inner1: ConstructCopy<*const Inner1, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    Inner2: ConstructCopy<*const Inner2, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        MapImplConstructorOfClosure::<Inner0, Inner1, Inner2, T, U, V, W>::construct_copy(this, p1)
    }
}

impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ConstructCopy<
        *mut MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>,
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
    > for MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    tuple_3<Inner0, Inner1, Inner2>:
        ConstructCopy<*mut tuple_3<Inner0, Inner1, Inner2>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        MapImplConstructorOfClosure::<Inner0, Inner1, Inner2, T, U, V, W>::construct_move(this, p1)
    }
}

impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy> Destroy<(), (), (), 0, 0, 0>
    for MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>
where
    Inner2: Destroy<(), (), (), 0, 0, 0>,
    Inner1: Destroy<(), (), (), 0, 0, 0>,
    Inner0: Destroy<(), (), (), 0, 0, 0>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        MapImplConstructorOfClosure::<Inner0, Inner1, Inner2, T, U, V, W>::destroy(this)
    }
}

impl<T: Copy, U: Copy, Inner0: Copy, V: Copy>
    ConstructCopy<
        *const MapImpl<Option<unsafe fn(*mut T, *const U)>, Inner0, T, V>,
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
    > for MapImpl<Option<unsafe fn(*mut T, *const U)>, Inner0, T, V>
where
    vector<tuple<V>, allocator<tuple<V>>>:
        ConstructCopy<*const vector<tuple<V>, allocator<tuple<V>>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    Inner0: ConstructCopy<*const Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <MapImpl<Option<unsafe fn(*mut T, *const U)>, Inner0, T, V>>::construct_copy_fn(this, p1)
    }
}

impl<T: Copy, U: Copy, Inner0: Copy, V: Copy>
    ConstructCopy<
        *mut MapImpl<Option<unsafe fn(*mut T, *const U)>, Inner0, T, V>,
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
    > for MapImpl<Option<unsafe fn(*mut T, *const U)>, Inner0, T, V>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    tuple<Inner0>: ConstructCopy<*mut tuple<Inner0>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        <MapImpl<Option<unsafe fn(*mut T, *const U)>, Inner0, T, V>>::construct_move_fn(this, p1)
    }
}

impl<T: Copy, Inner0: Copy, U: Copy>
    MapImpl<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, list<U, allocator<U>>>
{
    #[inline]
    pub unsafe fn construct_fn(this: *mut Self, mapper: Option<unsafe fn(*mut Value, *const T)>, inner: *mut Inner0)
    where
        DomainModel<Self, Value>: rt::Destroy + Construct<Self>,
        Inner0: ConstructCopy<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        *(this as *mut DomainBase<Self, Value, tuple<list<U, allocator<U>>>>) = <DomainBase<
            MapImpl<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, list<U, allocator<U>>>,
            Value,
            tuple<list<U, allocator<U>>>,
        >>::new();
        (*this).mapper = mapper;
        tuple::<Inner0>::construct_from_move(&raw mut (*this).inner, inner);
        (*this).map_function_name = basic_string_view::<i8, CharTraitsI8>::new();
    }
}

impl MapImplValue {
    #[inline]
    pub unsafe fn construct_fn_value(
        this: *mut Self,
        mapper: Option<unsafe fn(*mut basic_string<i8>, *const Value)>,
        inner: *mut Domain<Value>,
    ) {
        *(this as *mut DomainBaseFnCopyableAnyTuple) = DomainBaseFnCopyableAnyTuple::new();
        (*this).mapper = mapper;
        tuple::<Domain<Value>>::construct_from_move_value(&raw mut (*this).inner, inner);
        (*this).map_function_name = basic_string_view::<i8, CharTraitsI8>::new();
    }

    #[inline]
    pub unsafe fn init_fn(ret: *mut tuple<CopyableAny>, this: *mut Self, mut prng: BitGenRef) {
        {
            let mut seed = rt::room!(OptionalCopyableAnyTuple);
            DomainBaseFnCopyableAnyTuple::maybe_get_random_seed_bit_gen_ref_2::<(), ()>(
                &raw mut seed,
                this as *mut DomainBaseFnCopyableAnyTuple,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if OptionalCopyableAnyTuple::to_bool(&raw const seed) {
                *ret = tuple::<CopyableAny>::new_copy(OptionalCopyableAnyTuple::deref_mut(&raw mut seed));
                return;
            }
        }
        apply_move_11::<
            tuple<CopyableAny>,
            MapImplInitClosureValue,
            *mut tuple<Domain<Value>>,
            *mut Domain<Value>,
            Domain<Value>,
        >(
            ret,
            &mut MapImplInitClosureValue { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner,
        );
    }
}

impl<Inner0: Copy, T: Copy> MapImpl<ConstructorOfClosureValType<Inner0>, Inner0, ValType, T> {
    #[inline]
    pub unsafe fn construct_with_map_function_name(
        this: *mut Self,
        map_function_name: basic_string_view<i8, CharTraitsI8>,
        mapper: ConstructorOfClosureValType<Inner0>,
        inner: *mut Inner0,
    ) where
        DomainModel<Self, ValType>: rt::Destroy + Construct<Self>,
        Inner0: ConstructCopy<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        *(this as *mut DomainBase<Self, ValType, tuple<T>>) =
            <DomainBase<MapImpl<ConstructorOfClosureValType<Inner0>, Inner0, ValType, T>, ValType, tuple<T>>>::new();
        tuple::<Inner0>::construct_from_move(&raw mut (*this).inner, inner);
        (*this).map_function_name = map_function_name;
    }
}

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy> MapImpl<Mapper, Inner0, T, U, vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn init_bit_gen_ref(this: *mut Self, mut prng: BitGenRef) -> tuple<U>
    where
        __split_buffer<tuple<U>>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        DomainBase<Self, T, tuple<U>, vector<tuple<U>, allocator<tuple<U>>>, vector<T, allocator<T>>>:
            ReportBadSeedAndExit<T>,
        MapImplValidateCorpusValueClosure<Mapper, Inner0, T, U, vector<T, allocator<T>>>: ApplyIndex_3,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        Inner0: Init<U>,
    {
        let mut seed = DomainBase::<
            MapImpl<Mapper, Inner0, T, U, vector<T, allocator<T>>>,
            T,
            tuple<U>,
            vector<tuple<U>, allocator<tuple<U>>>,
            vector<T, allocator<T>>,
        >::maybe_get_random_seed_bit_gen_ref_11(
            this as *mut DomainBase<Self, T, tuple<U>, vector<tuple<U>, allocator<tuple<U>>>, vector<T, allocator<T>>>,
            prng,
        );
        if seed.to_bool_3() {
            return *optional_2::<tuple<U>, OptionalMoveBaseTrue<tuple<U>, __optional_copy_base<tuple<U>>>>::deref_mut_3(&raw mut seed);
        }
        apply_move::<MapImplInitClosure<Mapper, Inner0>, *mut tuple<Inner0>, tuple<U>, *mut Inner0, Inner0>(
            &mut MapImplInitClosure::<Mapper, Inner0> { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner,
        )
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const tuple<U>)
    where
        SerializeWithDomainTupleClosure<Inner0, U>: ApplyIndex_7,
    {
        serialize_with_domain_tuple::<Inner0, U>(ret, &raw const (*this).inner, v);
    }
}

impl<Mapper: Copy, Inner0: Copy, T: Copy> MapImpl<Mapper, Inner0, Value, T> {
    #[inline]
    pub unsafe fn init<U: Copy>(ret: *mut tuple<T>, this: *mut Self, mut prng: BitGenRef)
    where
        optional_2<tuple<T>, __optional_move_base<tuple<T>, __optional_destruct_base<tuple<T>>>>: rt::Destroy,
        DomainBase<Self, Value, tuple<T>>: WithSeeds<Value, Self, U, ()>,
        T: ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        MapImplInitClosure<Mapper, Inner0>: assembler::Call_2<tuple<T>, *mut Inner0, Inner0>,
    {
        {
            let mut seed =
                rt::room::<optional_2<tuple<T>, __optional_move_base<tuple<T>, __optional_destruct_base<tuple<T>>>>>();
            <DomainBase<MapImpl<Mapper, Inner0, Value, T>, Value, tuple<T>>>::maybe_get_random_seed::<(), (), U>(
                &raw mut seed,
                this as *mut DomainBase<Self, Value, tuple<T>>,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<tuple<T>, __optional_move_base<tuple<T>, __optional_destruct_base<tuple<T>>>>::to_bool(
                &raw const seed,
            ) {
                tuple::<T>::construct_copy(ret, optional_2::<tuple<T>, __optional_move_base<tuple<T>, __optional_destruct_base<tuple<T>>>>::deref_mut(&raw mut seed));
                return;
            }
        }
        apply_move_11::<tuple<T>, MapImplInitClosure<Mapper, Inner0>, *mut tuple<Inner0>, *mut Inner0, Inner0>(
            ret,
            &mut MapImplInitClosure::<Mapper, Inner0> { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner,
        );
    }

    #[inline]
    pub unsafe fn mutate_2<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, const N: bool>(
        this: *mut Self,
        val: *mut tuple<T>,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) where
        ContainerOfImplBase<U, V, W, T, X, Y>: Mutate<T, Z, N, 0>,
    {
        apply_index_mutate_closure_1_67::<Mapper, Inner0, T, U, V, W, X, Y, Z, N>(MapImplMutateClosure::<
            Mapper,
            Inner0,
            Value,
            T,
            VectorValueAllocator,
        > {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
            _of: std::marker::PhantomData,
        });
    }

    #[inline]
    pub unsafe fn serialize_corpus_3<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        ret: *mut IRObject,
        this: *const Self,
        v: *const tuple<T>,
    ) where
        ContainerOfImplBase<U, V, W, T, X, Y>: SerializeCorpus<T, Z>,
    {
        serialize_with_domain_tuple_tuple_2::<Inner0, T, U, V, W, X, Y, Z>(ret, &raw const (*this).inner, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value_2<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const tuple<T>,
    ) where
        ContainerOfImplBase<U, V, W, T, X, Y>: container_of_impl::ValidateCorpusValue<T>,
    {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_42::<Mapper, Inner0, T, U, V, W, X, Y>(
            MapImplValidateCorpusValueClosure::<Mapper, Inner0, Value, T, VectorValueAllocator> {
                result: ret,
                this_: this,
                corpus_value,
                _of: std::marker::PhantomData,
            },
        );
        core::mem::forget(_result);
    }
}

impl<T: Copy>
    MapImpl<ArbitraryBytesClosure<T>, OneOfImplI8, T, VariantElementOfImplCorpusTypeI8, vector<T, allocator<T>>>
{
    #[inline]
    pub unsafe fn init_bit_gen_ref_3(this: *mut Self, mut prng: BitGenRef) -> tuple<VariantElementOfImplCorpusTypeI8>
    where
        vector<T, allocator<T>>: rt::Destroy,
        DomainBase<
            Self,
            T,
            tuple<VariantElementOfImplCorpusTypeI8>,
            VectorI8VariantTupleAllocator,
            vector<T, allocator<T>>,
        >: ReportBadSeedAndExit<T>,
        MapImplValidateCorpusValueClosure<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            VariantElementOfImplCorpusTypeI8,
            vector<T, allocator<T>>,
        >: ApplyIndex_3,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
    {
        let mut seed = DomainBase::<
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                VariantElementOfImplCorpusTypeI8,
                vector<T, allocator<T>>,
            >,
            T,
            tuple<VariantElementOfImplCorpusTypeI8>,
            VectorI8VariantTupleAllocator,
            vector<T, allocator<T>>,
        >::maybe_get_random_seed_bit_gen_ref_4(
            this as *mut DomainBase<
                Self,
                T,
                tuple<VariantElementOfImplCorpusTypeI8>,
                VectorI8VariantTupleAllocator,
                vector<T, allocator<T>>,
            >,
            prng,
        );
        if OptionalI8VariantTuple::to_bool_4(&raw const seed) {
            return *OptionalI8VariantTuple::deref_mut_4(&raw mut seed);
        }
        apply_move::<
            MapImplInitClosure<ArbitraryBytesClosure<T>, OneOfImplI8>,
            *mut tuple<OneOfImplI8>,
            tuple<VariantElementOfImplCorpusTypeI8>,
            *mut OneOfImplI8,
            OneOfImplI8,
        >(
            &mut MapImplInitClosure::<ArbitraryBytesClosure<T>, OneOfImplI8> {
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
            &raw mut (*this).inner,
        )
    }

    #[inline]
    pub unsafe fn parse_corpus_ir_object_3(this: *const Self, obj: *const IRObject) -> OptionalI8VariantTuple {
        parse_with_domain_tuple_tuple_4::<OneOfImplI8, VariantElementOfImplCorpusTypeI8>(
            &raw const (*this).inner,
            obj,
            0,
        )
    }
}

impl MapImplI32 {
    #[inline]
    pub unsafe fn init_arbitrary_binop_structure_closure(this: *mut Self, mut prng: BitGenRef) -> tuple<i32> {
        let mut seed = DomainBaseArbitraryBinopStructureClosure::maybe_get_random_seed_bit_gen_ref::<OptionalI32Tuple>(
            this as *mut DomainBaseArbitraryBinopStructureClosure,
            prng,
        );
        if seed.to_bool_3() {
            return *OptionalI32Tuple::deref_mut_3(&raw mut seed);
        }
        apply_move::<
            MapImplInitClosureI32,
            *mut tuple<InRangeImpl<i32>>,
            tuple<i32>,
            *mut InRangeImpl<i32>,
            InRangeImpl<i32>,
        >(
            &mut MapImplInitClosureI32 { prng: &raw mut prng, _of: std::marker::PhantomData }, &raw mut (*this).inner
        )
    }
}

impl MapImplArbitraryBinopStructureClosure {
    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> TupleI32I32Tuple {
        let mut seed = DomainBaseConstructorOfClosureMapImplI32::maybe_get_random_seed_bit_gen_ref_7::<(), ()>(
            this as *mut DomainBaseConstructorOfClosureMapImplI32,
            prng,
        );
        if seed.to_bool_3() {
            return *optional_2::<TupleI32I32Tuple, OptionalMoveBaseI32TupleI32>::deref_mut_3(&raw mut seed);
        }
        apply_init_closure::<
            MapImplInitClosureI32InRangeImpl,
            InRangeImpl<i32>,
            InRangeImpl<i32>,
            MapImplI32,
            i32,
            i32,
            tuple<i32>,
        >(
            &mut MapImplInitClosureI32InRangeImpl { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner,
        )
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut TupleI32I32Tuple,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_3_21(MapImplMutateClosureI32InRangeImpl {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
            _of: std::marker::PhantomData,
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const TupleI32I32Tuple) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_3_18(
            MapImplValidateCorpusValueClosureI32InRangeImplConstructorOfClosure {
                result: ret,
                this_: this,
                corpus_value,
                _of: std::marker::PhantomData,
            },
        );
        core::mem::forget(_result);
    }
}

impl MapImplNullability {
    #[inline]
    pub unsafe fn init(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant {
        let mut seed = DomainBaseConstructorOfClosureMapImplElementOfImplCorpusTypeVariantTuple::maybe_get_random_seed_bit_gen_ref_5(this as *mut DomainBaseConstructorOfClosureMapImplElementOfImplCorpusTypeVariantTuple, prng);
        if optional_2::<
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
            OptionalMoveBaseElementOfImplCorpusTypeVariantTuple,
        >::to_bool_4(&raw const seed)
        {
            return *optional_2::<
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
                OptionalMoveBaseElementOfImplCorpusTypeVariantTuple,
            >::deref_mut_4(&raw mut seed);
        }
        apply_init_closure::<
            MapImplInitClosureSharedFlag,
            VariantOfImplGenericKind,
            ElementOfImplSharedFlag,
            ElementOfImpl<Nullability>,
            VariantU32ElementOfImplCorpusType,
            ElementOfImplCorpusType,
            ElementOfImplCorpusType,
        >(
            &mut MapImplInitClosureSharedFlag { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner,
        )
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_3_22(MapImplMutateClosureSharedFlag {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
            _of: std::marker::PhantomData,
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_3_19(MapImplValidateCorpusValueClosureSharedFlag {
            result: ret,
            this_: this,
            corpus_value,
            _of: std::marker::PhantomData,
        });
        core::mem::forget(_result);
    }
}

impl MapImplNumTypeVariant {
    #[inline]
    pub unsafe fn init_constructor_of_closure(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> tuple<VariantElementOfImplCorpusTypeVariantTuple> {
        let mut seed = DomainBaseConstructorOfClosureMapImplElementOfImplCorpusTypeTupleVariantTuple::maybe_get_random_seed_bit_gen_ref_5(this as *mut DomainBaseConstructorOfClosureMapImplElementOfImplCorpusTypeTupleVariantTuple, prng);
        if OptionalElementOfImplCorpusTypeTupleVariantTuple::to_bool_4(&raw const seed) {
            return *OptionalElementOfImplCorpusTypeTupleVariantTuple::deref_mut_4(&raw mut seed);
        }
        apply_move_4::<
            MapImplInitClosureNumTypeVariant,
            VariantOfImplNumType,
            tuple<VariantElementOfImplCorpusTypeVariantTuple>,
            *mut tuple<VariantOfImplNumType>,
            0,
        >(
            &mut MapImplInitClosureNumTypeVariant { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImplInitClosure<Mapper, Inner0> {
    pub prng: *mut BitGenRef,
    pub _of: std::marker::PhantomData<(Mapper, Inner0)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImplInitClosureConstructorOfClosure<Mapper, Inner0, Inner1, Inner2> {
    pub prng: *mut BitGenRef,
    pub _of: std::marker::PhantomData<(Mapper, Inner0, Inner1, Inner2)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImplInitClosureWasmOpcode {
    pub prng: *mut BitGenRef,
}

impl<Mapper: Copy, Inner0: Copy> MapImplInitClosure<Mapper, Inner0> {
    #[inline]
    pub unsafe fn call_2<T: Copy>(this: *const Self, inner: *mut Inner0) -> tuple<T>
    where
        Inner0: Init<T>,
    {
        tuple::<T>::from_u_2(<Inner0 as Init<T>>::init(inner, *(*this).prng))
    }

    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        ret: *mut tuple<T>,
        this: *const Self,
        inner: *mut Inner0,
    ) where
        T: rt::Destroy + ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        SequenceContainerOfImplBase<U, V, T, W, X>: container_of_impl::Init<T>,
    {
        {
            rt::temp!(t, T);
            <SequenceContainerOfImplBase<U, V, T, W, X> as container_of_impl::Init<T>>::init(
                t.p(),
                inner as *mut SequenceContainerOfImplBase<U, V, T, W, X>,
                *(*this).prng,
            );
            tuple::<T>::construct_from_move(ret, t.live());
        }
    }
}

impl MapImplInitClosureWasmOpcode {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        inner: *mut ElementOfImplWasmOpcode,
        inner_2: *mut ElementOfImplWasmOpcode,
        inner_3: *mut InRangeImpl<u8>,
        inner_4: *mut InRangeImpl<u8>,
        inner_5: *mut ElementOfImplWasmOpcode,
        inner_6: *mut ElementOfImplWasmOpcode,
        inner_7: *mut InRangeImpl<u8>,
        inner_8: *mut InRangeImpl<u8>,
        inner_9: *mut ElementOfImplWasmOpcode,
        inner_10: *mut InRangeImpl<u8>,
        inner_11: *mut ArbitraryImplBool,
        inner_12: *mut ElementOfImplWasmOpcode,
        inner_13: *mut ArbitraryImplBool,
    ) -> TupleElementOfImplCorpusTypeU8U8 {
        TupleElementOfImplCorpusTypeU8U8::new(
            ElementOfImplWasmOpcode::init(inner, *(*this).prng),
            ElementOfImplWasmOpcode::init(inner_2, *(*this).prng),
            InRangeImpl::<u8>::init(inner_3, *(*this).prng),
            InRangeImpl::<u8>::init(inner_4, *(*this).prng),
            ElementOfImplWasmOpcode::init(inner_5, *(*this).prng),
            ElementOfImplWasmOpcode::init(inner_6, *(*this).prng),
            InRangeImpl::<u8>::init(inner_7, *(*this).prng),
            InRangeImpl::<u8>::init(inner_8, *(*this).prng),
            ElementOfImplWasmOpcode::init(inner_9, *(*this).prng),
            InRangeImpl::<u8>::init(inner_10, *(*this).prng),
            ArbitraryImplBool::init(inner_11, *(*this).prng),
            ElementOfImplWasmOpcode::init(inner_12, *(*this).prng),
            ArbitraryImplBool::init(inner_13, *(*this).prng),
        )
    }
}

impl<T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy>
    MapImplInitClosureConstructorOfClosure<ConstructorOfClosure<T, Inner0, Inner1, Inner2>, Inner0, Inner1, Inner2>
{
    #[inline]
    pub unsafe fn call<U: Copy, V: Copy, W: Copy>(
        this: *const Self,
        inner: *mut Inner0,
        inner_2: *mut Inner1,
        inner_3: *mut Inner2,
    ) -> tuple_3<U, V, W>
    where
        Inner0: Init<U>,
        Inner1: Init<V>,
        Inner2: Init<W>,
    {
        tuple_3::<U, V, W>::with_u(
            <Inner0 as Init<U>>::init(inner, *(*this).prng),
            <Inner1 as Init<V>>::init(inner_2, *(*this).prng),
            <Inner2 as Init<W>>::init(inner_3, *(*this).prng),
        )
    }
}

impl MapImplInitClosureBoolArbitraryImpl {
    #[inline]
    pub unsafe fn call_function_type(
        ret: *mut TupleBoolElementOfImplCorpusType,
        this: *const Self,
        inner: *mut VariantOfImplFunctionType,
        inner_2: *mut ArbitraryImplBool,
        inner_3: *mut OneOfImplU32,
    ) {
        {
            rt::temp!(t, VariantTupleVariantTupleVariantTupleListTuple);
            VariantOfImplFunctionType::init(t.p(), inner, *(*this).prng);
            TupleBoolElementOfImplCorpusType::construct_with_u_element_of_impl_corpus_type(
                ret,
                t.live(),
                &mut ArbitraryImplBool::init(inner_2, *(*this).prng),
                &mut OneOfImplU32::init(inner_3, *(*this).prng),
            );
        }
    }
}

impl MapImplInitClosureNumTypeVariant {
    #[inline]
    pub unsafe fn call_num_type(
        this: *const Self,
        inner: *mut VariantOfImplNumType,
    ) -> tuple<VariantElementOfImplCorpusTypeVariantTuple> {
        tuple::<VariantElementOfImplCorpusTypeVariantTuple>::from_u_move_2(&mut VariantOfImplNumType::init(
            inner,
            *(*this).prng,
        ))
    }
}

impl MapImplInitClosureStringMap {
    #[inline]
    pub unsafe fn call_string(
        ret: *mut tuple<ListString>,
        this: *const Self,
        inner: *mut AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
    ) {
        {
            rt::temp!(t, ListString);
            <AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>>::init(
                t.p(),
                inner,
                *(*this).prng,
            );
            tuple::<ListString>::construct_from_move(ret, t.live());
        }
    }
}

impl MapImplInitClosureValue {
    #[inline]
    pub unsafe fn call_value(ret: *mut tuple<CopyableAny>, this: *const Self, inner: *mut Domain<Value>) {
        *ret = {
            rt::temp!(t, CopyableAny);
            Domain::<Value>::init(t.p(), inner, *(*this).prng);
            tuple::<CopyableAny>::from_u_3::<*mut CopyableAny>(t.live())
        };
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImplMutateClosureConstructorOfClosure<
    Inner0,
    Inner1,
    Inner2,
    T,
    U = variant_2<ElementOfImplCorpusType, u32, UnionTriviallyAvailable<0, ElementOfImplCorpusType, u32, 1, 2>>,
    V = ElementOfImplCorpusType,
    W = variant_2<ElementOfImplCorpusType, u32, UnionTriviallyAvailable<0, ElementOfImplCorpusType, u32, 1, 2>>,
> {
    pub this_: *mut MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>,
    pub val: *mut tuple_3<U, V, W>,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImplMutateClosureWasmOpcode {
    pub this_: *mut MapImplU8,
    pub val: *mut TupleElementOfImplCorpusTypeU8U8,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImplMutateClosure<Mapper, Inner0, T, U, V = vector<T, allocator<T>>> {
    pub this_: *mut MapImpl<Mapper, Inner0, T, U, V>,
    pub val: *mut tuple<U>,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
    pub _of: std::marker::PhantomData<T>,
}

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy> MapImplMutateClosure<Mapper, Inner0, T, U, V> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>)
    where
        Inner0: domain_core::Mutate<U, (), (), (), ()>,
    {
        <Inner0 as domain_core::Mutate<U, (), (), (), ()>>::mutate(
            get::<Inner0>(&raw mut (*(*this).this_).inner),
            get::<U>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl<Mapper: Copy, Inner0: Copy, T: Copy> MapImplMutateClosure<Mapper, Inner0, Value, T> {
    #[inline]
    pub unsafe fn call_2<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, const N: bool>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        ContainerOfImplBase<U, V, W, T, X, Y>: Mutate<T, Z, N, 0>,
    {
        <ContainerOfImplBase<U, V, W, T, X, Y> as Mutate<T, Z, N, 0>>::mutate(
            get::<Inner0>(&raw mut (*(*this).this_).inner) as *mut ContainerOfImplBase<U, V, W, T, X, Y>,
            get::<T>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl MapImplMutateClosureWasmOpcode {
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
    ) {
        ElementOfImplWasmOpcode::mutate(
            get_0_10::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(&raw mut (*(*this).this_).inner),
            get_0_10::<ElementOfImplCorpusType, u8, bool>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        ElementOfImplWasmOpcode::mutate(
            get_1_9::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(&raw mut (*(*this).this_).inner),
            get_1_9::<ElementOfImplCorpusType, u8, bool>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        InRangeImpl::<u8>::mutate(
            get_2_9::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(&raw mut (*(*this).this_).inner),
            get_2_9::<ElementOfImplCorpusType, u8, bool>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        InRangeImpl::<u8>::mutate(
            get_3_6::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(&raw mut (*(*this).this_).inner),
            get_3_6::<ElementOfImplCorpusType, u8, bool>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        ElementOfImplWasmOpcode::mutate(
            get_4_6::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(&raw mut (*(*this).this_).inner),
            get_4_6::<ElementOfImplCorpusType, u8, bool>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        ElementOfImplWasmOpcode::mutate(
            get_5_tuple_ref::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(
                &raw mut (*(*this).this_).inner,
            ),
            get_5_tuple_ref::<ElementOfImplCorpusType, u8, bool>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        InRangeImpl::<u8>::mutate(
            get_6_tuple_ref::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(
                &raw mut (*(*this).this_).inner,
            ),
            get_6_tuple_ref::<ElementOfImplCorpusType, u8, bool>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        InRangeImpl::<u8>::mutate(
            get_7_tuple_ref::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(
                &raw mut (*(*this).this_).inner,
            ),
            get_7_tuple_ref::<ElementOfImplCorpusType, u8, bool>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        ElementOfImplWasmOpcode::mutate(
            get_8_tuple_ref::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(
                &raw mut (*(*this).this_).inner,
            ),
            get_8_tuple_ref::<ElementOfImplCorpusType, u8, bool>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        InRangeImpl::<u8>::mutate(
            get_9_tuple_ref::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(
                &raw mut (*(*this).this_).inner,
            ),
            get_9_tuple_ref::<ElementOfImplCorpusType, u8, bool>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        ArbitraryImplBool::mutate(
            get_10_tuple_ref::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(
                &raw mut (*(*this).this_).inner,
            ),
            get_10_tuple_ref::<ElementOfImplCorpusType, u8, bool>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        ElementOfImplWasmOpcode::mutate(
            get_11_tuple_ref::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(
                &raw mut (*(*this).this_).inner,
            ),
            get_11_tuple_ref::<ElementOfImplCorpusType, u8, bool>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        ArbitraryImplBool::mutate(
            get_12_tuple_ref::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(
                &raw mut (*(*this).this_).inner,
            ),
            get_12_tuple_ref::<ElementOfImplCorpusType, u8, bool>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    MapImplMutateClosureConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) where
        Inner0: domain_core::Mutate<U, (), (), (), ()>,
        Inner1: domain_core::Mutate<V, (), (), (), ()>,
        Inner2: domain_core::Mutate<W, (), (), (), ()>,
    {
        <Inner0 as domain_core::Mutate<U, (), (), (), ()>>::mutate(
            get_0_3::<Inner0, Inner1, Inner2>(&raw mut (*(*this).this_).inner),
            get_0_3::<U, V, W>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        <Inner1 as domain_core::Mutate<V, (), (), (), ()>>::mutate(
            get_1_2::<Inner0, Inner1, Inner2>(&raw mut (*(*this).this_).inner),
            get_1_2::<U, V, W>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        <Inner2 as domain_core::Mutate<W, (), (), (), ()>>::mutate(
            get_2_2::<Inner0, Inner1, Inner2>(&raw mut (*(*this).this_).inner),
            get_2_2::<U, V, W>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl MapImplStringBasicString {
    #[inline]
    pub unsafe fn get_value_arbitrary_json_primitive_closure(
        ret: *mut Value,
        this: *const Self,
        v: *const tuple<basic_string<i8>>,
    ) {
        apply_index_get_value_closure_2(
            ret,
            MapImplGetValueClosureStringBasicString { this_: this, v, _of: std::marker::PhantomData },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImplGetValueClosureConstructorOfClosure<
    Inner0,
    Inner1,
    Inner2,
    T,
    U = variant_2<ElementOfImplCorpusType, u32, UnionTriviallyAvailable<0, ElementOfImplCorpusType, u32, 1, 2>>,
    V = ElementOfImplCorpusType,
    W = variant_2<ElementOfImplCorpusType, u32, UnionTriviallyAvailable<0, ElementOfImplCorpusType, u32, 1, 2>>,
> {
    pub this_: *const MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>,
    pub v: *const tuple_3<U, V, W>,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImplGetValueClosureWasmOpcode {
    pub this_: *const MapImplU8,
    pub v: *const TupleElementOfImplCorpusTypeU8U8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImplGetValueClosure<Mapper, Inner0, T, U, V = vector<T, allocator<T>>> {
    pub this_: *const MapImpl<Mapper, Inner0, T, U, V>,
    pub v: *const tuple<U>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy, Inner0: Copy> MapImplGetValueClosure<ArbitraryJsonPrimitiveClosure<T>, Inner0, Value, T> {
    #[inline]
    pub unsafe fn call_usize<U: Copy>(ret: *mut Value, this: *const Self, i: integral_constant<usize>)
    where
        ArbitraryJsonPrimitiveClosure<T>: json_unittest::Call<T>,
    {
        <ArbitraryJsonPrimitiveClosure<T> as json_unittest::Call<T>>::call(
            ret,
            &raw const (*(*this).this_).mapper,
            DomainBase::<Inner0, T, T, U, U>::get_value(
                get_t::<Inner0>(&raw const (*(*this).this_).inner) as *const DomainBase<Inner0, T, T, U, U>,
                *get_t::<T>((*this).v),
            ),
        );
    }
}

impl MapImplGetValueClosureStringBasicString {
    #[inline]
    pub unsafe fn call_arbitrary_json_primitive_closure(
        ret: *mut Value,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            ArbitraryJsonPrimitiveClosure::<basic_string<i8>>::call(ret, &raw const (*(*this).this_).mapper, {
                ContainerOfImplBaseI8CharTraits::get_value_2(
                    t.p(),
                    get_t::<ArbitraryImplString>(&raw const (*(*this).this_).inner)
                        as *const ContainerOfImplBaseI8CharTraits,
                    get_t::<basic_string<i8>>((*this).v),
                );
                t.live()
            });
        }
    }
}

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy> MapImplGetValueClosure<Mapper, Inner0, T, U> {
    #[inline]
    pub unsafe fn call_usize_2<V: Copy>(this: *const Self, i: integral_constant<usize>) -> T
    where
        Mapper: regexp_fuzzer::Call_2<V, T>,
        Inner0: GetValue<U, V, ()>,
    {
        <Mapper as regexp_fuzzer::Call_2<V, T>>::call(
            &raw const (*(*this).this_).mapper,
            <Inner0 as GetValue<U, V, ()>>::get_value(
                get_t::<Inner0>(&raw const (*(*this).this_).inner),
                get_t::<U>((*this).v),
            ),
        )
    }
}

impl<Mapper: Copy, T: Copy, U: Copy, V: Copy> MapImplGetValueClosure<Mapper, InRangeImpl<T>, U, T, V> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> U
    where
        Mapper: regexp_fuzzer::Call<T, U>,
    {
        <Mapper as regexp_fuzzer::Call<T, U>>::call(
            &raw const (*(*this).this_).mapper,
            DomainBase::<InRangeImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::get_value(
                get_t::<InRangeImpl<T>>(&raw const (*(*this).this_).inner)
                    as *const DomainBase<InRangeImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>,
                *get_t::<T>((*this).v),
            ),
        )
    }
}

impl<T: Copy>
    MapImplGetValueClosure<
        ArbitraryBytesClosure<T>,
        OneOfImplI8,
        T,
        VariantElementOfImplCorpusTypeI8,
        vector<T, allocator<T>>,
    >
{
    #[inline]
    pub unsafe fn call_usize_3(this: *const Self, i: integral_constant<usize>) -> T
    where
        ArbitraryBytesClosure<T>: regexp_fuzzer::Call<i8, T>,
    {
        <ArbitraryBytesClosure<T> as regexp_fuzzer::Call<i8, T>>::call(
            &raw const (*(*this).this_).mapper,
            OneOfImplI8::get_value(
                get_t::<OneOfImplI8>(&raw const (*(*this).this_).inner),
                get_t::<VariantElementOfImplCorpusTypeI8>((*this).v),
            ),
        )
    }
}

impl MapImplGetValueClosureWasmOpcode {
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
            &raw const (*(*this).this_).mapper,
            ElementOfImplWasmOpcode::get_value(
                get_t_0_7::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_t_0_7::<ElementOfImplCorpusType, u8, bool>((*this).v),
            ),
            ElementOfImplWasmOpcode::get_value(
                get_t_1_6::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_t_1_6::<ElementOfImplCorpusType, u8, bool>((*this).v),
            ),
            DomainBaseU8InRangeImpl::get_value(
                get_t_2_7::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(
                    &raw const (*(*this).this_).inner,
                ) as *const DomainBaseU8InRangeImpl,
                *get_t_2_7::<ElementOfImplCorpusType, u8, bool>((*this).v),
            ),
            DomainBaseU8InRangeImpl::get_value(
                get_t_3_6::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(
                    &raw const (*(*this).this_).inner,
                ) as *const DomainBaseU8InRangeImpl,
                *get_t_3_6::<ElementOfImplCorpusType, u8, bool>((*this).v),
            ),
            ElementOfImplWasmOpcode::get_value(
                get_t_4_4::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_t_4_4::<ElementOfImplCorpusType, u8, bool>((*this).v),
            ),
            ElementOfImplWasmOpcode::get_value(
                get_t_5_4::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_t_5_4::<ElementOfImplCorpusType, u8, bool>((*this).v),
            ),
            DomainBaseU8InRangeImpl::get_value(
                get_t_6_2::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(
                    &raw const (*(*this).this_).inner,
                ) as *const DomainBaseU8InRangeImpl,
                *get_t_6_2::<ElementOfImplCorpusType, u8, bool>((*this).v),
            ),
            DomainBaseU8InRangeImpl::get_value(
                get_t_7_2::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(
                    &raw const (*(*this).this_).inner,
                ) as *const DomainBaseU8InRangeImpl,
                *get_t_7_2::<ElementOfImplCorpusType, u8, bool>((*this).v),
            ),
            ElementOfImplWasmOpcode::get_value(
                get_t_8_2::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_t_8_2::<ElementOfImplCorpusType, u8, bool>((*this).v),
            ),
            DomainBaseU8InRangeImpl::get_value(
                get_t_9::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(
                    &raw const (*(*this).this_).inner,
                ) as *const DomainBaseU8InRangeImpl,
                *get_t_9::<ElementOfImplCorpusType, u8, bool>((*this).v),
            ),
            DomainBaseBoolArbitraryImpl::get_value(
                get_t_10::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(
                    &raw const (*(*this).this_).inner,
                ) as *const DomainBaseBoolArbitraryImpl,
                *get_t_10::<ElementOfImplCorpusType, u8, bool>((*this).v),
            ),
            ElementOfImplWasmOpcode::get_value(
                get_t_11::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_t_11::<ElementOfImplCorpusType, u8, bool>((*this).v),
            ),
            DomainBaseBoolArbitraryImpl::get_value(
                get_t_12::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(
                    &raw const (*(*this).this_).inner,
                ) as *const DomainBaseBoolArbitraryImpl,
                *get_t_12::<ElementOfImplCorpusType, u8, bool>((*this).v),
            ),
        )
    }
}

impl MapImplGetValueClosureI32InRangeImpl {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> FuzzBinopOp {
        ConstructorOfClosureFuzzBinopOp::call(
            &raw const (*(*this).this_).mapper,
            DomainBaseI32InRangeImpl::get_value(
                get_t_0_2::<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>(&raw const (*(*this).this_).inner)
                    as *const DomainBaseI32InRangeImpl,
                *get_t_0_2::<i32, i32, tuple<i32>>((*this).v),
            ),
            DomainBaseI32InRangeImpl::get_value(
                get_t_1::<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>(&raw const (*(*this).this_).inner)
                    as *const DomainBaseI32InRangeImpl,
                *get_t_1::<i32, i32, tuple<i32>>((*this).v),
            ),
            MapImplI32::get_value(
                get_t_2_2::<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>(&raw const (*(*this).this_).inner),
                get_t_2_2::<i32, i32, tuple<i32>>((*this).v),
            ),
        )
    }
}

impl MapImplGetValueClosureSharedFlag {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> RefType {
        ConstructorOfClosureRefType::call(
            &raw const (*(*this).this_).mapper,
            VariantOfImplGenericKind::get_value(
                get_t_0_2::<VariantOfImplGenericKind, ElementOfImplSharedFlag, ElementOfImpl<Nullability>>(
                    &raw const (*(*this).this_).inner,
                ),
                get_t_0_2::<VariantU32ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType>(
                    (*this).v,
                ),
            ),
            ElementOfImplSharedFlag::get_value(
                get_t_1::<VariantOfImplGenericKind, ElementOfImplSharedFlag, ElementOfImpl<Nullability>>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_t_1::<VariantU32ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType>(
                    (*this).v,
                ),
            ),
            <ElementOfImpl<Nullability>>::get_value(
                get_t_2_2::<VariantOfImplGenericKind, ElementOfImplSharedFlag, ElementOfImpl<Nullability>>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_t_2_2::<VariantU32ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType>(
                    (*this).v,
                ),
            ),
        )
    }
}

impl MapImplGetValueClosureBoolArbitraryImpl {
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
                &raw const (*(*this).this_).mapper,
                {
                    VariantOfImplFunctionType::get_value(
                        t.p(),
                        get_t_0_2::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>(
                            &raw const (*(*this).this_).inner,
                        ),
                        get_t_0_2::<
                            VariantTupleVariantTupleVariantTupleListTuple,
                            bool,
                            VariantU32ElementOfImplCorpusType,
                        >((*this).v),
                    );
                    t.live()
                },
                &mut DomainBaseBoolArbitraryImpl::get_value(
                    get_t_1::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>(
                        &raw const (*(*this).this_).inner,
                    ) as *const DomainBaseBoolArbitraryImpl,
                    *get_t_1::<VariantTupleVariantTupleVariantTupleListTuple, bool, VariantU32ElementOfImplCorpusType>(
                        (*this).v,
                    ),
                ),
                &mut OneOfImplU32::get_value(
                    get_t_2_2::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>(
                        &raw const (*(*this).this_).inner,
                    ),
                    get_t_2_2::<VariantTupleVariantTupleVariantTupleListTuple, bool, VariantU32ElementOfImplCorpusType>(
                        (*this).v,
                    ),
                ),
            );
        }
    }
}

impl MapImplGetValueClosureNumTypeVariant {
    #[inline]
    pub unsafe fn call_constructor_of_closure(this: *const Self, i: integral_constant<usize>) -> ValType {
        ConstructorOfClosureValType::<VariantOfImplNumType>::call(
            &raw const (*(*this).this_).mapper,
            &mut VariantOfImplNumType::get_value(
                get_t::<VariantOfImplNumType>(&raw const (*(*this).this_).inner),
                get_t::<VariantElementOfImplCorpusTypeVariantTuple>((*this).v),
            ),
        )
    }
}

impl<T: Copy, Inner0: Copy, U: Copy>
    MapImplGetValueClosure<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, list<U, allocator<U>>>
{
    #[inline]
    pub unsafe fn call_usize_4<V: Copy>(ret: *mut Value, this: *const Self, i: integral_constant<usize>)
    where
        T: rt::Destroy,
        ContainerOfImplBase<Inner0, T, V, list<U, allocator<U>>>: container_of_impl::GetValue<T, list<U, allocator<U>>>,
    {
        {
            rt::temp!(t, T);
            rt::known((*(*this).this_).mapper)(ret, {
                <ContainerOfImplBase<Inner0, T, V, list<U, allocator<U>>> as container_of_impl::GetValue<
                    T,
                    list<U, allocator<U>>,
                >>::get_value(
                    t.p(),
                    get_t::<Inner0>(&raw const (*(*this).this_).inner)
                        as *const ContainerOfImplBase<Inner0, T, V, list<U, allocator<U>>>,
                    get_t::<list<U, allocator<U>>>((*this).v),
                );
                t.live()
            });
        }
    }
}

impl MapImplGetValueClosureValue {
    #[inline]
    pub unsafe fn call_fn(ret: *mut basic_string<i8>, this: *const Self, i: integral_constant<usize>) {
        {
            rt::temp!(t, Value);
            rt::known((*(*this).this_).mapper)(ret, {
                Domain::<Value>::get_value_copyable_any(
                    t.p(),
                    get_t::<Domain<Value>>(&raw const (*(*this).this_).inner),
                    get_t::<CopyableAny>((*this).v),
                );
                t.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImplValidateCorpusValueClosureConstructorOfClosure<
    Inner0,
    Inner1,
    Inner2,
    T,
    U = variant_2<ElementOfImplCorpusType, u32, UnionTriviallyAvailable<0, ElementOfImplCorpusType, u32, 1, 2>>,
    V = ElementOfImplCorpusType,
    W = variant_2<ElementOfImplCorpusType, u32, UnionTriviallyAvailable<0, ElementOfImplCorpusType, u32, 1, 2>>,
> {
    pub result: *mut Status,
    pub this_: *const MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>,
    pub corpus_value: *const tuple_3<U, V, W>,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImplValidateCorpusValueClosureWasmOpcode {
    pub result: *mut Status,
    pub this_: *const MapImplU8,
    pub corpus_value: *const TupleElementOfImplCorpusTypeU8U8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImplValidateCorpusValueClosure<Mapper, Inner0, T, U, V = vector<T, allocator<T>>> {
    pub result: *mut Status,
    pub this_: *const MapImpl<Mapper, Inner0, T, U, V>,
    pub corpus_value: *const tuple<U>,
    pub _of: std::marker::PhantomData<T>,
}

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy> MapImplValidateCorpusValueClosure<Mapper, Inner0, T, U, V> {
    #[inline]
    pub unsafe fn call(this: *const Self, mut i: integral_constant<usize>)
    where
        Inner0: ValidateCorpusValue<U, (), (), (), (), ()>,
    {
        MapImplValidateCorpusValueClosureUsize::<Mapper, Inner0, T, U, V>::call(
            &MapImplValidateCorpusValueClosureUsize::<Mapper, Inner0, T, U, V> {
                result: (*this).result,
                i: &raw mut i,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl<Mapper: Copy, Inner0: Copy, T: Copy> MapImplValidateCorpusValueClosure<Mapper, Inner0, Value, T> {
    #[inline]
    pub unsafe fn call_2<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *const Self,
        mut i: integral_constant<usize>,
    ) where
        ContainerOfImplBase<U, V, W, T, X, Y>: container_of_impl::ValidateCorpusValue<T>,
    {
        <MapImplValidateCorpusValueClosureUsize<Mapper, Inner0, Value, T>>::call_2::<U, V, W, X, Y>(
            &MapImplValidateCorpusValueClosureUsize::<Mapper, Inner0, Value, T, VectorValueAllocator> {
                result: (*this).result,
                i: &raw mut i,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl MapImplValidateCorpusValueClosureWasmOpcode {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        mut i: integral_constant<usize>,
        mut i_2: integral_constant<usize>,
        mut i_3: integral_constant<usize>,
        mut i_4: integral_constant<usize>,
        mut i_5: integral_constant<usize>,
        mut i_6: integral_constant<usize>,
        mut i_7: integral_constant<usize>,
        mut i_8: integral_constant<usize>,
        mut i_9: integral_constant<usize>,
        mut i_10: integral_constant<usize>,
        mut i_11: integral_constant<usize>,
        mut i_12: integral_constant<usize>,
        mut i_13: integral_constant<usize>,
    ) {
        let t = MapImplValidateCorpusValueClosureUsizeUsize {
            result: (*this).result,
            i: &raw mut i,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
        };
        MapImplValidateCorpusValueClosureUsizeUsize::call_2::<0>(&raw const t);
        let t_2 = MapImplValidateCorpusValueClosureUsizeUsize {
            result: (*this).result,
            i: &raw mut i_2,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
        };
        MapImplValidateCorpusValueClosureUsizeUsize::call_2::<1>(&raw const t_2);
        let t_3 = MapImplValidateCorpusValueClosureUsizeUsize {
            result: (*this).result,
            i: &raw mut i_3,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
        };
        MapImplValidateCorpusValueClosureUsizeUsize::call::<InRangeImpl<u8>, u8, 2>(&raw const t_3);
        let t_4 = MapImplValidateCorpusValueClosureUsizeUsize {
            result: (*this).result,
            i: &raw mut i_4,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
        };
        MapImplValidateCorpusValueClosureUsizeUsize::call::<InRangeImpl<u8>, u8, 3>(&raw const t_4);
        let t_5 = MapImplValidateCorpusValueClosureUsizeUsize {
            result: (*this).result,
            i: &raw mut i_5,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
        };
        MapImplValidateCorpusValueClosureUsizeUsize::call_2::<4>(&raw const t_5);
        let t_6 = MapImplValidateCorpusValueClosureUsizeUsize {
            result: (*this).result,
            i: &raw mut i_6,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
        };
        MapImplValidateCorpusValueClosureUsizeUsize::call_2::<5>(&raw const t_6);
        let t_7 = MapImplValidateCorpusValueClosureUsizeUsize {
            result: (*this).result,
            i: &raw mut i_7,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
        };
        MapImplValidateCorpusValueClosureUsizeUsize::call::<InRangeImpl<u8>, u8, 6>(&raw const t_7);
        let t_8 = MapImplValidateCorpusValueClosureUsizeUsize {
            result: (*this).result,
            i: &raw mut i_8,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
        };
        MapImplValidateCorpusValueClosureUsizeUsize::call::<InRangeImpl<u8>, u8, 7>(&raw const t_8);
        let t_9 = MapImplValidateCorpusValueClosureUsizeUsize {
            result: (*this).result,
            i: &raw mut i_9,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
        };
        MapImplValidateCorpusValueClosureUsizeUsize::call_2::<8>(&raw const t_9);
        let t_10 = MapImplValidateCorpusValueClosureUsizeUsize {
            result: (*this).result,
            i: &raw mut i_10,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
        };
        MapImplValidateCorpusValueClosureUsizeUsize::call::<InRangeImpl<u8>, u8, 9>(&raw const t_10);
        let t_11 = MapImplValidateCorpusValueClosureUsizeUsize {
            result: (*this).result,
            i: &raw mut i_11,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
        };
        MapImplValidateCorpusValueClosureUsizeUsize::call::<ArbitraryImplBool, bool, 10>(&raw const t_11);
        let t_12 = MapImplValidateCorpusValueClosureUsizeUsize {
            result: (*this).result,
            i: &raw mut i_12,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
        };
        MapImplValidateCorpusValueClosureUsizeUsize::call_2::<11>(&raw const t_12);
        MapImplValidateCorpusValueClosureUsizeUsize::call::<ArbitraryImplBool, bool, 12>(
            &MapImplValidateCorpusValueClosureUsizeUsize {
                result: (*this).result,
                i: &raw mut i_13,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
            },
        );
    }
}

impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    MapImplValidateCorpusValueClosureConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        mut i: integral_constant<usize>,
        mut i_2: integral_constant<usize>,
        mut i_3: integral_constant<usize>,
    ) where
        Inner0: ValidateCorpusValue<U, (), (), (), (), ()>,
        Inner1: ValidateCorpusValue<V, (), (), (), (), ()>,
        Inner2: ValidateCorpusValue<W, (), (), (), (), ()>,
    {
        let t = MapImplValidateCorpusValueClosureUsize_2::<Inner0, Inner1, Inner2, T, U, V, W> {
            result: (*this).result,
            i: &raw mut i,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
            _of: std::marker::PhantomData,
        };
        MapImplValidateCorpusValueClosureUsize_2::<Inner0, Inner1, Inner2, T, U, V, W>::call::<Inner0, U, 0>(
            &raw const t,
        );
        let t_2 = MapImplValidateCorpusValueClosureUsize_2::<Inner0, Inner1, Inner2, T, U, V, W> {
            result: (*this).result,
            i: &raw mut i_2,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
            _of: std::marker::PhantomData,
        };
        MapImplValidateCorpusValueClosureUsize_2::<Inner0, Inner1, Inner2, T, U, V, W>::call::<Inner1, V, 1>(
            &raw const t_2,
        );
        MapImplValidateCorpusValueClosureUsize_2::<Inner0, Inner1, Inner2, T, U, V, W>::call::<Inner2, W, 2>(
            &MapImplValidateCorpusValueClosureUsize_2::<Inner0, Inner1, Inner2, T, U, V, W> {
                result: (*this).result,
                i: &raw mut i_3,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl MapImplValidateCorpusValueClosureSharedFlag {
    #[inline]
    pub unsafe fn call_constructor_of_closure(
        this: *const Self,
        mut i: integral_constant<usize>,
        mut i_2: integral_constant<usize>,
        mut i_3: integral_constant<usize>,
    ) {
        let t = MapImplValidateCorpusValueClosureUsizeGenericKind {
            result: (*this).result,
            i: &raw mut i,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
            _of: std::marker::PhantomData,
        };
        MapImplValidateCorpusValueClosureUsizeGenericKind::call::<
            VariantOfImplGenericKind,
            VariantU32ElementOfImplCorpusType,
            0,
        >(&raw const t);
        let t_2 = MapImplValidateCorpusValueClosureUsizeGenericKind {
            result: (*this).result,
            i: &raw mut i_2,
            this_: (*this).this_,
            corpus_value: (*this).corpus_value,
            _of: std::marker::PhantomData,
        };
        MapImplValidateCorpusValueClosureUsizeGenericKind::call_2::<StrongAlias<SharedFlagTag, bool>, 1>(
            &raw const t_2,
        );
        MapImplValidateCorpusValueClosureUsizeGenericKind::call_2::<Nullability, 2>(
            &MapImplValidateCorpusValueClosureUsizeGenericKind {
                result: (*this).result,
                i: &raw mut i_3,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
                _of: std::marker::PhantomData,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImplValidateCorpusValueClosureUsize_2<
    Inner0,
    Inner1,
    Inner2,
    T,
    U = variant_2<ElementOfImplCorpusType, u32, UnionTriviallyAvailable<0, ElementOfImplCorpusType, u32, 1, 2>>,
    V = ElementOfImplCorpusType,
    W = variant_2<ElementOfImplCorpusType, u32, UnionTriviallyAvailable<0, ElementOfImplCorpusType, u32, 1, 2>>,
> {
    pub result: *mut Status,
    pub i: *mut integral_constant<usize>,
    pub this_: *const MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>,
    pub corpus_value: *const tuple_3<U, V, W>,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImplValidateCorpusValueClosureUsizeUsize {
    pub result: *mut Status,
    pub i: *mut integral_constant<usize>,
    pub this_: *const MapImplU8,
    pub corpus_value: *const TupleElementOfImplCorpusTypeU8U8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImplValidateCorpusValueClosureUsize<Mapper, Inner0, T, U, V = vector<T, allocator<T>>> {
    pub result: *mut Status,
    pub i: *mut integral_constant<usize>,
    pub this_: *const MapImpl<Mapper, Inner0, T, U, V>,
    pub corpus_value: *const tuple<U>,
    pub _of: std::marker::PhantomData<T>,
}

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy>
    MapImplValidateCorpusValueClosureUsize<Mapper, Inner0, T, U, V>
{
    #[inline]
    pub unsafe fn call(this: *const Self)
    where
        Inner0: ValidateCorpusValue<U, (), (), (), (), ()>,
    {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        <Inner0 as ValidateCorpusValue<U, (), (), (), (), ()>>::validate_corpus_value(
            &raw mut s,
            get_t::<Inner0>(&raw const (*(*this).this_).inner),
            get_t::<U>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t, Status);
            Status::assign_move((*this).result, {
                prefix(
                    t.p(),
                    &raw const s,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t.live()
            });
        }
    }
}

impl<Mapper: Copy, Inner0: Copy, T: Copy> MapImplValidateCorpusValueClosureUsize<Mapper, Inner0, Value, T> {
    #[inline]
    pub unsafe fn call_2<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(this: *const Self)
    where
        ContainerOfImplBase<U, V, W, T, X, Y>: container_of_impl::ValidateCorpusValue<T>,
    {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        <ContainerOfImplBase<U, V, W, T, X, Y> as container_of_impl::ValidateCorpusValue<T>>::validate_corpus_value(
            &raw mut s,
            get_t::<Inner0>(&raw const (*(*this).this_).inner) as *const ContainerOfImplBase<U, V, W, T, X, Y>,
            get_t::<T>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t, Status);
            Status::assign_move((*this).result, {
                prefix(
                    t.p(),
                    &raw const s,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t.live()
            });
        }
    }
}

impl MapImplValidateCorpusValueClosureUsizeUsize {
    #[inline]
    pub unsafe fn call_2<const N: usize>(this: *const Self)
    where
        *const TupleWasmOpcodeElementOfImplU8: Get_7<ElementOfImplWasmOpcode, N>,
        *const TupleElementOfImplCorpusTypeU8U8: Get_7<ElementOfImplCorpusType, N>,
    {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        ElementOfImplWasmOpcode::validate_corpus_value(
            &raw mut s,
            <*const TupleWasmOpcodeElementOfImplU8 as Get_7<ElementOfImplWasmOpcode, N>>::get(
                &raw const (*(*this).this_).inner,
            ),
            *<*const TupleElementOfImplCorpusTypeU8U8 as Get_7<ElementOfImplCorpusType, N>>::get((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t, Status);
            Status::assign_move((*this).result, {
                prefix(
                    t.p(),
                    &raw const s,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, const N: usize>(this: *const Self)
    where
        T: ValidateCorpusValue<U, (), (), (), (), ()>,
        *const TupleWasmOpcodeElementOfImplU8: Get_7<T, N>,
        *const TupleElementOfImplCorpusTypeU8U8: Get_7<U, N>,
    {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        <T as ValidateCorpusValue<U, (), (), (), (), ()>>::validate_corpus_value(
            &raw mut s,
            <*const TupleWasmOpcodeElementOfImplU8 as Get_7<T, N>>::get(&raw const (*(*this).this_).inner),
            <*const TupleElementOfImplCorpusTypeU8U8 as Get_7<U, N>>::get((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t, Status);
            Status::assign_move((*this).result, {
                prefix(
                    t.p(),
                    &raw const s,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t.live()
            });
        }
    }
}

impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    MapImplValidateCorpusValueClosureUsize_2<Inner0, Inner1, Inner2, T, U, V, W>
{
    #[inline]
    pub unsafe fn call<X: Copy, Y: Copy, const N: usize>(this: *const Self)
    where
        X: ValidateCorpusValue<Y, (), (), (), (), ()>,
        *const tuple_3<Inner0, Inner1, Inner2>: Get<*const X, N, Inner0, Inner1, Inner2>,
        *const tuple_3<U, V, W>: Get<*const Y, N, U, V, W>,
    {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        <X as ValidateCorpusValue<Y, (), (), (), (), ()>>::validate_corpus_value(
            &raw mut s,
            <*const tuple_3<Inner0, Inner1, Inner2> as Get<*const X, N, Inner0, Inner1, Inner2>>::get(
                &raw const (*(*this).this_).inner,
            ),
            <*const tuple_3<U, V, W> as Get<*const Y, N, U, V, W>>::get((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t, Status);
            Status::assign_move((*this).result, {
                prefix(
                    t.p(),
                    &raw const s,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t.live()
            });
        }
    }
}

impl MapImplValidateCorpusValueClosureUsizeGenericKind {
    #[inline]
    pub unsafe fn call_2<T: Copy, const N: usize>(this: *const Self)
    where
        *const TupleSharedFlagElementOfImpl: Get<
                *const ElementOfImpl<T>,
                N,
                VariantOfImplGenericKind,
                ElementOfImplSharedFlag,
                ElementOfImpl<Nullability>,
            >,
        *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant: Get<
                *const ElementOfImplCorpusType,
                N,
                VariantU32ElementOfImplCorpusType,
                ElementOfImplCorpusType,
                ElementOfImplCorpusType,
            >,
    {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        <ElementOfImpl<T>>::validate_corpus_value(
            &raw mut s,
            <*const TupleSharedFlagElementOfImpl as Get<
                *const ElementOfImpl<T>,
                N,
                VariantOfImplGenericKind,
                ElementOfImplSharedFlag,
                ElementOfImpl<Nullability>,
            >>::get(&raw const (*(*this).this_).inner),
            *<*const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant as Get<
                *const ElementOfImplCorpusType,
                N,
                VariantU32ElementOfImplCorpusType,
                ElementOfImplCorpusType,
                ElementOfImplCorpusType,
            >>::get((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        {
            rt::temp!(t, Status);
            Status::assign_move((*this).result, {
                prefix(
                    t.p(),
                    &raw const s,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Invalid value for Map()-ed domain".as_ptr(),
                        __size: 33,
                        _of: std::marker::PhantomData,
                    },
                );
                t.live()
            });
        }
    }
}

impl rt::Destroy for MapImplBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplBool) { MapImplBool::destroy(this) }
}

impl rt::Destroy for MapImplF64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplF64) { MapImplF64::destroy(this) }
}

impl rt::Destroy for MapImplStringBasicString {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplStringBasicString) { MapImplStringBasicString::destroy_2(this) }
}

impl rt::Destroy for MapImplFlag {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplFlag) { MapImplFlag::destroy_arbitrary_flags_closure(this) }
}

impl rt::Destroy for MapImplI8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplI8) { MapImplI8::destroy(this) }
}

impl rt::Destroy for MapImplI8_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplI8_2) { MapImplI8_2::destroy(this) }
}

impl rt::Destroy for MapImplI8InRangeImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplI8InRangeImpl) { MapImplI8InRangeImpl::destroy(this) }
}

impl rt::Destroy for MapImplI8InRangeImpl_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplI8InRangeImpl_2) { MapImplI8InRangeImpl_2::destroy(this) }
}

impl rt::Destroy for MapImplI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplI32) { MapImplI32::destroy(this) }
}

impl rt::Destroy for MapImplU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplU8) { MapImplU8::destroy(this) }
}

impl rt::Destroy for MapImplNumType {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplNumType) { MapImplNumType::destroy_constructor_of_closure(this) }
}

impl rt::Destroy for MapImplArbitraryBinopStructureClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplArbitraryBinopStructureClosure) {
        MapImplArbitraryBinopStructureClosure::destroy(this)
    }
}

impl rt::Destroy for MapImplNullability {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplNullability) { MapImplNullability::destroy(this) }
}

impl rt::Destroy for MapImplU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplU32) { MapImplU32::destroy_constructor_of_closure(this) }
}

impl rt::Destroy for MapImplNumTypeVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplNumTypeVariant) { MapImplNumTypeVariant::destroy(this) }
}

impl rt::Destroy for MapImplStringMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplStringMap) { MapImplStringMap::destroy_2(this) }
}

impl rt::Destroy for MapImplValueVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplValueVector) { MapImplValueVector::destroy_fn(this) }
}

impl rt::Destroy for MapImplValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplValue) { MapImplValue::destroy_2(this) }
}

impl Init<tuple<bool>> for MapImplBool {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> tuple<bool> { MapImplBool::init_bit_gen_ref(this, prng) }
}

impl<T: Copy> Init<tuple<i8>> for MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>
where
    vector<T, allocator<T>>: rt::Destroy,
    DomainBase<Self, T, tuple<i8>, VectorI8TupleAllocator, vector<T, allocator<T>>>: ReportBadSeedAndExit<T>,
    MapImplValidateCorpusValueClosure<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>:
        ApplyIndex_3,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
{
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> tuple<i8> {
        MapImpl::<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>::init_bit_gen_ref(
            this, prng,
        )
    }
}

impl Init<tuple<f64>> for MapImplF64 {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> tuple<f64> { MapImplF64::init_bit_gen_ref_2(this, prng) }
}

impl Init<tuple<VariantFlag>> for MapImplFlag {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> tuple<VariantFlag> {
        MapImplFlag::init_bit_gen_ref_2(this, prng)
    }
}

impl Init<tuple<tuple<usize>>> for MapImplNumType {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> tuple<tuple<usize>> {
        MapImplNumType::init_bit_gen_ref_2(this, prng)
    }
}

impl<T: Copy, Mapper: Copy, Inner0: Copy, U: Copy> domain_core::Init<tuple<T>, U, ()>
    for MapImpl<Mapper, Inner0, Value, T>
where
    optional_2<tuple<T>, __optional_move_base<tuple<T>, __optional_destruct_base<tuple<T>>>>: rt::Destroy,
    DomainBase<Self, Value, tuple<T>>: WithSeeds<Value, Self, U, ()>,
    T: ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    MapImplInitClosure<Mapper, Inner0>: assembler::Call_2<tuple<T>, *mut Inner0, Inner0>,
{
    #[inline(always)]
    unsafe fn init(ret: *mut tuple<T>, this: *mut Self, prng: BitGenRef) {
        <MapImpl<Mapper, Inner0, Value, T>>::init::<U>(ret, this, prng)
    }
}

impl<T: Copy> Init<tuple<VariantElementOfImplCorpusTypeI8>>
    for MapImpl<ArbitraryBytesClosure<T>, OneOfImplI8, T, VariantElementOfImplCorpusTypeI8, vector<T, allocator<T>>>
where
    vector<T, allocator<T>>: rt::Destroy,
    DomainBase<
        Self,
        T,
        tuple<VariantElementOfImplCorpusTypeI8>,
        VectorI8VariantTupleAllocator,
        vector<T, allocator<T>>,
    >: ReportBadSeedAndExit<T>,
    MapImplValidateCorpusValueClosure<
        ArbitraryBytesClosure<T>,
        OneOfImplI8,
        T,
        VariantElementOfImplCorpusTypeI8,
        vector<T, allocator<T>>,
    >: ApplyIndex_3,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
{
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> tuple<VariantElementOfImplCorpusTypeI8> {
        MapImpl::<ArbitraryBytesClosure<T>, OneOfImplI8, T, VariantElementOfImplCorpusTypeI8, vector<T, allocator<T>>>::init_bit_gen_ref_3(this, prng)
    }
}

impl Init<tuple<i32>> for MapImplI32 {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> tuple<i32> {
        MapImplI32::init_arbitrary_binop_structure_closure(this, prng)
    }
}

impl Init<TupleElementOfImplCorpusTypeU8U8> for MapImplU8 {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> TupleElementOfImplCorpusTypeU8U8 { MapImplU8::init(this, prng) }
}

impl Init<TupleI32I32Tuple> for MapImplArbitraryBinopStructureClosure {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> TupleI32I32Tuple {
        MapImplArbitraryBinopStructureClosure::init(this, prng)
    }
}

impl Init<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant> for MapImplNullability {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant {
        MapImplNullability::init(this, prng)
    }
}

impl domain_core::Init<TupleBoolElementOfImplCorpusType, (), ()> for MapImplU32 {
    #[inline(always)]
    unsafe fn init(ret: *mut TupleBoolElementOfImplCorpusType, this: *mut Self, prng: BitGenRef) {
        MapImplU32::init(ret, this, prng)
    }
}

impl Init<tuple<VariantElementOfImplCorpusTypeVariantTuple>> for MapImplNumTypeVariant {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> tuple<VariantElementOfImplCorpusTypeVariantTuple> {
        MapImplNumTypeVariant::init_constructor_of_closure(this, prng)
    }
}

impl domain_core::Init<tuple<CopyableAny>, (), ()> for MapImplValue {
    #[inline(always)]
    unsafe fn init(ret: *mut tuple<CopyableAny>, this: *mut Self, prng: BitGenRef) {
        MapImplValue::init_fn(ret, this, prng)
    }
}

pub type MapImplInitClosureI8InRangeImpl = MapImplInitClosure<ArbitraryBytesClosure<u8>, OneOfImplI8>;

pub type MapImplInitClosureStringBasicString =
    MapImplInitClosure<ArbitraryJsonPrimitiveClosure<basic_string<i8>>, ArbitraryImplString>;

pub type MapImplInitClosureNumTypeVariant =
    MapImplInitClosure<ConstructorOfClosureValType<VariantOfImplNumType>, VariantOfImplNumType>;

pub type MapImplInitClosureStringMap = MapImplInitClosure<
    Option<unsafe fn(*mut Value, *const MapValueString)>,
    AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
>;

pub type MapImplInitClosureI32InRangeImpl = MapImplInitClosureConstructorOfClosure<
    ConstructorOfClosureFuzzBinopOp,
    InRangeImpl<i32>,
    InRangeImpl<i32>,
    MapImplI32,
>;

pub type MapImplInitClosureSharedFlag = MapImplInitClosureConstructorOfClosure<
    ConstructorOfClosureRefType,
    VariantOfImplGenericKind,
    ElementOfImplSharedFlag,
    ElementOfImpl<Nullability>,
>;

pub type MapImplInitClosureI8InRangeImpl_2 = MapImplInitClosure<ArbitraryBytesClosure<u16>, OneOfImplI8>;

pub type MapImplInitClosureF64 = MapImplInitClosure<ArbitraryJsonPrimitiveClosure<f64>, ArbitraryImplF64>;

pub type MapImplInitClosureBoolArbitraryImpl = MapImplInitClosureConstructorOfClosure<
    ConstructorOfClosureSubType,
    VariantOfImplFunctionType,
    ArbitraryImplBool,
    OneOfImplU32,
>;

pub type MapImplInitClosureI8 = MapImplInitClosure<ArbitraryBytesClosure<u8>, InRangeImpl<i8>>;

pub type MapImplInitClosureNumType =
    MapImplInitClosure<ConstructorOfClosureValType<AggregateOfImplValueType>, AggregateOfImplValueType>;

pub type MapImplInitClosureI8_2 = MapImplInitClosure<ArbitraryBytesClosure<u16>, InRangeImpl<i8>>;

pub type MapImplInitClosureValueVector =
    MapImplInitClosure<Option<unsafe fn(*mut Value, *const VectorValueAllocator)>, SequenceContainerOfImplValue>;

pub type MapImplInitClosureValue =
    MapImplInitClosure<Option<unsafe fn(*mut basic_string<i8>, *const Value)>, Domain<Value>>;

pub type MapImplInitClosureI32 = MapImplInitClosure<ArbitraryBinopStructureClosure, InRangeImpl<i32>>;

pub type MapImplInitClosureBool = MapImplInitClosure<ArbitraryJsonPrimitiveClosure<bool>, ArbitraryImplBool>;

impl<Inner0: Copy, T: Copy, Mapper: Copy> container_utils::Call<*mut Inner0, tuple<T>, Inner0, 0, 0, 0>
    for MapImplInitClosure<Mapper, Inner0>
where
    Inner0: Init<T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, inner: *mut Inner0) -> tuple<T> {
        MapImplInitClosure::<Mapper, Inner0>::call_2::<T>(this, inner)
    }
}

impl assembler::Call_2<tuple<basic_string<i8>>, *mut ArbitraryImplString, ArbitraryImplString>
    for MapImplInitClosureStringBasicString
{
    #[inline(always)]
    unsafe fn call(ret: *mut tuple<basic_string<i8>>, this: *const Self, inner: *mut ArbitraryImplString) {
        MapImplInitClosureStringBasicString::call::<
            basic_string<i8>,
            basic_string<i8>,
            ArbitraryImpl<i8>,
            ContainerDictionary<basic_string<i8>>,
            OptionalStringDictionaryEntry,
        >(ret, this, inner)
    }
}

impl assembler::Call_2<tuple<ListCopyableAny>, *mut SequenceContainerOfImplValue, SequenceContainerOfImplValue>
    for MapImplInitClosureValueVector
{
    #[inline(always)]
    unsafe fn call(ret: *mut tuple<ListCopyableAny>, this: *const Self, inner: *mut SequenceContainerOfImplValue) {
        MapImplInitClosureValueVector::call::<ListCopyableAny, VectorValueAllocator, Domain<Value>, bool, optional<bool>>(
            ret, this, inner,
        )
    }
}

impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy, T: Copy>
    assembler::Call<
        *mut Inner0,
        *mut Inner1,
        *mut Inner2,
        tuple_3<U, V, W>,
        Inner0,
        Inner1,
        Inner2,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    >
    for MapImplInitClosureConstructorOfClosure<ConstructorOfClosure<T, Inner0, Inner1, Inner2>, Inner0, Inner1, Inner2>
where
    Inner0: Init<U>,
    Inner1: Init<V>,
    Inner2: Init<W>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        inner: *mut Inner0,
        inner_2: *mut Inner1,
        inner_3: *mut Inner2,
    ) -> tuple_3<U, V, W> {
        MapImplInitClosureConstructorOfClosure::<ConstructorOfClosure<T, Inner0, Inner1, Inner2>, Inner0, Inner1, Inner2>::call::<U, V, W>(this, inner, inner_2, inner_3)
    }
}

impl
    Call_8<
        TupleBoolElementOfImplCorpusType,
        *mut VariantOfImplFunctionType,
        *mut ArbitraryImplBool,
        *mut OneOfImplU32,
        VariantOfImplFunctionType,
        ArbitraryImplBool,
        OneOfImplU32,
    > for MapImplInitClosureBoolArbitraryImpl
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut TupleBoolElementOfImplCorpusType,
        this: *const Self,
        inner: *mut VariantOfImplFunctionType,
        inner_2: *mut ArbitraryImplBool,
        inner_3: *mut OneOfImplU32,
    ) {
        MapImplInitClosureBoolArbitraryImpl::call_function_type(ret, this, inner, inner_2, inner_3)
    }
}

impl
    assembler::Call_2<
        tuple<ListString>,
        *mut AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
        AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
    > for MapImplInitClosureStringMap
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut tuple<ListString>,
        this: *const Self,
        inner: *mut AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
    ) {
        MapImplInitClosureStringMap::call_string(ret, this, inner)
    }
}

impl assembler::Call_2<tuple<CopyableAny>, *mut Domain<Value>, Domain<Value>> for MapImplInitClosureValue {
    #[inline(always)]
    unsafe fn call(ret: *mut tuple<CopyableAny>, this: *const Self, inner: *mut Domain<Value>) {
        MapImplInitClosureValue::call_value(ret, this, inner)
    }
}

impl<U: Copy, Mapper: Copy, Inner0: Copy, T: Copy, V: Copy> domain_core::Mutate<tuple<U>, (), (), (), ()>
    for MapImpl<Mapper, Inner0, T, U, V>
where
    MapImplMutateClosure<Mapper, Inner0, T, U, V>: ApplyIndex_4,
{
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut tuple<U>,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        MapImpl::<Mapper, Inner0, T, U, V>::mutate(this, val, prng, metadata, only_shrink)
    }
}

impl domain_core::Mutate<TupleElementOfImplCorpusTypeU8U8, (), (), (), ()> for MapImplU8 {
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut TupleElementOfImplCorpusTypeU8U8,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        MapImplU8::mutate(this, val, prng, metadata, only_shrink)
    }
}

impl domain_core::Mutate<TupleI32I32Tuple, (), (), (), ()> for MapImplArbitraryBinopStructureClosure {
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut TupleI32I32Tuple,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        MapImplArbitraryBinopStructureClosure::mutate(this, val, prng, metadata, only_shrink)
    }
}

impl domain_core::Mutate<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant, (), (), (), ()>
    for MapImplNullability
{
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        MapImplNullability::mutate(this, val, prng, metadata, only_shrink)
    }
}

impl domain_core::Mutate<TupleBoolElementOfImplCorpusType, (), (), (), ()> for MapImplU32 {
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut TupleBoolElementOfImplCorpusType,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        MapImplU32::mutate(this, val, prng, metadata, only_shrink)
    }
}

pub type MapImplMutateClosureI32InRangeImpl = MapImplMutateClosureConstructorOfClosure<
    InRangeImpl<i32>,
    InRangeImpl<i32>,
    MapImplI32,
    FuzzBinopOp,
    i32,
    i32,
    tuple<i32>,
>;

pub type MapImplMutateClosureSharedFlag = MapImplMutateClosureConstructorOfClosure<
    VariantOfImplGenericKind,
    ElementOfImplSharedFlag,
    ElementOfImpl<Nullability>,
    RefType,
    VariantU32ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
>;

pub type MapImplMutateClosureValue = MapImplMutateClosure<
    Option<unsafe fn(*mut basic_string<i8>, *const Value)>,
    Domain<Value>,
    basic_string<i8>,
    CopyableAny,
>;

pub type MapImplMutateClosureValueVector = MapImplMutateClosure<
    Option<unsafe fn(*mut Value, *const VectorValueAllocator)>,
    SequenceContainerOfImplValue,
    Value,
    ListCopyableAny,
>;

pub type MapImplMutateClosureNumTypeVariant = MapImplMutateClosure<
    ConstructorOfClosureValType<VariantOfImplNumType>,
    VariantOfImplNumType,
    ValType,
    VariantElementOfImplCorpusTypeVariantTuple,
>;

pub type MapImplMutateClosureBool =
    MapImplMutateClosure<ArbitraryJsonPrimitiveClosure<bool>, ArbitraryImplBool, Value, bool>;

pub type MapImplMutateClosureNumType = MapImplMutateClosure<
    ConstructorOfClosureValType<AggregateOfImplValueType>,
    AggregateOfImplValueType,
    ValType,
    tuple<usize>,
>;

pub type MapImplMutateClosureI8InRangeImpl_2 =
    MapImplMutateClosure<ArbitraryBytesClosure<u8>, OneOfImplI8, u8, VariantElementOfImplCorpusTypeI8, VectorWasmType>;

pub type MapImplMutateClosureF64 =
    MapImplMutateClosure<ArbitraryJsonPrimitiveClosure<f64>, ArbitraryImplF64, Value, f64>;

pub type MapImplMutateClosureI8_2 =
    MapImplMutateClosure<ArbitraryBytesClosure<u8>, InRangeImpl<i8>, u8, i8, VectorWasmType>;

pub type MapImplMutateClosureStringMap = MapImplMutateClosure<
    Option<unsafe fn(*mut Value, *const MapValueString)>,
    AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
    Value,
    ListString,
>;

pub type MapImplMutateClosureBoolArbitraryImpl = MapImplMutateClosureConstructorOfClosure<
    VariantOfImplFunctionType,
    ArbitraryImplBool,
    OneOfImplU32,
    SubType,
    VariantTupleVariantTupleVariantTupleListTuple,
    bool,
>;

pub type MapImplMutateClosureI8 = MapImplMutateClosure<ArbitraryBytesClosure<u16>, InRangeImpl<i8>, u16, i8>;

pub type MapImplMutateClosureStringBasicString =
    MapImplMutateClosure<ArbitraryJsonPrimitiveClosure<basic_string<i8>>, ArbitraryImplString, Value, basic_string<i8>>;

pub type MapImplMutateClosureFlag =
    MapImplMutateClosure<ArbitraryFlagsClosure, OneOfImplFlag, FlagsPropertyHandlerFlags, VariantFlag>;

pub type MapImplMutateClosureI8InRangeImpl =
    MapImplMutateClosure<ArbitraryBytesClosure<u16>, OneOfImplI8, u16, VariantElementOfImplCorpusTypeI8>;

pub type MapImplMutateClosureI32 =
    MapImplMutateClosure<ArbitraryBinopStructureClosure, InRangeImpl<i32>, bool, i32, VectorBoolAllocator>;

pub trait Call: Sized {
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
    );
}

impl Call for MapImplMutateClosureWasmOpcode {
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
    ) {
        MapImplMutateClosureWasmOpcode::call(this, i, i_2, i_3, i_4, i_5, i_6, i_7, i_8, i_9, i_10, i_11, i_12, i_13)
    }
}

impl domain_core::GetValue<Value, tuple<bool>, ()> for MapImplBool {
    #[inline(always)]
    unsafe fn get_value(ret: *mut Value, this: *const Self, v: *const tuple<bool>) {
        MapImplBool::get_value_tuple::<VectorBoolAllocator>(ret, this, v)
    }
}

impl domain_core::GetValue<Value, tuple<f64>, ()> for MapImplF64 {
    #[inline(always)]
    unsafe fn get_value(ret: *mut Value, this: *const Self, v: *const tuple<f64>) {
        MapImplF64::get_value_tuple::<VectorF64Allocator>(ret, this, v)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> domain_core::GetValue<T, tuple<U>, X>
    for MapImpl<Option<unsafe fn(*mut T, *const V)>, W, T, U>
where
    MapImplGetValueClosure<Option<unsafe fn(*mut T, *const V)>, W, T, U>: Call_6<T, X, (), (), ()>,
{
    #[inline(always)]
    unsafe fn get_value(ret: *mut T, this: *const Self, v: *const tuple<U>) {
        <MapImpl<Option<unsafe fn(*mut T, *const V)>, W, T, U>>::get_value_tuple::<X>(ret, this, v)
    }
}

impl domain_core::GetValue<Value, tuple<basic_string<i8>>, ()> for MapImplStringBasicString {
    #[inline(always)]
    unsafe fn get_value(ret: *mut Value, this: *const Self, v: *const tuple<basic_string<i8>>) {
        MapImplStringBasicString::get_value_arbitrary_json_primitive_closure(ret, this, v)
    }
}

impl<U: Copy, T: Copy, Mapper: Copy, Inner0: Copy, V: Copy> GetValue<tuple<U>, T, ()>
    for MapImpl<Mapper, Inner0, T, U, V>
where
    MapImplGetValueClosure<Mapper, Inner0, T, U, V>: Call_5<T, (), ()>,
{
    #[inline(always)]
    unsafe fn get_value(this: *const Self, v: *const tuple<U>) -> T {
        MapImpl::<Mapper, Inner0, T, U, V>::get_value(this, v)
    }
}

impl GetValue<TupleElementOfImplCorpusTypeU8U8, FuzzExtMulPairwiseTree, ()> for MapImplU8 {
    #[inline(always)]
    unsafe fn get_value(this: *const Self, v: *const TupleElementOfImplCorpusTypeU8U8) -> FuzzExtMulPairwiseTree {
        MapImplU8::get_value(this, v)
    }
}

impl<U: Copy, V: Copy, W: Copy, T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy> GetValue<tuple_3<U, V, W>, T, ()>
    for MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>
where
    MapImplGetValueClosureConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>: aggregate_of_impl::Call_2<T>,
{
    #[inline(always)]
    unsafe fn get_value(this: *const Self, v: *const tuple_3<U, V, W>) -> T {
        MapImplConstructorOfClosure::<Inner0, Inner1, Inner2, T, U, V, W>::get_value(this, v)
    }
}

impl domain_core::GetValue<SubType, TupleBoolElementOfImplCorpusType, ()> for MapImplU32 {
    #[inline(always)]
    unsafe fn get_value(ret: *mut SubType, this: *const Self, v: *const TupleBoolElementOfImplCorpusType) {
        MapImplU32::get_value_constructor_of_closure(ret, this, v)
    }
}

pub type MapImplGetValueClosureI32InRangeImpl = MapImplGetValueClosureConstructorOfClosure<
    InRangeImpl<i32>,
    InRangeImpl<i32>,
    MapImplI32,
    FuzzBinopOp,
    i32,
    i32,
    tuple<i32>,
>;

pub type MapImplGetValueClosureSharedFlag = MapImplGetValueClosureConstructorOfClosure<
    VariantOfImplGenericKind,
    ElementOfImplSharedFlag,
    ElementOfImpl<Nullability>,
    RefType,
    VariantU32ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
>;

pub type MapImplGetValueClosureValue = MapImplGetValueClosure<
    Option<unsafe fn(*mut basic_string<i8>, *const Value)>,
    Domain<Value>,
    basic_string<i8>,
    CopyableAny,
>;

pub type MapImplGetValueClosureValueVector = MapImplGetValueClosure<
    Option<unsafe fn(*mut Value, *const VectorValueAllocator)>,
    SequenceContainerOfImplValue,
    Value,
    ListCopyableAny,
>;

pub type MapImplGetValueClosureNumTypeVariant = MapImplGetValueClosure<
    ConstructorOfClosureValType<VariantOfImplNumType>,
    VariantOfImplNumType,
    ValType,
    VariantElementOfImplCorpusTypeVariantTuple,
>;

pub type MapImplGetValueClosureBool =
    MapImplGetValueClosure<ArbitraryJsonPrimitiveClosure<bool>, ArbitraryImplBool, Value, bool>;

pub type MapImplGetValueClosureNumType = MapImplGetValueClosure<
    ConstructorOfClosureValType<AggregateOfImplValueType>,
    AggregateOfImplValueType,
    ValType,
    tuple<usize>,
>;

pub type MapImplGetValueClosureI8InRangeImpl_2 = MapImplGetValueClosure<
    ArbitraryBytesClosure<u8>,
    OneOfImplI8,
    u8,
    VariantElementOfImplCorpusTypeI8,
    VectorWasmType,
>;

pub type MapImplGetValueClosureF64 =
    MapImplGetValueClosure<ArbitraryJsonPrimitiveClosure<f64>, ArbitraryImplF64, Value, f64>;

pub type MapImplGetValueClosureI8_2 =
    MapImplGetValueClosure<ArbitraryBytesClosure<u8>, InRangeImpl<i8>, u8, i8, VectorWasmType>;

pub type MapImplGetValueClosureStringMap = MapImplGetValueClosure<
    Option<unsafe fn(*mut Value, *const MapValueString)>,
    AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
    Value,
    ListString,
>;

pub type MapImplGetValueClosureBoolArbitraryImpl = MapImplGetValueClosureConstructorOfClosure<
    VariantOfImplFunctionType,
    ArbitraryImplBool,
    OneOfImplU32,
    SubType,
    VariantTupleVariantTupleVariantTupleListTuple,
    bool,
>;

pub type MapImplGetValueClosureI8 = MapImplGetValueClosure<ArbitraryBytesClosure<u16>, InRangeImpl<i8>, u16, i8>;

pub type MapImplGetValueClosureStringBasicString = MapImplGetValueClosure<
    ArbitraryJsonPrimitiveClosure<basic_string<i8>>,
    ArbitraryImplString,
    Value,
    basic_string<i8>,
>;

pub type MapImplGetValueClosureFlag =
    MapImplGetValueClosure<ArbitraryFlagsClosure, OneOfImplFlag, FlagsPropertyHandlerFlags, VariantFlag>;

pub type MapImplGetValueClosureI8InRangeImpl =
    MapImplGetValueClosure<ArbitraryBytesClosure<u16>, OneOfImplI8, u16, VariantElementOfImplCorpusTypeI8>;

pub type MapImplGetValueClosureI32 =
    MapImplGetValueClosure<ArbitraryBinopStructureClosure, InRangeImpl<i32>, bool, i32, VectorBoolAllocator>;

pub trait Call_2<T>: Sized {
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
    ) -> T;
}

impl<T: Copy, Inner0: Copy, U: Copy> Call_6<Value, U, (), (), ()>
    for MapImplGetValueClosure<ArbitraryJsonPrimitiveClosure<T>, Inner0, Value, T>
where
    ArbitraryJsonPrimitiveClosure<T>: json_unittest::Call<T>,
{
    #[inline(always)]
    unsafe fn call(ret: *mut Value, this: *const Self, i: integral_constant<usize>) {
        <MapImplGetValueClosure<ArbitraryJsonPrimitiveClosure<T>, Inner0, Value, T>>::call_usize::<U>(ret, this, i)
    }
}

impl<U: Copy, Mapper: Copy, T: Copy, V: Copy> Call_5<U, (), ()>
    for MapImplGetValueClosure<Mapper, InRangeImpl<T>, U, T, V>
where
    Mapper: regexp_fuzzer::Call<T, U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> U {
        MapImplGetValueClosure::<Mapper, InRangeImpl<T>, U, T, V>::call(this, i)
    }
}

impl<T: Copy> Call_5<T, (), ()>
    for MapImplGetValueClosure<
        ArbitraryBytesClosure<T>,
        OneOfImplI8,
        T,
        VariantElementOfImplCorpusTypeI8,
        vector<T, allocator<T>>,
    >
where
    ArbitraryBytesClosure<T>: regexp_fuzzer::Call<i8, T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> T {
        MapImplGetValueClosure::<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            VariantElementOfImplCorpusTypeI8,
            vector<T, allocator<T>>,
        >::call_usize_3(this, i)
    }
}

impl Call_2<FuzzExtMulPairwiseTree> for MapImplGetValueClosureWasmOpcode {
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
        MapImplGetValueClosureWasmOpcode::call(this, i, i_2, i_3, i_4, i_5, i_6, i_7, i_8, i_9, i_10, i_11, i_12, i_13)
    }
}

impl aggregate_of_impl::Call_2<FuzzBinopOp> for MapImplGetValueClosureI32InRangeImpl {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> FuzzBinopOp {
        MapImplGetValueClosureI32InRangeImpl::call(this, i, i_2, i_3)
    }
}

impl aggregate_of_impl::Call_2<RefType> for MapImplGetValueClosureSharedFlag {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> RefType {
        MapImplGetValueClosureSharedFlag::call(this, i, i_2, i_3)
    }
}

impl domain_core::Call_2<SubType, ()> for MapImplGetValueClosureBoolArbitraryImpl {
    #[inline(always)]
    unsafe fn call(
        ret: *mut SubType,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        MapImplGetValueClosureBoolArbitraryImpl::call(ret, this, i, i_2, i_3)
    }
}

impl Call_5<ValType, (), ()> for MapImplGetValueClosureNumTypeVariant {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> ValType {
        MapImplGetValueClosureNumTypeVariant::call_constructor_of_closure(this, i)
    }
}

impl<T: Copy, Inner0: Copy, U: Copy, V: Copy> Call_6<Value, V, (), (), ()>
    for MapImplGetValueClosure<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, list<U, allocator<U>>>
where
    T: rt::Destroy,
    ContainerOfImplBase<Inner0, T, V, list<U, allocator<U>>>: container_of_impl::GetValue<T, list<U, allocator<U>>>,
{
    #[inline(always)]
    unsafe fn call(ret: *mut Value, this: *const Self, i: integral_constant<usize>) {
        <MapImplGetValueClosure<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, list<U, allocator<U>>>>::call_usize_4::<V>(ret, this, i)
    }
}

impl Call_6<basic_string<i8>, (), (), (), ()> for MapImplGetValueClosureValue {
    #[inline(always)]
    unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, i: integral_constant<usize>) {
        MapImplGetValueClosureValue::call_fn(ret, this, i)
    }
}

impl<T: Copy, U: Copy, Mapper: Copy, Inner0: Copy, V: Copy>
    FromValue_2<T, optional_2<tuple<U>, OptionalMoveBaseTrue<tuple<U>, __optional_copy_base<tuple<U>>>>, (), ()>
    for MapImpl<Mapper, Inner0, T, U, V>
{
    #[inline(always)]
    unsafe fn from_value(
        this: *const Self,
        p1: *const T,
    ) -> optional_2<tuple<U>, OptionalMoveBaseTrue<tuple<U>, __optional_copy_base<tuple<U>>>> {
        MapImpl::<Mapper, Inner0, T, U, V>::from_value(this, p1)
    }
}

impl<U: Copy, T: Copy, Mapper: Copy, Inner0: Copy>
    FromValue<tuple<U>, __optional_move_base<tuple<U>, __optional_destruct_base<tuple<U>>>, T, (), (), (), (), ()>
    for MapImpl<Mapper, Inner0, T, U>
{
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<tuple<U>, __optional_move_base<tuple<U>, __optional_destruct_base<tuple<U>>>>,
        this: *const Self,
        p1: *const T,
    ) {
        <MapImpl<Mapper, Inner0, T, U>>::from_value_2(ret, this, p1)
    }
}

impl
    FromValue_2<
        FuzzExtMulPairwiseTree,
        optional_2<TupleElementOfImplCorpusTypeU8U8, OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8>,
        (),
        (),
    > for MapImplU8
{
    #[inline(always)]
    unsafe fn from_value(
        this: *const Self,
        p1: *const FuzzExtMulPairwiseTree,
    ) -> optional_2<TupleElementOfImplCorpusTypeU8U8, OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8> {
        MapImplU8::from_value(this, p1)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy>
    FromValue_2<
        T,
        optional_2<tuple_3<U, V, W>, OptionalMoveBaseTrue<tuple_3<U, V, W>, __optional_copy_base<tuple_3<U, V, W>>>>,
        (),
        (),
    > for MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>
{
    #[inline(always)]
    unsafe fn from_value(
        this: *const Self,
        p1: *const T,
    ) -> optional_2<tuple_3<U, V, W>, OptionalMoveBaseTrue<tuple_3<U, V, W>, __optional_copy_base<tuple_3<U, V, W>>>>
    {
        MapImplConstructorOfClosure::<Inner0, Inner1, Inner2, T, U, V, W>::from_value(this, p1)
    }
}

pub trait GetPrinter<T>: Sized {
    unsafe fn get_printer(this: *const Self) -> T;
}

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy> GetPrinter<MappedPrinter<Mapper, Inner0>>
    for MapImpl<Mapper, Inner0, T, U, V>
{
    #[inline(always)]
    unsafe fn get_printer(this: *const Self) -> MappedPrinter<Mapper, Inner0> {
        MapImpl::<Mapper, Inner0, T, U, V>::get_printer(this)
    }
}

impl GetPrinter<MappedPrinterU8> for MapImplU8 {
    #[inline(always)]
    unsafe fn get_printer(this: *const Self) -> MappedPrinterU8 { MapImplU8::get_printer(this) }
}

impl<T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy>
    GetPrinter<
        MappedPrinterConstructorOfClosure<ConstructorOfClosure<T, Inner0, Inner1, Inner2>, Inner0, Inner1, Inner2>,
    > for MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>
{
    #[inline(always)]
    unsafe fn get_printer(
        this: *const Self,
    ) -> MappedPrinterConstructorOfClosure<ConstructorOfClosure<T, Inner0, Inner1, Inner2>, Inner0, Inner1, Inner2>
    {
        MapImplConstructorOfClosure::<Inner0, Inner1, Inner2, T, U, V, W>::get_printer(this)
    }
}

impl<U: Copy, Mapper: Copy, Inner0: Copy, T: Copy>
    ParseCorpus<tuple<U>, __optional_move_base<tuple<U>, __optional_destruct_base<tuple<U>>>, (), ()>
    for MapImpl<Mapper, Inner0, T, U>
where
    *mut optional_2<tuple<U>, __optional_move_base<tuple<U>, __optional_destruct_base<tuple<U>>>>:
        ParseWithDomainTuple<Inner0>,
{
    #[inline(always)]
    unsafe fn parse_corpus(
        ret: *mut optional_2<tuple<U>, __optional_move_base<tuple<U>, __optional_destruct_base<tuple<U>>>>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        <MapImpl<Mapper, Inner0, T, U>>::parse_corpus_ir_object(ret, this, obj)
    }
}

impl ParseCorpus_2<OptionalFlag> for MapImplFlag {
    #[inline(always)]
    unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> OptionalFlag {
        MapImplFlag::parse_corpus_ir_object_2::<optional<VariantFlag>>(this, obj)
    }
}

impl ParseCorpus_2<OptionalElementOfImplCorpusTypeTupleVariantTuple> for MapImplNumTypeVariant {
    #[inline(always)]
    unsafe fn parse_corpus(
        this: *const Self,
        obj: *const IRObject,
    ) -> OptionalElementOfImplCorpusTypeTupleVariantTuple {
        MapImplNumTypeVariant::parse_corpus_ir_object_2::<
            optional_2<VariantElementOfImplCorpusTypeVariantTuple, OptionalMoveBaseElementOfImplCorpusTypeTupleVariant>,
        >(this, obj)
    }
}

impl<T: Copy> ParseCorpus_2<OptionalI8VariantTuple>
    for MapImpl<ArbitraryBytesClosure<T>, OneOfImplI8, T, VariantElementOfImplCorpusTypeI8, vector<T, allocator<T>>>
{
    #[inline(always)]
    unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> OptionalI8VariantTuple {
        MapImpl::<ArbitraryBytesClosure<T>, OneOfImplI8, T, VariantElementOfImplCorpusTypeI8, vector<T, allocator<T>>>::parse_corpus_ir_object_3(this, obj)
    }
}

impl aggregate_of_impl::SerializeCorpus<tuple<bool>, ()> for MapImplBool {
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const tuple<bool>) {
        MapImplBool::serialize_corpus_2::<VectorBoolAllocator>(ret, this, v)
    }
}

impl aggregate_of_impl::SerializeCorpus<tuple<f64>, ()> for MapImplF64 {
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const tuple<f64>) {
        MapImplF64::serialize_corpus_2::<VectorF64Allocator>(ret, this, v)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> aggregate_of_impl::SerializeCorpus<tuple<T>, ()>
    for MapImpl<U, InRangeImpl<T>, V, T, W>
where
    IRObject: serialization::New<T>,
{
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const tuple<T>) {
        MapImpl::<U, InRangeImpl<T>, V, T, W>::serialize_corpus_2::<vector<T, allocator<T>>>(ret, this, v)
    }
}

impl aggregate_of_impl::SerializeCorpus<tuple<basic_string<i8>>, ()> for MapImplStringBasicString {
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const tuple<basic_string<i8>>) {
        MapImplStringBasicString::serialize_corpus_3::<
            SequenceContainerOfImplI8ArbitraryImpl,
            basic_string<i8>,
            ArbitraryImpl<i8>,
            ContainerDictionary<basic_string<i8>>,
            OptionalStringDictionaryEntry,
            (),
        >(ret, this, v)
    }
}

impl aggregate_of_impl::SerializeCorpus<tuple<ListString>, ()> for MapImplStringMap {
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const tuple<ListString>) {
        MapImplStringMap::serialize_corpus_3::<
            AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
            MapValueString,
            AggregateOfImplStringArbitraryImplStringPair,
            bool,
            optional<bool>,
            TupleCopyableAnyStringBasicString,
        >(ret, this, v)
    }
}

impl aggregate_of_impl::SerializeCorpus<tuple<ListCopyableAny>, ()> for MapImplValueVector {
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const tuple<ListCopyableAny>) {
        MapImplValueVector::serialize_corpus_3::<
            SequenceContainerOfImplValue,
            VectorValueAllocator,
            Domain<Value>,
            bool,
            optional<bool>,
            CopyableAny,
        >(ret, this, v)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    aggregate_of_impl::SerializeCorpus<tuple<variant_2<T, U, V>>, ()>
    for MapImpl<W, OneOfImpl<X, Y, T, variant_2<T, U, V>>, Z, variant_2<T, U, V>, vector<Z, allocator<Z>>>
where
    SerializeWithDomainTupleClosure<OneOfImpl<X, Y, T, variant_2<T, U, V>>, variant_2<T, U, V>>: ApplyIndex_7,
{
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const tuple<variant_2<T, U, V>>) {
        MapImpl::<W, OneOfImpl<X, Y, T, variant_2<T, U, V>>, Z, variant_2<T, U, V>, vector<Z, allocator<Z>>>::serialize_corpus(ret, this, v)
    }
}

impl aggregate_of_impl::SerializeCorpus<tuple<tuple<usize>>, ()> for MapImplNumType {
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const tuple<tuple<usize>>) {
        MapImplNumType::serialize_corpus(ret, this, v)
    }
}

impl aggregate_of_impl::SerializeCorpus<tuple<VariantElementOfImplCorpusTypeVariantTuple>, ()>
    for MapImplNumTypeVariant
{
    #[inline(always)]
    unsafe fn serialize_corpus(
        ret: *mut IRObject,
        this: *const Self,
        v: *const tuple<VariantElementOfImplCorpusTypeVariantTuple>,
    ) {
        MapImplNumTypeVariant::serialize_corpus(ret, this, v)
    }
}

impl aggregate_of_impl::SerializeCorpus<tuple<CopyableAny>, ()> for MapImplValue {
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const tuple<CopyableAny>) {
        MapImplValue::serialize_corpus(ret, this, v)
    }
}

impl aggregate_of_impl::SerializeCorpus<TupleElementOfImplCorpusTypeU8U8, ()> for MapImplU8 {
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const TupleElementOfImplCorpusTypeU8U8) {
        MapImplU8::serialize_corpus(ret, this, v)
    }
}

impl<U: Copy, V: Copy, W: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy>
    aggregate_of_impl::SerializeCorpus<tuple_3<U, V, W>, ()>
    for MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>
where
    *mut IRObject: SerializeWithDomainTuple_3<Inner0, Inner1, Inner2, U, V, W>,
{
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const tuple_3<U, V, W>) {
        MapImplConstructorOfClosure::<Inner0, Inner1, Inner2, T, U, V, W>::serialize_corpus(ret, this, v)
    }
}

impl ValidateCorpusValue<tuple<bool>, (), (), (), (), ()> for MapImplBool {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const tuple<bool>) {
        MapImplBool::validate_corpus_value(ret, this, corpus_value)
    }
}

impl ValidateCorpusValue<tuple<f64>, (), (), (), (), ()> for MapImplF64 {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const tuple<f64>) {
        MapImplF64::validate_corpus_value(ret, this, corpus_value)
    }
}

impl ValidateCorpusValue<tuple<VariantFlag>, (), (), (), (), ()> for MapImplFlag {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const tuple<VariantFlag>) {
        MapImplFlag::validate_corpus_value(ret, this, corpus_value)
    }
}

impl<T: Copy, U: Copy, V: Copy> ValidateCorpusValue<tuple<T>, (), (), (), (), ()>
    for MapImpl<ArbitraryBytesClosure<U>, V, U, T, vector<U, allocator<U>>>
where
    MapImplValidateCorpusValueClosure<ArbitraryBytesClosure<U>, V, U, T, vector<U, allocator<U>>>: ApplyIndex_3,
{
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const tuple<T>) {
        MapImpl::<ArbitraryBytesClosure<U>, V, U, T, vector<U, allocator<U>>>::validate_corpus_value(
            ret,
            this,
            corpus_value,
        )
    }
}

impl ValidateCorpusValue<tuple<i32>, (), (), (), (), ()> for MapImplI32 {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const tuple<i32>) {
        MapImplI32::validate_corpus_value(ret, this, corpus_value)
    }
}

impl<T: Copy, U: Copy> ValidateCorpusValue<tuple<T>, (), (), (), (), ()>
    for MapImpl<ConstructorOfClosureValType<U>, U, ValType, T>
where
    MapImplValidateCorpusValueClosure<ConstructorOfClosureValType<U>, U, ValType, T>: ApplyIndex_3,
{
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const tuple<T>) {
        <MapImpl<ConstructorOfClosureValType<U>, U, ValType, T>>::validate_corpus_value(ret, this, corpus_value)
    }
}

impl ValidateCorpusValue<tuple<CopyableAny>, (), (), (), (), ()> for MapImplValue {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const tuple<CopyableAny>) {
        MapImplValue::validate_corpus_value(ret, this, corpus_value)
    }
}

impl ValidateCorpusValue<tuple<basic_string<i8>>, (), (), (), (), ()> for MapImplStringBasicString {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const tuple<basic_string<i8>>) {
        MapImplStringBasicString::validate_corpus_value_2::<
            SequenceContainerOfImplI8ArbitraryImpl,
            basic_string<i8>,
            ArbitraryImpl<i8>,
            ContainerDictionary<basic_string<i8>>,
            OptionalStringDictionaryEntry,
        >(ret, this, corpus_value)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> ValidateCorpusValue<tuple<list<T, allocator<T>>>, W, (), (), (), ()>
    for MapImpl<Option<unsafe fn(*mut Value, *const U)>, V, Value, list<T, allocator<T>>>
where
    ContainerOfImplBase<V, U, W, list<T, allocator<T>>>: container_of_impl::ValidateCorpusValue<list<T, allocator<T>>>,
{
    #[inline(always)]
    unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const tuple<list<T, allocator<T>>>,
    ) {
        <MapImpl<Option<unsafe fn(*mut Value, *const U)>, V, Value, list<T, allocator<T>>>>::validate_corpus_value_2::<
            V,
            U,
            W,
            bool,
            optional<bool>,
        >(ret, this, corpus_value)
    }
}

impl ValidateCorpusValue<TupleElementOfImplCorpusTypeU8U8, (), (), (), (), ()> for MapImplU8 {
    #[inline(always)]
    unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const TupleElementOfImplCorpusTypeU8U8,
    ) {
        MapImplU8::validate_corpus_value(ret, this, corpus_value)
    }
}

impl ValidateCorpusValue<TupleI32I32Tuple, (), (), (), (), ()> for MapImplArbitraryBinopStructureClosure {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const TupleI32I32Tuple) {
        MapImplArbitraryBinopStructureClosure::validate_corpus_value(ret, this, corpus_value)
    }
}

impl ValidateCorpusValue<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant, (), (), (), (), ()>
    for MapImplNullability
{
    #[inline(always)]
    unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
    ) {
        MapImplNullability::validate_corpus_value(ret, this, corpus_value)
    }
}

impl ValidateCorpusValue<TupleBoolElementOfImplCorpusType, (), (), (), (), ()> for MapImplU32 {
    #[inline(always)]
    unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const TupleBoolElementOfImplCorpusType,
    ) {
        MapImplU32::validate_corpus_value(ret, this, corpus_value)
    }
}

pub type MapImplValidateCorpusValueClosureI32InRangeImplConstructorOfClosure =
    MapImplValidateCorpusValueClosureConstructorOfClosure<
        InRangeImpl<i32>,
        InRangeImpl<i32>,
        MapImplI32,
        FuzzBinopOp,
        i32,
        i32,
        tuple<i32>,
    >;

pub type MapImplValidateCorpusValueClosureSharedFlag = MapImplValidateCorpusValueClosureConstructorOfClosure<
    VariantOfImplGenericKind,
    ElementOfImplSharedFlag,
    ElementOfImpl<Nullability>,
    RefType,
    VariantU32ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
>;

pub type MapImplValidateCorpusValueClosureValue = MapImplValidateCorpusValueClosure<
    Option<unsafe fn(*mut basic_string<i8>, *const Value)>,
    Domain<Value>,
    basic_string<i8>,
    CopyableAny,
>;

pub type MapImplValidateCorpusValueClosureValueVector = MapImplValidateCorpusValueClosure<
    Option<unsafe fn(*mut Value, *const VectorValueAllocator)>,
    SequenceContainerOfImplValue,
    Value,
    ListCopyableAny,
>;

pub type MapImplValidateCorpusValueClosureNumTypeVariant = MapImplValidateCorpusValueClosure<
    ConstructorOfClosureValType<VariantOfImplNumType>,
    VariantOfImplNumType,
    ValType,
    VariantElementOfImplCorpusTypeVariantTuple,
>;

pub type MapImplValidateCorpusValueClosureBool =
    MapImplValidateCorpusValueClosure<ArbitraryJsonPrimitiveClosure<bool>, ArbitraryImplBool, Value, bool>;

pub type MapImplValidateCorpusValueClosureNumType = MapImplValidateCorpusValueClosure<
    ConstructorOfClosureValType<AggregateOfImplValueType>,
    AggregateOfImplValueType,
    ValType,
    tuple<usize>,
>;

pub type MapImplValidateCorpusValueClosureI8InRangeImplArbitraryBytesClosure = MapImplValidateCorpusValueClosure<
    ArbitraryBytesClosure<u8>,
    OneOfImplI8,
    u8,
    VariantElementOfImplCorpusTypeI8,
    VectorWasmType,
>;

pub type MapImplValidateCorpusValueClosureF64 =
    MapImplValidateCorpusValueClosure<ArbitraryJsonPrimitiveClosure<f64>, ArbitraryImplF64, Value, f64>;

pub type MapImplValidateCorpusValueClosureI8_2 =
    MapImplValidateCorpusValueClosure<ArbitraryBytesClosure<u8>, InRangeImpl<i8>, u8, i8, VectorWasmType>;

pub type MapImplValidateCorpusValueClosureStringMap = MapImplValidateCorpusValueClosure<
    Option<unsafe fn(*mut Value, *const MapValueString)>,
    AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
    Value,
    ListString,
>;

pub type MapImplValidateCorpusValueClosureBoolArbitraryImplConstructorOfClosure =
    MapImplValidateCorpusValueClosureConstructorOfClosure<
        VariantOfImplFunctionType,
        ArbitraryImplBool,
        OneOfImplU32,
        SubType,
        VariantTupleVariantTupleVariantTupleListTuple,
        bool,
    >;

pub type MapImplValidateCorpusValueClosureI8 =
    MapImplValidateCorpusValueClosure<ArbitraryBytesClosure<u16>, InRangeImpl<i8>, u16, i8>;

pub type MapImplValidateCorpusValueClosureStringBasicString = MapImplValidateCorpusValueClosure<
    ArbitraryJsonPrimitiveClosure<basic_string<i8>>,
    ArbitraryImplString,
    Value,
    basic_string<i8>,
>;

pub type MapImplValidateCorpusValueClosureFlagBitFlagCombinationOfImpl =
    MapImplValidateCorpusValueClosure<ArbitraryFlagsClosure, OneOfImplFlag, FlagsPropertyHandlerFlags, VariantFlag>;

pub type MapImplValidateCorpusValueClosureI8InRangeImplArbitraryBytesClosure_2 =
    MapImplValidateCorpusValueClosure<ArbitraryBytesClosure<u16>, OneOfImplI8, u16, VariantElementOfImplCorpusTypeI8>;

pub type MapImplValidateCorpusValueClosureI32 =
    MapImplValidateCorpusValueClosure<ArbitraryBinopStructureClosure, InRangeImpl<i32>, bool, i32, VectorBoolAllocator>;

impl Call for MapImplValidateCorpusValueClosureWasmOpcode {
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
    ) {
        MapImplValidateCorpusValueClosureWasmOpcode::call(
            this, i, i_2, i_3, i_4, i_5, i_6, i_7, i_8, i_9, i_10, i_11, i_12, i_13,
        )
    }
}

pub type MapImplValidateCorpusValueClosureUsizeI32 = MapImplValidateCorpusValueClosureUsize_2<
    InRangeImpl<i32>,
    InRangeImpl<i32>,
    MapImplI32,
    FuzzBinopOp,
    i32,
    i32,
    tuple<i32>,
>;

pub type MapImplValidateCorpusValueClosureUsizeGenericKind = MapImplValidateCorpusValueClosureUsize_2<
    VariantOfImplGenericKind,
    ElementOfImplSharedFlag,
    ElementOfImpl<Nullability>,
    RefType,
    VariantU32ElementOfImplCorpusType,
    usize,
    usize,
>;

pub type MapImplValidateCorpusValueClosureValueDomain = MapImplValidateCorpusValueClosureUsize<
    Option<unsafe fn(*mut basic_string<i8>, *const Value)>,
    Domain<Value>,
    basic_string<i8>,
    CopyableAny,
>;

pub type MapImplValidateCorpusValueClosureValueVectorSequenceContainerOfImpl = MapImplValidateCorpusValueClosureUsize<
    Option<unsafe fn(*mut Value, *const VectorValueAllocator)>,
    SequenceContainerOfImplValue,
    Value,
    ListCopyableAny,
>;

pub type MapImplValidateCorpusValueClosureNumTypeVariantVariantOfImpl = MapImplValidateCorpusValueClosureUsize<
    ConstructorOfClosureValType<VariantOfImplNumType>,
    VariantOfImplNumType,
    ValType,
    VariantElementOfImplCorpusTypeVariantTuple,
>;

pub type MapImplValidateCorpusValueClosureBoolArbitraryImplUsize =
    MapImplValidateCorpusValueClosureUsize<ArbitraryJsonPrimitiveClosure<bool>, ArbitraryImplBool, Value, bool>;

pub type MapImplValidateCorpusValueClosureNumTypeAggregateOfImpl = MapImplValidateCorpusValueClosureUsize<
    ConstructorOfClosureValType<AggregateOfImplValueType>,
    AggregateOfImplValueType,
    ValType,
    tuple<usize>,
>;

pub type MapImplValidateCorpusValueClosureI8InRangeImplOneOfImpl = MapImplValidateCorpusValueClosureUsize<
    ArbitraryBytesClosure<u8>,
    OneOfImplI8,
    u8,
    VariantElementOfImplCorpusTypeI8,
    VectorWasmType,
>;

pub type MapImplValidateCorpusValueClosureF64ArbitraryImpl =
    MapImplValidateCorpusValueClosureUsize<ArbitraryJsonPrimitiveClosure<f64>, ArbitraryImplF64, Value, f64>;

pub type MapImplValidateCorpusValueClosureI8InRangeImplUsize_2 =
    MapImplValidateCorpusValueClosureUsize<ArbitraryBytesClosure<u8>, InRangeImpl<i8>, u8, i8, VectorWasmType>;

pub type MapImplValidateCorpusValueClosureStringMapAssociativeContainerOfImpl = MapImplValidateCorpusValueClosureUsize<
    Option<unsafe fn(*mut Value, *const MapValueString)>,
    AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
    Value,
    ListString,
>;

pub type MapImplValidateCorpusValueClosureUsizeFunctionType = MapImplValidateCorpusValueClosureUsize_2<
    VariantOfImplFunctionType,
    ArbitraryImplBool,
    OneOfImplU32,
    SubType,
    VariantTupleVariantTupleVariantTupleListTuple,
    bool,
>;

pub type MapImplValidateCorpusValueClosureI8InRangeImplUsize =
    MapImplValidateCorpusValueClosureUsize<ArbitraryBytesClosure<u16>, InRangeImpl<i8>, u16, i8>;

pub type MapImplValidateCorpusValueClosureStringArbitraryImpl = MapImplValidateCorpusValueClosureUsize<
    ArbitraryJsonPrimitiveClosure<basic_string<i8>>,
    ArbitraryImplString,
    Value,
    basic_string<i8>,
>;

pub type MapImplValidateCorpusValueClosureFlagBitFlagCombinationOfImplOneOfImpl =
    MapImplValidateCorpusValueClosureUsize<
        ArbitraryFlagsClosure,
        OneOfImplFlag,
        FlagsPropertyHandlerFlags,
        VariantFlag,
    >;

pub type MapImplValidateCorpusValueClosureI8InRangeImplOneOfImpl_2 = MapImplValidateCorpusValueClosureUsize<
    ArbitraryBytesClosure<u16>,
    OneOfImplI8,
    u16,
    VariantElementOfImplCorpusTypeI8,
>;

pub type MapImplValidateCorpusValueClosureI32InRangeImplUsize = MapImplValidateCorpusValueClosureUsize<
    ArbitraryBinopStructureClosure,
    InRangeImpl<i32>,
    bool,
    i32,
    VectorBoolAllocator,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImpl<Mapper, InvMapper, Inner0, T = Float32, U = array<i32, 4>> {
    pub base: DomainBase<ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U>, T, tuple<U>>,
    pub mapper: Mapper,
    pub inv_mapper: InvMapper,
    pub inner: tuple<Inner0>,
    pub _of: std::marker::PhantomData<(T, U)>,
}

pub type ReversibleMapImplArbitraryFloat32Closure =
    ReversibleMapImpl<ArbitraryFloat32Closure, ArbitraryFloat32Closure_2, ArbitraryImpl<u32>, Float32, u32>;

impl<Mapper: Copy, InvMapper: Copy, Inner0: Copy, T: Copy, U: Copy> ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        vector<tuple<U>, allocator<tuple<U>>>:
            ConstructCopy<*const vector<tuple<U>, allocator<tuple<U>>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
        Inner0: ConstructCopy<*const Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <DomainBase<ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U>, T, tuple<U>>>::construct_copy(
            this as *mut DomainBase<Self, T, tuple<U>>,
            p1 as *const DomainBase<Self, T, tuple<U>>,
        );
        tuple::<Inner0>::construct_copy(&raw mut (*this).inner, &raw const (*p1).inner);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Inner0: Destroy<(), (), (), 0, 0, 0>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    {
        tuple::<Inner0>::destroy(&raw mut (*this).inner);
        <DomainBase<ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U>, T, tuple<U>>>::destroy(
            this as *mut DomainBase<Self, T, tuple<U>>,
        );
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut tuple<U>,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) where
        ReversibleMapImplMutateClosure<Mapper, InvMapper, Inner0, T, U>: ApplyIndex_13,
    {
        <ReversibleMapImplMutateClosure<Mapper, InvMapper, Inner0, T, U> as ApplyIndex_13>::apply_index(
            ReversibleMapImplMutateClosure::<Mapper, InvMapper, Inner0, T, U> {
                this_: this,
                val,
                prng: &raw mut prng,
                metadata,
                only_shrink: &raw mut only_shrink,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn get_value(this: *const Self, v: *const tuple<U>) -> T
    where
        ReversibleMapImplGetValueClosure<Mapper, InvMapper, Inner0, T, U>: Call_5<T, (), ()>,
    {
        apply_index_1::<ReversibleMapImplGetValueClosure<Mapper, InvMapper, Inner0, T, U>, T, (), ()>(
            ReversibleMapImplGetValueClosure::<Mapper, InvMapper, Inner0, T, U> {
                this_: this,
                v,
                _of: std::marker::PhantomData,
            },
        )
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> MappedPrinter<Mapper, Inner0> {
        MappedPrinter::<Mapper, Inner0> {
            mapper: &raw const (*this).mapper,
            inner: &raw const (*this).inner,
            map_fn_name: basic_string_view::<i8, CharTraitsI8>::new(),
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const tuple<U>)
    where
        ReversibleMapImplValidateCorpusValueClosure<Mapper, InvMapper, Inner0, T, U>: ApplyIndex_14,
    {
        ok_status(ret);
        let _result = rt::guard(ret);
        <ReversibleMapImplValidateCorpusValueClosure<Mapper, InvMapper, Inner0, T, U> as ApplyIndex_14>::apply_index(
            ReversibleMapImplValidateCorpusValueClosure::<Mapper, InvMapper, Inner0, T, U> {
                result: ret,
                this_: this,
                corpus_value,
                _of: std::marker::PhantomData,
            },
        );
        core::mem::forget(_result);
    }
}

impl ReversibleMapImplArbitraryFloat32Closure {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBaseArbitraryFloat32Closure) =
            DomainBaseArbitraryFloat32Closure::new_move(p1 as *mut DomainBaseArbitraryFloat32Closure);
        (*this).inner = tuple::<ArbitraryImpl<u32>>::new_move(&raw mut (*p1).inner);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        mapper: ArbitraryFloat32Closure,
        inv_mapper: ArbitraryFloat32Closure_2,
        inner: *mut ArbitraryImpl<u32>,
    ) {
        *(this as *mut DomainBaseArbitraryFloat32Closure) = DomainBaseArbitraryFloat32Closure::new();
        (*this).inner = tuple::<ArbitraryImpl<u32>>::from_u_move(inner);
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> tuple<u32> {
        let mut seed = DomainBaseArbitraryFloat32Closure::maybe_get_random_seed_bit_gen_ref::<OptionalU32Tuple>(
            this as *mut DomainBaseArbitraryFloat32Closure,
            prng,
        );
        if seed.to_bool_3() {
            return *OptionalU32Tuple::deref_mut_3(&raw mut seed);
        }
        apply_move::<
            ReversibleMapImplInitClosureArbitraryFloat32Closure,
            *mut tuple<ArbitraryImpl<u32>>,
            tuple<u32>,
            *mut ArbitraryImpl<u32>,
            ArbitraryImpl<u32>,
        >(
            &mut ReversibleMapImplInitClosureArbitraryFloat32Closure {
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
            &raw mut (*this).inner,
        )
    }

    #[inline]
    pub unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> OptionalU32Tuple {
        parse_with_domain_tuple_tuple_6::<ArbitraryImpl<u32>, u32, VectorU32Allocator>(&raw const (*this).inner, obj, 0)
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const tuple<u32>) {
        serialize_with_domain_tuple_tuple::<ArbitraryImpl<u32>, u32, VectorU32Allocator>(
            ret,
            &raw const (*this).inner,
            v,
        );
    }

    #[inline]
    pub unsafe fn from_value(this: *const Self, v: Float32) -> OptionalU32Tuple {
        let mut inner_v =
            invoke_4::<ArbitraryFloat32Closure_2, Float32, OptionalU32Tuple, (), (), (), (), (), (), (), (), (), ()>(
                &raw const (*this).inv_mapper,
                v,
            );
        if !inner_v.base.base.base.base.base.has_value() {
            return OptionalU32Tuple::from_nullopt_t(NULLOPT);
        }
        apply_index_1::<ReversibleMapImplFromValueClosureArbitraryFloat32Closure, OptionalU32Tuple, (), ()>(
            ReversibleMapImplFromValueClosureArbitraryFloat32Closure {
                this_: this,
                inner_v: &raw mut inner_v,
                _of: std::marker::PhantomData,
            },
        )
    }
}

pub type ReversibleMapImplArbitrarySimdClosure =
    ReversibleMapImpl<ArbitrarySimdClosure, ArbitrarySimdClosure_2, AggregateOfImplI32ArbitraryImplI32, Simd128>;

impl ReversibleMapImplArbitrarySimdClosure {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBaseArbitrarySimdClosure) =
            DomainBaseArbitrarySimdClosure::new_move(p1 as *mut DomainBaseArbitrarySimdClosure);
        tuple::<AggregateOfImplI32ArbitraryImplI32>::construct_move(&raw mut (*this).inner, &raw mut (*p1).inner);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        mapper: ArbitrarySimdClosure,
        inv_mapper: ArbitrarySimdClosure_2,
        inner: *mut AggregateOfImplI32ArbitraryImplI32,
    ) {
        *(this as *mut DomainBaseArbitrarySimdClosure) = DomainBaseArbitrarySimdClosure::new();
        tuple::<AggregateOfImplI32ArbitraryImplI32>::construct_from_move(&raw mut (*this).inner, inner);
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> TupleI32Array {
        let mut seed = DomainBaseArbitrarySimdClosure::maybe_get_random_seed_arbitrary_simd_closure(
            this as *mut DomainBaseArbitrarySimdClosure,
            prng,
        );
        if optional_2::<TupleI32Array, OptionalMoveBaseI32ArrayTuple>::to_bool_4(&raw const seed) {
            return *optional_2::<TupleI32Array, OptionalMoveBaseI32ArrayTuple>::deref_mut_4(&raw mut seed);
        }
        apply_move::<
            ReversibleMapImplInitClosureArbitrarySimdClosure,
            *mut tuple<AggregateOfImplI32ArbitraryImplI32>,
            TupleI32Array,
            *mut AggregateOfImplI32ArbitraryImplI32,
            AggregateOfImplI32ArbitraryImplI32,
        >(
            &mut ReversibleMapImplInitClosureArbitrarySimdClosure {
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
            &raw mut (*this).inner,
        )
    }

    #[inline]
    pub unsafe fn parse_corpus(
        this: *const Self,
        obj: *const IRObject,
    ) -> optional_2<TupleI32Array, OptionalMoveBaseI32ArrayTuple> {
        parse_with_domain_tuple_tuple_4::<AggregateOfImplI32ArbitraryImplI32, array<i32, 4>>(
            &raw const (*this).inner,
            obj,
            0,
        )
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const TupleI32Array) {
        serialize_with_domain_tuple::<AggregateOfImplI32ArbitraryImplI32, array<i32, 4>>(
            ret,
            &raw const (*this).inner,
            v,
        );
    }

    #[inline]
    pub unsafe fn from_value(
        this: *const Self,
        v: Simd128,
    ) -> optional_2<TupleI32Array, OptionalMoveBaseI32ArrayTuple> {
        let mut inner_v = invoke_4::<
            ArbitrarySimdClosure_2,
            Simd128,
            optional_2<TupleI32Array, OptionalMoveBaseI32ArrayTuple>,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(&raw const (*this).inv_mapper, v);
        if !OptionalStorageBaseI32ArrayTuple::has_value_3(&raw const inner_v.base.base.base.base.base) {
            return optional_2::<TupleI32Array, OptionalMoveBaseI32ArrayTuple>::from_nullopt_t(NULLOPT);
        }
        apply_index_1::<
            ReversibleMapImplFromValueClosureArbitrarySimdClosure,
            optional_2<TupleI32Array, OptionalMoveBaseI32ArrayTuple>,
            (),
            (),
        >(ReversibleMapImplFromValueClosureArbitrarySimdClosure {
            this_: this,
            inner_v: &raw mut inner_v,
            _of: std::marker::PhantomData,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImplInitClosure<Mapper, InvMapper, Inner0> {
    pub prng: *mut BitGenRef,
    pub _of: std::marker::PhantomData<(Mapper, InvMapper, Inner0)>,
}

impl<Mapper: Copy, InvMapper: Copy, Inner0: Copy> ReversibleMapImplInitClosure<Mapper, InvMapper, Inner0> {
    #[inline]
    pub unsafe fn call<T: Copy>(this: *const Self, inner: *mut Inner0) -> tuple<T>
    where
        Inner0: Init<T>,
    {
        tuple::<T>::from_u_2(<Inner0 as Init<T>>::init(inner, *(*this).prng))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImplMutateClosure<Mapper, InvMapper, Inner0, T = Float32, U = array<i32, 4>> {
    pub this_: *mut ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U>,
    pub val: *mut tuple<U>,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
    pub _of: std::marker::PhantomData<T>,
}

impl<Mapper: Copy, InvMapper: Copy, Inner0: Copy, T: Copy, U: Copy>
    ReversibleMapImplMutateClosure<Mapper, InvMapper, Inner0, T, U>
{
    #[inline]
    pub unsafe fn call<V: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        Inner0: domain_core::Mutate<U, V, V, V, V>,
    {
        <Inner0 as domain_core::Mutate<U, V, V, V, V>>::mutate(
            get::<Inner0>(&raw mut (*(*this).this_).inner),
            get::<U>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImplGetValueClosure<Mapper, InvMapper, Inner0, T = Float32, U = array<i32, 4>> {
    pub this_: *const ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U>,
    pub v: *const tuple<U>,
    pub _of: std::marker::PhantomData<T>,
}

impl ReversibleMapImplGetValueClosureArbitraryFloat32Closure {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> Float32 {
        ArbitraryFloat32Closure::call(
            &raw const (*(*this).this_).mapper,
            DomainBaseU32ArbitraryImpl::get_value(
                get_t::<ArbitraryImpl<u32>>(&raw const (*(*this).this_).inner) as *const DomainBaseU32ArbitraryImpl,
                *get_t::<u32>((*this).v),
            ),
        )
    }
}

impl ReversibleMapImplGetValueClosureArbitrarySimdClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> Simd128 {
        ArbitrarySimdClosure::call(
            &raw const (*(*this).this_).mapper,
            AggregateOfImplI32ArbitraryImplI32::get_value_i32_array(
                get_t::<AggregateOfImplI32ArbitraryImplI32>(&raw const (*(*this).this_).inner),
                *get_t::<array<i32, 4>>((*this).v),
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImplValidateCorpusValueClosure<Mapper, InvMapper, Inner0, T = Float32, U = array<i32, 4>> {
    pub result: *mut Status,
    pub this_: *const ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U>,
    pub corpus_value: *const tuple<U>,
    pub _of: std::marker::PhantomData<T>,
}

impl<Mapper: Copy, InvMapper: Copy, Inner0: Copy, T: Copy, U: Copy>
    ReversibleMapImplValidateCorpusValueClosure<Mapper, InvMapper, Inner0, T, U>
{
    #[inline]
    pub unsafe fn call(this: *const Self, mut i: integral_constant<usize>)
    where
        Inner0: ValidateCorpusValue<U, (), (), (), (), ()>,
    {
        ReversibleMapImplValidateCorpusValueClosureUsize::<Mapper, InvMapper, Inner0, T, U>::call(
            &ReversibleMapImplValidateCorpusValueClosureUsize::<Mapper, InvMapper, Inner0, T, U> {
                result: (*this).result,
                i: &raw mut i,
                this_: (*this).this_,
                corpus_value: (*this).corpus_value,
                _of: std::marker::PhantomData,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImplValidateCorpusValueClosureUsize<Mapper, InvMapper, Inner0, T = Float32, U = array<i32, 4>> {
    pub result: *mut Status,
    pub i: *mut integral_constant<usize>,
    pub this_: *const ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U>,
    pub corpus_value: *const tuple<U>,
    pub _of: std::marker::PhantomData<T>,
}

impl<Mapper: Copy, InvMapper: Copy, Inner0: Copy, T: Copy, U: Copy>
    ReversibleMapImplValidateCorpusValueClosureUsize<Mapper, InvMapper, Inner0, T, U>
{
    #[inline]
    pub unsafe fn call(this: *const Self)
    where
        Inner0: ValidateCorpusValue<U, (), (), (), (), ()>,
    {
        if !Status::ok((*this).result) {
            return;
        }
        let mut s = rt::room!(Status);
        <Inner0 as ValidateCorpusValue<U, (), (), (), (), ()>>::validate_corpus_value(
            &raw mut s,
            get_t::<Inner0>(&raw const (*(*this).this_).inner),
            get_t::<U>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        if !Status::ok(&raw const s) {
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(
                        t.p(),
                        &raw const s,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Invalid value for ReversibleMap()-ed domain".as_ptr(),
                            __size: 43,
                            _of: std::marker::PhantomData,
                        },
                    );
                    t.live()
                });
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImplFromValueClosure<Mapper, InvMapper, Inner0, T = Float32, U = array<i32, 4>> {
    pub this_: *const ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U>,
    pub inner_v: *mut optional_2<tuple<U>, OptionalMoveBaseTrue<tuple<U>, __optional_copy_base<tuple<U>>>>,
    pub _of: std::marker::PhantomData<T>,
}

impl ReversibleMapImplFromValueClosureArbitraryFloat32Closure {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> OptionalU32Tuple {
        let mut inner_corpus_vals = tuple::<optional<u32>>::from_u_2(DomainBaseU32ArbitraryImpl::from_value(
            get_t::<ArbitraryImpl<u32>>(&raw const (*(*this).this_).inner) as *const DomainBaseU32ArbitraryImpl,
            *get::<u32>(OptionalU32Tuple::deref_mut_3((*this).inner_v)),
        ));
        let has_nullopt = !(*get::<optional<u32>>(&raw mut inner_corpus_vals)).base.base.base.base.base.has_value();
        if has_nullopt {
            return OptionalU32Tuple::from_nullopt_t(NULLOPT);
        }
        OptionalU32Tuple::from_v_move(tuple::<u32>::from_u_2(*optional::<u32>::deref_mut_3(get::<optional<u32>>(
            &raw mut inner_corpus_vals,
        ))))
    }
}

impl ReversibleMapImplFromValueClosureArbitrarySimdClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<TupleI32Array, OptionalMoveBaseI32ArrayTuple> {
        let mut inner_corpus_vals =
            tuple::<OptionalI32Array>::from_u_move_2(&mut AggregateOfImplI32ArbitraryImplI32::from_value_i32_array(
                get_t::<AggregateOfImplI32ArbitraryImplI32>(&raw const (*(*this).this_).inner),
                *get::<array<i32, 4>>(optional_2::<TupleI32Array, OptionalMoveBaseI32ArrayTuple>::deref_mut_4(
                    (*this).inner_v,
                )),
            ));
        let has_nullopt = !OptionalStorageBaseI32Array::has_value_3(
            &raw const (*get::<OptionalI32Array>(&raw mut inner_corpus_vals)).base.base.base.base.base,
        );
        if has_nullopt {
            return optional_2::<TupleI32Array, OptionalMoveBaseI32ArrayTuple>::from_nullopt_t(NULLOPT);
        }
        optional_2::from_v_move(TupleI32Array::from_u_2(*OptionalI32Array::deref_mut_4(get::<OptionalI32Array>(
            &raw mut inner_corpus_vals,
        ))))
    }
}

impl<Mapper: Copy, InvMapper: Copy, Inner0: Copy, T: Copy, U: Copy> rt::Destroy
    for ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U>
where
    Inner0: Destroy<(), (), (), 0, 0, 0>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U>) {
        ReversibleMapImpl::<Mapper, InvMapper, Inner0, T, U>::destroy(this)
    }
}

impl Init<tuple<u32>> for ReversibleMapImplArbitraryFloat32Closure {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> tuple<u32> {
        ReversibleMapImplArbitraryFloat32Closure::init(this, prng)
    }
}

impl Init<TupleI32Array> for ReversibleMapImplArbitrarySimdClosure {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> TupleI32Array {
        ReversibleMapImplArbitrarySimdClosure::init(this, prng)
    }
}

pub type ReversibleMapImplInitClosureArbitraryFloat32Closure =
    ReversibleMapImplInitClosure<ArbitraryFloat32Closure, ArbitraryFloat32Closure_2, ArbitraryImpl<u32>>;

pub type ReversibleMapImplInitClosureArbitrarySimdClosure =
    ReversibleMapImplInitClosure<ArbitrarySimdClosure, ArbitrarySimdClosure_2, AggregateOfImplI32ArbitraryImplI32>;

impl<Inner0: Copy, T: Copy, Mapper: Copy, InvMapper: Copy> container_utils::Call<*mut Inner0, tuple<T>, Inner0, 0, 0, 0>
    for ReversibleMapImplInitClosure<Mapper, InvMapper, Inner0>
where
    Inner0: Init<T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, inner: *mut Inner0) -> tuple<T> {
        ReversibleMapImplInitClosure::<Mapper, InvMapper, Inner0>::call::<T>(this, inner)
    }
}

impl<U: Copy, Mapper: Copy, InvMapper: Copy, Inner0: Copy, T: Copy> domain_core::Mutate<tuple<U>, (), (), (), ()>
    for ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U>
where
    ReversibleMapImplMutateClosure<Mapper, InvMapper, Inner0, T, U>: ApplyIndex_13,
{
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut tuple<U>,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        ReversibleMapImpl::<Mapper, InvMapper, Inner0, T, U>::mutate(this, val, prng, metadata, only_shrink)
    }
}

pub type ReversibleMapImplMutateClosureArbitraryFloat32Closure = ReversibleMapImplMutateClosure<
    ArbitraryFloat32Closure,
    ArbitraryFloat32Closure_2,
    ArbitraryImpl<u32>,
    Float32,
    u32,
>;

pub type ReversibleMapImplMutateClosureArbitrarySimdClosure = ReversibleMapImplMutateClosure<
    ArbitrarySimdClosure,
    ArbitrarySimdClosure_2,
    AggregateOfImplI32ArbitraryImplI32,
    Simd128,
>;

impl<U: Copy, T: Copy, Mapper: Copy, InvMapper: Copy, Inner0: Copy> GetValue<tuple<U>, T, ()>
    for ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U>
where
    ReversibleMapImplGetValueClosure<Mapper, InvMapper, Inner0, T, U>: Call_5<T, (), ()>,
{
    #[inline(always)]
    unsafe fn get_value(this: *const Self, v: *const tuple<U>) -> T {
        ReversibleMapImpl::<Mapper, InvMapper, Inner0, T, U>::get_value(this, v)
    }
}

pub type ReversibleMapImplGetValueClosureArbitraryFloat32Closure = ReversibleMapImplGetValueClosure<
    ArbitraryFloat32Closure,
    ArbitraryFloat32Closure_2,
    ArbitraryImpl<u32>,
    Float32,
    u32,
>;

pub type ReversibleMapImplGetValueClosureArbitrarySimdClosure = ReversibleMapImplGetValueClosure<
    ArbitrarySimdClosure,
    ArbitrarySimdClosure_2,
    AggregateOfImplI32ArbitraryImplI32,
    Simd128,
>;

impl Call_5<Float32, (), ()> for ReversibleMapImplGetValueClosureArbitraryFloat32Closure {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> Float32 {
        ReversibleMapImplGetValueClosureArbitraryFloat32Closure::call(this, i)
    }
}

impl Call_5<Simd128, (), ()> for ReversibleMapImplGetValueClosureArbitrarySimdClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> Simd128 {
        ReversibleMapImplGetValueClosureArbitrarySimdClosure::call(this, i)
    }
}

impl<U: Copy, Mapper: Copy, InvMapper: Copy, Inner0: Copy, T: Copy> ValidateCorpusValue<tuple<U>, (), (), (), (), ()>
    for ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U>
where
    ReversibleMapImplValidateCorpusValueClosure<Mapper, InvMapper, Inner0, T, U>: ApplyIndex_14,
{
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const tuple<U>) {
        ReversibleMapImpl::<Mapper, InvMapper, Inner0, T, U>::validate_corpus_value(ret, this, corpus_value)
    }
}

pub type ReversibleMapImplValidateCorpusValueClosureU32 = ReversibleMapImplValidateCorpusValueClosure<
    ArbitraryFloat32Closure,
    ArbitraryFloat32Closure_2,
    ArbitraryImpl<u32>,
    Float32,
    u32,
>;

pub type ReversibleMapImplValidateCorpusValueClosureI32 = ReversibleMapImplValidateCorpusValueClosure<
    ArbitrarySimdClosure,
    ArbitrarySimdClosure_2,
    AggregateOfImplI32ArbitraryImplI32,
    Simd128,
>;

pub type ReversibleMapImplValidateCorpusValueClosureArbitraryFloat32Closure =
    ReversibleMapImplValidateCorpusValueClosureUsize<
        ArbitraryFloat32Closure,
        ArbitraryFloat32Closure_2,
        ArbitraryImpl<u32>,
        Float32,
        u32,
    >;

pub type ReversibleMapImplValidateCorpusValueClosureArbitrarySimdClosure =
    ReversibleMapImplValidateCorpusValueClosureUsize<
        ArbitrarySimdClosure,
        ArbitrarySimdClosure_2,
        AggregateOfImplI32ArbitraryImplI32,
        Simd128,
    >;

impl FromValue_5<Float32, u32> for ReversibleMapImplArbitraryFloat32Closure {
    #[inline(always)]
    unsafe fn from_value(this: *const Self, v: Float32) -> OptionalU32Tuple {
        ReversibleMapImplArbitraryFloat32Closure::from_value(this, v)
    }
}

pub type ReversibleMapImplFromValueClosureArbitraryFloat32Closure = ReversibleMapImplFromValueClosure<
    ArbitraryFloat32Closure,
    ArbitraryFloat32Closure_2,
    ArbitraryImpl<u32>,
    Float32,
    u32,
>;

pub type ReversibleMapImplFromValueClosureArbitrarySimdClosure = ReversibleMapImplFromValueClosure<
    ArbitrarySimdClosure,
    ArbitrarySimdClosure_2,
    AggregateOfImplI32ArbitraryImplI32,
    Simd128,
>;

impl Call_5<OptionalU32Tuple, (), ()> for ReversibleMapImplFromValueClosureArbitraryFloat32Closure {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> OptionalU32Tuple {
        ReversibleMapImplFromValueClosureArbitraryFloat32Closure::call(this, i)
    }
}

impl Call_5<optional_2<TupleI32Array, OptionalMoveBaseI32ArrayTuple>, (), ()>
    for ReversibleMapImplFromValueClosureArbitrarySimdClosure
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<TupleI32Array, OptionalMoveBaseI32ArrayTuple> {
        ReversibleMapImplFromValueClosureArbitrarySimdClosure::call(this, i)
    }
}

pub unsafe fn named_map<Inner0: Copy, T: Copy>(
    ret: *mut MapImpl<ConstructorOfClosureValType<Inner0>, Inner0, ValType, T>,
    name: basic_string_view<i8, CharTraitsI8>,
    mapper: ConstructorOfClosureValType<Inner0>,
    inner: *mut Inner0,
) where
    DomainModel<MapImpl<ConstructorOfClosureValType<Inner0>, Inner0, ValType, T>, ValType>:
        rt::Destroy + Construct<MapImpl<ConstructorOfClosureValType<Inner0>, Inner0, ValType, T>>,
    Inner0: rt::Destroy + ConstructCopy<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    {
        rt::temp!(t, Inner0);
        <MapImpl<ConstructorOfClosureValType<Inner0>, Inner0, ValType, T>>::construct_with_map_function_name(
            ret,
            name,
            mapper,
            {
                <Inner0 as ConstructCopy<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
                    t.p(),
                    inner,
                );
                t.live()
            },
        );
    }
}

pub unsafe fn named_map_i32(
    ret: *mut MapImplArbitraryBinopStructureClosure,
    name: basic_string_view<i8, CharTraitsI8>,
    mapper: ConstructorOfClosureFuzzBinopOp,
    inner: *mut InRangeImpl<i32>,
    inner_4: *mut InRangeImpl<i32>,
    inner_5: *mut MapImplI32,
) {
    {
        rt::temp!(t, InRangeImpl<i32>);
        rt::temp!(t_2, InRangeImpl<i32>);
        rt::temp!(t_3, MapImplI32);
        MapImplArbitraryBinopStructureClosure::construct(
            ret,
            name,
            mapper,
            {
                InRangeImpl::<i32>::construct_move(t.p(), inner);
                t.live()
            },
            {
                InRangeImpl::<i32>::construct_move(t_2.p(), inner_4);
                t_2.live()
            },
            {
                MapImplI32::construct_move(t_3.p(), inner_5);
                t_3.live()
            },
        );
    }
}

pub unsafe fn named_map_generic_kind(
    ret: *mut MapImplNullability,
    name: basic_string_view<i8, CharTraitsI8>,
    mapper: ConstructorOfClosureRefType,
    inner: *mut VariantOfImplGenericKind,
    inner_4: *mut ElementOfImplSharedFlag,
    inner_5: *mut ElementOfImpl<Nullability>,
) {
    {
        rt::temp!(t, VariantOfImplGenericKind);
        rt::temp!(t_2, ElementOfImplSharedFlag);
        rt::temp!(t_3, ElementOfImpl<Nullability>);
        MapImplNullability::construct(
            ret,
            name,
            mapper,
            {
                VariantOfImplGenericKind::construct_move(t.p(), inner);
                t.live()
            },
            {
                *t_2.p() = ElementOfImplSharedFlag::new_move(inner_4);
                t_2.live()
            },
            {
                *t_3.p() = <ElementOfImpl<Nullability>>::new_move(inner_5);
                t_3.live()
            },
        );
    }
}

pub unsafe fn named_map_function_type(
    ret: *mut MapImplU32,
    name: basic_string_view<i8, CharTraitsI8>,
    mapper: ConstructorOfClosureSubType,
    inner: *mut VariantOfImplFunctionType,
    inner_4: *mut ArbitraryImplBool,
    inner_5: *mut OneOfImplU32,
) {
    {
        rt::temp!(t, VariantOfImplFunctionType);
        rt::temp!(t_3, ArbitraryImplBool);
        rt::temp!(t_2, OneOfImplU32);
        MapImplU32::construct(
            ret,
            name,
            mapper,
            {
                VariantOfImplFunctionType::construct_move(t.p(), inner);
                t.live()
            },
            {
                *t_3.p() = ArbitraryImplBool::new_move(inner_4);
                t_3.live()
            },
            {
                OneOfImplU32::construct_move(t_2.p(), inner_5);
                t_2.live()
            },
        );
    }
}
