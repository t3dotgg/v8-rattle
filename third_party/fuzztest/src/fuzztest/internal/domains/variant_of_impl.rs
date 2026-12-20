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
// From third_party/fuzztest/src/fuzztest/internal/domains/variant_of_impl.h

use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::{bernoulli, uniform_bit_gen_ref};
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::functional::{NewCopy, NewMove, __policy_func, __policy_storage};
use crate::lib::list::{
    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
};
use crate::lib::memory::allocator;
use crate::lib::optional::{
    NULLOPT, OptionalElementOfImplCorpusTypeTuple, OptionalElementOfImplCorpusTypeTupleVariantTupleListTuple,
    OptionalElementOfImplCorpusTypeTupleVariantTupleVariantTuple, OptionalMoveBaseElementOfImplCorpusTypeTupleVariant,
    OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
    OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTupleTuple,
    OptionalMoveBaseElementOfImplCorpusTypeVariantTuple, OptionalTupleVariantTupleVariantTupleListTuple, nullopt_t,
    optional, optional_2,
};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{
    Get, Get_2, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
    TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType, TupleStructTypeAggregateOfImpl,
    TupleU32InRangeImplGenericKind, get_0_3, get_0_tuple_ref, get_1_2, get_1_tuple_ref, get_2_2, get_t_0_2,
    get_t_0_tuple_2, get_t_1, get_t_1_tuple_2, get_t_2_2, tuple, tuple_2,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::in_place_t;
use crate::lib::variant::{
    AccessBase, CopyAssignmentElementOfImplCorpusTypeVariantTuple, CopyAssignmentU32ElementOfImplCorpusType, GetAlt,
    GetAlt_18, GetAlt_2, GetAlt_3, ImplElementOfImplCorpusTypeTuple, ImplElementOfImplCorpusTypeU32, New_3,
    UnionElementOfImplCorpusTypeTuple0, UnionElementOfImplCorpusTypeU32, UnionGenericKind, VariantStructType,
    VariantTupleVariantTupleVariantTupleListTuple, VariantU32ElementOfImplCorpusType, VariantU32GenericKind, __variant,
    get, get_v, get_v_2, get_variant_ref,
};
use crate::lib::vector::{VectorValTypeAllocator, vector};
use crate::src::copies::lib::utility::{IN_PLACE_INDEX_0, IN_PLACE_INDEX_1, IN_PLACE_INDEX_2};
use crate::src::wasm::value_type::{GenericKind, ValueType};
use crate::test_::unittests::copies::lib::variant::{VariantElementOfImplCorpusTypeVariantTuple, VariantRefType};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplGenericKind;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, NumType, RefType, StructType,
};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::domain_core;
use crate::third_party::fuzztest::src::fuzztest::domain_core::Mutate;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplFieldTypeAggregateOfImpl, AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
    AggregateOfImplValType, AggregateOfImplValueType, Call, Call_13, Call_9, FromValue_2, FromValue_6, GetValue, Init,
    ParseCorpus_2, SerializeCorpus, ValidateCorpusValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseFunctionTypeVariantVariantOfImpl, DomainBaseGenericKindVariantVariantOfImpl,
    DomainBaseNumTypeVariantVariantOfImpl, DomainBaseU32InRangeImpl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    GetPrinter, MapImplNullability, MapImplNumTypeVariant,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{Call_2, Call_3, Call_4, FromValue};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers::{
    ParseWithDomainVariantClosure, SerializeWithDomainVariant, parse_with_domain_variant_tuple,
    parse_with_domain_variant_variant, serialize_with_domain_variant_tuple,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{SwitchClosure, switch, switch_2, switch_3};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::status::prefix;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    VariantPrinter, VariantPrinterFunctionType, reconstruct_in_place, reconstruct_in_place_tuple,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImpl<T, Inner0, Inner1, U = VariantElementOfImplCorpusTypeVariantTuple> {
    pub base: DomainBase<VariantOfImpl<T, Inner0, Inner1, U>, T, U>,
    pub inner: tuple_2<Inner0, Inner1>,
    pub _of: std::marker::PhantomData<(T, U)>,
}

pub type VariantOfImplGenericKind =
    VariantOfImpl<VariantU32GenericKind, ElementOfImplGenericKind, InRangeImpl<u32>, VariantU32ElementOfImplCorpusType>;

impl<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy> VariantOfImpl<T, Inner0, Inner1, U> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        vector<U, allocator<U>>:
            ConstructCopy<*const vector<U, allocator<U>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
        Inner0: ConstructCopy<*const Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        Inner1: ConstructCopy<*const Inner1, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <DomainBase<VariantOfImpl<T, Inner0, Inner1, U>, T, U>>::construct_copy(
            this as *mut DomainBase<Self, T, U>,
            p1 as *const DomainBase<Self, T, U>,
        );
        tuple_2::<Inner0, Inner1>::construct_copy(&raw mut (*this).inner, &raw const (*p1).inner);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        tuple_2<Inner0, Inner1>:
            ConstructCopy<*mut tuple_2<Inner0, Inner1>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        *(this as *mut DomainBase<Self, T, U>) =
            <DomainBase<VariantOfImpl<T, Inner0, Inner1, U>, T, U>>::new_move(p1 as *mut DomainBase<Self, T, U>);
        <tuple_2<Inner0, Inner1> as ConstructCopy<
            *mut tuple_2<Inner0, Inner1>,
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
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> VariantPrinter<Inner0, Inner1> {
        VariantPrinter::<Inner0, Inner1> { inner: &raw const (*this).inner }
    }

    #[inline]
    pub unsafe fn parse_corpus<V: Copy>(this: *const Self, obj: *const IRObject) -> V
    where
        V: New<nullopt_t, false, (), (), (), false>,
        SwitchClosure<2, ParseWithDomainVariantClosure<Inner0, Inner1, U>>:
            Call<*const Option<unsafe fn(*mut ParseWithDomainVariantClosure<Inner0, Inner1, U>) -> V>, (), ()>,
    {
        parse_with_domain_variant_tuple::<Inner0, Inner1, V, U>(&raw const (*this).inner, obj)
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const U)
    where
        *mut IRObject: SerializeWithDomainVariant<Inner0, Inner1, U>,
    {
        <*mut IRObject as SerializeWithDomainVariant<Inner0, Inner1, U>>::serialize_with_domain_variant(
            ret,
            &raw const (*this).inner,
            v,
        );
    }
}

impl VariantOfImplGenericKind {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleU32InRangeImplGenericKind::destroy(&raw mut (*this).inner);
        DomainBaseGenericKindVariantVariantOfImpl::destroy(this as *mut DomainBaseGenericKindVariantVariantOfImpl);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: in_place_t,
        inner: *mut ElementOfImplGenericKind,
        inner_3: *mut InRangeImpl<u32>,
    ) {
        *(this as *mut DomainBaseGenericKindVariantVariantOfImpl) = DomainBaseGenericKindVariantVariantOfImpl::new();
        TupleU32InRangeImplGenericKind::construct_with_u_u32(&raw mut (*this).inner, inner, inner_3);
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> VariantU32ElementOfImplCorpusType {
        let mut seed = DomainBaseGenericKindVariantVariantOfImpl::maybe_get_random_seed_bit_gen_ref::<
            optional<VariantU32ElementOfImplCorpusType>,
        >(this as *mut DomainBaseGenericKindVariantVariantOfImpl, prng);
        if optional::<VariantU32ElementOfImplCorpusType>::to_bool_2(&raw const seed) {
            return *optional::<VariantU32ElementOfImplCorpusType>::deref_mut_2(&raw mut seed);
        }
        switch_3::<VariantOfImplInitClosureGenericKind, VariantU32ElementOfImplCorpusType, 2>(
            uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(&raw mut prng, 0, 2),
            VariantOfImplInitClosureGenericKind { this_: this, prng: &raw mut prng, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut VariantU32ElementOfImplCorpusType,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Flip a coin to choose between generating a value of an alternative type
        // and mutating the value of the current type. Assign more weight to the
        // mutating case in order to explore more on a given type before we start
        // from scratch again.
        if bernoulli(&raw mut prng, 0.2) {
            reconstruct_in_place::<VariantU32ElementOfImplCorpusType>(val, Self::init(this, prng));
        } else {
            switch::<VariantOfImplMutateClosureGenericKind, 2>(
                (*val).index(),
                VariantOfImplMutateClosureGenericKind {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    metadata,
                    only_shrink: &raw mut only_shrink,
                    _of: std::marker::PhantomData,
                },
            );
        }
    }

    #[inline]
    pub unsafe fn get_value(this: *const Self, v: *const VariantU32ElementOfImplCorpusType) -> VariantU32GenericKind {
        switch_3::<VariantOfImplGetValueClosureGenericKind, VariantU32GenericKind, 2>(
            (*v).index(),
            VariantOfImplGetValueClosureGenericKind { this_: this, v, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn from_value(
        this: *const Self,
        v: *const VariantU32GenericKind,
    ) -> optional<VariantU32ElementOfImplCorpusType> {
        switch_3::<VariantOfImplFromValueClosureGenericKind, optional<VariantU32ElementOfImplCorpusType>, 2>(
            (*v).index(),
            VariantOfImplFromValueClosureGenericKind { this_: this, v, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const VariantU32ElementOfImplCorpusType,
    ) {
        switch_2::<Status, VariantOfImplValidateCorpusValueClosureGenericKind, 2>(
            ret,
            (*corpus_value).index(),
            VariantOfImplValidateCorpusValueClosureGenericKind {
                this_: this,
                corpus_value,
                _of: std::marker::PhantomData,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImplFunctionType {
    pub base: DomainBaseFunctionTypeVariantVariantOfImpl,
    pub inner: TupleStructTypeAggregateOfImpl,
}

impl VariantOfImplFunctionType {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        DomainBaseFunctionTypeVariantVariantOfImpl::construct_copy(
            this as *mut DomainBaseFunctionTypeVariantVariantOfImpl,
            p1 as *const DomainBaseFunctionTypeVariantVariantOfImpl,
        );
        TupleStructTypeAggregateOfImpl::construct_copy(&raw mut (*this).inner, &raw const (*p1).inner);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBaseFunctionTypeVariantVariantOfImpl) =
            DomainBaseFunctionTypeVariantVariantOfImpl::new_move(p1 as *mut DomainBaseFunctionTypeVariantVariantOfImpl);
        TupleStructTypeAggregateOfImpl::construct_move(&raw mut (*this).inner, &raw mut (*p1).inner);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleStructTypeAggregateOfImpl::destroy_function_type(&raw mut (*this).inner);
        DomainBaseFunctionTypeVariantVariantOfImpl::destroy_2(this as *mut DomainBaseFunctionTypeVariantVariantOfImpl);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: in_place_t,
        inner: *mut AggregateOfImplValType,
        inner_3: *mut AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
        inner_4: *mut AggregateOfImplFieldTypeAggregateOfImpl,
    ) {
        *(this as *mut DomainBaseFunctionTypeVariantVariantOfImpl) = DomainBaseFunctionTypeVariantVariantOfImpl::new();
        TupleStructTypeAggregateOfImpl::construct_with_u::<
            *mut AggregateOfImplValType,
            *mut AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
        >(&raw mut (*this).inner, inner, inner_3, inner_4);
    }

    #[inline]
    pub unsafe fn init(ret: *mut VariantTupleVariantTupleVariantTupleListTuple, this: *mut Self, mut prng: BitGenRef) {
        {
            rt::object!(optional_2<VariantTupleVariantTupleVariantTupleListTuple, OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant>, seed = DomainBaseFunctionTypeVariantVariantOfImpl::maybe_get_random_seed::<(), (), ()>(this as *mut DomainBaseFunctionTypeVariantVariantOfImpl, prng));
            if optional_2::<
                VariantTupleVariantTupleVariantTupleListTuple,
                OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
            >::to_bool_2(seed)
            {
                VariantTupleVariantTupleVariantTupleListTuple::construct_copy(
                    ret,
                    optional_2::<
                        VariantTupleVariantTupleVariantTupleListTuple,
                        OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
                    >::deref_mut_2(seed),
                );
                return;
            }
        }
        switch_2::<VariantTupleVariantTupleVariantTupleListTuple, VariantOfImplInitClosureFunctionType, 3>(
            ret,
            uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(&raw mut prng, 0, 3),
            VariantOfImplInitClosureFunctionType { this_: this, prng: &raw mut prng },
        );
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut VariantTupleVariantTupleVariantTupleListTuple,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Flip a coin to choose between generating a value of an alternative type
        // and mutating the value of the current type. Assign more weight to the
        // mutating case in order to explore more on a given type before we start
        // from scratch again.
        if bernoulli(&raw mut prng, 0.2) {
            {
                rt::temp!(t, VariantTupleVariantTupleVariantTupleListTuple);
                Self::init(t.p(), this, prng);
                reconstruct_in_place_tuple(val, t.live());
            }
        } else {
            switch::<VariantOfImplMutateClosureFunctionType, 3>(
                VariantTupleVariantTupleVariantTupleListTuple::index(val),
                VariantOfImplMutateClosureFunctionType {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    metadata,
                    only_shrink: &raw mut only_shrink,
                },
            );
        }
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> VariantPrinterFunctionType {
        VariantPrinterFunctionType { inner: &raw const (*this).inner }
    }

    #[inline]
    pub unsafe fn get_value(
        ret: *mut VariantStructType,
        this: *const Self,
        v: *const VariantTupleVariantTupleVariantTupleListTuple,
    ) {
        switch_2::<VariantStructType, VariantOfImplGetValueClosureFunctionType, 3>(
            ret,
            VariantTupleVariantTupleVariantTupleListTuple::index(v),
            VariantOfImplGetValueClosureFunctionType { this_: this, v },
        );
    }

    #[inline]
    pub unsafe fn from_value(
        ret: *mut optional_2<
            VariantTupleVariantTupleVariantTupleListTuple,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
        >,
        this: *const Self,
        v: *const VariantStructType,
    ) {
        switch_2::<
            optional_2<
                VariantTupleVariantTupleVariantTupleListTuple,
                OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
            >,
            VariantOfImplFromValueClosureFunctionType,
            3,
        >(ret, VariantStructType::index(v), VariantOfImplFromValueClosureFunctionType { this_: this, v });
    }

    #[inline]
    pub unsafe fn parse_corpus(
        ret: *mut optional_2<
            VariantTupleVariantTupleVariantTupleListTuple,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
        >,
        this: *const Self,
        obj: *const IRObject,
    ) {
        parse_with_domain_variant_variant::<
            VariantTupleVariantTupleVariantTupleListTuple,
            AggregateOfImplValType,
            AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
            AggregateOfImplFieldTypeAggregateOfImpl,
        >(ret, &raw const (*this).inner, obj);
    }

    #[inline]
    pub unsafe fn serialize_corpus(
        ret: *mut IRObject,
        this: *const Self,
        v: *const VariantTupleVariantTupleVariantTupleListTuple,
    ) {
        serialize_with_domain_variant_tuple::<
            AggregateOfImplValType,
            AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
            AggregateOfImplFieldTypeAggregateOfImpl,
            VariantTupleVariantTupleVariantTupleListTuple,
        >(ret, &raw const (*this).inner, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const VariantTupleVariantTupleVariantTupleListTuple,
    ) {
        switch_2::<Status, VariantOfImplValidateCorpusValueClosureFunctionType, 3>(
            ret,
            VariantTupleVariantTupleVariantTupleListTuple::index(corpus_value),
            VariantOfImplValidateCorpusValueClosureFunctionType { this_: this, corpus_value },
        );
    }
}

pub type VariantOfImplNumType = VariantOfImpl<VariantRefType, AggregateOfImplValueType, MapImplNullability>;

impl VariantOfImplNumType {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        tuple_2::<AggregateOfImplValueType, MapImplNullability>::destroy_num_type(&raw mut (*this).inner);
        DomainBaseNumTypeVariantVariantOfImpl::destroy(this as *mut DomainBaseNumTypeVariantVariantOfImpl);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: in_place_t,
        inner: *mut AggregateOfImplValueType,
        inner_3: *mut MapImplNullability,
    ) {
        *(this as *mut DomainBaseNumTypeVariantVariantOfImpl) = DomainBaseNumTypeVariantVariantOfImpl::new();
        tuple_2::<AggregateOfImplValueType, MapImplNullability>::construct_with_u(
            &raw mut (*this).inner,
            inner,
            inner_3,
        );
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> VariantElementOfImplCorpusTypeVariantTuple {
        let mut seed = DomainBaseNumTypeVariantVariantOfImpl::maybe_get_random_seed_bit_gen_ref_5(
            this as *mut DomainBaseNumTypeVariantVariantOfImpl,
            prng,
        );
        if optional_2::<VariantElementOfImplCorpusTypeVariantTuple, OptionalMoveBaseElementOfImplCorpusTypeTupleVariant>::to_bool_4(&raw const seed) {
            return *optional_2::<VariantElementOfImplCorpusTypeVariantTuple, OptionalMoveBaseElementOfImplCorpusTypeTupleVariant>::deref_mut_4(&raw mut seed);
        }
        switch_3::<VariantOfImplInitClosureNumType, VariantElementOfImplCorpusTypeVariantTuple, 2>(
            uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(&raw mut prng, 0, 2),
            VariantOfImplInitClosureNumType { this_: this, prng: &raw mut prng, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut VariantElementOfImplCorpusTypeVariantTuple,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Flip a coin to choose between generating a value of an alternative type
        // and mutating the value of the current type. Assign more weight to the
        // mutating case in order to explore more on a given type before we start
        // from scratch again.
        if bernoulli(&raw mut prng, 0.2) {
            reconstruct_in_place::<VariantElementOfImplCorpusTypeVariantTuple>(val, Self::init(this, prng));
        } else {
            switch::<VariantOfImplMutateClosureNumType, 2>(
                VariantElementOfImplCorpusTypeVariantTuple::index(val),
                VariantOfImplMutateClosureNumType {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    metadata,
                    only_shrink: &raw mut only_shrink,
                    _of: std::marker::PhantomData,
                },
            );
        }
    }

    #[inline]
    pub unsafe fn get_value(this: *const Self, v: *const VariantElementOfImplCorpusTypeVariantTuple) -> VariantRefType {
        switch_3::<VariantOfImplGetValueClosureNumType, VariantRefType, 2>(
            VariantElementOfImplCorpusTypeVariantTuple::index(v),
            VariantOfImplGetValueClosureNumType { this_: this, v, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn from_value(
        this: *const Self,
        v: *const VariantRefType,
    ) -> optional_2<VariantElementOfImplCorpusTypeVariantTuple, OptionalMoveBaseElementOfImplCorpusTypeTupleVariant>
    {
        switch_3::<
            VariantOfImplFromValueClosureNumType,
            optional_2<VariantElementOfImplCorpusTypeVariantTuple, OptionalMoveBaseElementOfImplCorpusTypeTupleVariant>,
            2,
        >(
            VariantRefType::index(v),
            VariantOfImplFromValueClosureNumType { this_: this, v, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const VariantElementOfImplCorpusTypeVariantTuple,
    ) {
        switch_2::<Status, VariantOfImplValidateCorpusValueClosureNumType, 2>(
            ret,
            VariantElementOfImplCorpusTypeVariantTuple::index(corpus_value),
            VariantOfImplValidateCorpusValueClosureNumType { this_: this, corpus_value, _of: std::marker::PhantomData },
        );
    }
}

impl<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy>
    ConstructCopy<*const VariantOfImpl<T, Inner0, Inner1, U>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for VariantOfImpl<T, Inner0, Inner1, U>
where
    vector<U, allocator<U>>:
        ConstructCopy<*const vector<U, allocator<U>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    Inner0: ConstructCopy<*const Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    Inner1: ConstructCopy<*const Inner1, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        VariantOfImpl::<T, Inner0, Inner1, U>::construct_copy(this, p1)
    }
}

impl<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy>
    ConstructCopy<*mut VariantOfImpl<T, Inner0, Inner1, U>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for VariantOfImpl<T, Inner0, Inner1, U>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    tuple_2<Inner0, Inner1>: ConstructCopy<*mut tuple_2<Inner0, Inner1>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        VariantOfImpl::<T, Inner0, Inner1, U>::construct_move(this, p1)
    }
}

impl Destroy<(), (), (), 0, 0, 0> for VariantOfImplGenericKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { VariantOfImplGenericKind::destroy(this) }
}

impl ConstructCopy<*const VariantOfImplFunctionType, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for VariantOfImplFunctionType
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { VariantOfImplFunctionType::construct_copy(this, p1) }
}

impl ConstructCopy<*mut VariantOfImplFunctionType, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for VariantOfImplFunctionType
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { VariantOfImplFunctionType::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for VariantOfImplFunctionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { VariantOfImplFunctionType::destroy(this) }
}

impl Destroy<(), (), (), 0, 0, 0> for VariantOfImplNumType {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { VariantOfImplNumType::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImplInitClosure<T, Inner0, Inner1, U = VariantElementOfImplCorpusTypeVariantTuple> {
    pub this_: *mut VariantOfImpl<T, Inner0, Inner1, U>,
    pub prng: *mut BitGenRef,
    pub _of: std::marker::PhantomData<(T, U)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImplInitClosureFunctionType {
    pub this_: *mut VariantOfImplFunctionType,
    pub prng: *mut BitGenRef,
}

impl<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy> VariantOfImplInitClosure<T, Inner0, Inner1, U> {
    #[inline]
    pub unsafe fn call<V: Copy>(this: *const Self, i: integral_constant<usize>) -> U
    where
        U: New_3<0, V, V>,
        Inner0: Init<V>,
    {
        <U as New_3<0, V, V>>::new(
            IN_PLACE_INDEX_0,
            <Inner0 as Init<V>>::init(
                get_0_tuple_ref::<Inner0, Inner1>(&raw mut (*(*this).this_).inner),
                *(*this).prng,
            ),
        )
    }
}

impl VariantOfImplInitClosureGenericKind {
    #[inline]
    pub unsafe fn call_generic_kind(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> VariantU32ElementOfImplCorpusType {
        VariantU32ElementOfImplCorpusType::new_in_place_index_t_1(
            IN_PLACE_INDEX_1,
            InRangeImpl::<u32>::init(
                get_1_tuple_ref::<ElementOfImplGenericKind, InRangeImpl<u32>>(&raw mut (*(*this).this_).inner),
                *(*this).prng,
            ),
        )
    }
}

impl VariantOfImplInitClosureFunctionType {
    #[inline]
    pub unsafe fn call(
        ret: *mut VariantTupleVariantTupleVariantTupleListTuple,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, tuple_2<ListElementOfImplCorpusTypeTupleVariantTupleAllocator, ListElementOfImplCorpusTypeTupleVariantTupleAllocator>);
            AggregateOfImplValType::init::<VectorValTypeAllocator, MapImplNumTypeVariant>(
                t.p(),
                get_0_3::<
                    AggregateOfImplValType,
                    AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
                    AggregateOfImplFieldTypeAggregateOfImpl,
                >(&raw mut (*(*this).this_).inner),
                *(*this).prng,
            );
            VariantTupleVariantTupleVariantTupleListTuple::construct_0(ret, IN_PLACE_INDEX_0, t.live());
        }
    }

    #[inline]
    pub unsafe fn call_2(
        ret: *mut VariantTupleVariantTupleVariantTupleListTuple,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>);
            AggregateOfImplFieldTypeVectorSequenceContainerOfImpl::init(
                t.p(),
                get_1_2::<
                    AggregateOfImplValType,
                    AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
                    AggregateOfImplFieldTypeAggregateOfImpl,
                >(&raw mut (*(*this).this_).inner),
                *(*this).prng,
            );
            VariantTupleVariantTupleVariantTupleListTuple::construct_1(ret, IN_PLACE_INDEX_1, t.live());
        }
    }

    #[inline]
    pub unsafe fn call_3(
        ret: *mut VariantTupleVariantTupleVariantTupleListTuple,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        *ret = VariantTupleVariantTupleVariantTupleListTuple::new(
            IN_PLACE_INDEX_2,
            &mut AggregateOfImplFieldTypeAggregateOfImpl::init_array_type(
                get_2_2::<
                    AggregateOfImplValType,
                    AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
                    AggregateOfImplFieldTypeAggregateOfImpl,
                >(&raw mut (*(*this).this_).inner),
                *(*this).prng,
            ),
        );
    }
}

impl VariantOfImplInitClosureNumType {
    #[inline]
    pub unsafe fn call_num_type(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> VariantElementOfImplCorpusTypeVariantTuple {
        VariantElementOfImplCorpusTypeVariantTuple::new_1(
            IN_PLACE_INDEX_1,
            &mut MapImplNullability::init(
                get_1_tuple_ref::<AggregateOfImplValueType, MapImplNullability>(&raw mut (*(*this).this_).inner),
                *(*this).prng,
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImplMutateClosure<T, Inner0, Inner1, U = VariantElementOfImplCorpusTypeVariantTuple> {
    pub this_: *mut VariantOfImpl<T, Inner0, Inner1, U>,
    pub val: *mut U,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImplMutateClosureFunctionType {
    pub this_: *mut VariantOfImplFunctionType,
    pub val: *mut VariantTupleVariantTupleVariantTupleListTuple,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

impl VariantOfImplMutateClosureGenericKind {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        T: Mutate<U, (), (), (), ()>,
        *mut TupleU32InRangeImplGenericKind: Get_2<*mut T, N, ElementOfImplGenericKind, InRangeImpl<u32>>,
        AccessBase: GetAlt<
                ElementOfImplCorpusType,
                u32,
                CopyAssignmentU32ElementOfImplCorpusType,
                N,
                U,
                *mut ImplElementOfImplCorpusTypeU32,
                (),
                0,
            >,
    {
        <T as Mutate<U, (), (), (), ()>>::mutate(
            <*mut TupleU32InRangeImplGenericKind as Get_2<*mut T, N, ElementOfImplGenericKind, InRangeImpl<u32>>>::get(
                &raw mut (*(*this).this_).inner,
            ),
            get_variant_ref::<ElementOfImplCorpusType, u32, UnionElementOfImplCorpusTypeU32, U, N>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl VariantOfImplMutateClosureFunctionType {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        T: Mutate<U, (), (), (), ()>,
        *mut TupleStructTypeAggregateOfImpl: Get<
                *mut T,
                N,
                AggregateOfImplValType,
                AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
                AggregateOfImplFieldTypeAggregateOfImpl,
            >,
        __variant: GetAlt_3<
                VariantTupleVariantTupleVariantTupleListTuple,
                N,
                U,
                *mut VariantTupleVariantTupleVariantTupleListTuple,
                (),
                (),
                0,
            >,
    {
        <T as Mutate<U, (), (), (), ()>>::mutate(
            <*mut TupleStructTypeAggregateOfImpl as Get<
                *mut T,
                N,
                AggregateOfImplValType,
                AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
                AggregateOfImplFieldTypeAggregateOfImpl,
            >>::get(&raw mut (*(*this).this_).inner),
            get::<VariantTupleVariantTupleVariantTupleListTuple, U, N, (), ()>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl VariantOfImplMutateClosureNumType {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        T: Mutate<U, (), (), (), ()>,
        *mut tuple_2<AggregateOfImplValueType, MapImplNullability>:
            Get_2<*mut T, N, AggregateOfImplValueType, MapImplNullability>,
        AccessBase: GetAlt<
                tuple<usize>,
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
                CopyAssignmentElementOfImplCorpusTypeVariantTuple,
                N,
                U,
                *mut ImplElementOfImplCorpusTypeTuple,
                (),
                0,
            >,
    {
        <T as Mutate<U, (), (), (), ()>>::mutate(
            <*mut tuple_2<AggregateOfImplValueType, MapImplNullability> as Get_2<
                *mut T,
                N,
                AggregateOfImplValueType,
                MapImplNullability,
            >>::get(&raw mut (*(*this).this_).inner),
            get::<VariantElementOfImplCorpusTypeVariantTuple, U, N, (), ()>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImplGetValueClosure<T, Inner0, Inner1, U = VariantElementOfImplCorpusTypeVariantTuple> {
    pub this_: *const VariantOfImpl<T, Inner0, Inner1, U>,
    pub v: *const U,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImplGetValueClosureFunctionType {
    pub this_: *const VariantOfImplFunctionType,
    pub v: *const VariantTupleVariantTupleVariantTupleListTuple,
}

impl VariantOfImplGetValueClosureGenericKind {
    #[inline]
    pub unsafe fn call_generic_kind(this: *const Self, i: integral_constant<usize>) -> VariantU32GenericKind {
        VariantU32GenericKind::new_in_place_index_t(
            IN_PLACE_INDEX_0,
            ElementOfImplGenericKind::get_value(
                get_t_0_tuple_2::<ElementOfImplGenericKind, InRangeImpl<u32>>(&raw const (*(*this).this_).inner),
                *get_v_2::<ElementOfImplCorpusType, u32, UnionElementOfImplCorpusTypeU32, ElementOfImplCorpusType, 0>(
                    (*this).v,
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_generic_kind_2(this: *const Self, i: integral_constant<usize>) -> VariantU32GenericKind {
        VariantU32GenericKind::new_in_place_index_t_1(
            IN_PLACE_INDEX_1,
            DomainBaseU32InRangeImpl::get_value(
                get_t_1_tuple_2::<ElementOfImplGenericKind, InRangeImpl<u32>>(&raw const (*(*this).this_).inner)
                    as *const DomainBaseU32InRangeImpl,
                *get_v_2::<ElementOfImplCorpusType, u32, UnionElementOfImplCorpusTypeU32, u32, 1>((*this).v),
            ),
        )
    }
}

impl VariantOfImplGetValueClosureFunctionType {
    #[inline]
    pub unsafe fn call(ret: *mut VariantStructType, this: *const Self, i: integral_constant<usize>) {
        *ret = {
            rt::temp!(t, FunctionType);
            AggregateOfImplValType::get_value(
                t.p(),
                get_t_0_2::<
                    AggregateOfImplValType,
                    AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
                    AggregateOfImplFieldTypeAggregateOfImpl,
                >(&raw const (*(*this).this_).inner),
                get_v::<
                    VariantTupleVariantTupleVariantTupleListTuple,
                    tuple_2<
                        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                        ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
                    >,
                    0,
                >((*this).v),
            );
            VariantStructType::new_0(IN_PLACE_INDEX_0, t.live())
        };
    }

    #[inline]
    pub unsafe fn call_2(ret: *mut VariantStructType, this: *const Self, i: integral_constant<usize>) {
        *ret = {
            rt::temp!(t, StructType);
            AggregateOfImplFieldTypeVectorSequenceContainerOfImpl::get_value(
                t.p(),
                get_t_1::<
                    AggregateOfImplValType,
                    AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
                    AggregateOfImplFieldTypeAggregateOfImpl,
                >(&raw const (*(*this).this_).inner),
                get_v::<
                    VariantTupleVariantTupleVariantTupleListTuple,
                    tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
                    1,
                >((*this).v),
            );
            VariantStructType::new_1(IN_PLACE_INDEX_1, t.live())
        };
    }

    #[inline]
    pub unsafe fn call_3(ret: *mut VariantStructType, this: *const Self, i: integral_constant<usize>) {
        *ret = VariantStructType::new(
            IN_PLACE_INDEX_2,
            &mut AggregateOfImplFieldTypeAggregateOfImpl::get_value_tuple(
                get_t_2_2::<
                    AggregateOfImplValType,
                    AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
                    AggregateOfImplFieldTypeAggregateOfImpl,
                >(&raw const (*(*this).this_).inner),
                get_v::<
                    VariantTupleVariantTupleVariantTupleListTuple,
                    TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
                    2,
                >((*this).v),
            ),
        );
    }
}

impl VariantOfImplGetValueClosureNumType {
    #[inline]
    pub unsafe fn call_num_type(this: *const Self, i: integral_constant<usize>) -> VariantRefType {
        VariantRefType::new_in_place_index_t_0(
            IN_PLACE_INDEX_0,
            AggregateOfImplValueType::get_value_tuple(
                get_t_0_tuple_2::<AggregateOfImplValueType, MapImplNullability>(&raw const (*(*this).this_).inner),
                get_v::<VariantElementOfImplCorpusTypeVariantTuple, tuple<usize>, 0>((*this).v),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_num_type_2(this: *const Self, i: integral_constant<usize>) -> VariantRefType {
        VariantRefType::new_in_place_index_t_1(
            IN_PLACE_INDEX_1,
            &mut MapImplNullability::get_value(
                get_t_1_tuple_2::<AggregateOfImplValueType, MapImplNullability>(&raw const (*(*this).this_).inner),
                get_v::<
                    VariantElementOfImplCorpusTypeVariantTuple,
                    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
                    1,
                >((*this).v),
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImplFromValueClosure<T, Inner0, Inner1, U = VariantElementOfImplCorpusTypeVariantTuple> {
    pub this_: *const VariantOfImpl<T, Inner0, Inner1, U>,
    pub v: *const T,
    pub _of: std::marker::PhantomData<U>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImplFromValueClosureFunctionType {
    pub this_: *const VariantOfImplFunctionType,
    pub v: *const VariantStructType,
}

impl VariantOfImplFromValueClosureGenericKind {
    #[inline]
    pub unsafe fn call_generic_kind(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional<VariantU32ElementOfImplCorpusType> {
        let mut inner_value = ElementOfImplGenericKind::from_value(
            get_t_0_tuple_2::<ElementOfImplGenericKind, InRangeImpl<u32>>(&raw const (*(*this).this_).inner),
            *get_v_2::<GenericKind, u32, UnionGenericKind, GenericKind, 0>((*this).v),
        );
        if inner_value.to_bool() {
            optional::<VariantU32ElementOfImplCorpusType>::from_v(
                VariantU32ElementOfImplCorpusType::new_in_place_index_t(
                    IN_PLACE_INDEX_0,
                    *optional::<usize>::deref_mut_3(&raw mut inner_value),
                ),
            )
        } else {
            optional::<VariantU32ElementOfImplCorpusType>::from_nullopt_t(NULLOPT)
        }
    }

    #[inline]
    pub unsafe fn call_generic_kind_2(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional<VariantU32ElementOfImplCorpusType> {
        let mut inner_value = DomainBaseU32InRangeImpl::from_value(
            get_t_1_tuple_2::<ElementOfImplGenericKind, InRangeImpl<u32>>(&raw const (*(*this).this_).inner)
                as *const DomainBaseU32InRangeImpl,
            *get_v_2::<GenericKind, u32, UnionGenericKind, u32, 1>((*this).v),
        );
        if inner_value.to_bool() {
            optional::<VariantU32ElementOfImplCorpusType>::from_v(
                VariantU32ElementOfImplCorpusType::new_in_place_index_t_1(
                    IN_PLACE_INDEX_1,
                    *optional::<u32>::deref_mut_3(&raw mut inner_value),
                ),
            )
        } else {
            optional::<VariantU32ElementOfImplCorpusType>::from_nullopt_t(NULLOPT)
        }
    }
}

impl VariantOfImplFromValueClosureFunctionType {
    #[inline]
    pub unsafe fn call(
        ret: *mut optional_2<
            VariantTupleVariantTupleVariantTupleListTuple,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
        >,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        let mut inner_value = rt::room!(OptionalElementOfImplCorpusTypeTupleVariantTupleListTuple);
        AggregateOfImplValType::from_value::<VectorValTypeAllocator, MapImplNumTypeVariant>(
            &raw mut inner_value,
            get_t_0_2::<
                AggregateOfImplValType,
                AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
                AggregateOfImplFieldTypeAggregateOfImpl,
            >(&raw const (*(*this).this_).inner),
            get_v::<VariantStructType, FunctionType, 0>((*this).v),
        );
        let _inner_value = rt::guard(&raw mut inner_value);
        if OptionalElementOfImplCorpusTypeTupleVariantTupleListTuple::to_bool(&raw const inner_value) {
            {
                rt::temp!(t, VariantTupleVariantTupleVariantTupleListTuple);
                VariantTupleVariantTupleVariantTupleListTuple::construct_0(
                    t.p(),
                    IN_PLACE_INDEX_0,
                    OptionalElementOfImplCorpusTypeTupleVariantTupleListTuple::deref_mut_6(&raw mut inner_value),
                );
                optional_2::<
                    VariantTupleVariantTupleVariantTupleListTuple,
                    OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
                >::construct_from_v(ret, t.live());
            }
        } else {
            *ret = optional_2::<
                VariantTupleVariantTupleVariantTupleListTuple,
                OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
            >::from_nullopt_t(NULLOPT);
        }
    }

    #[inline]
    pub unsafe fn call_2(
        ret: *mut optional_2<
            VariantTupleVariantTupleVariantTupleListTuple,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
        >,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        let mut inner_value = rt::room!(OptionalTupleVariantTupleVariantTupleListTuple);
        AggregateOfImplFieldTypeVectorSequenceContainerOfImpl::from_value(
            &raw mut inner_value,
            get_t_1::<
                AggregateOfImplValType,
                AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
                AggregateOfImplFieldTypeAggregateOfImpl,
            >(&raw const (*(*this).this_).inner),
            get_v::<VariantStructType, StructType, 1>((*this).v),
        );
        let _inner_value = rt::guard(&raw mut inner_value);
        if OptionalTupleVariantTupleVariantTupleListTuple::to_bool(&raw const inner_value) {
            {
                rt::temp!(t, VariantTupleVariantTupleVariantTupleListTuple);
                VariantTupleVariantTupleVariantTupleListTuple::construct_1(
                    t.p(),
                    IN_PLACE_INDEX_1,
                    OptionalTupleVariantTupleVariantTupleListTuple::deref_mut_6(&raw mut inner_value),
                );
                optional_2::<
                    VariantTupleVariantTupleVariantTupleListTuple,
                    OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
                >::construct_from_v(ret, t.live());
            }
        } else {
            *ret = optional_2::<
                VariantTupleVariantTupleVariantTupleListTuple,
                OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
            >::from_nullopt_t(NULLOPT);
        }
    }

    #[inline]
    pub unsafe fn call_3(
        ret: *mut optional_2<
            VariantTupleVariantTupleVariantTupleListTuple,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
        >,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        let mut inner_value = AggregateOfImplFieldTypeAggregateOfImpl::from_value_2::<
            FieldType,
            OptionalElementOfImplCorpusTypeTupleVariantTupleVariantTuple,
        >(
            get_t_2_2::<
                AggregateOfImplValType,
                AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
                AggregateOfImplFieldTypeAggregateOfImpl,
            >(&raw const (*(*this).this_).inner),
            get_v::<VariantStructType, ArrayType, 2>((*this).v),
        );
        if optional_2::<
            TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTupleTuple,
        >::to_bool_5(&raw const inner_value)
        {
            optional_2::<
                VariantTupleVariantTupleVariantTupleListTuple,
                OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
            >::construct_from_v(
                ret,
                &mut rt::scoped(VariantTupleVariantTupleVariantTupleListTuple::new(
                    IN_PLACE_INDEX_2,
                    optional_2::<
                        TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
                        OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTupleTuple,
                    >::deref_mut_10(&raw mut inner_value),
                ))
                .0,
            );
        } else {
            *ret = optional_2::<
                VariantTupleVariantTupleVariantTupleListTuple,
                OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
            >::from_nullopt_t(NULLOPT);
        }
    }
}

impl VariantOfImplFromValueClosureNumType {
    #[inline]
    pub unsafe fn call_num_type(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<VariantElementOfImplCorpusTypeVariantTuple, OptionalMoveBaseElementOfImplCorpusTypeTupleVariant>
    {
        let mut inner_value = AggregateOfImplValueType::from_value_2::<ValueType, optional<usize>>(
            get_t_0_tuple_2::<AggregateOfImplValueType, MapImplNullability>(&raw const (*(*this).this_).inner),
            get_v::<VariantRefType, NumType, 0>((*this).v),
        );
        if inner_value.to_bool_3() {
            optional_2::<VariantElementOfImplCorpusTypeVariantTuple, OptionalMoveBaseElementOfImplCorpusTypeTupleVariant>::from_v_3(&mut VariantElementOfImplCorpusTypeVariantTuple::new_0(IN_PLACE_INDEX_0, *OptionalElementOfImplCorpusTypeTuple::deref_mut_7(&raw mut inner_value)))
        } else {
            optional_2::<VariantElementOfImplCorpusTypeVariantTuple, OptionalMoveBaseElementOfImplCorpusTypeTupleVariant>::from_nullopt_t(NULLOPT)
        }
    }

    #[inline]
    pub unsafe fn call_num_type_2(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<VariantElementOfImplCorpusTypeVariantTuple, OptionalMoveBaseElementOfImplCorpusTypeTupleVariant>
    {
        let mut inner_value = MapImplNullability::from_value(
            get_t_1_tuple_2::<AggregateOfImplValueType, MapImplNullability>(&raw const (*(*this).this_).inner),
            get_v::<VariantRefType, RefType, 1>((*this).v),
        );
        if optional_2::<
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
            OptionalMoveBaseElementOfImplCorpusTypeVariantTuple,
        >::to_bool_4(&raw const inner_value)
        {
            optional_2::<VariantElementOfImplCorpusTypeVariantTuple, OptionalMoveBaseElementOfImplCorpusTypeTupleVariant>::from_v_3(&mut VariantElementOfImplCorpusTypeVariantTuple::new_1(IN_PLACE_INDEX_1, optional_2::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant, OptionalMoveBaseElementOfImplCorpusTypeVariantTuple>::deref_mut_9(&raw mut inner_value)))
        } else {
            optional_2::<VariantElementOfImplCorpusTypeVariantTuple, OptionalMoveBaseElementOfImplCorpusTypeTupleVariant>::from_nullopt_t(NULLOPT)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImplValidateCorpusValueClosure<T, Inner0, Inner1, U = VariantElementOfImplCorpusTypeVariantTuple> {
    pub this_: *const VariantOfImpl<T, Inner0, Inner1, U>,
    pub corpus_value: *const U,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImplValidateCorpusValueClosureFunctionType {
    pub this_: *const VariantOfImplFunctionType,
    pub corpus_value: *const VariantTupleVariantTupleVariantTupleListTuple,
}

impl VariantOfImplValidateCorpusValueClosureGenericKind {
    #[inline]
    pub unsafe fn call_generic_kind(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        let mut s = rt::room!(Status);
        ElementOfImplGenericKind::validate_corpus_value(
            &raw mut s,
            get_t_0_tuple_2::<ElementOfImplGenericKind, InRangeImpl<u32>>(&raw const (*(*this).this_).inner),
            *get_v_2::<ElementOfImplCorpusType, u32, UnionElementOfImplCorpusTypeU32, ElementOfImplCorpusType, 0>(
                (*this).corpus_value,
            ),
        );
        let _s = rt::guard(&raw mut s);
        prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Invalid value for variant domain".as_ptr(),
                __size: 32,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn call_generic_kind_2(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        let mut s = rt::room!(Status);
        InRangeImpl::<u32>::validate_corpus_value(
            &raw mut s,
            get_t_1_tuple_2::<ElementOfImplGenericKind, InRangeImpl<u32>>(&raw const (*(*this).this_).inner),
            get_v_2::<ElementOfImplCorpusType, u32, UnionElementOfImplCorpusTypeU32, u32, 1>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Invalid value for variant domain".as_ptr(),
                __size: 32,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl VariantOfImplValidateCorpusValueClosureFunctionType {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, const N: usize>(
        ret: *mut Status,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        T: ValidateCorpusValue<U, (), (), (), (), ()>,
        *const TupleStructTypeAggregateOfImpl: Get<
                *const T,
                N,
                AggregateOfImplValType,
                AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
                AggregateOfImplFieldTypeAggregateOfImpl,
            >,
        __variant: GetAlt_2<
                VariantTupleVariantTupleVariantTupleListTuple,
                N,
                U,
                *const VariantTupleVariantTupleVariantTupleListTuple,
            >,
    {
        let mut s = rt::room!(Status);
        <T as ValidateCorpusValue<U, (), (), (), (), ()>>::validate_corpus_value(
            &raw mut s,
            <*const TupleStructTypeAggregateOfImpl as Get<
                *const T,
                N,
                AggregateOfImplValType,
                AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
                AggregateOfImplFieldTypeAggregateOfImpl,
            >>::get(&raw const (*(*this).this_).inner),
            get_v::<VariantTupleVariantTupleVariantTupleListTuple, U, N>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Invalid value for variant domain".as_ptr(),
                __size: 32,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl VariantOfImplValidateCorpusValueClosureNumType {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, const N: usize>(
        ret: *mut Status,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        T: ValidateCorpusValue<U, (), (), (), (), ()>,
        *const tuple_2<AggregateOfImplValueType, MapImplNullability>:
            Get_2<*const T, N, AggregateOfImplValueType, MapImplNullability>,
        AccessBase: GetAlt_18<
                ElementOfImplCorpusType,
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
                UnionElementOfImplCorpusTypeTuple0,
                N,
                U,
                *const ImplElementOfImplCorpusTypeTuple,
            >,
    {
        let mut s = rt::room!(Status);
        <T as ValidateCorpusValue<U, (), (), (), (), ()>>::validate_corpus_value(
            &raw mut s,
            <*const tuple_2<AggregateOfImplValueType, MapImplNullability> as Get_2<
                *const T,
                N,
                AggregateOfImplValueType,
                MapImplNullability,
            >>::get(&raw const (*(*this).this_).inner),
            get_v::<VariantElementOfImplCorpusTypeVariantTuple, U, N>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Invalid value for variant domain".as_ptr(),
                __size: 32,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl rt::Destroy for VariantOfImplGenericKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VariantOfImplGenericKind) { VariantOfImplGenericKind::destroy(this) }
}

impl rt::Destroy for VariantOfImplFunctionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VariantOfImplFunctionType) { VariantOfImplFunctionType::destroy(this) }
}

impl rt::Destroy for VariantOfImplNumType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VariantOfImplNumType) { VariantOfImplNumType::destroy(this) }
}

impl Init<VariantU32ElementOfImplCorpusType> for VariantOfImplGenericKind {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> VariantU32ElementOfImplCorpusType {
        VariantOfImplGenericKind::init(this, prng)
    }
}

impl domain_core::Init<VariantTupleVariantTupleVariantTupleListTuple, (), ()> for VariantOfImplFunctionType {
    #[inline(always)]
    unsafe fn init(ret: *mut VariantTupleVariantTupleVariantTupleListTuple, this: *mut Self, prng: BitGenRef) {
        VariantOfImplFunctionType::init(ret, this, prng)
    }
}

impl Init<VariantElementOfImplCorpusTypeVariantTuple> for VariantOfImplNumType {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> VariantElementOfImplCorpusTypeVariantTuple {
        VariantOfImplNumType::init(this, prng)
    }
}

pub type VariantOfImplInitClosureNumType =
    VariantOfImplInitClosure<VariantRefType, AggregateOfImplValueType, MapImplNullability>;

pub type VariantOfImplInitClosureGenericKind = VariantOfImplInitClosure<
    VariantU32GenericKind,
    ElementOfImplGenericKind,
    InRangeImpl<u32>,
    VariantU32ElementOfImplCorpusType,
>;

impl<U: Copy, T: Copy, Inner0: Copy, Inner1: Copy, V: Copy> Call_2<U, V, 0>
    for VariantOfImplInitClosure<T, Inner0, Inner1, U>
where
    U: New_3<0, V, V>,
    Inner0: Init<V>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> U {
        VariantOfImplInitClosure::<T, Inner0, Inner1, U>::call::<V>(this, i)
    }
}

impl Call_3<VariantTupleVariantTupleVariantTupleListTuple, (), (), (), 0> for VariantOfImplInitClosureFunctionType {
    #[inline(always)]
    unsafe fn call(
        ret: *mut VariantTupleVariantTupleVariantTupleListTuple,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        VariantOfImplInitClosureFunctionType::call(ret, this, i)
    }
}

impl Mutate<VariantU32ElementOfImplCorpusType, (), (), (), ()> for VariantOfImplGenericKind {
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut VariantU32ElementOfImplCorpusType,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        VariantOfImplGenericKind::mutate(this, val, prng, metadata, only_shrink)
    }
}

impl Mutate<VariantTupleVariantTupleVariantTupleListTuple, (), (), (), ()> for VariantOfImplFunctionType {
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut VariantTupleVariantTupleVariantTupleListTuple,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        VariantOfImplFunctionType::mutate(this, val, prng, metadata, only_shrink)
    }
}

impl Mutate<VariantElementOfImplCorpusTypeVariantTuple, (), (), (), ()> for VariantOfImplNumType {
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut VariantElementOfImplCorpusTypeVariantTuple,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        VariantOfImplNumType::mutate(this, val, prng, metadata, only_shrink)
    }
}

pub type VariantOfImplMutateClosureNumType =
    VariantOfImplMutateClosure<VariantRefType, AggregateOfImplValueType, MapImplNullability>;

pub type VariantOfImplMutateClosureGenericKind = VariantOfImplMutateClosure<
    VariantU32GenericKind,
    ElementOfImplGenericKind,
    InRangeImpl<u32>,
    VariantU32ElementOfImplCorpusType,
>;

impl<T: Copy, U: Copy, const N: usize>
    Call_9<T, U, (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), N>
    for VariantOfImplMutateClosureGenericKind
where
    T: Mutate<U, (), (), (), ()>,
    *mut TupleU32InRangeImplGenericKind: Get_2<*mut T, N, ElementOfImplGenericKind, InRangeImpl<u32>>,
    AccessBase: GetAlt<
            ElementOfImplCorpusType,
            u32,
            CopyAssignmentU32ElementOfImplCorpusType,
            N,
            U,
            *mut ImplElementOfImplCorpusTypeU32,
            (),
            0,
        >,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        VariantOfImplMutateClosureGenericKind::call::<T, U, N>(this, i)
    }
}

impl<T: Copy, U: Copy, const N: usize> Call_13<T, U, (), (), 0, (), (), (), N>
    for VariantOfImplMutateClosureFunctionType
where
    T: Mutate<U, (), (), (), ()>,
    *mut TupleStructTypeAggregateOfImpl: Get<
            *mut T,
            N,
            AggregateOfImplValType,
            AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
            AggregateOfImplFieldTypeAggregateOfImpl,
        >,
    __variant: GetAlt_3<
            VariantTupleVariantTupleVariantTupleListTuple,
            N,
            U,
            *mut VariantTupleVariantTupleVariantTupleListTuple,
            (),
            (),
            0,
        >,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        VariantOfImplMutateClosureFunctionType::call::<T, U, N>(this, i)
    }
}

impl<T: Copy, U: Copy, const N: usize>
    Call_9<T, U, (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), N>
    for VariantOfImplMutateClosureNumType
where
    T: Mutate<U, (), (), (), ()>,
    *mut tuple_2<AggregateOfImplValueType, MapImplNullability>:
        Get_2<*mut T, N, AggregateOfImplValueType, MapImplNullability>,
    AccessBase: GetAlt<
            tuple<usize>,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
            CopyAssignmentElementOfImplCorpusTypeVariantTuple,
            N,
            U,
            *mut ImplElementOfImplCorpusTypeTuple,
            (),
            0,
        >,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        VariantOfImplMutateClosureNumType::call::<T, U, N>(this, i)
    }
}

impl<Inner0: Copy, Inner1: Copy, T: Copy, U: Copy> GetPrinter<VariantPrinter<Inner0, Inner1>>
    for VariantOfImpl<T, Inner0, Inner1, U>
{
    #[inline(always)]
    unsafe fn get_printer(this: *const Self) -> VariantPrinter<Inner0, Inner1> {
        VariantOfImpl::<T, Inner0, Inner1, U>::get_printer(this)
    }
}

impl GetPrinter<VariantPrinterFunctionType> for VariantOfImplFunctionType {
    #[inline(always)]
    unsafe fn get_printer(this: *const Self) -> VariantPrinterFunctionType {
        VariantOfImplFunctionType::get_printer(this)
    }
}

impl GetValue<VariantU32ElementOfImplCorpusType, VariantU32GenericKind, ()> for VariantOfImplGenericKind {
    #[inline(always)]
    unsafe fn get_value(this: *const Self, v: *const VariantU32ElementOfImplCorpusType) -> VariantU32GenericKind {
        VariantOfImplGenericKind::get_value(this, v)
    }
}

impl domain_core::GetValue<VariantStructType, VariantTupleVariantTupleVariantTupleListTuple, ()>
    for VariantOfImplFunctionType
{
    #[inline(always)]
    unsafe fn get_value(
        ret: *mut VariantStructType,
        this: *const Self,
        v: *const VariantTupleVariantTupleVariantTupleListTuple,
    ) {
        VariantOfImplFunctionType::get_value(ret, this, v)
    }
}

impl GetValue<VariantElementOfImplCorpusTypeVariantTuple, VariantRefType, ()> for VariantOfImplNumType {
    #[inline(always)]
    unsafe fn get_value(this: *const Self, v: *const VariantElementOfImplCorpusTypeVariantTuple) -> VariantRefType {
        VariantOfImplNumType::get_value(this, v)
    }
}

pub type VariantOfImplGetValueClosureNumType =
    VariantOfImplGetValueClosure<VariantRefType, AggregateOfImplValueType, MapImplNullability>;

pub type VariantOfImplGetValueClosureGenericKind = VariantOfImplGetValueClosure<
    VariantU32GenericKind,
    ElementOfImplGenericKind,
    InRangeImpl<u32>,
    VariantU32ElementOfImplCorpusType,
>;

impl Call_2<VariantU32GenericKind, (), 0> for VariantOfImplGetValueClosureGenericKind {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> VariantU32GenericKind {
        VariantOfImplGetValueClosureGenericKind::call_generic_kind(this, i)
    }
}

impl Call_3<VariantStructType, (), (), (), 0> for VariantOfImplGetValueClosureFunctionType {
    #[inline(always)]
    unsafe fn call(ret: *mut VariantStructType, this: *const Self, i: integral_constant<usize>) {
        VariantOfImplGetValueClosureFunctionType::call(ret, this, i)
    }
}

impl Call_2<VariantRefType, (), 0> for VariantOfImplGetValueClosureNumType {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> VariantRefType {
        VariantOfImplGetValueClosureNumType::call_num_type(this, i)
    }
}

impl FromValue<VariantU32GenericKind, ElementOfImplCorpusType, u32, UnionElementOfImplCorpusTypeU32>
    for VariantOfImplGenericKind
{
    #[inline(always)]
    unsafe fn from_value(
        this: *const Self,
        v: *const VariantU32GenericKind,
    ) -> optional<VariantU32ElementOfImplCorpusType> {
        VariantOfImplGenericKind::from_value(this, v)
    }
}

impl FromValue_6<VariantTupleVariantTupleVariantTupleListTuple, VariantStructType> for VariantOfImplFunctionType {
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<
            VariantTupleVariantTupleVariantTupleListTuple,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
        >,
        this: *const Self,
        v: *const VariantStructType,
    ) {
        VariantOfImplFunctionType::from_value(ret, this, v)
    }
}

impl
    FromValue_2<
        VariantRefType,
        optional_2<VariantElementOfImplCorpusTypeVariantTuple, OptionalMoveBaseElementOfImplCorpusTypeTupleVariant>,
        (),
        (),
    > for VariantOfImplNumType
{
    #[inline(always)]
    unsafe fn from_value(
        this: *const Self,
        v: *const VariantRefType,
    ) -> optional_2<VariantElementOfImplCorpusTypeVariantTuple, OptionalMoveBaseElementOfImplCorpusTypeTupleVariant>
    {
        VariantOfImplNumType::from_value(this, v)
    }
}

pub type VariantOfImplFromValueClosureNumType =
    VariantOfImplFromValueClosure<VariantRefType, AggregateOfImplValueType, MapImplNullability>;

pub type VariantOfImplFromValueClosureGenericKind = VariantOfImplFromValueClosure<
    VariantU32GenericKind,
    ElementOfImplGenericKind,
    InRangeImpl<u32>,
    VariantU32ElementOfImplCorpusType,
>;

impl Call_2<optional<VariantU32ElementOfImplCorpusType>, (), 0> for VariantOfImplFromValueClosureGenericKind {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> optional<VariantU32ElementOfImplCorpusType> {
        VariantOfImplFromValueClosureGenericKind::call_generic_kind(this, i)
    }
}

impl
    Call_3<
        optional_2<
            VariantTupleVariantTupleVariantTupleListTuple,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
        >,
        (),
        (),
        (),
        0,
    > for VariantOfImplFromValueClosureFunctionType
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<
            VariantTupleVariantTupleVariantTupleListTuple,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleListTupleVariant,
        >,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        VariantOfImplFromValueClosureFunctionType::call(ret, this, i)
    }
}

impl
    Call_2<
        optional_2<VariantElementOfImplCorpusTypeVariantTuple, OptionalMoveBaseElementOfImplCorpusTypeTupleVariant>,
        (),
        0,
    > for VariantOfImplFromValueClosureNumType
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<VariantElementOfImplCorpusTypeVariantTuple, OptionalMoveBaseElementOfImplCorpusTypeTupleVariant>
    {
        VariantOfImplFromValueClosureNumType::call_num_type(this, i)
    }
}

impl<V: Copy, T: Copy, Inner0: Copy, Inner1: Copy, U: Copy> ParseCorpus_2<V> for VariantOfImpl<T, Inner0, Inner1, U>
where
    V: New<nullopt_t, false, (), (), (), false>,
    SwitchClosure<2, ParseWithDomainVariantClosure<Inner0, Inner1, U>>:
        Call<*const Option<unsafe fn(*mut ParseWithDomainVariantClosure<Inner0, Inner1, U>) -> V>, (), ()>,
{
    #[inline(always)]
    unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> V {
        VariantOfImpl::<T, Inner0, Inner1, U>::parse_corpus::<V>(this, obj)
    }
}

impl<U: Copy, T: Copy, Inner0: Copy, Inner1: Copy> SerializeCorpus<U, ()> for VariantOfImpl<T, Inner0, Inner1, U>
where
    *mut IRObject: SerializeWithDomainVariant<Inner0, Inner1, U>,
{
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const U) {
        VariantOfImpl::<T, Inner0, Inner1, U>::serialize_corpus(ret, this, v)
    }
}

impl ValidateCorpusValue<VariantU32ElementOfImplCorpusType, (), (), (), (), ()> for VariantOfImplGenericKind {
    #[inline(always)]
    unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const VariantU32ElementOfImplCorpusType,
    ) {
        VariantOfImplGenericKind::validate_corpus_value(ret, this, corpus_value)
    }
}

impl ValidateCorpusValue<VariantTupleVariantTupleVariantTupleListTuple, (), (), (), (), ()>
    for VariantOfImplFunctionType
{
    #[inline(always)]
    unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const VariantTupleVariantTupleVariantTupleListTuple,
    ) {
        VariantOfImplFunctionType::validate_corpus_value(ret, this, corpus_value)
    }
}

impl ValidateCorpusValue<VariantElementOfImplCorpusTypeVariantTuple, (), (), (), (), ()> for VariantOfImplNumType {
    #[inline(always)]
    unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const VariantElementOfImplCorpusTypeVariantTuple,
    ) {
        VariantOfImplNumType::validate_corpus_value(ret, this, corpus_value)
    }
}

pub type VariantOfImplValidateCorpusValueClosureNumType =
    VariantOfImplValidateCorpusValueClosure<VariantRefType, AggregateOfImplValueType, MapImplNullability>;

pub type VariantOfImplValidateCorpusValueClosureGenericKind = VariantOfImplValidateCorpusValueClosure<
    VariantU32GenericKind,
    ElementOfImplGenericKind,
    InRangeImpl<u32>,
    VariantU32ElementOfImplCorpusType,
>;

impl Call_4<Status, (), (), 0> for VariantOfImplValidateCorpusValueClosureGenericKind {
    #[inline(always)]
    unsafe fn call(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        VariantOfImplValidateCorpusValueClosureGenericKind::call_generic_kind_2(ret, this, i)
    }
}

impl<T: Copy, U: Copy, const N: usize> Call_3<Status, T, U, (), N>
    for VariantOfImplValidateCorpusValueClosureFunctionType
where
    T: ValidateCorpusValue<U, (), (), (), (), ()>,
    *const TupleStructTypeAggregateOfImpl: Get<
            *const T,
            N,
            AggregateOfImplValType,
            AggregateOfImplFieldTypeVectorSequenceContainerOfImpl,
            AggregateOfImplFieldTypeAggregateOfImpl,
        >,
    __variant: GetAlt_2<
            VariantTupleVariantTupleVariantTupleListTuple,
            N,
            U,
            *const VariantTupleVariantTupleVariantTupleListTuple,
        >,
{
    #[inline(always)]
    unsafe fn call(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        VariantOfImplValidateCorpusValueClosureFunctionType::call::<T, U, N>(ret, this, i)
    }
}

impl<T: Copy, U: Copy, const N: usize> Call_4<Status, T, U, N> for VariantOfImplValidateCorpusValueClosureNumType
where
    T: ValidateCorpusValue<U, (), (), (), (), ()>,
    *const tuple_2<AggregateOfImplValueType, MapImplNullability>:
        Get_2<*const T, N, AggregateOfImplValueType, MapImplNullability>,
    AccessBase: GetAlt_18<
            ElementOfImplCorpusType,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
            UnionElementOfImplCorpusTypeTuple0,
            N,
            U,
            *const ImplElementOfImplCorpusTypeTuple,
        >,
{
    #[inline(always)]
    unsafe fn call(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        VariantOfImplValidateCorpusValueClosureNumType::call::<T, U, N>(ret, this, i)
    }
}
