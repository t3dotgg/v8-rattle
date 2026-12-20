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

use crate::include::v8_maybe;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::functional;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::array::array;
use crate::lib::functional::{Assign, Destroy, NewCopy, __policy_func, __policy_storage, invoke_5};
use crate::lib::json::value::Value;
use crate::lib::list::{CreateNode, DeleteNode, __list_imp, list};
use crate::lib::map::MapValueString;
use crate::lib::memory::allocator;
use crate::lib::optional::{
    NULLOPT, OptionalCopyableAnyTuple, OptionalElementOfImplCorpusTypeTupleU8U8,
    OptionalElementOfImplCorpusTypeTuple_2, OptionalElementOfImplCorpusTypeVariant_3, OptionalFlag, OptionalFlagTuple,
    OptionalI32Array, OptionalI32Tuple, OptionalI32TupleI32, OptionalI8Tuple_2,
    OptionalMoveBaseElementOfImplCorpusTypeTuple, OptionalMoveBaseElementOfImplCorpusTypeVariant,
    OptionalMoveBaseStringDictionaryEntry, OptionalMoveBaseTrue, OptionalStorageBaseI32Array,
    OptionalStorageBaseI32TupleArray, OptionalStringTupleI8, OptionalTupleVariantList_2, OptionalU32Tuple,
    __optional_copy_base, __optional_destruct_base, __optional_move_base, optional, optional_2,
};
use crate::lib::split_buffer::__split_buffer;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleAggregateOfImpl, TupleArray, TupleElementOfImplCorpusTypeVariantList, TupleFlagVariant, TupleI32InRangeImpl,
    TupleI8Variant, TupleInRangeImpl, TupleList, TupleListList, TupleOneOfImpl, TupleOptional_2, TupleTuple,
    TupleVariant, TupleVector, apply_init_closure, apply_init_closure_2, apply_move_3, apply_move_4, get_copy,
    get_copy_0_8, get_copy_0_tuple, get_copy_0_tuple_2, get_copy_1_7, get_copy_1_tuple, get_copy_1_tuple_2,
    get_copy_2_2, get_copy_2_3, get_copy_aggregate_of_impl, get_copy_array, get_copy_in_range_impl,
    get_copy_list_tuple, get_copy_one_of_impl, get_copy_tuple_3, get_copy_variant, get_mut_0, get_mut_0_13,
    get_mut_0_2, get_mut_1, get_mut_1_13, get_mut_1_2, get_mut_2, get_mut_2_2, get_mut_3, get_mut_array,
    get_mut_optional_tuple, get_mut_tuple_ref_4, tuple, tuple_13, tuple_1_3, tuple_1_4, tuple_1_5,
};
use crate::lib::type_traits::{CallWith3Args, CallWith3Inner, CallWithArgsAndArgs, CallWithAs, integral_constant};
use crate::lib::variant::{
    CopyAssignmentArrayType, CopyAssignmentElementOfImplCorpusType, UnionAvailable, UnionAvailable_3, UnionAvailable_4,
    UnionElementOfImplCorpusTypeU32, UnionFlag, UnionI8, VariantElementOfImplCorpusType, __copy_assignment,
    __copy_constructor, __traits, __traits_2, variant_2, variant_3,
};
use crate::lib::vector::{VectorConstructTransaction, vector};
use crate::src::base::flags::Flags;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::template_utils::GetOperation;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::turboshaft::operations;
use crate::src::copies::lib::tuple::TupleBool;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::heap::memory_pool;
use crate::src::regexp::regexp_flags::Flag;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::Nullability;
use crate::test_::unittests::copies::lib::tuple::{
    TupleBoolArbitraryImpl, TupleCopyableAny, TupleElementOfImplCorpusTypeTuple, TupleElementOfImplCorpusTypeVariant,
    TupleElementOfImplCorpusTypeVariantVariant, TupleF64, TupleF64ArbitraryImpl, TupleI8, TupleNumTypeVariant,
    TupleStringArbitraryImplString, TupleStringBasicStringCopyableAny, TupleStringBasicStringI8, TupleStringMap,
    TupleU32ArbitraryImpl, TupleValueDomain, apply_num_type, apply_wasm_opcode_element_of_impl_3,
    get_copy_copyable_any_tuple, get_copy_element_of_impl_corpus_type_tuple, get_copy_num_type,
    get_copy_string_arbitrary_impl, get_copy_string_tuple, get_copy_u32_arbitrary_impl, get_copy_value_tuple,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplWasmOpcode;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplFlag, OneOfImplI8, OneOfImplU32,
};
use crate::test_::unittests::json::json_unittest::ArbitraryJsonPrimitiveClosure;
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
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    ConstructorOfClosure, ConstructorOfClosureFuzzBinopOp, ConstructorOfClosureRefType, ConstructorOfClosureValType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::{meta, serialization};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{
    aggregate_of_impl, container_of_impl, domain_base, domain_type_erasure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplI32ArbitraryImpl, AggregateOfImplStringValue, AggregateOfImpl_2, ConstructBool, ConstructMove,
    Destroy_2, FromValue, FromValueValue, GetI32Array, Init, Mutate, MutateCopyableAny, NewWithU, ValidateCorpusValue,
    ValidateCorpusValueString,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplF64, ArbitraryImplString,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, ContainerOfImplBase, ContainerOfImplBaseI8CharTraits, GetValue, ParseCorpus,
    ParseCorpus_2, SequenceContainerOfImplBaseI8CharTraits, SequenceContainerOfImplBaseValue,
    SequenceContainerOfImplI8ArbitraryImpl, SequenceContainerOfImplValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseArbitraryBinopStructureClosure, DomainBaseArbitrarySimdClosure, DomainBaseBoolArbitraryImpl,
    DomainBaseConstructorOfClosure, DomainBaseExtMulPairwiseTreeClosure, DomainBaseI32InRangeImpl,
    DomainBaseU32ArbitraryImpl, DomainBaseU8InRangeImpl, FromValueWithValueI32Tuple, ReportBadSeedAndExit, ToCorpus,
    WithSeeds,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    DomainModel, ParseCorpus_3, ParseCorpus_4,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers::{
    CallBool, ParseWithDomainTupleClosure, ParseWithDomainTupleClosureUsize, SerializeCorpus,
    SerializeCorpusCopyableAny, parse_with_domain_tuple, parse_with_domain_tuple_num_type,
    parse_with_domain_tuple_tuple, parse_with_domain_tuple_tuple_2, parse_with_domain_tuple_tuple_3,
    parse_with_domain_tuple_tuple_4, parse_with_domain_tuple_tuple_5, serialize_with_domain_tuple,
    serialize_with_domain_tuple_i32_array, serialize_with_domain_tuple_tuple, serialize_with_domain_tuple_tuple_2,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::{
    VariantOfImplFunctionType, VariantOfImplGenericKind, VariantOfImplNumType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    CallWith12I, CallWith12I_2, CallWith2I, CallWithIsAndIs, Call_2, apply_index_1, apply_index_13, apply_index_13_2,
    apply_index_1_2, apply_index_3, apply_index_3_2, apply_index_get_value_closure, apply_index_get_value_closure_3,
    apply_index_mutate_closure_1, apply_index_mutate_closure_1_56, apply_index_mutate_closure_1_57,
    apply_index_mutate_closure_1_58, apply_index_mutate_closure_1_59, apply_index_mutate_closure_1_60,
    apply_index_mutate_closure_1_61, apply_index_mutate_closure_1_62, apply_index_mutate_closure_1_63,
    apply_index_mutate_closure_1_64, apply_index_mutate_closure_1_65, apply_index_mutate_closure_1_66,
    apply_index_mutate_closure_1_67, apply_index_mutate_closure_1_68, apply_index_mutate_closure_3_21,
    apply_index_mutate_closure_3_22, apply_index_mutate_closure_3_23, apply_index_validate_corpus_value_closure_1_2,
    apply_index_validate_corpus_value_closure_1_35, apply_index_validate_corpus_value_closure_1_36,
    apply_index_validate_corpus_value_closure_1_37, apply_index_validate_corpus_value_closure_1_38,
    apply_index_validate_corpus_value_closure_1_39, apply_index_validate_corpus_value_closure_1_40,
    apply_index_validate_corpus_value_closure_1_41, apply_index_validate_corpus_value_closure_1_42,
    apply_index_validate_corpus_value_closure_1_43, apply_index_validate_corpus_value_closure_1_44,
    apply_index_validate_corpus_value_closure_1_45, apply_index_validate_corpus_value_closure_1_46,
    apply_index_validate_corpus_value_closure_1_47, apply_index_validate_corpus_value_closure_3_18,
    apply_index_validate_corpus_value_closure_3_19, apply_index_validate_corpus_value_closure_3_20,
};
use crate::third_party::fuzztest::src::fuzztest::internal::printer::GetPrinter_2;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::status::prefix;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    MappedPrinter, MappedPrinterExtMulPairwiseTreeClosure,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImpl<Mapper, Inner0, T, U, V, W = vector<T, allocator<T>>> {
    pub base: DomainBase<MapImpl<Mapper, Inner0, T, U, V, W>, T, U, vector<U, allocator<U>>, W>,
    pub mapper: Mapper,
    pub inner: V,
    pub map_function_name: string_view,
    pub _of: std::marker::PhantomData<(Inner0, T)>,
}

pub type MapImplBool =
    MapImpl<ArbitraryJsonPrimitiveClosure<bool>, ArbitraryImplBool, Value, TupleBool, TupleBoolArbitraryImpl>;

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy> MapImpl<Mapper, Inner0, T, U, V, vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn construct_copy_map_impl(this: *mut Self, other: *const Self)
    where
        VectorConstructTransaction<U, allocator<U>, vector<U, allocator<U>>>: rt::Destroy,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
        V: ConstructCopy,
    {
        *(this as *mut DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>) = DomainBase::<
            MapImpl<Mapper, Inner0, T, U, V, vector<T, allocator<T>>>,
            T,
            U,
            vector<U, allocator<U>>,
            vector<T, allocator<T>>,
        >::new_copy_map_impl(
            other as *const DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>,
        );
        <V as ConstructCopy>::construct_copy(&raw mut (*this).inner, &raw const (*other).inner);
        (*this).map_function_name = (*other).map_function_name;
    }

    #[inline]
    pub unsafe fn init_bit_gen_ref_2<W: Copy>(this: *mut Self, mut prng: BitGenRef) -> U
    where
        __split_buffer<U>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>: ReportBadSeedAndExit<T>,
        Self: ValidateCorpusValue<U, (), (), (), (), ()>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        *mut V: GetOperation<*mut Inner0, Inner0>,
        U: NewWithU<W, W>,
        Inner0: Init<W>,
    {
        let mut seed = DomainBase::<
            MapImpl<Mapper, Inner0, T, U, V, vector<T, allocator<T>>>,
            T,
            U,
            vector<U, allocator<U>>,
            vector<T, allocator<T>>,
        >::maybe_get_random_seed_bit_gen_ref_12(
            this as *mut DomainBase<Self, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>,
            prng,
        );
        if seed.to_bool_2() {
            return *optional_2::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::deref_mut(&raw mut seed);
        }
        apply_move_3::<MapImplInitClosure<Mapper, Inner0>, *mut V, U, *mut Inner0, Inner0, W>(
            &mut MapImplInitClosure::<Mapper, Inner0> { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner,
        )
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const U)
    where
        *mut IRObject: SerializeWithDomainTuple<V, U>,
    {
        <*mut IRObject as SerializeWithDomainTuple<V, U>>::serialize_with_domain_tuple(
            ret,
            &raw const (*this).inner,
            v,
        );
    }
}

impl<T: Copy, Inner0: Copy, U: Copy, V: Copy> MapImpl<ArbitraryJsonPrimitiveClosure<T>, Inner0, Value, U, V> {
    #[inline]
    pub unsafe fn construct_move_arbitrary_json_primitive_closure(this: *mut Self, other: *mut Self)
    where
        V: NewMove,
    {
        *(this as *mut DomainBase<Self, Value, U>) =
            <DomainBase<MapImpl<ArbitraryJsonPrimitiveClosure<T>, Inner0, Value, U, V>, Value, U>>::new_move(
                other as *mut DomainBase<Self, Value, U>,
            );
        (*this).inner = <V as NewMove>::new_move(&raw mut (*other).inner);
        (*this).map_function_name = (*other).map_function_name;
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mapper: ArbitraryJsonPrimitiveClosure<T>, inner: *mut Inner0)
    where
        DomainModel<Self, Value>: rt::Destroy + domain_base::Construct<Self>,
        V: New<Inner0>,
    {
        *(this as *mut DomainBase<Self, Value, U>) =
            <DomainBase<MapImpl<ArbitraryJsonPrimitiveClosure<T>, Inner0, Value, U, V>, Value, U>>::new();
        (*this).inner = <V as New<Inner0>>::new(inner);
        (*this).map_function_name = string_view::new();
    }
}

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy, W: Copy> MapImpl<Mapper, Inner0, T, U, V, W> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        V: Destroy_2,
        __policy_func<unsafe fn(*mut W, *const __policy_storage)>: Destroy,
    {
        <V as Destroy_2>::destroy(&raw mut (*this).inner);
        DomainBase::<MapImpl<Mapper, Inner0, T, U, V, W>, T, U, vector<U, allocator<U>>, W>::destroy(
            this as *mut DomainBase<Self, T, U, vector<U, allocator<U>>, W>,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        __policy_func<unsafe fn(*mut W, *const __policy_storage)>: functional::NewMove,
        V: ConstructMove,
    {
        *(this as *mut DomainBase<Self, T, U, vector<U, allocator<U>>, W>) =
            DomainBase::<MapImpl<Mapper, Inner0, T, U, V, W>, T, U, vector<U, allocator<U>>, W>::new_move(
                other as *mut DomainBase<Self, T, U, vector<U, allocator<U>>, W>,
            );
        <V as ConstructMove>::construct_move(&raw mut (*this).inner, &raw mut (*other).inner);
        (*this).map_function_name = (*other).map_function_name;
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        VectorConstructTransaction<U, allocator<U>, vector<U, allocator<U>>>: rt::Destroy,
        __policy_func<unsafe fn(*mut W, *const __policy_storage)>: NewCopy,
        V: ConstructCopy,
    {
        *(this as *mut DomainBase<Self, T, U, vector<U, allocator<U>>, W>) = DomainBase::<
            MapImpl<Mapper, Inner0, T, U, V, W>,
            T,
            U,
            vector<U, allocator<U>>,
            W,
        >::new_copy_domain_base_4(
            other as *const DomainBase<Self, T, U, vector<U, allocator<U>>, W>,
        );
        <V as ConstructCopy>::construct_copy(&raw mut (*this).inner, &raw const (*other).inner);
        (*this).map_function_name = (*other).map_function_name;
    }

    #[inline]
    pub unsafe fn construct_2(this: *mut Self, mapper: Mapper, inner: *mut Inner0)
    where
        DomainModel<Self, T>: rt::Destroy + domain_base::Construct<Self>,
        __policy_func<unsafe fn(*mut W, *const __policy_storage)>: functional::New,
        V: aggregate_of_impl::Construct<Inner0>,
    {
        *(this as *mut DomainBase<Self, T, U, vector<U, allocator<U>>, W>) =
            DomainBase::<MapImpl<Mapper, Inner0, T, U, V, W>, T, U, vector<U, allocator<U>>, W>::new();
        <V as aggregate_of_impl::Construct<Inner0>>::construct(&raw mut (*this).inner, inner);
        (*this).map_function_name = string_view::new();
    }

    #[inline]
    pub unsafe fn get_value(this: *const Self, v: *const U) -> T
    where
        MapImplGetValueClosure<Self, U>: meta::Call<T, (), ()>,
    {
        apply_index_1::<MapImplGetValueClosure<MapImpl<Mapper, Inner0, T, U, V, W>, U>, T, (), ()>(
            MapImplGetValueClosure::<MapImpl<Mapper, Inner0, T, U, V, W>, U> { this_: this, v },
        )
    }

    #[inline]
    pub unsafe fn from_value(
        this: *const Self,
        p1: *const T,
    ) -> optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>> {
        optional_2::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::from_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> MappedPrinter<Mapper, V> {
        MappedPrinter::<Mapper, V> {
            mapper: &raw const (*this).mapper,
            inner: &raw const (*this).inner,
            map_fn_name: (*this).map_function_name,
        }
    }

    #[inline]
    pub unsafe fn parse_corpus<X: Copy, Y: Copy>(
        this: *const Self,
        obj: *const IRObject,
    ) -> optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>
    where
        U: NewWithU<X, X>,
        IRObject: ToCorpus<X>,
        *const V: GetI32Array<Inner0>,
    {
        parse_with_domain_tuple_tuple_2::<V, U, Inner0, X, Y>(&raw const (*this).inner, obj, 0)
    }

    #[inline]
    pub unsafe fn serialize_corpus_2<X: Copy, Y: Copy>(ret: *mut IRObject, this: *const Self, v: *const U)
    where
        IRObject: serialization::New<X>,
        *const V: GetI32Array<Inner0>,
        *const U: GetOperation<*const X, X>,
    {
        serialize_with_domain_tuple_tuple::<V, U, Inner0, X, Y>(ret, &raw const (*this).inner, v);
    }
}

pub type MapImplF64 =
    MapImpl<ArbitraryJsonPrimitiveClosure<f64>, ArbitraryImplF64, Value, TupleF64, TupleF64ArbitraryImpl>;

impl MapImplF64 {
    #[inline]
    pub unsafe fn construct_copy_arbitrary_json_primitive_closure(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBase<Self, Value, TupleF64>) = <DomainBase<Self, Value, TupleF64>>::new_copy_domain_base_4(
            other as *const DomainBase<Self, Value, TupleF64>,
        );
        (*this).inner = TupleF64ArbitraryImpl::new_copy(&raw const (*other).inner);
        (*this).map_function_name = (*other).map_function_name;
    }

    #[inline]
    pub unsafe fn mutate_f64(
        this: *mut Self,
        val: *mut TupleF64,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_1_60(MapImplMutateClosure::<Self, TupleF64> {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value_f64(ret: *mut Status, this: *const Self, corpus_value: *const TupleF64) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_39(MapImplValidateCorpusValueClosure::<Self, TupleF64> {
            result: ret,
            this_: this,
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

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy> MapImpl<Mapper, Inner0, T, U, V> {
    #[inline]
    pub unsafe fn construct_copy_map_impl_2(this: *mut Self, other: *const Self)
    where
        DomainBase<Self, T, U>: aggregate_of_impl::NewCopy,
        V: aggregate_of_impl::ConstructCopy,
    {
        *(this as *mut DomainBase<Self, T, U>) =
            <DomainBase<Self, T, U> as aggregate_of_impl::NewCopy>::new_copy(other as *const DomainBase<Self, T, U>);
        <V as aggregate_of_impl::ConstructCopy>::construct_copy(&raw mut (*this).inner, &raw const (*other).inner);
        (*this).map_function_name = (*other).map_function_name;
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        V: aggregate_of_impl::Destroy,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Destroy,
        U: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    {
        <V as aggregate_of_impl::Destroy>::destroy(&raw mut (*this).inner);
        <DomainBase<MapImpl<Mapper, Inner0, T, U, V>, T, U>>::destroy_2(this as *mut DomainBase<Self, T, U>);
    }

    #[inline]
    pub unsafe fn init<W: Copy>(this: *mut Self, mut prng: BitGenRef) -> U
    where
        __split_buffer<U>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        DomainBase<Self, T, U>: ReportBadSeedAndExit<T>,
        Self: ValidateCorpusValue<U, (), (), (), (), ()>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        *mut V: GetOperation<*mut Inner0, Inner0>,
        U: NewWithU<W, W>,
        Inner0: Init<W>,
    {
        let mut seed = <DomainBase<MapImpl<Mapper, Inner0, T, U, V>, T, U>>::maybe_get_random_seed_bit_gen_ref_9::<
            (),
            (),
        >(this as *mut DomainBase<Self, T, U>, prng);
        if seed.to_bool_2() {
            return *optional_2::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::deref_mut(&raw mut seed);
        }
        apply_move_3::<MapImplInitClosure<Mapper, Inner0>, *mut V, U, *mut Inner0, Inner0, W>(
            &mut MapImplInitClosure::<Mapper, Inner0> { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner,
        )
    }

    #[inline]
    pub unsafe fn init_bit_gen_ref_3(ret: *mut U, this: *mut Self, mut prng: BitGenRef)
    where
        vector<T, allocator<T>>: rt::Destroy,
        optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>: rt::Destroy,
        DomainBase<Self, T, U>: WithSeeds<T, Self, (), ()>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        U: NewWithZone<*const U, (), false, (), (), false>,
        *mut V: GetOperation<*mut Inner0, Inner0>,
        MapImplInitClosure<Mapper, Inner0>: CallWithAs<U, *mut Inner0, Inner0>,
    {
        {
            let mut seed = rt::room::<optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>>();
            <DomainBase<MapImpl<Mapper, Inner0, T, U, V>, T, U>>::maybe_get_random_seed::<(), ()>(
                &raw mut seed,
                this as *mut DomainBase<Self, T, U>,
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
        apply_move_4::<U, MapImplInitClosure<Mapper, Inner0>, *mut V, *mut Inner0, Inner0>(
            ret,
            &mut MapImplInitClosure::<Mapper, Inner0> { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner,
        );
    }

    #[inline]
    pub unsafe fn get_value_tuple<W: Copy>(ret: *mut T, this: *const Self, v: *const U)
    where
        MapImplGetValueClosure<Self, U>: Call_2<T, W, (), ()>,
    {
        apply_index_1_2::<T, MapImplGetValueClosure<MapImpl<Mapper, Inner0, T, U, V>, U>, W, (), ()>(
            ret,
            MapImplGetValueClosure::<MapImpl<Mapper, Inner0, T, U, V>, U> { this_: this, v },
        );
    }

    #[inline]
    pub unsafe fn get_value_tuple_2<W: Copy, X: Copy>(this: *const Self, v: *const U) -> T
    where
        Mapper: CallWithBits<W, T>,
        Inner0: GetValue<X, W, ()>,
        *const V: GetI32Array<Inner0>,
        *const U: GetOperation<*const X, X>,
    {
        apply_index_get_value_closure::<Mapper, Inner0, T, U, V, W, X>(MapImplGetValueClosure::<
            MapImpl<Mapper, Inner0, T, U, V>,
            U,
        > {
            this_: this,
            v,
        })
    }

    #[inline]
    pub unsafe fn from_value_2(
        ret: *mut optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
        this: *const Self,
        p1: *const T,
    ) {
        *ret = optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::from_nullopt_t(NULLOPT);
    }

    #[inline]
    pub unsafe fn parse_corpus_ir_object<W: Copy>(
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

pub type MapImplFlag = MapImpl<
    ArbitraryFlagsClosure,
    OneOfImplFlag,
    Flags<i32, i32, i32>,
    TupleFlagVariant,
    TupleOneOfImpl<OneOfImplFlag>,
>;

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
    tuple_1_3,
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

impl MapImplWasmOpcode {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBaseExtMulPairwiseTreeClosure) =
            DomainBaseExtMulPairwiseTreeClosure::new_copy_domain_base_3(
                other as *const DomainBaseExtMulPairwiseTreeClosure,
            );
        tuple_13::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>::construct_copy(
            &raw mut (*this).inner,
            &raw const (*other).inner,
        );
        (*this).map_function_name = (*other).map_function_name;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        *(this as *mut DomainBaseExtMulPairwiseTreeClosure) =
            DomainBaseExtMulPairwiseTreeClosure::new_move(other as *mut DomainBaseExtMulPairwiseTreeClosure);
        tuple_13::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>::construct_move(
            &raw mut (*this).inner,
            &raw mut (*other).inner,
        );
        (*this).map_function_name = (*other).map_function_name;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        tuple_13::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>::destroy(&raw mut (*this).inner);
        DomainBaseExtMulPairwiseTreeClosure::destroy(this as *mut DomainBaseExtMulPairwiseTreeClosure);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        mapper: ExtMulPairwiseTreeClosure,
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
    ) {
        *(this as *mut DomainBaseExtMulPairwiseTreeClosure) = DomainBaseExtMulPairwiseTreeClosure::new();
        tuple_13::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>::construct(
            &raw mut (*this).inner,
            inner,
            inner_2,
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
        );
        (*this).map_function_name = string_view::new();
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> tuple_13<ElementOfImplCorpusType, u8, bool> {
        let mut seed = DomainBaseExtMulPairwiseTreeClosure::maybe_get_random_seed_bit_gen_ref_7::<(), ()>(
            this as *mut DomainBaseExtMulPairwiseTreeClosure,
            prng,
        );
        if OptionalElementOfImplCorpusTypeTupleU8U8::to_bool_3(&raw const seed) {
            return *OptionalElementOfImplCorpusTypeTupleU8U8::deref_mut_3(&raw mut seed);
        }
        apply_wasm_opcode_element_of_impl_3(&mut MapImplInitClosureU8 { prng: &raw mut prng }, &raw mut (*this).inner)
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut tuple_13<ElementOfImplCorpusType, u8, bool>,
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
    pub unsafe fn get_value(
        this: *const Self,
        v: *const tuple_13<ElementOfImplCorpusType, u8, bool>,
    ) -> FuzzExtMulPairwiseTree {
        apply_index_13_2::<MapImplGetValueClosureWasmOpcode, FuzzExtMulPairwiseTree>(MapImplGetValueClosureWasmOpcode {
            this_: this,
            v,
        })
    }

    #[inline]
    pub unsafe fn from_value(
        this: *const Self,
        p1: *const FuzzExtMulPairwiseTree,
    ) -> OptionalElementOfImplCorpusTypeTupleU8U8 {
        OptionalElementOfImplCorpusTypeTupleU8U8::from_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> MappedPrinterExtMulPairwiseTreeClosure {
        MappedPrinterExtMulPairwiseTreeClosure {
            mapper: &raw const (*this).mapper,
            inner: &raw const (*this).inner,
            map_fn_name: (*this).map_function_name,
        }
    }

    #[inline]
    pub unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> OptionalElementOfImplCorpusTypeTupleU8U8 {
        parse_with_domain_tuple_tuple::<
            tuple_13<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>,
            tuple_13<ElementOfImplCorpusType, u8, bool>,
            13,
            (),
            (),
            (),
            (),
            (),
        >(&raw const (*this).inner, obj, 0)
    }

    #[inline]
    pub unsafe fn serialize_corpus(
        ret: *mut IRObject,
        this: *const Self,
        v: *const tuple_13<ElementOfImplCorpusType, u8, bool>,
    ) {
        serialize_with_domain_tuple::<
            tuple_13<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>,
            tuple_13<ElementOfImplCorpusType, u8, bool>,
            13,
        >(ret, &raw const (*this).inner, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const tuple_13<ElementOfImplCorpusType, u8, bool>,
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

pub type MapImplNumType = MapImpl<
    ConstructorOfClosureValType<AggregateOfImpl_2>,
    AggregateOfImpl_2,
    ValType,
    TupleTuple<tuple_1_4>,
    TupleAggregateOfImpl<AggregateOfImpl_2>,
>;

impl MapImplNumType {
    #[inline]
    pub unsafe fn construct_copy_constructor_of_closure(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBase<Self, ValType, TupleTuple<tuple_1_4>>) =
            <DomainBase<Self, ValType, TupleTuple<tuple_1_4>>>::new_copy_domain_base_4(
                other as *const DomainBase<Self, ValType, TupleTuple<tuple_1_4>>,
            );
        TupleAggregateOfImpl::<AggregateOfImpl_2>::construct_copy_num_type(
            &raw mut (*this).inner,
            &raw const (*other).inner,
        );
        (*this).map_function_name = (*other).map_function_name;
    }

    #[inline]
    pub unsafe fn construct_move_constructor_of_closure(this: *mut Self, other: *mut Self) {
        *(this as *mut DomainBase<Self, ValType, TupleTuple<tuple_1_4>>) =
            <DomainBase<Self, ValType, TupleTuple<tuple_1_4>>>::new_move(
                other as *mut DomainBase<Self, ValType, TupleTuple<tuple_1_4>>,
            );
        TupleAggregateOfImpl::<AggregateOfImpl_2>::construct_move_num_type(
            &raw mut (*this).inner,
            &raw mut (*other).inner,
        );
        (*this).map_function_name = (*other).map_function_name;
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut TupleTuple<tuple_1_4>,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_1_67(MapImplMutateClosure::<Self, TupleTuple<tuple_1_4>> {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }

    #[inline]
    pub unsafe fn parse_corpus_constructor_of_closure(
        this: *const Self,
        obj: *const IRObject,
    ) -> optional_2<TupleTuple<tuple_1_4>, OptionalMoveBaseElementOfImplCorpusTypeTuple> {
        parse_with_domain_tuple_num_type(&raw const (*this).inner, obj, 0)
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const TupleTuple<tuple_1_4>,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_46(MapImplValidateCorpusValueClosure::<
            Self,
            TupleTuple<tuple_1_4>,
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
pub struct MapImplConstructorOfClosure<
    Inner0,
    Inner1,
    Inner2,
    T,
    U = variant_3<
        8,
        __copy_assignment<
            __traits<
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
                __traits<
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
                UnionAvailable_3<
                    9,
                    0,
                    TupleListList<
                        list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
                    >,
                    UnionAvailable<
                        UnionAvailable_4<2, TupleElementOfImplCorpusTypeTuple, 3>,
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
    W = tuple_1_3,
> {
    pub base: DomainBase<MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>, T, tuple<U, V, W>>,
    pub mapper: ConstructorOfClosure<T, Inner0, Inner1, Inner2>,
    pub inner: tuple<Inner0, Inner1, Inner2>,
    pub map_function_name: string_view,
    pub _of: std::marker::PhantomData<(T, U, V, W)>,
}

pub type MapImplI32InRangeImpl =
    MapImplConstructorOfClosure<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32, FuzzBinopOp, i32, i32>;

impl MapImplI32InRangeImpl {
    #[inline]
    pub unsafe fn construct_copy_constructor_of_closure(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBaseConstructorOfClosure) =
            DomainBaseConstructorOfClosure::new_copy_domain_base_4(other as *const DomainBaseConstructorOfClosure);
        TupleI32InRangeImpl::construct_copy(&raw mut (*this).inner, &raw const (*other).inner);
        (*this).map_function_name = (*other).map_function_name;
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> tuple<i32, i32, tuple_1_3> {
        let mut seed = DomainBaseConstructorOfClosure::maybe_get_random_seed_bit_gen_ref_9::<(), ()>(
            this as *mut DomainBaseConstructorOfClosure,
            prng,
        );
        if seed.to_bool_2() {
            return *OptionalI32TupleI32::deref_mut(&raw mut seed);
        }
        apply_init_closure_2::<
            MapImplInitClosureArbitraryBinopStructureClosure,
            InRangeImpl<i32>,
            InRangeImpl<i32>,
            MapImplI32,
            i32,
            i32,
            tuple_1_3,
            272,
        >(
            &mut MapImplInitClosureArbitraryBinopStructureClosure {
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
            &raw mut (*this).inner,
        )
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut tuple<i32, i32, tuple_1_3>,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_3_21(MapImplMutateClosureI32 {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const tuple<i32, i32, tuple_1_3>,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_3_18(MapImplValidateCorpusValueClosureI32 {
            result: ret,
            this_: this,
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>
{
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::NewMove,
        tuple<Inner0, Inner1, Inner2>:
            memory_pool::ConstructMove<*mut tuple<Inner0, Inner1, Inner2>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        *(this as *mut DomainBase<Self, T, tuple<U, V, W>>) =
            <DomainBase<MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>, T, tuple<U, V, W>>>::new_move(
                other as *mut DomainBase<Self, T, tuple<U, V, W>>,
            );
        <tuple<Inner0, Inner1, Inner2> as memory_pool::ConstructMove<
            *mut tuple<Inner0, Inner1, Inner2>,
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
        (*this).map_function_name = (*other).map_function_name;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Inner2: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
        Inner1: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
        Inner0: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Destroy,
    {
        tuple::<Inner0, Inner1, Inner2>::destroy_2(&raw mut (*this).inner);
        <DomainBase<MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>, T, tuple<U, V, W>>>::destroy(
            this as *mut DomainBase<Self, T, tuple<U, V, W>>,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        DomainBase<Self, T, tuple<U, V, W>>: aggregate_of_impl::NewCopy,
        tuple<Inner0, Inner1, Inner2>:
            memory_pool::ConstructMove<*const tuple<Inner0, Inner1, Inner2>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        *(this as *mut DomainBase<Self, T, tuple<U, V, W>>) =
            <DomainBase<Self, T, tuple<U, V, W>> as aggregate_of_impl::NewCopy>::new_copy(
                other as *const DomainBase<Self, T, tuple<U, V, W>>,
            );
        <tuple<Inner0, Inner1, Inner2> as memory_pool::ConstructMove<
            *const tuple<Inner0, Inner1, Inner2>,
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
        (*this).map_function_name = (*other).map_function_name;
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        map_function_name: string_view,
        mapper: ConstructorOfClosure<T, Inner0, Inner1, Inner2>,
        inner: *mut Inner0,
        inner_2: *mut Inner1,
        inner_3: *mut Inner2,
    ) where
        DomainModel<Self, T>: rt::Destroy + domain_base::Construct<Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
        tuple<Inner0, Inner1, Inner2>: ConstructBool<*mut Inner0, *mut Inner1, Inner2, Inner0>,
    {
        *(this as *mut DomainBase<Self, T, tuple<U, V, W>>) =
            <DomainBase<MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>, T, tuple<U, V, W>>>::new();
        <tuple<Inner0, Inner1, Inner2> as ConstructBool<*mut Inner0, *mut Inner1, Inner2, Inner0>>::construct(
            &raw mut (*this).inner,
            inner,
            inner_2,
            inner_3,
        );
        (*this).map_function_name = map_function_name;
    }

    #[inline]
    pub unsafe fn get_value(this: *const Self, v: *const tuple<U, V, W>) -> T
    where
        MapImplGetValueClosure<Self, tuple<U, V, W>>: CallWith2I<T>,
    {
        apply_index_3_2::<
            MapImplGetValueClosure<MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>, tuple<U, V, W>>,
            T,
        >(MapImplGetValueClosure::<
            MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>,
            tuple<U, V, W>,
        > {
            this_: this,
            v,
        })
    }

    #[inline]
    pub unsafe fn from_value(
        this: *const Self,
        p1: *const T,
    ) -> optional_2<tuple<U, V, W>, OptionalMoveBaseTrue<tuple<U, V, W>, __optional_copy_base<tuple<U, V, W>>>> {
        optional_2::<tuple<U, V, W>, OptionalMoveBaseTrue<tuple<U, V, W>, __optional_copy_base<tuple<U, V, W>>>>::from_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn get_printer(
        this: *const Self,
    ) -> MappedPrinter<ConstructorOfClosure<T, Inner0, Inner1, Inner2>, tuple<Inner0, Inner1, Inner2>> {
        MappedPrinter::<ConstructorOfClosure<T, Inner0, Inner1, Inner2>, tuple<Inner0, Inner1, Inner2>> {
            mapper: &raw const (*this).mapper,
            inner: &raw const (*this).inner,
            map_fn_name: (*this).map_function_name,
        }
    }

    #[inline]
    pub unsafe fn parse_corpus(
        this: *const Self,
        obj: *const IRObject,
    ) -> optional_2<tuple<U, V, W>, OptionalMoveBaseTrue<tuple<U, V, W>, __optional_copy_base<tuple<U, V, W>>>>
    where
        ParseWithDomainTupleClosure<tuple<Inner0, Inner1, Inner2>>: CallWith2I<
            optional_2<tuple<U, V, W>, OptionalMoveBaseTrue<tuple<U, V, W>, __optional_copy_base<tuple<U, V, W>>>>,
        >,
    {
        parse_with_domain_tuple_tuple::<tuple<Inner0, Inner1, Inner2>, tuple<U, V, W>, 3, (), (), (), (), ()>(
            &raw const (*this).inner,
            obj,
            0,
        )
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const tuple<U, V, W>)
    where
        *mut IRObject: SerializeWithDomainTupleI32<Inner0, Inner1, Inner2, U, V, W>,
    {
        <*mut IRObject as SerializeWithDomainTupleI32<Inner0, Inner1, Inner2, U, V, W>>::serialize_with_domain_tuple(
            ret,
            &raw const (*this).inner,
            v,
        );
    }
}

pub type MapImplSharedFlag = MapImplConstructorOfClosure<
    VariantOfImplGenericKind,
    ElementOfImpl<SharedFlag>,
    ElementOfImpl<Nullability>,
    RefType,
    variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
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
    variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

impl MapImplBoolArbitraryImpl {
    #[inline]
    pub unsafe fn destroy_constructor_of_closure(this: *mut Self) {
        tuple::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>::destroy_2(&raw mut (*this).inner);
        <DomainBase<Self, SubType, TupleElementOfImplCorpusTypeVariantList>>::destroy_function_type(
            this as *mut DomainBase<Self, SubType, TupleElementOfImplCorpusTypeVariantList>,
        );
    }

    #[inline]
    pub unsafe fn init(ret: *mut TupleElementOfImplCorpusTypeVariantList, this: *mut Self, mut prng: BitGenRef) {
        {
            rt::object!(OptionalTupleVariantList_2, seed = <DomainBase<Self, SubType, TupleElementOfImplCorpusTypeVariantList>>::maybe_get_random_seed_constructor_of_closure(this as *mut DomainBase<Self, SubType, TupleElementOfImplCorpusTypeVariantList>, prng));
            if OptionalTupleVariantList_2::to_bool_2(seed) {
                TupleElementOfImplCorpusTypeVariantList::construct_copy_element_of_impl_corpus_type(
                    ret,
                    OptionalTupleVariantList_2::deref_mut_2(seed),
                );
                return;
            }
        }
        apply_init_closure::<
            VariantElementOfImplCorpusType,
            bool,
            variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
            MapImplInitClosureU32,
            VariantOfImplFunctionType,
            ArbitraryImplBool,
            OneOfImplU32,
            4592,
        >(
            ret,
            &mut MapImplInitClosureU32 { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner,
        );
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut TupleElementOfImplCorpusTypeVariantList,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_3_23(MapImplMutateClosure::<Self, TupleElementOfImplCorpusTypeVariantList> {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }

    #[inline]
    pub unsafe fn get_value_constructor_of_closure(
        ret: *mut SubType,
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeVariantList,
    ) {
        apply_index_3::<SubType, MapImplGetValueClosure<Self, TupleElementOfImplCorpusTypeVariantList>>(
            ret,
            MapImplGetValueClosure::<Self, TupleElementOfImplCorpusTypeVariantList> { this_: this, v },
        );
    }

    #[inline]
    pub unsafe fn from_value_constructor_of_closure(
        ret: *mut OptionalTupleVariantList_2,
        this: *const Self,
        p1: *const SubType,
    ) {
        *ret = OptionalTupleVariantList_2::from_nullopt_t(NULLOPT);
    }

    #[inline]
    pub unsafe fn parse_corpus_constructor_of_closure(
        ret: *mut OptionalTupleVariantList_2,
        this: *const Self,
        obj: *const IRObject,
    ) {
        parse_with_domain_tuple::<
            TupleElementOfImplCorpusTypeVariantList,
            tuple<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>,
            3,
            (),
            (),
            (),
        >(ret, &raw const (*this).inner, obj, 0);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const TupleElementOfImplCorpusTypeVariantList,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_3_20(MapImplValidateCorpusValueClosure::<
            Self,
            TupleElementOfImplCorpusTypeVariantList,
        > {
            result: ret,
            this_: this,
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

pub type MapImplNumTypeVariant = MapImpl<
    ConstructorOfClosureValType<VariantOfImplNumType>,
    VariantOfImplNumType,
    ValType,
    TupleElementOfImplCorpusTypeVariant,
    TupleNumTypeVariant,
>;

pub type MapImplStringMap = MapImpl<
    Option<unsafe fn(*mut Value, *const MapValueString)>,
    AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>,
    Value,
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
    TupleStringMap,
>;

impl<T: Copy, U: Copy, Inner0: Copy, V: Copy, W: Copy> MapImpl<Option<unsafe fn(*mut T, *const U)>, Inner0, T, V, W> {
    #[inline]
    pub unsafe fn construct_copy_fn(this: *mut Self, other: *const Self)
    where
        DomainBase<Self, T, V>: aggregate_of_impl::NewCopy,
        W: aggregate_of_impl::ConstructCopy,
    {
        *(this as *mut DomainBase<Self, T, V>) =
            <DomainBase<Self, T, V> as aggregate_of_impl::NewCopy>::new_copy(other as *const DomainBase<Self, T, V>);
        (*this).mapper = (*other).mapper;
        <W as aggregate_of_impl::ConstructCopy>::construct_copy(&raw mut (*this).inner, &raw const (*other).inner);
        (*this).map_function_name = (*other).map_function_name;
    }

    #[inline]
    pub unsafe fn construct_move_fn(this: *mut Self, other: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::NewMove,
        W: ConstructMove,
    {
        *(this as *mut DomainBase<Self, T, V>) =
            <DomainBase<MapImpl<Option<unsafe fn(*mut T, *const U)>, Inner0, T, V, W>, T, V>>::new_move(
                other as *mut DomainBase<Self, T, V>,
            );
        (*this).mapper = (*other).mapper;
        <W as ConstructMove>::construct_move(&raw mut (*this).inner, &raw mut (*other).inner);
        (*this).map_function_name = (*other).map_function_name;
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mapper: Option<unsafe fn(*mut T, *const U)>, inner: *mut Inner0)
    where
        DomainModel<Self, T>: rt::Destroy + domain_base::Construct<Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
        W: aggregate_of_impl::Construct<Inner0>,
    {
        *(this as *mut DomainBase<Self, T, V>) =
            <DomainBase<MapImpl<Option<unsafe fn(*mut T, *const U)>, Inner0, T, V, W>, T, V>>::new();
        (*this).mapper = mapper;
        <W as aggregate_of_impl::Construct<Inner0>>::construct(&raw mut (*this).inner, inner);
        (*this).map_function_name = string_view::new();
    }
}

pub type MapImplValueVector = MapImpl<
    Option<unsafe fn(*mut Value, *const vector<Value, allocator<Value>>)>,
    SequenceContainerOfImplValue,
    Value,
    TupleList<list<CopyableAny, allocator<CopyableAny>>>,
    TupleVector<SequenceContainerOfImplValue>,
>;

pub type MapImplValue =
    MapImpl<Option<unsafe fn(*mut string, *const Value)>, Domain<Value>, string, TupleCopyableAny, TupleValueDomain>;

pub trait ConstructCopy: Sized {
    unsafe fn construct_copy(this: *mut Self, other: *const Self);
}

pub trait NewMove: Sized {
    unsafe fn new_move(other: *mut Self) -> Self;
}

rt::forward!(MapImplBool as memory_pool::ConstructMove<*const MapImplBool, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy_map_impl);

impl<T: Copy>
    memory_pool::ConstructMove<
        *const MapImpl<
            ArbitraryBytesClosure<T>,
            InRangeImpl<i8>,
            T,
            TupleI8,
            TupleInRangeImpl<InRangeImpl<i8>>,
            vector<T, allocator<T>>,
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
    for MapImpl<
        ArbitraryBytesClosure<T>,
        InRangeImpl<i8>,
        T,
        TupleI8,
        TupleInRangeImpl<InRangeImpl<i8>>,
        vector<T, allocator<T>>,
    >
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *const Self) {
        MapImpl::<
            ArbitraryBytesClosure<T>,
            InRangeImpl<i8>,
            T,
            TupleI8,
            TupleInRangeImpl<InRangeImpl<i8>>,
            vector<T, allocator<T>>,
        >::construct_copy_map_impl(this, other)
    }
}

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy, W: Copy> v8_maybe::Destroy<(), (), (), 0, 0, 0>
    for MapImpl<Mapper, Inner0, T, U, V, W>
where
    V: Destroy_2,
    __policy_func<unsafe fn(*mut W, *const __policy_storage)>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MapImpl::<Mapper, Inner0, T, U, V, W>::destroy(this) }
}

rt::forward!(MapImplStringBasicString as memory_pool::ConstructMove<*const MapImplStringBasicString, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy_map_impl_2);
rt::forward!(MapImplNumTypeVariant as memory_pool::ConstructMove<*const MapImplNumTypeVariant, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy_map_impl_2);
rt::forward!(MapImplStringBasicString as memory_pool::ConstructMove<*mut MapImplStringBasicString, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
rt::forward!(MapImplFlag as memory_pool::ConstructMove<*mut MapImplFlag, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    memory_pool::ConstructMove<
        *mut MapImpl<ArbitraryBytesClosure<T>, U, T, V, W, vector<T, allocator<T>>>,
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
    > for MapImpl<ArbitraryBytesClosure<T>, U, T, V, W, vector<T, allocator<T>>>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::NewMove,
    W: ConstructMove,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        MapImpl::<ArbitraryBytesClosure<T>, U, T, V, W, vector<T, allocator<T>>>::construct_move(this, other)
    }
}

rt::forward!(MapImplI32 as memory_pool::ConstructMove<*mut MapImplI32, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
rt::forward!(MapImplNumTypeVariant as memory_pool::ConstructMove<*mut MapImplNumTypeVariant, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
rt::forward!(MapImplFlag as memory_pool::ConstructMove<*const MapImplFlag, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);

impl<T: Copy>
    memory_pool::ConstructMove<
        *const MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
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
    for MapImpl<
        ArbitraryBytesClosure<T>,
        OneOfImplI8,
        T,
        TupleI8Variant,
        TupleOneOfImpl<OneOfImplI8>,
        vector<T, allocator<T>>,
    >
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *const Self) {
        MapImpl::<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >::construct_copy(this, other)
    }
}

rt::forward!(MapImplI32 as memory_pool::ConstructMove<*const MapImplI32, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);
rt::forward!(MapImplWasmOpcode as memory_pool::ConstructMove<*const MapImplWasmOpcode, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);
rt::forward!(MapImplWasmOpcode as memory_pool::ConstructMove<*mut MapImplWasmOpcode, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
rt::forward!(MapImplWasmOpcode as v8_maybe::Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
rt::forward!(MapImplNumType as memory_pool::ConstructMove<*const MapImplNumType, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy_constructor_of_closure);
rt::forward!(MapImplNumType as memory_pool::ConstructMove<*mut MapImplNumType, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move_constructor_of_closure);

impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    memory_pool::ConstructMove<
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
    > for MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::NewMove,
    tuple<Inner0, Inner1, Inner2>:
        memory_pool::ConstructMove<*mut tuple<Inner0, Inner1, Inner2>, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        MapImplConstructorOfClosure::<Inner0, Inner1, Inner2, T, U, V, W>::construct_move(this, other)
    }
}

impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    v8_maybe::Destroy<(), (), (), 0, 0, 0> for MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>
where
    Inner2: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    Inner1: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    Inner0: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        MapImplConstructorOfClosure::<Inner0, Inner1, Inner2, T, U, V, W>::destroy(this)
    }
}

impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    memory_pool::ConstructMove<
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
    > for MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>
where
    DomainBase<Self, T, tuple<U, V, W>>: aggregate_of_impl::NewCopy,
    tuple<Inner0, Inner1, Inner2>:
        memory_pool::ConstructMove<*const tuple<Inner0, Inner1, Inner2>, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *const Self) {
        MapImplConstructorOfClosure::<Inner0, Inner1, Inner2, T, U, V, W>::construct_copy(this, other)
    }
}

impl<Inner0: Copy, T: Copy, U: Copy> MapImpl<ConstructorOfClosureValType<Inner0>, Inner0, ValType, T, U> {
    #[inline]
    pub unsafe fn construct_with_map_function_name(
        this: *mut Self,
        map_function_name: string_view,
        mapper: ConstructorOfClosureValType<Inner0>,
        inner: *mut Inner0,
    ) where
        DomainModel<Self, ValType>: rt::Destroy + domain_base::Construct<Self>,
        U: Construct<Inner0>,
    {
        *(this as *mut DomainBase<Self, ValType, T>) =
            <DomainBase<MapImpl<ConstructorOfClosureValType<Inner0>, Inner0, ValType, T, U>, ValType, T>>::new();
        <U as Construct<Inner0>>::construct(&raw mut (*this).inner, inner);
        (*this).map_function_name = map_function_name;
    }
}

impl<T: Copy>
    MapImpl<
        ArbitraryBytesClosure<T>,
        OneOfImplI8,
        T,
        TupleI8Variant,
        TupleOneOfImpl<OneOfImplI8>,
        vector<T, allocator<T>>,
    >
{
    #[inline]
    pub unsafe fn init_bit_gen_ref(this: *mut Self, mut prng: BitGenRef) -> TupleI8Variant
    where
        vector<T, allocator<T>>: rt::Destroy,
        DomainBase<Self, T, TupleI8Variant, vector<TupleI8Variant, allocator<TupleI8Variant>>, vector<T, allocator<T>>>:
            ReportBadSeedAndExit<T>,
        Self: ValidateCorpusValue<TupleI8Variant, (), (), (), (), ()>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
    {
        let mut seed = DomainBase::<
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                TupleI8Variant,
                TupleOneOfImpl<OneOfImplI8>,
                vector<T, allocator<T>>,
            >,
            T,
            TupleI8Variant,
            vector<TupleI8Variant, allocator<TupleI8Variant>>,
            vector<T, allocator<T>>,
        >::maybe_get_random_seed_bit_gen_ref_10(
            this as *mut DomainBase<
                Self,
                T,
                TupleI8Variant,
                vector<TupleI8Variant, allocator<TupleI8Variant>>,
                vector<T, allocator<T>>,
            >,
            prng,
        );
        if OptionalI8Tuple_2::to_bool(&raw const seed) {
            return *OptionalI8Tuple_2::deref_mut_2(&raw mut seed);
        }
        apply_move_3::<
            MapImplInitClosure<ArbitraryBytesClosure<T>, OneOfImplI8>,
            *mut TupleOneOfImpl<OneOfImplI8>,
            TupleI8Variant,
            *mut OneOfImplI8,
            OneOfImplI8,
            variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>,
        >(
            &mut MapImplInitClosure::<ArbitraryBytesClosure<T>, OneOfImplI8> {
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
            &raw mut (*this).inner,
        )
    }

    #[inline]
    pub unsafe fn parse_corpus_ir_object_2(this: *const Self, obj: *const IRObject) -> OptionalI8Tuple_2 {
        parse_with_domain_tuple_tuple_4::<
            TupleOneOfImpl<OneOfImplI8>,
            TupleI8Variant,
            OneOfImplI8,
            variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>,
        >(&raw const (*this).inner, obj, 0)
    }
}

impl MapImplI32 {
    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> tuple_1_3 {
        let mut seed = DomainBaseArbitraryBinopStructureClosure::maybe_get_random_seed_bit_gen_ref_2::<OptionalI32Tuple>(
            this as *mut DomainBaseArbitraryBinopStructureClosure,
            prng,
        );
        if seed.to_bool_2() {
            return *OptionalI32Tuple::deref_mut(&raw mut seed);
        }
        apply_move_3::<
            MapImplInitClosure<ArbitraryBinopStructureClosure, InRangeImpl<i32>>,
            *mut TupleInRangeImpl<InRangeImpl<i32>>,
            tuple_1_3,
            *mut InRangeImpl<i32>,
            InRangeImpl<i32>,
            i32,
        >(
            &mut MapImplInitClosure::<ArbitraryBinopStructureClosure, InRangeImpl<i32>> {
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
            &raw mut (*this).inner,
        )
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut tuple_1_3,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_1_58(MapImplMutateClosure::<Self, tuple_1_3> {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const tuple_1_3) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_37(MapImplValidateCorpusValueClosure::<Self, tuple_1_3> {
            result: ret,
            this_: this,
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl MapImplSharedFlag {
    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> crate::lib::tuple::TupleElementOfImplCorpusTypeVariant {
        let mut seed = <DomainBase<Self, RefType, crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>>::maybe_get_random_seed_bit_gen_ref_6(this as *mut DomainBase<Self, RefType, crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>, prng);
        if OptionalElementOfImplCorpusTypeTuple_2::to_bool(&raw const seed) {
            return *OptionalElementOfImplCorpusTypeTuple_2::deref_mut_2(&raw mut seed);
        }
        apply_init_closure_2::<
            MapImplInitClosureNullability,
            VariantOfImplGenericKind,
            ElementOfImpl<SharedFlag>,
            ElementOfImpl<Nullability>,
            variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
            ElementOfImplCorpusType,
            ElementOfImplCorpusType,
            352,
        >(
            &mut MapImplInitClosureNullability { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner,
        )
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut crate::lib::tuple::TupleElementOfImplCorpusTypeVariant,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_3_22(MapImplMutateClosure::<
            Self,
            crate::lib::tuple::TupleElementOfImplCorpusTypeVariant,
        > {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const crate::lib::tuple::TupleElementOfImplCorpusTypeVariant,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_3_19(MapImplValidateCorpusValueClosure::<
            Self,
            crate::lib::tuple::TupleElementOfImplCorpusTypeVariant,
        > {
            result: ret,
            this_: this,
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl MapImplNumTypeVariant {
    #[inline]
    pub unsafe fn init_constructor_of_closure(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> TupleElementOfImplCorpusTypeVariant {
        let mut seed =
            <DomainBase<Self, ValType, TupleElementOfImplCorpusTypeVariant>>::maybe_get_random_seed_bit_gen_ref_6(
                this as *mut DomainBase<Self, ValType, TupleElementOfImplCorpusTypeVariant>,
                prng,
            );
        if OptionalElementOfImplCorpusTypeVariant_3::to_bool(&raw const seed) {
            return *OptionalElementOfImplCorpusTypeVariant_3::deref_mut_2(&raw mut seed);
        }
        apply_num_type(
            &mut MapImplInitClosure::<ConstructorOfClosureValType<VariantOfImplNumType>, VariantOfImplNumType> {
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
            &raw mut (*this).inner,
        )
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut TupleElementOfImplCorpusTypeVariant,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_1_68(MapImplMutateClosure::<Self, TupleElementOfImplCorpusTypeVariant> {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const TupleElementOfImplCorpusTypeVariant,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_47(MapImplValidateCorpusValueClosure::<
            Self,
            TupleElementOfImplCorpusTypeVariant,
        > {
            result: ret,
            this_: this,
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl<T: Copy, Inner0: Copy, U: Copy, V: Copy>
    MapImpl<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, TupleList<list<U, allocator<U>>>, V>
{
    #[inline]
    pub unsafe fn init_bit_gen_ref<W: Copy>(
        ret: *mut TupleList<list<U, allocator<U>>>,
        this: *mut Self,
        mut prng: BitGenRef,
    ) where
        __split_buffer<TupleList<list<U, allocator<U>>>>: rt::Destroy,
        optional_2<
            TupleList<list<U, allocator<U>>>,
            __optional_move_base<
                TupleList<list<U, allocator<U>>>,
                __optional_destruct_base<TupleList<list<U, allocator<U>>>>,
            >,
        >: rt::Destroy,
        list<U, allocator<U>>:
            memory_pool::ConstructMove<*const list<U, allocator<U>>, 0, (), (), (), (), (), (), (), (), (), ()>,
        *mut V: GetOperation<*mut Inner0, Inner0>,
        MapImplInitClosure<Option<unsafe fn(*mut Value, *const T)>, Inner0>:
            CallWithAs<TupleList<list<U, allocator<U>>>, *mut Inner0, Inner0>,
        W: ValidateCorpusValue<U, (), (), (), (), ()>,
        *const V: GetI32Array<Inner0>,
        __list_imp<U, allocator<U>>: DeleteNode<U>,
    {
        {
            let mut seed = rt::room::<
                optional_2<
                    TupleList<list<U, allocator<U>>>,
                    __optional_move_base<
                        TupleList<list<U, allocator<U>>>,
                        __optional_destruct_base<TupleList<list<U, allocator<U>>>>,
                    >,
                >,
            >();
            <DomainBase<
                MapImpl<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, TupleList<list<U, allocator<U>>>, V>,
                Value,
                TupleList<list<U, allocator<U>>>,
            >>::maybe_get_random_seed_bit_gen_ref::<W>(
                &raw mut seed,
                this as *mut DomainBase<Self, Value, TupleList<list<U, allocator<U>>>>,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<
                TupleList<list<U, allocator<U>>>,
                __optional_move_base<
                    TupleList<list<U, allocator<U>>>,
                    __optional_destruct_base<TupleList<list<U, allocator<U>>>>,
                >,
            >::to_bool(&raw const seed)
            {
                TupleList::<list<U, allocator<U>>>::construct_copy(
                    ret,
                    optional_2::<
                        TupleList<list<U, allocator<U>>>,
                        __optional_move_base<
                            TupleList<list<U, allocator<U>>>,
                            __optional_destruct_base<TupleList<list<U, allocator<U>>>>,
                        >,
                    >::deref_mut(&raw mut seed),
                );
                return;
            }
        }
        apply_move_4::<
            TupleList<list<U, allocator<U>>>,
            MapImplInitClosure<Option<unsafe fn(*mut Value, *const T)>, Inner0>,
            *mut V,
            *mut Inner0,
            Inner0,
        >(
            ret,
            &mut MapImplInitClosure::<Option<unsafe fn(*mut Value, *const T)>, Inner0> {
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
            &raw mut (*this).inner,
        );
    }

    #[inline]
    pub unsafe fn parse_corpus_ir_object_2<W: Copy>(
        ret: *mut optional_2<
            TupleList<list<U, allocator<U>>>,
            __optional_move_base<
                TupleList<list<U, allocator<U>>>,
                __optional_destruct_base<TupleList<list<U, allocator<U>>>>,
            >,
        >,
        this: *const Self,
        obj: *const IRObject,
    ) where
        TupleList<list<U, allocator<U>>>: rt::Destroy,
        list<U, allocator<U>>: rt::Destroy,
        optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>: rt::Destroy,
        optional_2<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >: rt::Destroy,
        W: ParseCorpus_2<U, (), (), ()>,
        __list_imp<U, allocator<U>>: CreateNode<U, *mut U, U>,
        *const V: GetI32Array<Inner0>,
    {
        parse_with_domain_tuple::<TupleList<list<U, allocator<U>>>, V, 1, Inner0, T, W>(
            ret,
            &raw const (*this).inner,
            obj,
            0,
        );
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
pub struct MapImplInitClosure_2<Mapper, Inner0, Inner1, Inner2> {
    pub prng: *mut BitGenRef,
    pub _of: std::marker::PhantomData<(Mapper, Inner0, Inner1, Inner2)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImplInitClosureU8 {
    pub prng: *mut BitGenRef,
}

impl<Mapper: Copy, Inner0: Copy> MapImplInitClosure<Mapper, Inner0> {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy>(this: *const Self, inner: *mut Inner0) -> T
    where
        T: NewWithU<U, U>,
        Inner0: Init<U>,
    {
        <T as NewWithU<U, U>>::new(<Inner0 as Init<U>>::init(inner, *(*this).prng))
    }
}

impl MapImplInitClosure<ArbitraryJsonPrimitiveClosure<string>, ArbitraryImplString> {
    #[inline]
    pub unsafe fn call_string_arbitrary_impl(
        ret: *mut TupleStringBasicStringI8,
        this: *const Self,
        inner: *mut ArbitraryImplString,
    ) {
        *ret = {
            rt::temp!(t, string);
            SequenceContainerOfImplBaseI8CharTraits::init(
                t.p(),
                inner as *mut SequenceContainerOfImplBaseI8CharTraits,
                *(*this).prng,
            );
            TupleStringBasicStringI8::new(t.live())
        };
    }
}

impl MapImplInitClosureU8 {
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
    ) -> tuple_13<ElementOfImplCorpusType, u8, bool> {
        tuple_13::<ElementOfImplCorpusType, u8, bool>::new(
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
    MapImplInitClosure_2<ConstructorOfClosure<T, Inner0, Inner1, Inner2>, Inner0, Inner1, Inner2>
{
    #[inline]
    pub unsafe fn call<U: Copy, V: Copy, W: Copy>(
        this: *const Self,
        inner: *mut Inner0,
        inner_2: *mut Inner1,
        inner_3: *mut Inner2,
    ) -> tuple<U, V, W>
    where
        Inner0: Init<U>,
        Inner1: Init<V>,
        Inner2: Init<W>,
    {
        tuple::<U, V, W>::with_3_u(
            <Inner0 as Init<U>>::init(inner, *(*this).prng),
            <Inner1 as Init<V>>::init(inner_2, *(*this).prng),
            <Inner2 as Init<W>>::init(inner_3, *(*this).prng),
        )
    }
}

impl MapImplInitClosureU32 {
    #[inline]
    pub unsafe fn call_function_type(
        ret: *mut TupleElementOfImplCorpusTypeVariantList,
        this: *const Self,
        inner: *mut VariantOfImplFunctionType,
        inner_2: *mut ArbitraryImplBool,
        inner_3: *mut OneOfImplU32,
    ) {
        {
            rt::temp!(t, VariantElementOfImplCorpusType);
            VariantOfImplFunctionType::init(t.p(), inner, *(*this).prng);
            TupleElementOfImplCorpusTypeVariantList::construct_with_3_u_element_of_impl_corpus_type(
                ret,
                t.live(),
                &mut ArbitraryImplBool::init(inner_2, *(*this).prng),
                &mut OneOfImplU32::init(inner_3, *(*this).prng),
            );
        }
    }
}

impl MapImplInitClosure<ConstructorOfClosureValType<VariantOfImplNumType>, VariantOfImplNumType> {
    #[inline]
    pub unsafe fn call_num_type(
        this: *const Self,
        inner: *mut VariantOfImplNumType,
    ) -> TupleElementOfImplCorpusTypeVariant {
        TupleElementOfImplCorpusTypeVariant::new(&mut VariantOfImplNumType::init(inner, *(*this).prng))
    }
}

impl MapImplInitClosureString {
    #[inline]
    pub unsafe fn call_string_map(
        ret: *mut TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
        this: *const Self,
        inner: *mut AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>,
    ) {
        {
            rt::temp!(t, list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>);
            <AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>::init(t.p(), inner, *(*this).prng);
            TupleList::<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>::construct(ret, t.live());
        }
    }
}

impl MapImplInitClosureValue {
    #[inline]
    pub unsafe fn call_value_vector(
        ret: *mut TupleList<list<CopyableAny, allocator<CopyableAny>>>,
        this: *const Self,
        inner: *mut SequenceContainerOfImplValue,
    ) {
        {
            rt::temp!(t, list<CopyableAny, allocator<CopyableAny>>);
            SequenceContainerOfImplBaseValue::init_bit_gen_ref(
                t.p(),
                inner as *mut SequenceContainerOfImplBaseValue,
                *(*this).prng,
            );
            TupleList::<list<CopyableAny, allocator<CopyableAny>>>::construct(ret, t.live());
        }
    }
}

impl MapImplInitClosure<Option<unsafe fn(*mut string, *const Value)>, Domain<Value>> {
    #[inline]
    pub unsafe fn call_value_domain(ret: *mut TupleCopyableAny, this: *const Self, inner: *mut Domain<Value>) {
        *ret = {
            rt::temp!(t, CopyableAny);
            Domain::<Value>::init(t.p(), inner, *(*this).prng);
            TupleCopyableAny::new(t.live())
        };
    }
}

impl MapImplBool {
    #[inline]
    pub unsafe fn mutate_bool(
        this: *mut Self,
        val: *mut TupleBool,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_1_59(MapImplMutateClosure::<Self, TupleBool> {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value_bool(ret: *mut Status, this: *const Self, corpus_value: *const TupleBool) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_38(MapImplValidateCorpusValueClosure::<Self, TupleBool> {
            result: ret,
            this_: this,
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy> MapImpl<Mapper, Inner0, Value, T, U> {
    #[inline]
    pub unsafe fn mutate<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, const N: bool>(
        this: *mut Self,
        val: *mut T,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) where
        ContainerOfImplBase<V, W, X, Y, Z, T2>: MutateCopyableAny<Y, (), (), N, 0>,
        *mut U: GetOperation<*mut Inner0, Inner0>,
        *mut T: Get<Y>,
    {
        apply_index_mutate_closure_1::<Mapper, Inner0, T, U, V, W, X, Y, Z, T2, N>(MapImplMutateClosure::<
            MapImpl<Mapper, Inner0, Value, T, U>,
            T,
        > {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }

    #[inline]
    pub unsafe fn serialize_corpus_3<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        ret: *mut IRObject,
        this: *const Self,
        v: *const T,
    ) where
        ContainerOfImplBase<V, W, X, Y, Z, T2>: SerializeCorpus<Y>,
        *const U: GetI32Array<Inner0>,
        *const T: GetOperation<*const Y, Y>,
    {
        serialize_with_domain_tuple_tuple_2::<U, T, V, W, X, Y, Z, T2, Inner0>(ret, &raw const (*this).inner, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const T,
    ) where
        ContainerOfImplBase<V, W, X, Y, Z, T2>: ValidateCorpusValueString<Y, T2_2>,
        *const U: GetI32Array<Inner0>,
        *const T: GetOperation<*const Y, Y>,
    {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_2::<Mapper, Inner0, T, U, V, W, X, Y, Z, T2, T2_2>(
            MapImplValidateCorpusValueClosure::<MapImpl<Mapper, Inner0, Value, T, U>, T> {
                result: ret,
                this_: this,
                corpus_value,
            },
        );
        core::mem::forget(_result);
    }
}

impl MapImplFlag {
    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut TupleFlagVariant,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_1_64(MapImplMutateClosure::<Self, TupleFlagVariant> {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const TupleFlagVariant) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_43(MapImplValidateCorpusValueClosure::<Self, TupleFlagVariant> {
            result: ret,
            this_: this,
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl MapImplI8 {
    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut TupleI8,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_1_62(MapImplMutateClosure::<Self, TupleI8> {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const TupleI8) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_41(MapImplValidateCorpusValueClosure::<Self, TupleI8> {
            result: ret,
            this_: this,
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl MapImplI8_2 {
    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut TupleI8,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_1_63(MapImplMutateClosure::<Self, TupleI8> {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const TupleI8) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_42(MapImplValidateCorpusValueClosure::<Self, TupleI8> {
            result: ret,
            this_: this,
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl MapImplI8InRangeImpl {
    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut TupleI8Variant,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_1_65(MapImplMutateClosure::<Self, TupleI8Variant> {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const TupleI8Variant) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_44(MapImplValidateCorpusValueClosure::<Self, TupleI8Variant> {
            result: ret,
            this_: this,
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl MapImplI8InRangeImpl_2 {
    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut TupleI8Variant,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_1_66(MapImplMutateClosure::<Self, TupleI8Variant> {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const TupleI8Variant) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_45(MapImplValidateCorpusValueClosure::<Self, TupleI8Variant> {
            result: ret,
            this_: this,
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl MapImplValue {
    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut TupleCopyableAny,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_1_61(MapImplMutateClosure::<Self, TupleCopyableAny> {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
        });
    }

    #[inline]
    pub unsafe fn parse_corpus_fn(ret: *mut OptionalCopyableAnyTuple, this: *const Self, obj: *const IRObject) {
        parse_with_domain_tuple_tuple_3::<TupleCopyableAny, TupleValueDomain, CopyableAny, Domain<Value>>(
            ret,
            &raw const (*this).inner,
            obj,
            0,
        );
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const TupleCopyableAny) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_40(MapImplValidateCorpusValueClosure::<Self, TupleCopyableAny> {
            result: ret,
            this_: this,
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImplMutateClosure<T, U> {
    pub this_: *mut T,
    pub val: *mut U,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    MapImplMutateClosure<MapImpl<Mapper, Inner0, T, U, V, W>, U>
{
    #[inline]
    pub unsafe fn call<X: Copy, Y: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        Inner0: Mutate<X, Y, (), (), (), false>,
        *mut V: GetOperation<*mut Inner0, Inner0>,
        *mut U: operations::Get<X>,
    {
        <Inner0 as Mutate<X, Y, (), (), (), false>>::mutate(
            <*mut V as GetOperation<*mut Inner0, Inner0>>::get(&raw mut (*(*this).this_).inner),
            <*mut U as operations::Get<X>>::get((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy> MapImplMutateClosure<MapImpl<Mapper, Inner0, Value, T, U>, T> {
    #[inline]
    pub unsafe fn call_2<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, const N: bool>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        ContainerOfImplBase<V, W, X, Y, Z, T2>: MutateCopyableAny<Y, (), (), N, 0>,
        *mut U: GetOperation<*mut Inner0, Inner0>,
        *mut T: Get<Y>,
    {
        <ContainerOfImplBase<V, W, X, Y, Z, T2> as MutateCopyableAny<Y, (), (), N, 0>>::mutate(
            <*mut U as GetOperation<*mut Inner0, Inner0>>::get(&raw mut (*(*this).this_).inner)
                as *mut ContainerOfImplBase<V, W, X, Y, Z, T2>,
            <*mut T as Get<Y>>::get((*this).val),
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
            get_mut_0_13::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(
                &raw mut (*(*this).this_).inner,
            ),
            get_mut_0_13::<ElementOfImplCorpusType, u8, bool>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        ElementOfImplWasmOpcode::mutate(
            get_mut_1_13::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(
                &raw mut (*(*this).this_).inner,
            ),
            get_mut_1_13::<ElementOfImplCorpusType, u8, bool>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        InRangeImpl::<u8>::mutate(
            get_mut_3::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 2, 160>(
                &raw mut (*(*this).this_).inner,
            ),
            get_mut_3::<ElementOfImplCorpusType, u8, bool, u8, 2, 16>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        InRangeImpl::<u8>::mutate(
            get_mut_3::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 3, 296>(
                &raw mut (*(*this).this_).inner,
            ),
            get_mut_3::<ElementOfImplCorpusType, u8, bool, u8, 3, 17>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        ElementOfImplWasmOpcode::mutate(
            get_mut_3::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ElementOfImplWasmOpcode, 4, 432>(
                &raw mut (*(*this).this_).inner,
            ),
            get_mut_3::<ElementOfImplCorpusType, u8, bool, ElementOfImplCorpusType, 4, 24>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        ElementOfImplWasmOpcode::mutate(
            get_mut_3::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ElementOfImplWasmOpcode, 5, 512>(
                &raw mut (*(*this).this_).inner,
            ),
            get_mut_3::<ElementOfImplCorpusType, u8, bool, ElementOfImplCorpusType, 5, 32>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        InRangeImpl::<u8>::mutate(
            get_mut_3::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 6, 592>(
                &raw mut (*(*this).this_).inner,
            ),
            get_mut_3::<ElementOfImplCorpusType, u8, bool, u8, 6, 40>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        InRangeImpl::<u8>::mutate(
            get_mut_3::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 7, 728>(
                &raw mut (*(*this).this_).inner,
            ),
            get_mut_3::<ElementOfImplCorpusType, u8, bool, u8, 7, 41>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        ElementOfImplWasmOpcode::mutate(
            get_mut_3::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ElementOfImplWasmOpcode, 8, 864>(
                &raw mut (*(*this).this_).inner,
            ),
            get_mut_3::<ElementOfImplCorpusType, u8, bool, ElementOfImplCorpusType, 8, 48>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        InRangeImpl::<u8>::mutate(
            get_mut_3::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 9, 944>(
                &raw mut (*(*this).this_).inner,
            ),
            get_mut_3::<ElementOfImplCorpusType, u8, bool, u8, 9, 56>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        ArbitraryImplBool::mutate(
            get_mut_3::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ArbitraryImplBool, 10, 1080>(
                &raw mut (*(*this).this_).inner,
            ),
            get_mut_3::<ElementOfImplCorpusType, u8, bool, bool, 10, 57>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        ElementOfImplWasmOpcode::mutate(
            get_mut_3::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ElementOfImplWasmOpcode, 11, 1136>(
                &raw mut (*(*this).this_).inner,
            ),
            get_mut_3::<ElementOfImplCorpusType, u8, bool, ElementOfImplCorpusType, 11, 64>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        ArbitraryImplBool::mutate(
            get_mut_3::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ArbitraryImplBool, 12, 1216>(
                &raw mut (*(*this).this_).inner,
            ),
            get_mut_3::<ElementOfImplCorpusType, u8, bool, bool, 12, 72>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    MapImplMutateClosure<MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>, tuple<U, V, W>>
{
    #[inline]
    pub unsafe fn call<const N: usize>(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) where
        Inner0: Mutate<U, (), (), (), (), false>,
        Inner1: Mutate<V, (), (), (), (), false>,
        Inner2: Mutate<W, (), (), (), (), false>,
    {
        <Inner0 as Mutate<U, (), (), (), (), false>>::mutate(
            get_mut_0_2::<Inner0, Inner1, Inner2>(&raw mut (*(*this).this_).inner),
            get_mut_0::<U, V, W>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        <Inner1 as Mutate<V, (), (), (), (), false>>::mutate(
            get_mut_1_2::<Inner0, Inner1, Inner2>(&raw mut (*(*this).this_).inner),
            get_mut_1::<U, V, W>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        <Inner2 as Mutate<W, (), (), (), (), false>>::mutate(
            get_mut_2::<Inner0, Inner1, Inner2, 2, N>(&raw mut (*(*this).this_).inner),
            get_mut_2_2::<U, V, W>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl MapImplMutateClosure<MapImplBoolArbitraryImpl, TupleElementOfImplCorpusTypeVariantList> {
    #[inline]
    pub unsafe fn call_usize(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        VariantOfImplFunctionType::mutate(
            get_mut_0_2::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>(&raw mut (*(*this).this_).inner),
            get_mut_0_2::<
                VariantElementOfImplCorpusType,
                bool,
                variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
            >((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        ArbitraryImplBool::mutate(
            get_mut_1_2::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>(&raw mut (*(*this).this_).inner),
            get_mut_1_2::<
                VariantElementOfImplCorpusType,
                bool,
                variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
            >((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
        OneOfImplU32::mutate(
            get_mut_2::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32, 2, 4592>(
                &raw mut (*(*this).this_).inner,
            ),
            get_mut_2::<
                VariantElementOfImplCorpusType,
                bool,
                variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
                2,
                96,
            >((*this).val),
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
        v: *const TupleStringBasicStringI8,
    ) {
        apply_index_get_value_closure_3(
            ret,
            MapImplGetValueClosure::<Self, TupleStringBasicStringI8> { this_: this, v },
        );
    }

    #[inline]
    pub unsafe fn parse_corpus_arbitrary_json_primitive_closure(
        ret: *mut OptionalStringTupleI8,
        this: *const Self,
        obj: *const IRObject,
    ) {
        parse_with_domain_tuple_tuple_5::<
            TupleStringBasicStringI8,
            TupleStringArbitraryImplString,
            string,
            ArbitraryImplString,
            string,
            ArbitraryImpl<i8>,
            ContainerDictionary<string>,
            optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >(ret, &raw const (*this).inner, obj, 0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImplGetValueClosure<T, U> {
    pub this_: *const T,
    pub v: *const U,
}

impl<T: Copy, Inner0: Copy, U: Copy, V: Copy>
    MapImplGetValueClosure<MapImpl<ArbitraryJsonPrimitiveClosure<T>, Inner0, Value, U, V>, U>
{
    #[inline]
    pub unsafe fn call_2<W: Copy>(ret: *mut Value, this: *const Self, i: integral_constant<usize>)
    where
        ArbitraryJsonPrimitiveClosure<T>: CallWithVal<T>,
        *const V: GetI32Array<Inner0>,
        *const U: GetOperation<*const T, T>,
    {
        <ArbitraryJsonPrimitiveClosure<T> as CallWithVal<T>>::call(
            ret,
            &raw const (*(*this).this_).mapper,
            DomainBase::<Inner0, T, T, W, W>::get_value(
                <*const V as GetI32Array<Inner0>>::get(&raw const (*(*this).this_).inner)
                    as *const DomainBase<Inner0, T, T, W, W>,
                *<*const U as GetOperation<*const T, T>>::get((*this).v),
            ),
        );
    }
}

impl MapImplGetValueClosure<MapImplStringBasicString, TupleStringBasicStringI8> {
    #[inline]
    pub unsafe fn call(ret: *mut Value, this: *const Self, i: integral_constant<usize>) {
        {
            rt::temp!(t, string);
            ArbitraryJsonPrimitiveClosure::<string>::call(ret, &raw const (*(*this).this_).mapper, {
                ContainerOfImplBaseI8CharTraits::get_value(
                    t.p(),
                    get_copy_string_arbitrary_impl(&raw const (*(*this).this_).inner)
                        as *const ContainerOfImplBaseI8CharTraits,
                    get_copy_string_tuple((*this).v),
                );
                t.live()
            });
        }
    }
}

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy>
    MapImplGetValueClosure<MapImpl<Mapper, Inner0, T, U, V>, U>
{
    #[inline]
    pub unsafe fn call_3<W: Copy, X: Copy>(this: *const Self, i: integral_constant<usize>) -> T
    where
        Mapper: CallWithBits<W, T>,
        Inner0: GetValue<X, W, ()>,
        *const V: GetI32Array<Inner0>,
        *const U: GetOperation<*const X, X>,
    {
        <Mapper as CallWithBits<W, T>>::call(
            &raw const (*(*this).this_).mapper,
            <Inner0 as GetValue<X, W, ()>>::get_value(
                <*const V as GetI32Array<Inner0>>::get(&raw const (*(*this).this_).inner),
                <*const U as GetOperation<*const X, X>>::get((*this).v),
            ),
        )
    }
}

impl<Mapper: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    MapImplGetValueClosure<MapImpl<Mapper, InRangeImpl<T>, U, V, TupleInRangeImpl<InRangeImpl<T>>, W>, V>
{
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> U
    where
        Mapper: Call<T, U>,
        *const V: GetOperation<*const T, T>,
    {
        <Mapper as Call<T, U>>::call(
            &raw const (*(*this).this_).mapper,
            DomainBase::<InRangeImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::get_value(
                get_copy_in_range_impl::<T>(&raw const (*(*this).this_).inner)
                    as *const DomainBase<InRangeImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>,
                *<*const V as GetOperation<*const T, T>>::get((*this).v),
            ),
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
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> T
    where
        ArbitraryBytesClosure<T>: Call<i8, T>,
    {
        <ArbitraryBytesClosure<T> as Call<i8, T>>::call(
            &raw const (*(*this).this_).mapper,
            OneOfImplI8::get_value(
                get_copy_one_of_impl::<OneOfImplI8>(&raw const (*(*this).this_).inner),
                get_copy_variant::<i8, ElementOfImplCorpusType, UnionI8>((*this).v),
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
                get_copy_0_8::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_copy_0_8::<ElementOfImplCorpusType, u8, bool>((*this).v),
            ),
            ElementOfImplWasmOpcode::get_value(
                get_copy_1_7::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_copy_1_7::<ElementOfImplCorpusType, u8, bool>((*this).v),
            ),
            DomainBaseU8InRangeImpl::get_value(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 2, 160>(
                    &raw const (*(*this).this_).inner,
                ) as *const DomainBaseU8InRangeImpl,
                *get_copy::<ElementOfImplCorpusType, u8, bool, u8, 2, 16>((*this).v),
            ),
            DomainBaseU8InRangeImpl::get_value(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 3, 296>(
                    &raw const (*(*this).this_).inner,
                ) as *const DomainBaseU8InRangeImpl,
                *get_copy::<ElementOfImplCorpusType, u8, bool, u8, 3, 17>((*this).v),
            ),
            ElementOfImplWasmOpcode::get_value(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ElementOfImplWasmOpcode, 4, 432>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_copy::<ElementOfImplCorpusType, u8, bool, ElementOfImplCorpusType, 4, 24>((*this).v),
            ),
            ElementOfImplWasmOpcode::get_value(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ElementOfImplWasmOpcode, 5, 512>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_copy::<ElementOfImplCorpusType, u8, bool, ElementOfImplCorpusType, 5, 32>((*this).v),
            ),
            DomainBaseU8InRangeImpl::get_value(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 6, 592>(
                    &raw const (*(*this).this_).inner,
                ) as *const DomainBaseU8InRangeImpl,
                *get_copy::<ElementOfImplCorpusType, u8, bool, u8, 6, 40>((*this).v),
            ),
            DomainBaseU8InRangeImpl::get_value(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 7, 728>(
                    &raw const (*(*this).this_).inner,
                ) as *const DomainBaseU8InRangeImpl,
                *get_copy::<ElementOfImplCorpusType, u8, bool, u8, 7, 41>((*this).v),
            ),
            ElementOfImplWasmOpcode::get_value(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ElementOfImplWasmOpcode, 8, 864>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_copy::<ElementOfImplCorpusType, u8, bool, ElementOfImplCorpusType, 8, 48>((*this).v),
            ),
            DomainBaseU8InRangeImpl::get_value(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 9, 944>(
                    &raw const (*(*this).this_).inner,
                ) as *const DomainBaseU8InRangeImpl,
                *get_copy::<ElementOfImplCorpusType, u8, bool, u8, 9, 56>((*this).v),
            ),
            DomainBaseBoolArbitraryImpl::get_value(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ArbitraryImplBool, 10, 1080>(
                    &raw const (*(*this).this_).inner,
                ) as *const DomainBaseBoolArbitraryImpl,
                *get_copy::<ElementOfImplCorpusType, u8, bool, bool, 10, 57>((*this).v),
            ),
            ElementOfImplWasmOpcode::get_value(
                get_copy::<
                    ElementOfImplWasmOpcode,
                    InRangeImpl<u8>,
                    ArbitraryImplBool,
                    ElementOfImplWasmOpcode,
                    11,
                    1136,
                >(&raw const (*(*this).this_).inner),
                *get_copy::<ElementOfImplCorpusType, u8, bool, ElementOfImplCorpusType, 11, 64>((*this).v),
            ),
            DomainBaseBoolArbitraryImpl::get_value(
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ArbitraryImplBool, 12, 1216>(
                    &raw const (*(*this).this_).inner,
                ) as *const DomainBaseBoolArbitraryImpl,
                *get_copy::<ElementOfImplCorpusType, u8, bool, bool, 12, 72>((*this).v),
            ),
        )
    }
}

impl MapImplGetValueClosureI32 {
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
                get_copy_0_tuple_2::<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>(&raw const (*(*this).this_).inner)
                    as *const DomainBaseI32InRangeImpl,
                *get_copy_0_tuple::<i32, i32, tuple_1_3>((*this).v),
            ),
            DomainBaseI32InRangeImpl::get_value(
                get_copy_1_tuple_2::<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>(&raw const (*(*this).this_).inner)
                    as *const DomainBaseI32InRangeImpl,
                *get_copy_1_tuple::<i32, i32, tuple_1_3>((*this).v),
            ),
            MapImplI32::get_value(
                get_copy_2_3::<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32, 272>(&raw const (*(*this).this_).inner),
                get_copy_2_2::<i32, i32, tuple_1_3>((*this).v),
            ),
        )
    }
}

impl MapImplGetValueClosure<MapImplSharedFlag, crate::lib::tuple::TupleElementOfImplCorpusTypeVariant> {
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
                get_copy_0_tuple_2::<VariantOfImplGenericKind, ElementOfImpl<SharedFlag>, ElementOfImpl<Nullability>>(
                    &raw const (*(*this).this_).inner,
                ),
                get_copy_0_tuple::<
                    variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
                    ElementOfImplCorpusType,
                    ElementOfImplCorpusType,
                >((*this).v),
            ),
            <ElementOfImpl<SharedFlag>>::get_value(
                get_copy_1_tuple_2::<VariantOfImplGenericKind, ElementOfImpl<SharedFlag>, ElementOfImpl<Nullability>>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_copy_1_tuple::<
                    variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
                    ElementOfImplCorpusType,
                    ElementOfImplCorpusType,
                >((*this).v),
            ),
            <ElementOfImpl<Nullability>>::get_value(
                get_copy_2_3::<VariantOfImplGenericKind, ElementOfImpl<SharedFlag>, ElementOfImpl<Nullability>, 352>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_copy_2_2::<
                    variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
                    ElementOfImplCorpusType,
                    ElementOfImplCorpusType,
                >((*this).v),
            ),
        )
    }
}

impl MapImplGetValueClosure<MapImplBoolArbitraryImpl, TupleElementOfImplCorpusTypeVariantList> {
    #[inline]
    pub unsafe fn call(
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
                &raw const (*(*this).this_).mapper,
                {
                    VariantOfImplFunctionType::get_value(
                        t.p(),
                        get_copy_0_tuple_2::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>(
                            &raw const (*(*this).this_).inner,
                        ),
                        get_copy_0_tuple_2::<
                            VariantElementOfImplCorpusType,
                            bool,
                            variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
                        >((*this).v),
                    );
                    t.live()
                },
                &mut DomainBaseBoolArbitraryImpl::get_value(
                    get_copy_1_tuple_2::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>(
                        &raw const (*(*this).this_).inner,
                    ) as *const DomainBaseBoolArbitraryImpl,
                    *get_copy_1_tuple_2::<
                        VariantElementOfImplCorpusType,
                        bool,
                        variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
                    >((*this).v),
                ),
                &mut OneOfImplU32::get_value(
                    get_copy_2_3::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32, 4592>(
                        &raw const (*(*this).this_).inner,
                    ),
                    get_copy_2_3::<
                        VariantElementOfImplCorpusType,
                        bool,
                        variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
                        96,
                    >((*this).v),
                ),
            );
        }
    }
}

impl MapImplGetValueClosure<MapImplNumTypeVariant, TupleElementOfImplCorpusTypeVariant> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> ValType {
        ConstructorOfClosureValType::<VariantOfImplNumType>::call(
            &raw const (*(*this).this_).mapper,
            &mut VariantOfImplNumType::get_value(
                get_copy_num_type(&raw const (*(*this).this_).inner),
                get_copy_element_of_impl_corpus_type_tuple((*this).v),
            ),
        )
    }
}

impl<T: Copy, Inner0: Copy, U: Copy, V: Copy>
    MapImplGetValueClosure<
        MapImpl<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, TupleList<list<U, allocator<U>>>, V>,
        TupleList<list<U, allocator<U>>>,
    >
{
    #[inline]
    pub unsafe fn call_2<W: Copy>(ret: *mut Value, this: *const Self, i: integral_constant<usize>)
    where
        T: rt::Destroy,
        ContainerOfImplBase<Inner0, T, W, list<U, allocator<U>>>: domain_base::GetValue<T, list<U, allocator<U>>>,
        *const V: GetI32Array<Inner0>,
    {
        {
            rt::temp!(t, T);
            rt::known((*(*this).this_).mapper)(ret, {
                <ContainerOfImplBase<Inner0, T, W, list<U, allocator<U>>> as domain_base::GetValue<
                    T,
                    list<U, allocator<U>>,
                >>::get_value(
                    t.p(),
                    <*const V as GetI32Array<Inner0>>::get(&raw const (*(*this).this_).inner)
                        as *const ContainerOfImplBase<Inner0, T, W, list<U, allocator<U>>>,
                    get_copy_list_tuple::<U>((*this).v),
                );
                t.live()
            });
        }
    }
}

impl MapImplGetValueClosure<MapImplValue, TupleCopyableAny> {
    #[inline]
    pub unsafe fn call(ret: *mut string, this: *const Self, i: integral_constant<usize>) {
        {
            rt::temp!(t, Value);
            rt::known((*(*this).this_).mapper)(ret, {
                Domain::<Value>::get_value_copyable_any(
                    t.p(),
                    get_copy_value_tuple(&raw const (*(*this).this_).inner),
                    get_copy_copyable_any_tuple((*this).v),
                );
                t.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapImplValidateCorpusValueClosure<T, U> {
    pub result: *mut Status,
    pub this_: *const T,
    pub corpus_value: *const U,
}

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    MapImplValidateCorpusValueClosure<MapImpl<Mapper, Inner0, T, U, V, W>, U>
{
    #[inline]
    pub unsafe fn call<X: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        Inner0: ValidateCorpusValue<X, (), (), (), (), ()>,
        *const V: GetI32Array<Inner0>,
        *const U: GetOperation<*const X, X>,
    {
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            <Inner0 as ValidateCorpusValue<X, (), (), (), (), ()>>::validate_corpus_value(
                &raw mut s,
                <*const V as GetI32Array<Inner0>>::get(&raw const (*(*this).this_).inner),
                <*const U as GetOperation<*const X, X>>::get((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value for Map()-ed domain"));
                    t.live()
                });
            }
        }
    }
}

impl<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy>
    MapImplValidateCorpusValueClosure<MapImpl<Mapper, Inner0, Value, T, U>, T>
{
    #[inline]
    pub unsafe fn call_2<V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        ContainerOfImplBase<V, W, X, Y, Z, T2>: ValidateCorpusValueString<Y, T2_2>,
        *const U: GetI32Array<Inner0>,
        *const T: GetOperation<*const Y, Y>,
    {
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            <ContainerOfImplBase<V, W, X, Y, Z, T2> as ValidateCorpusValueString<Y, T2_2>>::validate_corpus_value(
                &raw mut s,
                <*const U as GetI32Array<Inner0>>::get(&raw const (*(*this).this_).inner)
                    as *const ContainerOfImplBase<V, W, X, Y, Z, T2>,
                <*const T as GetOperation<*const Y, Y>>::get((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value for Map()-ed domain"));
                    t.live()
                });
            }
        }
    }
}

impl MapImplValidateCorpusValueClosureWasmOpcode {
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
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ElementOfImplWasmOpcode::validate_corpus_value(
                &raw mut s,
                get_copy_0_8::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_copy_0_8::<ElementOfImplCorpusType, u8, bool>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value for Map()-ed domain"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ElementOfImplWasmOpcode::validate_corpus_value(
                &raw mut s,
                get_copy_1_7::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_copy_1_7::<ElementOfImplCorpusType, u8, bool>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value for Map()-ed domain"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            InRangeImpl::<u8>::validate_corpus_value(
                &raw mut s,
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 2, 160>(
                    &raw const (*(*this).this_).inner,
                ),
                get_copy::<ElementOfImplCorpusType, u8, bool, u8, 2, 16>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value for Map()-ed domain"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            InRangeImpl::<u8>::validate_corpus_value(
                &raw mut s,
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 3, 296>(
                    &raw const (*(*this).this_).inner,
                ),
                get_copy::<ElementOfImplCorpusType, u8, bool, u8, 3, 17>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value for Map()-ed domain"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ElementOfImplWasmOpcode::validate_corpus_value(
                &raw mut s,
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ElementOfImplWasmOpcode, 4, 432>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_copy::<ElementOfImplCorpusType, u8, bool, ElementOfImplCorpusType, 4, 24>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value for Map()-ed domain"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ElementOfImplWasmOpcode::validate_corpus_value(
                &raw mut s,
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ElementOfImplWasmOpcode, 5, 512>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_copy::<ElementOfImplCorpusType, u8, bool, ElementOfImplCorpusType, 5, 32>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value for Map()-ed domain"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            InRangeImpl::<u8>::validate_corpus_value(
                &raw mut s,
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 6, 592>(
                    &raw const (*(*this).this_).inner,
                ),
                get_copy::<ElementOfImplCorpusType, u8, bool, u8, 6, 40>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value for Map()-ed domain"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            InRangeImpl::<u8>::validate_corpus_value(
                &raw mut s,
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 7, 728>(
                    &raw const (*(*this).this_).inner,
                ),
                get_copy::<ElementOfImplCorpusType, u8, bool, u8, 7, 41>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value for Map()-ed domain"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ElementOfImplWasmOpcode::validate_corpus_value(
                &raw mut s,
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ElementOfImplWasmOpcode, 8, 864>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_copy::<ElementOfImplCorpusType, u8, bool, ElementOfImplCorpusType, 8, 48>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value for Map()-ed domain"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            InRangeImpl::<u8>::validate_corpus_value(
                &raw mut s,
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, InRangeImpl<u8>, 9, 944>(
                    &raw const (*(*this).this_).inner,
                ),
                get_copy::<ElementOfImplCorpusType, u8, bool, u8, 9, 56>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value for Map()-ed domain"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ArbitraryImplBool::validate_corpus_value(
                &raw mut s,
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ArbitraryImplBool, 10, 1080>(
                    &raw const (*(*this).this_).inner,
                ),
                get_copy::<ElementOfImplCorpusType, u8, bool, bool, 10, 57>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value for Map()-ed domain"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ElementOfImplWasmOpcode::validate_corpus_value(
                &raw mut s,
                get_copy::<
                    ElementOfImplWasmOpcode,
                    InRangeImpl<u8>,
                    ArbitraryImplBool,
                    ElementOfImplWasmOpcode,
                    11,
                    1136,
                >(&raw const (*(*this).this_).inner),
                *get_copy::<ElementOfImplCorpusType, u8, bool, ElementOfImplCorpusType, 11, 64>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value for Map()-ed domain"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ArbitraryImplBool::validate_corpus_value(
                &raw mut s,
                get_copy::<ElementOfImplWasmOpcode, InRangeImpl<u8>, ArbitraryImplBool, ArbitraryImplBool, 12, 1216>(
                    &raw const (*(*this).this_).inner,
                ),
                get_copy::<ElementOfImplCorpusType, u8, bool, bool, 12, 72>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value for Map()-ed domain"));
                    t.live()
                });
            }
        }
    }
}

impl MapImplValidateCorpusValueClosureI32 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            InRangeImpl::<i32>::validate_corpus_value(
                &raw mut s,
                get_copy_0_tuple_2::<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>(&raw const (*(*this).this_).inner),
                get_copy_0_tuple::<i32, i32, tuple_1_3>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value for Map()-ed domain"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            InRangeImpl::<i32>::validate_corpus_value(
                &raw mut s,
                get_copy_1_tuple_2::<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>(&raw const (*(*this).this_).inner),
                get_copy_1_tuple::<i32, i32, tuple_1_3>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value for Map()-ed domain"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            MapImplI32::validate_corpus_value(
                &raw mut s,
                get_copy_2_3::<InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32, 272>(&raw const (*(*this).this_).inner),
                get_copy_2_2::<i32, i32, tuple_1_3>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value for Map()-ed domain"));
                    t.live()
                });
            }
        }
    }
}

impl MapImplValidateCorpusValueClosure<MapImplSharedFlag, crate::lib::tuple::TupleElementOfImplCorpusTypeVariant> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            VariantOfImplGenericKind::validate_corpus_value(
                &raw mut s,
                get_copy_0_tuple_2::<VariantOfImplGenericKind, ElementOfImpl<SharedFlag>, ElementOfImpl<Nullability>>(
                    &raw const (*(*this).this_).inner,
                ),
                get_copy_0_tuple::<
                    variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
                    ElementOfImplCorpusType,
                    ElementOfImplCorpusType,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value for Map()-ed domain"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            <ElementOfImpl<SharedFlag>>::validate_corpus_value(
                &raw mut s,
                get_copy_1_tuple_2::<VariantOfImplGenericKind, ElementOfImpl<SharedFlag>, ElementOfImpl<Nullability>>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_copy_1_tuple::<
                    variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
                    ElementOfImplCorpusType,
                    ElementOfImplCorpusType,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value for Map()-ed domain"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            <ElementOfImpl<Nullability>>::validate_corpus_value(
                &raw mut s,
                get_copy_2_3::<VariantOfImplGenericKind, ElementOfImpl<SharedFlag>, ElementOfImpl<Nullability>, 352>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_copy_2_2::<
                    variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
                    ElementOfImplCorpusType,
                    ElementOfImplCorpusType,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value for Map()-ed domain"));
                    t.live()
                });
            }
        }
    }
}

impl MapImplValidateCorpusValueClosure<MapImplBoolArbitraryImpl, TupleElementOfImplCorpusTypeVariantList> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            VariantOfImplFunctionType::validate_corpus_value(
                &raw mut s,
                get_copy_0_tuple_2::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>(
                    &raw const (*(*this).this_).inner,
                ),
                get_copy_0_tuple_2::<
                    VariantElementOfImplCorpusType,
                    bool,
                    variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value for Map()-ed domain"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ArbitraryImplBool::validate_corpus_value(
                &raw mut s,
                get_copy_1_tuple_2::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>(
                    &raw const (*(*this).this_).inner,
                ),
                get_copy_1_tuple_2::<
                    VariantElementOfImplCorpusType,
                    bool,
                    variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value for Map()-ed domain"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            OneOfImplU32::validate_corpus_value(
                &raw mut s,
                get_copy_2_3::<VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32, 4592>(
                    &raw const (*(*this).this_).inner,
                ),
                get_copy_2_3::<
                    VariantElementOfImplCorpusType,
                    bool,
                    variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
                    96,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value for Map()-ed domain"));
                    t.live()
                });
            }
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
    unsafe fn destroy(this: *mut MapImplFlag) { MapImplFlag::destroy(this) }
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

impl rt::Destroy for MapImplWasmOpcode {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplWasmOpcode) { MapImplWasmOpcode::destroy(this) }
}

impl rt::Destroy for MapImplNumType {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplNumType) { MapImplNumType::destroy(this) }
}

impl rt::Destroy for MapImplI32InRangeImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplI32InRangeImpl) { MapImplI32InRangeImpl::destroy(this) }
}

impl rt::Destroy for MapImplSharedFlag {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplSharedFlag) { MapImplSharedFlag::destroy(this) }
}

impl rt::Destroy for MapImplBoolArbitraryImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplBoolArbitraryImpl) {
        MapImplBoolArbitraryImpl::destroy_constructor_of_closure(this)
    }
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
    unsafe fn destroy(this: *mut MapImplValueVector) { MapImplValueVector::destroy_2(this) }
}

impl rt::Destroy for MapImplValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapImplValue) { MapImplValue::destroy_2(this) }
}

pub trait New<_Tp0>: Sized {
    unsafe fn new(__u: *mut _Tp0) -> Self;
}

pub trait Construct<_Tp0>: Sized {
    unsafe fn construct(this: *mut Self, __u: *mut _Tp0);
}

rt::forward!(MapImplBool as Init<TupleBool>: init(this: *mut Self, prng: BitGenRef) -> TupleBool = Self::init_bit_gen_ref_2::<bool>);

impl<T: Copy> Init<TupleI8>
    for MapImpl<
        ArbitraryBytesClosure<T>,
        InRangeImpl<i8>,
        T,
        TupleI8,
        TupleInRangeImpl<InRangeImpl<i8>>,
        vector<T, allocator<T>>,
    >
where
    vector<T, allocator<T>>: rt::Destroy,
    DomainBase<Self, T, TupleI8, vector<TupleI8, allocator<TupleI8>>, vector<T, allocator<T>>>: ReportBadSeedAndExit<T>,
    Self: ValidateCorpusValue<TupleI8, (), (), (), (), ()>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
{
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> TupleI8 {
        MapImpl::<
            ArbitraryBytesClosure<T>,
            InRangeImpl<i8>,
            T,
            TupleI8,
            TupleInRangeImpl<InRangeImpl<i8>>,
            vector<T, allocator<T>>,
        >::init_bit_gen_ref_2::<i8>(this, prng)
    }
}

rt::forward!(MapImplF64 as Init<TupleF64>: init(this: *mut Self, prng: BitGenRef) -> TupleF64 = Self::init::<f64>);
rt::forward!(MapImplFlag as Init<TupleFlagVariant>: init(this: *mut Self, prng: BitGenRef) -> TupleFlagVariant = Self::init::<variant_2<__traits_2<Flag, Flag>, UnionFlag>>);
rt::forward!(MapImplNumType as Init<TupleTuple<tuple_1_4>>: init(this: *mut Self, prng: BitGenRef) -> TupleTuple<tuple_1_4> = Self::init::<tuple_1_4>);
rt::forward!(MapImplStringBasicString as container_of_impl::Init<TupleStringBasicStringI8, (), ()>: init(ret: *mut TupleStringBasicStringI8, this: *mut Self, prng: BitGenRef) = Self::init_bit_gen_ref_3);
rt::forward!(MapImplValue as container_of_impl::Init<TupleCopyableAny, (), ()>: init(ret: *mut TupleCopyableAny, this: *mut Self, prng: BitGenRef) = Self::init_bit_gen_ref_3);

impl<T: Copy> Init<TupleI8Variant>
    for MapImpl<
        ArbitraryBytesClosure<T>,
        OneOfImplI8,
        T,
        TupleI8Variant,
        TupleOneOfImpl<OneOfImplI8>,
        vector<T, allocator<T>>,
    >
where
    vector<T, allocator<T>>: rt::Destroy,
    DomainBase<Self, T, TupleI8Variant, vector<TupleI8Variant, allocator<TupleI8Variant>>, vector<T, allocator<T>>>:
        ReportBadSeedAndExit<T>,
    Self: ValidateCorpusValue<TupleI8Variant, (), (), (), (), ()>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
{
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> TupleI8Variant {
        MapImpl::<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >::init_bit_gen_ref(this, prng)
    }
}

rt::forward!(MapImplI32 as Init<tuple_1_3>: init(this: *mut Self, prng: BitGenRef) -> tuple_1_3 = Self::init);
rt::forward!(MapImplWasmOpcode as Init<tuple_13<ElementOfImplCorpusType, u8, bool>>: init(this: *mut Self, prng: BitGenRef) -> tuple_13<ElementOfImplCorpusType, u8, bool> = Self::init);
rt::forward!(MapImplI32InRangeImpl as Init<tuple<i32, i32, tuple_1_3>>: init(this: *mut Self, prng: BitGenRef) -> tuple<i32, i32, tuple_1_3> = Self::init);
rt::forward!(MapImplSharedFlag as Init<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>: init(this: *mut Self, prng: BitGenRef) -> crate::lib::tuple::TupleElementOfImplCorpusTypeVariant = Self::init);
rt::forward!(MapImplBoolArbitraryImpl as container_of_impl::Init<TupleElementOfImplCorpusTypeVariantList, (), ()>: init(ret: *mut TupleElementOfImplCorpusTypeVariantList, this: *mut Self, prng: BitGenRef) = Self::init);
rt::forward!(MapImplNumTypeVariant as Init<TupleElementOfImplCorpusTypeVariant>: init(this: *mut Self, prng: BitGenRef) -> TupleElementOfImplCorpusTypeVariant = Self::init_constructor_of_closure);

impl<U: Copy, T: Copy, Inner0: Copy, V: Copy, W: Copy> container_of_impl::Init<TupleList<list<U, allocator<U>>>, W, ()>
    for MapImpl<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, TupleList<list<U, allocator<U>>>, V>
where
    __split_buffer<TupleList<list<U, allocator<U>>>>: rt::Destroy,
    optional_2<
        TupleList<list<U, allocator<U>>>,
        __optional_move_base<
            TupleList<list<U, allocator<U>>>,
            __optional_destruct_base<TupleList<list<U, allocator<U>>>>,
        >,
    >: rt::Destroy,
    list<U, allocator<U>>:
        memory_pool::ConstructMove<*const list<U, allocator<U>>, 0, (), (), (), (), (), (), (), (), (), ()>,
    *mut V: GetOperation<*mut Inner0, Inner0>,
    MapImplInitClosure<Option<unsafe fn(*mut Value, *const T)>, Inner0>:
        CallWithAs<TupleList<list<U, allocator<U>>>, *mut Inner0, Inner0>,
    W: ValidateCorpusValue<U, (), (), (), (), ()>,
    *const V: GetI32Array<Inner0>,
    __list_imp<U, allocator<U>>: DeleteNode<U>,
{
    #[inline(always)]
    unsafe fn init(ret: *mut TupleList<list<U, allocator<U>>>, this: *mut Self, prng: BitGenRef) {
        <MapImpl<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, TupleList<list<U, allocator<U>>>, V>>::init_bit_gen_ref::<W>(ret, this, prng)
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

impl<Inner0: Copy, T: Copy, Mapper: Copy, U: Copy> CallWithArgsAndArgs<*mut Inner0, T, Inner0, U, 0, 0, 0>
    for MapImplInitClosure<Mapper, Inner0>
where
    T: NewWithU<U, U>,
    Inner0: Init<U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, inner: *mut Inner0) -> T {
        MapImplInitClosure::<Mapper, Inner0>::call::<T, U>(this, inner)
    }
}

rt::forward!(MapImplInitClosure<ArbitraryJsonPrimitiveClosure<string>, ArbitraryImplString> as CallWithAs<TupleStringBasicStringI8, *mut ArbitraryImplString, ArbitraryImplString>: call(ret: *mut TupleStringBasicStringI8, this: *const Self, inner: *mut ArbitraryImplString) = MapImplInitClosure::<ArbitraryJsonPrimitiveClosure<string>, ArbitraryImplString>::call_string_arbitrary_impl);

impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy, T: Copy>
    CallWith3Args<
        *mut Inner0,
        *mut Inner1,
        *mut Inner2,
        tuple<U, V, W>,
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
        (),
        (),
        (),
        (),
    > for MapImplInitClosure_2<ConstructorOfClosure<T, Inner0, Inner1, Inner2>, Inner0, Inner1, Inner2>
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
    ) -> tuple<U, V, W> {
        MapImplInitClosure_2::<ConstructorOfClosure<T, Inner0, Inner1, Inner2>, Inner0, Inner1, Inner2>::call::<U, V, W>(
            this, inner, inner_2, inner_3,
        )
    }
}

rt::forward!(MapImplInitClosureU32 as CallWith3Inner<TupleElementOfImplCorpusTypeVariantList, *mut VariantOfImplFunctionType, *mut ArbitraryImplBool, *mut OneOfImplU32, VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>: call(ret: *mut TupleElementOfImplCorpusTypeVariantList, this: *const Self, inner: *mut VariantOfImplFunctionType, inner_2: *mut ArbitraryImplBool, inner_3: *mut OneOfImplU32) = Self::call_function_type);
rt::forward!(MapImplInitClosureString as CallWithAs<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>, *mut AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>, AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>: call(ret: *mut TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>, this: *const Self, inner: *mut AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>) = Self::call_string_map);
rt::forward!(MapImplInitClosureValue as CallWithAs<TupleList<list<CopyableAny, allocator<CopyableAny>>>, *mut SequenceContainerOfImplValue, SequenceContainerOfImplValue>: call(ret: *mut TupleList<list<CopyableAny, allocator<CopyableAny>>>, this: *const Self, inner: *mut SequenceContainerOfImplValue) = Self::call_value_vector);
rt::forward!(MapImplInitClosure<Option<unsafe fn(*mut string, *const Value)>, Domain<Value>> as CallWithAs<TupleCopyableAny, *mut Domain<Value>, Domain<Value>>: call(ret: *mut TupleCopyableAny, this: *const Self, inner: *mut Domain<Value>) = MapImplInitClosure::<Option<unsafe fn(*mut string, *const Value)>, Domain<Value>>::call_value_domain);
rt::forward!(MapImplBool as Mutate<TupleBool, (), (), (), (), false>: mutate(this: *mut Self, val: *mut TupleBool, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate_bool);
rt::forward!(MapImplF64 as Mutate<TupleF64, (), (), (), (), false>: mutate(this: *mut Self, val: *mut TupleF64, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate_f64);
rt::forward!(MapImplStringBasicString as Mutate<TupleStringBasicStringI8, (), (), (), (), false>: mutate(this: *mut Self, val: *mut TupleStringBasicStringI8, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate::<SequenceContainerOfImplI8ArbitraryImpl, string, ArbitraryImpl<i8>, string, ContainerDictionary<string>, optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>, { ContainerOfImplBaseI8CharTraits::CONTAINER_HAS_MEMORY_DICT }>);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const N: bool>
    Mutate<TupleList<list<T, allocator<T>>>, X, (), (), (), N>
    for MapImpl<Option<unsafe fn(*mut Value, *const U)>, V, Value, TupleList<list<T, allocator<T>>>, W>
where
    ContainerOfImplBase<V, U, X, list<T, allocator<T>>>: MutateCopyableAny<list<T, allocator<T>>, (), (), N, 0>,
    *mut W: GetOperation<*mut V, V>,
{
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut TupleList<list<T, allocator<T>>>,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        <MapImpl<Option<unsafe fn(*mut Value, *const U)>, V, Value, TupleList<list<T, allocator<T>>>, W>>::mutate::<
            V,
            U,
            X,
            list<T, allocator<T>>,
            bool,
            optional<bool>,
            N,
        >(this, val, prng, metadata, only_shrink)
    }
}

rt::forward!(MapImplFlag as Mutate<TupleFlagVariant, (), (), (), (), false>: mutate(this: *mut Self, val: *mut TupleFlagVariant, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);
rt::forward!(MapImplI8 as Mutate<TupleI8, (), (), (), (), false>: mutate(this: *mut Self, val: *mut TupleI8, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);
rt::forward!(MapImplI8_2 as Mutate<TupleI8, (), (), (), (), false>: mutate(this: *mut Self, val: *mut TupleI8, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);
rt::forward!(MapImplI8InRangeImpl as Mutate<TupleI8Variant, (), (), (), (), false>: mutate(this: *mut Self, val: *mut TupleI8Variant, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);
rt::forward!(MapImplI8InRangeImpl_2 as Mutate<TupleI8Variant, (), (), (), (), false>: mutate(this: *mut Self, val: *mut TupleI8Variant, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);
rt::forward!(MapImplI32 as Mutate<tuple_1_3, (), (), (), (), false>: mutate(this: *mut Self, val: *mut tuple_1_3, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);
rt::forward!(MapImplWasmOpcode as Mutate<tuple_13<ElementOfImplCorpusType, u8, bool>, (), (), (), (), false>: mutate(this: *mut Self, val: *mut tuple_13<ElementOfImplCorpusType, u8, bool>, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);
rt::forward!(MapImplNumType as Mutate<TupleTuple<tuple_1_4>, (), (), (), (), false>: mutate(this: *mut Self, val: *mut TupleTuple<tuple_1_4>, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);
rt::forward!(MapImplI32InRangeImpl as Mutate<tuple<i32, i32, tuple_1_3>, (), (), (), (), false>: mutate(this: *mut Self, val: *mut tuple<i32, i32, tuple_1_3>, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);
rt::forward!(MapImplSharedFlag as Mutate<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant, (), (), (), (), false>: mutate(this: *mut Self, val: *mut crate::lib::tuple::TupleElementOfImplCorpusTypeVariant, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);
rt::forward!(MapImplBoolArbitraryImpl as Mutate<TupleElementOfImplCorpusTypeVariantList, (), (), (), (), false>: mutate(this: *mut Self, val: *mut TupleElementOfImplCorpusTypeVariantList, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);
rt::forward!(MapImplNumTypeVariant as Mutate<TupleElementOfImplCorpusTypeVariant, (), (), (), (), false>: mutate(this: *mut Self, val: *mut TupleElementOfImplCorpusTypeVariant, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);
rt::forward!(MapImplValue as Mutate<TupleCopyableAny, (), (), (), (), false>: mutate(this: *mut Self, val: *mut TupleCopyableAny, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);

pub type MapImplMutateClosureI32 = MapImplMutateClosure<MapImplI32InRangeImpl, tuple<i32, i32, tuple_1_3>>;

pub type MapImplMutateClosureWasmOpcode =
    MapImplMutateClosure<MapImplWasmOpcode, tuple_13<ElementOfImplCorpusType, u8, bool>>;

pub type MapImplMutateClosureValue =
    MapImplMutateClosure<MapImplValueVector, TupleList<list<CopyableAny, allocator<CopyableAny>>>>;

pub type MapImplMutateClosureString = MapImplMutateClosure<
    MapImplStringMap,
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
>;

pub trait Get<_Tp0>: Sized {
    unsafe fn get(__t: Self) -> *mut _Tp0;
}

rt::forward!(MapImplMutateClosureWasmOpcode as CallWith12I: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>, i_6: integral_constant<usize>, i_7: integral_constant<usize>, i_8: integral_constant<usize>, i_9: integral_constant<usize>, i_10: integral_constant<usize>, i_11: integral_constant<usize>, i_12: integral_constant<usize>, i_13: integral_constant<usize>) = Self::call);
rt::forward!(MapImplBool as aggregate_of_impl::GetValue<Value, TupleBool, ()>: get_value(ret: *mut Value, this: *const Self, v: *const TupleBool) = Self::get_value_tuple::<VectorBool>);
rt::forward!(MapImplF64 as aggregate_of_impl::GetValue<Value, TupleF64, ()>: get_value(ret: *mut Value, this: *const Self, v: *const TupleF64) = Self::get_value_tuple::<vector<f64, allocator<f64>>>);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> aggregate_of_impl::GetValue<T, U, Y>
    for MapImpl<Option<unsafe fn(*mut T, *const V)>, W, T, U, X>
where
    MapImplGetValueClosure<Self, U>: Call_2<T, Y, (), ()>,
{
    #[inline(always)]
    unsafe fn get_value(ret: *mut T, this: *const Self, v: *const U) {
        <MapImpl<Option<unsafe fn(*mut T, *const V)>, W, T, U, X>>::get_value_tuple::<Y>(ret, this, v)
    }
}

rt::forward!(MapImplStringBasicString as aggregate_of_impl::GetValue<Value, TupleStringBasicStringI8, ()>: get_value(ret: *mut Value, this: *const Self, v: *const TupleStringBasicStringI8) = Self::get_value_arbitrary_json_primitive_closure);

impl<U: Copy, T: Copy, Mapper: Copy, Inner0: Copy, V: Copy, W: Copy> GetValue<U, T, ()>
    for MapImpl<Mapper, Inner0, T, U, V, W>
where
    MapImplGetValueClosure<Self, U>: meta::Call<T, (), ()>,
{
    #[inline(always)]
    unsafe fn get_value(this: *const Self, v: *const U) -> T {
        MapImpl::<Mapper, Inner0, T, U, V, W>::get_value(this, v)
    }
}

rt::forward!(MapImplWasmOpcode as GetValue<tuple_13<ElementOfImplCorpusType, u8, bool>, FuzzExtMulPairwiseTree, ()>: get_value(this: *const Self, v: *const tuple_13<ElementOfImplCorpusType, u8, bool>) -> FuzzExtMulPairwiseTree = Self::get_value);

impl<U: Copy, V: Copy, W: Copy, T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy> GetValue<tuple<U, V, W>, T, ()>
    for MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>
where
    MapImplGetValueClosure<Self, tuple<U, V, W>>: CallWith2I<T>,
{
    #[inline(always)]
    unsafe fn get_value(this: *const Self, v: *const tuple<U, V, W>) -> T {
        MapImplConstructorOfClosure::<Inner0, Inner1, Inner2, T, U, V, W>::get_value(this, v)
    }
}

rt::forward!(MapImplBoolArbitraryImpl as aggregate_of_impl::GetValue<SubType, TupleElementOfImplCorpusTypeVariantList, ()>: get_value(ret: *mut SubType, this: *const Self, v: *const TupleElementOfImplCorpusTypeVariantList) = Self::get_value_constructor_of_closure);

pub trait CallWithVal<T>: Sized {
    unsafe fn call(ret: *mut Value, this: *const Self, val: T);
}

pub trait CallWithBits<T, U>: Sized {
    unsafe fn call(this: *const Self, bits: T) -> U;
}

pub trait Call<T, U>: Sized {
    unsafe fn call(this: *const Self, cr: T) -> U;
}

pub type MapImplGetValueClosureI32 = MapImplGetValueClosure<MapImplI32InRangeImpl, tuple<i32, i32, tuple_1_3>>;

pub type MapImplGetValueClosureWasmOpcode =
    MapImplGetValueClosure<MapImplWasmOpcode, tuple_13<ElementOfImplCorpusType, u8, bool>>;

pub type MapImplGetValueClosureValue =
    MapImplGetValueClosure<MapImplValueVector, TupleList<list<CopyableAny, allocator<CopyableAny>>>>;

pub type MapImplGetValueClosureString = MapImplGetValueClosure<
    MapImplStringMap,
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
>;

impl<T: Copy, Inner0: Copy, U: Copy, V: Copy, W: Copy> Call_2<Value, W, (), ()>
    for MapImplGetValueClosure<MapImpl<ArbitraryJsonPrimitiveClosure<T>, Inner0, Value, U, V>, U>
where
    ArbitraryJsonPrimitiveClosure<T>: CallWithVal<T>,
    *const V: GetI32Array<Inner0>,
    *const U: GetOperation<*const T, T>,
{
    #[inline(always)]
    unsafe fn call(ret: *mut Value, this: *const Self, i: integral_constant<usize>) {
        MapImplGetValueClosure::<MapImpl<ArbitraryJsonPrimitiveClosure<T>, Inner0, Value, U, V>, U>::call_2::<W>(
            ret, this, i,
        )
    }
}

impl<U: Copy, Mapper: Copy, T: Copy, V: Copy, W: Copy> meta::Call<U, (), ()>
    for MapImplGetValueClosure<MapImpl<Mapper, InRangeImpl<T>, U, V, TupleInRangeImpl<InRangeImpl<T>>, W>, V>
where
    Mapper: Call<T, U>,
    *const V: GetOperation<*const T, T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> U {
        MapImplGetValueClosure::<MapImpl<Mapper, InRangeImpl<T>, U, V, TupleInRangeImpl<InRangeImpl<T>>, W>, V>::call(
            this, i,
        )
    }
}

impl<T: Copy> meta::Call<T, (), ()>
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
    ArbitraryBytesClosure<T>: Call<i8, T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> T {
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
        >::call(this, i)
    }
}

rt::forward!(MapImplGetValueClosureWasmOpcode as CallWith12I_2<FuzzExtMulPairwiseTree>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>, i_6: integral_constant<usize>, i_7: integral_constant<usize>, i_8: integral_constant<usize>, i_9: integral_constant<usize>, i_10: integral_constant<usize>, i_11: integral_constant<usize>, i_12: integral_constant<usize>, i_13: integral_constant<usize>) -> FuzzExtMulPairwiseTree = Self::call);
rt::forward!(MapImplGetValueClosureI32 as CallWith2I<FuzzBinopOp>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) -> FuzzBinopOp = Self::call);
rt::forward!(MapImplGetValueClosure<MapImplSharedFlag, crate::lib::tuple::TupleElementOfImplCorpusTypeVariant> as CallWith2I<RefType>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) -> RefType = MapImplGetValueClosure::<MapImplSharedFlag, crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>::call);
rt::forward!(MapImplGetValueClosure<MapImplBoolArbitraryImpl, TupleElementOfImplCorpusTypeVariantList> as CallWithIsAndIs<SubType>: call(ret: *mut SubType, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = MapImplGetValueClosure::<MapImplBoolArbitraryImpl, TupleElementOfImplCorpusTypeVariantList>::call);
rt::forward!(MapImplGetValueClosure<MapImplNumTypeVariant, TupleElementOfImplCorpusTypeVariant> as meta::Call<ValType, (), ()>: call(this: *const Self, i: integral_constant<usize>) -> ValType = MapImplGetValueClosure::<MapImplNumTypeVariant, TupleElementOfImplCorpusTypeVariant>::call);

impl<T: Copy, Inner0: Copy, U: Copy, V: Copy, W: Copy> Call_2<Value, W, (), ()>
    for MapImplGetValueClosure<
        MapImpl<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, TupleList<list<U, allocator<U>>>, V>,
        TupleList<list<U, allocator<U>>>,
    >
where
    T: rt::Destroy,
    ContainerOfImplBase<Inner0, T, W, list<U, allocator<U>>>: domain_base::GetValue<T, list<U, allocator<U>>>,
    *const V: GetI32Array<Inner0>,
{
    #[inline(always)]
    unsafe fn call(ret: *mut Value, this: *const Self, i: integral_constant<usize>) {
        MapImplGetValueClosure::<
            MapImpl<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, TupleList<list<U, allocator<U>>>, V>,
            TupleList<list<U, allocator<U>>>,
        >::call_2::<W>(ret, this, i)
    }
}

rt::forward!(MapImplGetValueClosure<MapImplValue, TupleCopyableAny> as Call_2<string, (), (), ()>: call(ret: *mut string, this: *const Self, i: integral_constant<usize>) = MapImplGetValueClosure::<MapImplValue, TupleCopyableAny>::call);

impl<T: Copy, U: Copy, Mapper: Copy, Inner0: Copy, V: Copy, W: Copy>
    FromValueValue<T, optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>, (), ()>
    for MapImpl<Mapper, Inner0, T, U, V, W>
{
    #[inline(always)]
    unsafe fn from_value(
        this: *const Self,
        p1: *const T,
    ) -> optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>> {
        MapImpl::<Mapper, Inner0, T, U, V, W>::from_value(this, p1)
    }
}

impl<U: Copy, T: Copy, Mapper: Copy, Inner0: Copy, V: Copy> FromValue<U, T, (), (), (), (), ()>
    for MapImpl<Mapper, Inner0, T, U, V>
{
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
        this: *const Self,
        p1: *const T,
    ) {
        <MapImpl<Mapper, Inner0, T, U, V>>::from_value_2(ret, this, p1)
    }
}

rt::forward!(MapImplWasmOpcode as FromValueValue<FuzzExtMulPairwiseTree, OptionalElementOfImplCorpusTypeTupleU8U8, (), ()>: from_value(this: *const Self, p1: *const FuzzExtMulPairwiseTree) -> OptionalElementOfImplCorpusTypeTupleU8U8 = Self::from_value);

impl<T: Copy, U: Copy, V: Copy, W: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy>
    FromValueValue<
        T,
        optional_2<tuple<U, V, W>, OptionalMoveBaseTrue<tuple<U, V, W>, __optional_copy_base<tuple<U, V, W>>>>,
        (),
        (),
    > for MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>
{
    #[inline(always)]
    unsafe fn from_value(
        this: *const Self,
        p1: *const T,
    ) -> optional_2<tuple<U, V, W>, OptionalMoveBaseTrue<tuple<U, V, W>, __optional_copy_base<tuple<U, V, W>>>> {
        MapImplConstructorOfClosure::<Inner0, Inner1, Inner2, T, U, V, W>::from_value(this, p1)
    }
}

impl<Mapper: Copy, V: Copy, Inner0: Copy, T: Copy, U: Copy, W: Copy> GetPrinter_2<MappedPrinter<Mapper, V>>
    for MapImpl<Mapper, Inner0, T, U, V, W>
{
    #[inline(always)]
    unsafe fn get_printer(this: *const Self) -> MappedPrinter<Mapper, V> {
        MapImpl::<Mapper, Inner0, T, U, V, W>::get_printer(this)
    }
}

impl<T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, U: Copy, V: Copy, W: Copy>
    GetPrinter_2<MappedPrinter<ConstructorOfClosure<T, Inner0, Inner1, Inner2>, tuple<Inner0, Inner1, Inner2>>>
    for MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>
{
    #[inline(always)]
    unsafe fn get_printer(
        this: *const Self,
    ) -> MappedPrinter<ConstructorOfClosure<T, Inner0, Inner1, Inner2>, tuple<Inner0, Inner1, Inner2>> {
        MapImplConstructorOfClosure::<Inner0, Inner1, Inner2, T, U, V, W>::get_printer(this)
    }
}

impl<U: Copy, Mapper: Copy, Inner0: Copy, T: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> ParseCorpus_4<U, X, Y>
    for MapImpl<Mapper, Inner0, T, U, V, W>
where
    U: NewWithU<X, X>,
    IRObject: ToCorpus<X>,
    *const V: GetI32Array<Inner0>,
{
    #[inline(always)]
    unsafe fn parse_corpus(
        this: *const Self,
        obj: *const IRObject,
    ) -> optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>> {
        MapImpl::<Mapper, Inner0, T, U, V, W>::parse_corpus::<X, Y>(this, obj)
    }
}

rt::forward!(MapImplStringBasicString as ParseCorpus_3: parse_corpus(ret: *mut OptionalStringTupleI8, this: *const Self, obj: *const IRObject) = Self::parse_corpus_arbitrary_json_primitive_closure);
rt::forward!(MapImplFlag as ParseCorpus<OptionalFlagTuple>: parse_corpus(this: *const Self, obj: *const IRObject) -> OptionalFlagTuple = Self::parse_corpus_ir_object::<OptionalFlag>);
rt::forward!(MapImplNumTypeVariant as ParseCorpus<OptionalElementOfImplCorpusTypeVariant_3>: parse_corpus(this: *const Self, obj: *const IRObject) -> OptionalElementOfImplCorpusTypeVariant_3 = Self::parse_corpus_ir_object::<optional_2<variant_3<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant>>);

impl<T: Copy> ParseCorpus<OptionalI8Tuple_2>
    for MapImpl<
        ArbitraryBytesClosure<T>,
        OneOfImplI8,
        T,
        TupleI8Variant,
        TupleOneOfImpl<OneOfImplI8>,
        vector<T, allocator<T>>,
    >
{
    #[inline(always)]
    unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> OptionalI8Tuple_2 {
        MapImpl::<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >::parse_corpus_ir_object_2(this, obj)
    }
}

impl<U: Copy, T: Copy, Inner0: Copy, V: Copy, W: Copy> domain_type_erasure::ParseCorpus<U, W>
    for MapImpl<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, TupleList<list<U, allocator<U>>>, V>
where
    TupleList<list<U, allocator<U>>>: rt::Destroy,
    list<U, allocator<U>>: rt::Destroy,
    optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>: rt::Destroy,
    optional_2<
        list<U, allocator<U>>,
        __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
    >: rt::Destroy,
    W: ParseCorpus_2<U, (), (), ()>,
    __list_imp<U, allocator<U>>: CreateNode<U, *mut U, U>,
    *const V: GetI32Array<Inner0>,
{
    #[inline(always)]
    unsafe fn parse_corpus(
        ret: *mut optional_2<
            TupleList<list<U, allocator<U>>>,
            __optional_move_base<
                TupleList<list<U, allocator<U>>>,
                __optional_destruct_base<TupleList<list<U, allocator<U>>>>,
            >,
        >,
        this: *const Self,
        obj: *const IRObject,
    ) {
        <MapImpl<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, TupleList<list<U, allocator<U>>>, V>>::parse_corpus_ir_object_2::<W>(ret, this, obj)
    }
}

rt::forward!(MapImplValue as ParseCorpus_2<TupleCopyableAny, (), (), ()>: parse_corpus(ret: *mut OptionalCopyableAnyTuple, this: *const Self, obj: *const IRObject) = Self::parse_corpus_fn);

pub trait SerializeWithDomainTuple<T, U>: Sized {
    unsafe fn serialize_with_domain_tuple(ret: *mut IRObject, domains: *const T, corpus: *const U);
}

pub trait SerializeWithDomainTupleI32<Domain0, Domain1, Domain2, T, U, V>: Sized {
    unsafe fn serialize_with_domain_tuple(
        ret: *mut IRObject,
        domains: *const tuple<Domain0, Domain1, Domain2>,
        corpus: *const tuple<T, U, V>,
    );
}

rt::forward!(MapImplBool as container_of_impl::SerializeCorpus<TupleBool>: serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const TupleBool) = Self::serialize_corpus_2::<bool, VectorBool>);
rt::forward!(MapImplF64 as container_of_impl::SerializeCorpus<TupleF64>: serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const TupleF64) = Self::serialize_corpus_2::<f64, vector<f64, allocator<f64>>>);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> container_of_impl::SerializeCorpus<T>
    for MapImpl<U, InRangeImpl<V>, W, T, TupleInRangeImpl<InRangeImpl<V>>, X>
where
    IRObject: serialization::New<V>,
    *const T: GetOperation<*const V, V>,
{
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const T) {
        MapImpl::<U, InRangeImpl<V>, W, T, TupleInRangeImpl<InRangeImpl<V>>, X>::serialize_corpus_2::<
            V,
            vector<V, allocator<V>>,
        >(ret, this, v)
    }
}

impl<T: Copy, Mapper: Copy, Inner0: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    SerializeCorpusCopyableAny<T, V, W, X, Y, Z, T2> for MapImpl<Mapper, Inner0, Value, T, U>
where
    ContainerOfImplBase<V, W, X, Y, Z, T2>: SerializeCorpus<Y>,
    *const U: GetI32Array<Inner0>,
    *const T: GetOperation<*const Y, Y>,
{
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const T) {
        <MapImpl<Mapper, Inner0, Value, T, U>>::serialize_corpus_3::<V, W, X, Y, Z, T2>(ret, this, v)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    container_of_impl::SerializeCorpus<TupleVariant<variant_2<__traits_2<T, U>, V>>>
    for MapImpl<W, X, Y, TupleVariant<variant_2<__traits_2<T, U>, V>>, TupleOneOfImpl<X>, vector<Y, allocator<Y>>>
where
    *mut IRObject: SerializeWithDomainTuple<TupleOneOfImpl<X>, TupleVariant<variant_2<__traits_2<T, U>, V>>>,
{
    #[inline(always)]
    unsafe fn serialize_corpus(
        ret: *mut IRObject,
        this: *const Self,
        v: *const TupleVariant<variant_2<__traits_2<T, U>, V>>,
    ) {
        MapImpl::<W, X, Y, TupleVariant<variant_2<__traits_2<T, U>, V>>, TupleOneOfImpl<X>, vector<Y, allocator<Y>>>::serialize_corpus(ret, this, v)
    }
}

rt::forward!(MapImplNumType as container_of_impl::SerializeCorpus<TupleTuple<tuple_1_4>>: serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const TupleTuple<tuple_1_4>) = Self::serialize_corpus);
rt::forward!(MapImplNumTypeVariant as container_of_impl::SerializeCorpus<TupleElementOfImplCorpusTypeVariant>: serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const TupleElementOfImplCorpusTypeVariant) = Self::serialize_corpus);
rt::forward!(MapImplValue as container_of_impl::SerializeCorpus<TupleCopyableAny>: serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const TupleCopyableAny) = Self::serialize_corpus);
rt::forward!(MapImplWasmOpcode as SerializeCorpusCopyableAny<tuple_13<ElementOfImplCorpusType, u8, bool>, (), (), (), (), (), ()>: serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const tuple_13<ElementOfImplCorpusType, u8, bool>) = Self::serialize_corpus);

impl<U: Copy, V: Copy, W: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy>
    container_of_impl::SerializeCorpus<tuple<U, V, W>>
    for MapImplConstructorOfClosure<Inner0, Inner1, Inner2, T, U, V, W>
where
    *mut IRObject: SerializeWithDomainTupleI32<Inner0, Inner1, Inner2, U, V, W>,
{
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const tuple<U, V, W>) {
        MapImplConstructorOfClosure::<Inner0, Inner1, Inner2, T, U, V, W>::serialize_corpus(ret, this, v)
    }
}

rt::forward!(MapImplBool as ValidateCorpusValue<TupleBool, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const TupleBool) = Self::validate_corpus_value_bool);
rt::forward!(MapImplF64 as ValidateCorpusValue<TupleF64, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const TupleF64) = Self::validate_corpus_value_f64);
rt::forward!(MapImplStringBasicString as ValidateCorpusValue<TupleStringBasicStringI8, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const TupleStringBasicStringI8) = Self::validate_corpus_value::<SequenceContainerOfImplI8ArbitraryImpl, string, ArbitraryImpl<i8>, string, ContainerDictionary<string>, optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>, i8>);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    ValidateCorpusValue<TupleList<list<T, allocator<T>>>, X, (), (), (), ()>
    for MapImpl<Option<unsafe fn(*mut Value, *const U)>, V, Value, TupleList<list<T, allocator<T>>>, W>
where
    X: ValidateCorpusValue<T, (), (), (), (), ()>,
    *const W: GetI32Array<V>,
{
    #[inline(always)]
    unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const TupleList<list<T, allocator<T>>>,
    ) {
        <MapImpl<Option<unsafe fn(*mut Value, *const U)>, V, Value, TupleList<list<T, allocator<T>>>, W>>::validate_corpus_value::<V, U, X, list<T, allocator<T>>, bool, optional<bool>, ()>(ret, this, corpus_value)
    }
}

rt::forward!(MapImplFlag as ValidateCorpusValue<TupleFlagVariant, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const TupleFlagVariant) = Self::validate_corpus_value);
rt::forward!(MapImplI8 as ValidateCorpusValue<TupleI8, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const TupleI8) = Self::validate_corpus_value);
rt::forward!(MapImplI8_2 as ValidateCorpusValue<TupleI8, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const TupleI8) = Self::validate_corpus_value);
rt::forward!(MapImplI8InRangeImpl as ValidateCorpusValue<TupleI8Variant, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const TupleI8Variant) = Self::validate_corpus_value);
rt::forward!(MapImplI8InRangeImpl_2 as ValidateCorpusValue<TupleI8Variant, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const TupleI8Variant) = Self::validate_corpus_value);
rt::forward!(MapImplWasmOpcode as ValidateCorpusValue<tuple_13<ElementOfImplCorpusType, u8, bool>, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const tuple_13<ElementOfImplCorpusType, u8, bool>) = Self::validate_corpus_value);
rt::forward!(MapImplNumType as ValidateCorpusValue<TupleTuple<tuple_1_4>, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const TupleTuple<tuple_1_4>) = Self::validate_corpus_value);
rt::forward!(MapImplI32InRangeImpl as ValidateCorpusValue<tuple<i32, i32, tuple_1_3>, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const tuple<i32, i32, tuple_1_3>) = Self::validate_corpus_value);
rt::forward!(MapImplSharedFlag as ValidateCorpusValue<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const crate::lib::tuple::TupleElementOfImplCorpusTypeVariant) = Self::validate_corpus_value);
rt::forward!(MapImplBoolArbitraryImpl as ValidateCorpusValue<TupleElementOfImplCorpusTypeVariantList, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const TupleElementOfImplCorpusTypeVariantList) = Self::validate_corpus_value);
rt::forward!(MapImplNumTypeVariant as ValidateCorpusValue<TupleElementOfImplCorpusTypeVariant, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const TupleElementOfImplCorpusTypeVariant) = Self::validate_corpus_value);
rt::forward!(MapImplValue as ValidateCorpusValue<TupleCopyableAny, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const TupleCopyableAny) = Self::validate_corpus_value);

pub type MapImplValidateCorpusValueClosureI32 =
    MapImplValidateCorpusValueClosure<MapImplI32InRangeImpl, tuple<i32, i32, tuple_1_3>>;

pub type MapImplValidateCorpusValueClosureWasmOpcode =
    MapImplValidateCorpusValueClosure<MapImplWasmOpcode, tuple_13<ElementOfImplCorpusType, u8, bool>>;

pub type MapImplValidateCorpusValueClosureValue =
    MapImplValidateCorpusValueClosure<MapImplValueVector, TupleList<list<CopyableAny, allocator<CopyableAny>>>>;

pub type MapImplValidateCorpusValueClosureString = MapImplValidateCorpusValueClosure<
    MapImplStringMap,
    TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
>;

rt::forward!(MapImplValidateCorpusValueClosureWasmOpcode as CallWith12I: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>, i_6: integral_constant<usize>, i_7: integral_constant<usize>, i_8: integral_constant<usize>, i_9: integral_constant<usize>, i_10: integral_constant<usize>, i_11: integral_constant<usize>, i_12: integral_constant<usize>, i_13: integral_constant<usize>) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImpl<Mapper, InvMapper, Inner0, T = Float32, U = tuple_1_5, V = TupleAggregateOfImpl<Inner0>> {
    pub base: DomainBase<ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U, V>, T, U>,
    pub mapper: Mapper,
    pub inv_mapper: InvMapper,
    pub inner: V,
    pub _of: std::marker::PhantomData<(Inner0, T, U)>,
}

pub type ReversibleMapImplArbitraryFloat32Closure = ReversibleMapImpl<
    ArbitraryFloat32Closure,
    ArbitraryFloat32Closure_2,
    ArbitraryImpl<u32>,
    Float32,
    tuple_1_5,
    TupleU32ArbitraryImpl,
>;

impl ReversibleMapImplArbitraryFloat32Closure {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBase<Self, Float32, tuple_1_5>) =
            <DomainBase<Self, Float32, tuple_1_5>>::new_copy_domain_base_4(
                other as *const DomainBase<Self, Float32, tuple_1_5>,
            );
        (*this).inner = TupleU32ArbitraryImpl::new_copy(&raw const (*other).inner);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        *(this as *mut DomainBase<Self, Float32, tuple_1_5>) =
            <DomainBase<Self, Float32, tuple_1_5>>::new_move(other as *mut DomainBase<Self, Float32, tuple_1_5>);
        (*this).inner = TupleU32ArbitraryImpl::new_move(&raw mut (*other).inner);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        mapper: ArbitraryFloat32Closure,
        inv_mapper: ArbitraryFloat32Closure_2,
        inner: *mut ArbitraryImpl<u32>,
    ) {
        *(this as *mut DomainBase<Self, Float32, tuple_1_5>) = <DomainBase<Self, Float32, tuple_1_5>>::new();
        (*this).inner = TupleU32ArbitraryImpl::new(inner);
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> tuple_1_5 {
        let mut seed = <DomainBase<Self, Float32, tuple_1_5>>::maybe_get_random_seed_bit_gen_ref_11(
            this as *mut DomainBase<Self, Float32, tuple_1_5>,
            prng,
        );
        if seed.to_bool_2() {
            return *OptionalU32Tuple::deref_mut(&raw mut seed);
        }
        apply_move_3::<
            ReversibleMapImplInitClosure<ArbitraryFloat32Closure, ArbitraryFloat32Closure_2, ArbitraryImpl<u32>>,
            *mut TupleU32ArbitraryImpl,
            tuple_1_5,
            *mut ArbitraryImpl<u32>,
            ArbitraryImpl<u32>,
            u32,
        >(
            &mut ReversibleMapImplInitClosure::<ArbitraryFloat32Closure, ArbitraryFloat32Closure_2, ArbitraryImpl<u32>> {
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
            &raw mut (*this).inner,
        )
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut tuple_1_5,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_1_56(ReversibleMapImplMutateClosureArbitraryFloat32Closure {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
            _of: std::marker::PhantomData,
        });
    }

    #[inline]
    pub unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> OptionalU32Tuple {
        parse_with_domain_tuple_tuple_2::<
            TupleU32ArbitraryImpl,
            tuple_1_5,
            ArbitraryImpl<u32>,
            u32,
            vector<u32, allocator<u32>>,
        >(&raw const (*this).inner, obj, 0)
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const tuple_1_5) {
        serialize_with_domain_tuple_tuple::<
            TupleU32ArbitraryImpl,
            tuple_1_5,
            ArbitraryImpl<u32>,
            u32,
            vector<u32, allocator<u32>>,
        >(ret, &raw const (*this).inner, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const tuple_1_5) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_35(
            ReversibleMapImplValidateCorpusValueClosureArbitraryFloat32Closure {
                result: ret,
                this_: this,
                corpus_value,
                _of: std::marker::PhantomData,
            },
        );
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_value(this: *const Self, v: Float32) -> OptionalU32Tuple {
        let mut inner_v =
            invoke_5::<ArbitraryFloat32Closure_2, Float32, OptionalU32Tuple, (), (), (), (), (), (), (), (), (), ()>(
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

impl<Mapper: Copy, InvMapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy>
    ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U, V>
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        V: aggregate_of_impl::Destroy,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Destroy,
    {
        <V as aggregate_of_impl::Destroy>::destroy(&raw mut (*this).inner);
        <DomainBase<ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U, V>, T, U>>::destroy(
            this as *mut DomainBase<Self, T, U>,
        );
    }

    #[inline]
    pub unsafe fn get_value(this: *const Self, v: *const U) -> T
    where
        ReversibleMapImplGetValueClosure<Mapper, InvMapper, Inner0, T, U, V>: meta::Call<T, (), ()>,
    {
        apply_index_1::<ReversibleMapImplGetValueClosure<Mapper, InvMapper, Inner0, T, U, V>, T, (), ()>(
            ReversibleMapImplGetValueClosure::<Mapper, InvMapper, Inner0, T, U, V> {
                this_: this,
                v,
                _of: std::marker::PhantomData,
            },
        )
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> MappedPrinter<Mapper, V> {
        MappedPrinter::<Mapper, V> {
            mapper: &raw const (*this).mapper,
            inner: &raw const (*this).inner,
            map_fn_name: string_view::new(),
        }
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
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBaseArbitrarySimdClosure) =
            DomainBaseArbitrarySimdClosure::new_copy_domain_base_4(other as *const DomainBaseArbitrarySimdClosure);
        TupleAggregateOfImpl::<AggregateOfImplI32ArbitraryImpl>::construct_copy(
            &raw mut (*this).inner,
            &raw const (*other).inner,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        *(this as *mut DomainBaseArbitrarySimdClosure) =
            DomainBaseArbitrarySimdClosure::new_move(other as *mut DomainBaseArbitrarySimdClosure);
        TupleAggregateOfImpl::<AggregateOfImplI32ArbitraryImpl>::construct_move(
            &raw mut (*this).inner,
            &raw mut (*other).inner,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        mapper: ArbitrarySimdClosure,
        inv_mapper: ArbitrarySimdClosure_2,
        inner: *mut AggregateOfImplI32ArbitraryImpl,
    ) {
        *(this as *mut DomainBaseArbitrarySimdClosure) = DomainBaseArbitrarySimdClosure::new();
        TupleAggregateOfImpl::<AggregateOfImplI32ArbitraryImpl>::construct(&raw mut (*this).inner, inner);
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> TupleArray<array<i32, 4>> {
        let mut seed = DomainBaseArbitrarySimdClosure::maybe_get_random_seed_bit_gen_ref_2::<OptionalI32Array>(
            this as *mut DomainBaseArbitrarySimdClosure,
            prng,
        );
        if OptionalI32Array::to_bool(&raw const seed) {
            return *OptionalI32Array::deref_mut_2(&raw mut seed);
        }
        apply_move_3::<
            ReversibleMapImplInitClosure<ArbitrarySimdClosure, ArbitrarySimdClosure_2, AggregateOfImplI32ArbitraryImpl>,
            *mut TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>,
            TupleArray<array<i32, 4>>,
            *mut AggregateOfImplI32ArbitraryImpl,
            AggregateOfImplI32ArbitraryImpl,
            array<i32, 4>,
        >(
            &mut ReversibleMapImplInitClosure::<
                ArbitrarySimdClosure,
                ArbitrarySimdClosure_2,
                AggregateOfImplI32ArbitraryImpl,
            > {
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
            &raw mut (*this).inner,
        )
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut TupleArray<array<i32, 4>>,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        apply_index_mutate_closure_1_57(ReversibleMapImplMutateClosureArbitrarySimdClosure {
            this_: this,
            val,
            prng: &raw mut prng,
            metadata,
            only_shrink: &raw mut only_shrink,
            _of: std::marker::PhantomData,
        });
    }

    #[inline]
    pub unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> OptionalI32Array {
        parse_with_domain_tuple_tuple_4::<
            TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>,
            TupleArray<array<i32, 4>>,
            AggregateOfImplI32ArbitraryImpl,
            array<i32, 4>,
        >(&raw const (*this).inner, obj, 0)
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const TupleArray<array<i32, 4>>) {
        serialize_with_domain_tuple_i32_array(ret, &raw const (*this).inner, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const TupleArray<array<i32, 4>>,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_36(
            ReversibleMapImplValidateCorpusValueClosureArbitrarySimdClosure {
                result: ret,
                this_: this,
                corpus_value,
                _of: std::marker::PhantomData,
            },
        );
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_value(this: *const Self, v: Simd128) -> OptionalI32Array {
        let mut inner_v =
            invoke_5::<ArbitrarySimdClosure_2, Simd128, OptionalI32Array, (), (), (), (), (), (), (), (), (), ()>(
                &raw const (*this).inv_mapper,
                v,
            );
        if !OptionalStorageBaseI32TupleArray::has_value_2(&raw const inner_v.base.base.base.base.base) {
            return OptionalI32Array::from_nullopt_t(NULLOPT);
        }
        apply_index_1::<ReversibleMapImplFromValueClosureArbitrarySimdClosure, OptionalI32Array, (), ()>(
            ReversibleMapImplFromValueClosureArbitrarySimdClosure {
                this_: this,
                inner_v: &raw mut inner_v,
                _of: std::marker::PhantomData,
            },
        )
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
    pub unsafe fn call<T: Copy, U: Copy>(this: *const Self, inner: *mut Inner0) -> T
    where
        T: NewWithU<U, U>,
        Inner0: Init<U>,
    {
        <T as NewWithU<U, U>>::new(<Inner0 as Init<U>>::init(inner, *(*this).prng))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImplMutateClosure<
    Mapper,
    InvMapper,
    Inner0,
    T = Float32,
    U = tuple_1_5,
    V = TupleAggregateOfImpl<Inner0>,
> {
    pub this_: *mut ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U, V>,
    pub val: *mut U,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
    pub _of: std::marker::PhantomData<(Inner0, T)>,
}

impl<Mapper: Copy, InvMapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy>
    ReversibleMapImplMutateClosure<Mapper, InvMapper, Inner0, T, U, V>
{
    #[inline]
    pub unsafe fn call<W: Copy, X: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        Inner0: Mutate<W, X, X, X, X, false>,
        *mut V: GetOperation<*mut Inner0, Inner0>,
        *mut U: operations::Get<W>,
    {
        <Inner0 as Mutate<W, X, X, X, X, false>>::mutate(
            <*mut V as GetOperation<*mut Inner0, Inner0>>::get(&raw mut (*(*this).this_).inner),
            <*mut U as operations::Get<W>>::get((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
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
    U = tuple_1_5,
    V = TupleAggregateOfImpl<Inner0>,
> {
    pub this_: *const ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U, V>,
    pub v: *const U,
    pub _of: std::marker::PhantomData<(Inner0, T)>,
}

impl ReversibleMapImplGetValueClosureArbitraryFloat32Closure {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> Float32 {
        ArbitraryFloat32Closure::call(
            &raw const (*(*this).this_).mapper,
            DomainBaseU32ArbitraryImpl::get_value(
                get_copy_u32_arbitrary_impl(&raw const (*(*this).this_).inner) as *const DomainBaseU32ArbitraryImpl,
                *get_copy_tuple_3((*this).v),
            ),
        )
    }
}

impl ReversibleMapImplGetValueClosureArbitrarySimdClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> Simd128 {
        ArbitrarySimdClosure::call(
            &raw const (*(*this).this_).mapper,
            AggregateOfImplI32ArbitraryImpl::get_value_i32_array(
                get_copy_aggregate_of_impl::<AggregateOfImplI32ArbitraryImpl>(&raw const (*(*this).this_).inner),
                *get_copy_array::<i32, 4>((*this).v),
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReversibleMapImplValidateCorpusValueClosure<
    Mapper,
    InvMapper,
    Inner0,
    T = Float32,
    U = tuple_1_5,
    V = TupleAggregateOfImpl<Inner0>,
> {
    pub result: *mut Status,
    pub this_: *const ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U, V>,
    pub corpus_value: *const U,
    pub _of: std::marker::PhantomData<(Inner0, T)>,
}

impl<Mapper: Copy, InvMapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy>
    ReversibleMapImplValidateCorpusValueClosure<Mapper, InvMapper, Inner0, T, U, V>
{
    #[inline]
    pub unsafe fn call<W: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        Inner0: ValidateCorpusValue<W, (), (), (), (), ()>,
        *const V: GetI32Array<Inner0>,
        *const U: GetOperation<*const W, W>,
    {
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            <Inner0 as ValidateCorpusValue<W, (), (), (), (), ()>>::validate_corpus_value(
                &raw mut s,
                <*const V as GetI32Array<Inner0>>::get(&raw const (*(*this).this_).inner),
                <*const U as GetOperation<*const W, W>>::get((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            if !Status::ok(&raw const s) {
                {
                    rt::temp!(t, Status);
                    Status::assign_move((*this).result, {
                        prefix(t.p(), &raw const s, string_view::of(c"Invalid value for ReversibleMap()-ed domain"));
                        t.live()
                    });
                }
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
    U = tuple_1_5,
    V = TupleAggregateOfImpl<Inner0>,
> {
    pub this_: *const ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U, V>,
    pub inner_v: *mut optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>,
    pub _of: std::marker::PhantomData<(Inner0, T)>,
}

impl ReversibleMapImplFromValueClosureArbitraryFloat32Closure {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> OptionalU32Tuple {
        let mut inner_corpus_vals =
            TupleOptional_2::<optional<u32>>::from_optional(DomainBaseU32ArbitraryImpl::from_value(
                get_copy_u32_arbitrary_impl(&raw const (*(*this).this_).inner) as *const DomainBaseU32ArbitraryImpl,
                *get_mut_tuple_ref_4(OptionalU32Tuple::deref_mut((*this).inner_v)),
            ));
        let has_nullopt =
            !(*get_mut_optional_tuple::<u32>(&raw mut inner_corpus_vals)).base.base.base.base.base.has_value();
        if has_nullopt {
            return OptionalU32Tuple::from_nullopt_t(NULLOPT);
        }
        OptionalU32Tuple::from_v(tuple_1_5::new(*optional::<u32>::deref_move(get_mut_optional_tuple::<u32>(
            &raw mut inner_corpus_vals,
        ))))
    }
}

impl ReversibleMapImplFromValueClosureArbitrarySimdClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> OptionalI32Array {
        let mut inner_corpus_vals = TupleOptional_2::<optional<array<i32, 4>>>::from_optional_i32(
            &mut AggregateOfImplI32ArbitraryImpl::from_value_i32_array(
                get_copy_aggregate_of_impl::<AggregateOfImplI32ArbitraryImpl>(&raw const (*(*this).this_).inner),
                *get_mut_array::<i32, 4>(OptionalI32Array::deref_mut_2((*this).inner_v)),
            ),
        );
        let has_nullopt = !OptionalStorageBaseI32Array::has_value_2(
            &raw const (*get_mut_optional_tuple::<array<i32, 4>>(&raw mut inner_corpus_vals)).base.base.base.base.base,
        );
        if has_nullopt {
            return OptionalI32Array::from_nullopt_t(NULLOPT);
        }
        OptionalI32Array::from_v(TupleArray::<array<i32, 4>>::from_i32(*optional::<array<i32, 4>>::deref_move_2(
            get_mut_optional_tuple::<array<i32, 4>>(&raw mut inner_corpus_vals),
        )))
    }
}

impl<Mapper: Copy, InvMapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy> rt::Destroy
    for ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U, V>
where
    V: aggregate_of_impl::Destroy,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U, V>) {
        ReversibleMapImpl::<Mapper, InvMapper, Inner0, T, U, V>::destroy(this)
    }
}

rt::forward!(ReversibleMapImplArbitraryFloat32Closure as Init<tuple_1_5>: init(this: *mut Self, prng: BitGenRef) -> tuple_1_5 = Self::init);
rt::forward!(ReversibleMapImplArbitrarySimdClosure as Init<TupleArray<array<i32, 4>>>: init(this: *mut Self, prng: BitGenRef) -> TupleArray<array<i32, 4>> = Self::init);

impl<Inner0: Copy, T: Copy, Mapper: Copy, InvMapper: Copy, U: Copy>
    CallWithArgsAndArgs<*mut Inner0, T, Inner0, U, 0, 0, 0> for ReversibleMapImplInitClosure<Mapper, InvMapper, Inner0>
where
    T: NewWithU<U, U>,
    Inner0: Init<U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, inner: *mut Inner0) -> T {
        ReversibleMapImplInitClosure::<Mapper, InvMapper, Inner0>::call::<T, U>(this, inner)
    }
}

rt::forward!(ReversibleMapImplArbitraryFloat32Closure as Mutate<tuple_1_5, (), (), (), (), false>: mutate(this: *mut Self, val: *mut tuple_1_5, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);
rt::forward!(ReversibleMapImplArbitrarySimdClosure as Mutate<TupleArray<array<i32, 4>>, (), (), (), (), false>: mutate(this: *mut Self, val: *mut TupleArray<array<i32, 4>>, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);

pub type ReversibleMapImplMutateClosureArbitraryFloat32Closure = ReversibleMapImplMutateClosure<
    ArbitraryFloat32Closure,
    ArbitraryFloat32Closure_2,
    ArbitraryImpl<u32>,
    Float32,
    tuple_1_5,
    TupleU32ArbitraryImpl,
>;

pub type ReversibleMapImplMutateClosureArbitrarySimdClosure = ReversibleMapImplMutateClosure<
    ArbitrarySimdClosure,
    ArbitrarySimdClosure_2,
    AggregateOfImplI32ArbitraryImpl,
    Simd128,
    TupleArray<array<i32, 4>>,
>;

impl<U: Copy, T: Copy, Mapper: Copy, InvMapper: Copy, Inner0: Copy, V: Copy> GetValue<U, T, ()>
    for ReversibleMapImpl<Mapper, InvMapper, Inner0, T, U, V>
where
    ReversibleMapImplGetValueClosure<Mapper, InvMapper, Inner0, T, U, V>: meta::Call<T, (), ()>,
{
    #[inline(always)]
    unsafe fn get_value(this: *const Self, v: *const U) -> T {
        ReversibleMapImpl::<Mapper, InvMapper, Inner0, T, U, V>::get_value(this, v)
    }
}

pub type ReversibleMapImplGetValueClosureArbitraryFloat32Closure = ReversibleMapImplGetValueClosure<
    ArbitraryFloat32Closure,
    ArbitraryFloat32Closure_2,
    ArbitraryImpl<u32>,
    Float32,
    tuple_1_5,
    TupleU32ArbitraryImpl,
>;

pub type ReversibleMapImplGetValueClosureArbitrarySimdClosure = ReversibleMapImplGetValueClosure<
    ArbitrarySimdClosure,
    ArbitrarySimdClosure_2,
    AggregateOfImplI32ArbitraryImpl,
    Simd128,
    TupleArray<array<i32, 4>>,
>;

rt::forward!(ReversibleMapImplGetValueClosureArbitraryFloat32Closure as meta::Call<Float32, (), ()>: call(this: *const Self, i: integral_constant<usize>) -> Float32 = Self::call);
rt::forward!(ReversibleMapImplGetValueClosureArbitrarySimdClosure as meta::Call<Simd128, (), ()>: call(this: *const Self, i: integral_constant<usize>) -> Simd128 = Self::call);
rt::forward!(ReversibleMapImplArbitraryFloat32Closure as domain_base::ValidateCorpusValue<tuple_1_5>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const tuple_1_5) = Self::validate_corpus_value);

pub type ReversibleMapImplValidateCorpusValueClosureArbitraryFloat32Closure =
    ReversibleMapImplValidateCorpusValueClosure<
        ArbitraryFloat32Closure,
        ArbitraryFloat32Closure_2,
        ArbitraryImpl<u32>,
        Float32,
        tuple_1_5,
        TupleU32ArbitraryImpl,
    >;

pub type ReversibleMapImplValidateCorpusValueClosureArbitrarySimdClosure = ReversibleMapImplValidateCorpusValueClosure<
    ArbitrarySimdClosure,
    ArbitrarySimdClosure_2,
    AggregateOfImplI32ArbitraryImpl,
    Simd128,
    TupleArray<array<i32, 4>>,
>;

rt::forward!(ReversibleMapImplArbitraryFloat32Closure as FromValueWithValueI32Tuple<Float32, tuple_1_5>: from_value(this: *const Self, v: Float32) -> OptionalU32Tuple = Self::from_value);

pub type ReversibleMapImplFromValueClosureArbitraryFloat32Closure = ReversibleMapImplFromValueClosure<
    ArbitraryFloat32Closure,
    ArbitraryFloat32Closure_2,
    ArbitraryImpl<u32>,
    Float32,
    tuple_1_5,
    TupleU32ArbitraryImpl,
>;

pub type ReversibleMapImplFromValueClosureArbitrarySimdClosure = ReversibleMapImplFromValueClosure<
    ArbitrarySimdClosure,
    ArbitrarySimdClosure_2,
    AggregateOfImplI32ArbitraryImpl,
    Simd128,
    TupleArray<array<i32, 4>>,
>;

rt::forward!(ReversibleMapImplFromValueClosureArbitraryFloat32Closure as meta::Call<OptionalU32Tuple, (), ()>: call(this: *const Self, i: integral_constant<usize>) -> OptionalU32Tuple = Self::call);
rt::forward!(ReversibleMapImplFromValueClosureArbitrarySimdClosure as meta::Call<OptionalI32Array, (), ()>: call(this: *const Self, i: integral_constant<usize>) -> OptionalI32Array = Self::call);

pub unsafe fn named_map_num_type_aggregate_of_impl(
    ret: *mut MapImplNumType,
    name: string_view,
    mapper: ConstructorOfClosureValType<AggregateOfImpl_2>,
    inner: *mut AggregateOfImpl_2,
) {
    {
        rt::temp!(t, AggregateOfImpl_2);
        MapImplNumType::construct_with_map_function_name(ret, name, mapper, {
            AggregateOfImpl_2::construct_move_num_type(t.p(), inner);
            t.live()
        });
    }
}

pub unsafe fn named_map_i32(
    ret: *mut MapImplI32InRangeImpl,
    name: string_view,
    mapper: ConstructorOfClosureFuzzBinopOp,
    inner: *mut InRangeImpl<i32>,
    inner_2: *mut InRangeImpl<i32>,
    inner_3: *mut MapImplI32,
) {
    {
        rt::temp!(t, InRangeImpl<i32>);
        rt::temp!(t_2, InRangeImpl<i32>);
        rt::temp!(t_3, MapImplI32);
        MapImplI32InRangeImpl::construct(
            ret,
            name,
            mapper,
            {
                InRangeImpl::<i32>::construct_move(t.p(), inner);
                t.live()
            },
            {
                InRangeImpl::<i32>::construct_move(t_2.p(), inner_2);
                t_2.live()
            },
            {
                MapImplI32::construct_move(t_3.p(), inner_3);
                t_3.live()
            },
        );
    }
}

pub unsafe fn named_map_generic_kind(
    ret: *mut MapImplSharedFlag,
    name: string_view,
    mapper: ConstructorOfClosureRefType,
    inner: *mut VariantOfImplGenericKind,
    inner_2: *mut ElementOfImpl<SharedFlag>,
    inner_3: *mut ElementOfImpl<Nullability>,
) {
    {
        rt::temp!(t, VariantOfImplGenericKind);
        rt::temp!(t_2, ElementOfImpl<SharedFlag>);
        rt::temp!(t_3, ElementOfImpl<Nullability>);
        MapImplSharedFlag::construct(
            ret,
            name,
            mapper,
            {
                VariantOfImplGenericKind::construct_move(t.p(), inner);
                t.live()
            },
            {
                *t_2.p() = <ElementOfImpl<SharedFlag>>::new_move(inner_2);
                t_2.live()
            },
            {
                *t_3.p() = <ElementOfImpl<Nullability>>::new_move(inner_3);
                t_3.live()
            },
        );
    }
}

pub unsafe fn named_map_function_type(
    ret: *mut MapImplBoolArbitraryImpl,
    name: string_view,
    mapper: ConstructorOfClosure<SubType, VariantOfImplFunctionType, ArbitraryImplBool, OneOfImplU32>,
    inner: *mut VariantOfImplFunctionType,
    inner_2: *mut ArbitraryImplBool,
    inner_3: *mut OneOfImplU32,
) {
    {
        rt::temp!(t, VariantOfImplFunctionType);
        rt::temp!(t_3, ArbitraryImplBool);
        rt::temp!(t_2, OneOfImplU32);
        MapImplBoolArbitraryImpl::construct(
            ret,
            name,
            mapper,
            {
                VariantOfImplFunctionType::construct_move(t.p(), inner);
                t.live()
            },
            {
                *t_3.p() = ArbitraryImplBool::new_move(inner_2);
                t_3.live()
            },
            {
                OneOfImplU32::construct_move(t_2.p(), inner_3);
                t_2.live()
            },
        );
    }
}

pub unsafe fn named_map_num_type_variant(
    ret: *mut MapImplNumTypeVariant,
    name: string_view,
    mapper: ConstructorOfClosureValType<VariantOfImplNumType>,
    inner: *mut VariantOfImplNumType,
) {
    {
        rt::temp!(t, VariantOfImplNumType);
        MapImplNumTypeVariant::construct_with_map_function_name(ret, name, mapper, {
            VariantOfImplNumType::construct_move(t.p(), inner);
            t.live()
        });
    }
}
