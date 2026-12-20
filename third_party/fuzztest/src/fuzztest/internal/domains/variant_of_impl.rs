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

use crate::include::v8_maybe::Destroy;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::{bernoulli, uniform_bit_gen_ref};
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::list::list;
use crate::lib::memory::allocator;
use crate::lib::optional::{
    NULLOPT, OptionalElementOfImplCorpusTypeTuple, OptionalElementOfImplCorpusTypeTuple_2,
    OptionalElementOfImplCorpusTypeVariantTuple, OptionalElementOfImplCorpusTypeVariantU32,
    OptionalElementOfImplCorpusTypeVariantVariant, OptionalElementOfImplCorpusTypeVariant_2,
    OptionalElementOfImplCorpusTypeVariant_4, OptionalMoveBaseElementOfImplCorpusTypeVariant,
    OptionalTupleVariantVariant, optional, optional_2,
};
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleElementOfImplU32, TupleList, TupleListList, get_copy_0_tuple_2, get_copy_1_tuple_2, get_copy_2_3,
    get_copy_u32_0, get_copy_u32_1, get_mut_0_2, get_mut_1_2, get_mut_2, get_mut_u32_in_range_impl_0,
    get_mut_u32_in_range_impl_1, tuple, tuple_1_4,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::in_place_t;
use crate::lib::variant::{
    AccessBase, CopyAssignmentArrayType, CopyAssignmentElementOfImplCorpusType, GetAlt, GetAltDuration,
    UnionElementOfImplCorpusTypeList, UnionElementOfImplCorpusTypeU32, UnionGenericKind, UnionTriviallyAvailable,
    UnionTriviallyAvailable_2, UnionTupleVariant, VariantElementOfImplCorpusType, VariantNumType, __copy_assignment,
    __copy_constructor_2, __impl, __traits_2, __union, __variant, get, get_2, get_mut, get_mut_variant_0,
    get_mut_variant_1, variant_2, variant_3,
};
use crate::lib::vector::vector;
use crate::src::copies::lib::utility::{IN_PLACE_INDEX_0, IN_PLACE_INDEX_1, IN_PLACE_INDEX_2};
use crate::src::heap::memory_pool::ConstructMove;
use crate::src::wasm::value_type::{GenericKind, ValueType};
use crate::test_::unittests::copies::lib::tuple::{
    TupleElementOfImplCorpusTypeTuple, TupleElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeVariantVariant,
    TupleNumTypeAggregateOfImpl, get_copy_constructor_of_closure_0_num_type,
    get_copy_constructor_of_closure_1_num_type, get_mut_constructor_of_closure_0_num_type,
    get_mut_constructor_of_closure_1_num_type,
};
use crate::test_::unittests::copies::lib::variant::get_tuple;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::type_support;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplGenericKind;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, NumType, RefType, StructType, ValType,
};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{aggregate_of_impl, container_of_impl, one_of_impl};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplConstructorOfClosure, AggregateOfImplFieldType, AggregateOfImplValType, AggregateOfImplYes,
    AggregateOfImpl_2, FromValueValue, Init, Mutate, ValidateCorpusValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    GetValue, ParseCorpus, SerializeCorpus,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBaseFunctionTypeVariant, DomainBaseGenericKind, DomainBaseNumType, DomainBaseU32InRangeImpl, FromValueI32,
    FromValueWithValueWasmOpcode, ValidateCorpusValueElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::ParseCorpus_5;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{MapImplNumTypeVariant, MapImplSharedFlag};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers::{
    parse_with_domain_variant, parse_with_domain_variant_2, serialize_with_domain_variant,
    serialize_with_domain_variant_2,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    Call_3, Call_4, Call_5, Call_6, Call_8, switch, switch_2, switch_3,
};
use crate::third_party::fuzztest::src::fuzztest::internal::printer::{GetPrinter_2, GetPrinter_3};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::status::prefix;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{VariantPrinter, reconstruct_in_place};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImplGenericKind {
    pub base: DomainBaseGenericKind,
    pub inner: TupleElementOfImplU32<ElementOfImplGenericKind>,
}

impl VariantOfImplGenericKind {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBaseGenericKind) =
            DomainBaseGenericKind::new_copy_domain_base_2(other as *const DomainBaseGenericKind);
        TupleElementOfImplU32::<ElementOfImplGenericKind>::construct_copy(
            &raw mut (*this).inner,
            &raw const (*other).inner,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        *(this as *mut DomainBaseGenericKind) = DomainBaseGenericKind::new_move(other as *mut DomainBaseGenericKind);
        TupleElementOfImplU32::<ElementOfImplGenericKind>::construct_move(
            &raw mut (*this).inner,
            &raw mut (*other).inner,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleElementOfImplU32::<ElementOfImplGenericKind>::destroy(&raw mut (*this).inner);
        DomainBaseGenericKind::destroy(this as *mut DomainBaseGenericKind);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: in_place_t,
        inner: *mut ElementOfImplGenericKind,
        inner_2: *mut InRangeImpl<u32>,
    ) {
        *(this as *mut DomainBaseGenericKind) = DomainBaseGenericKind::new();
        TupleElementOfImplU32::<ElementOfImplGenericKind>::construct(&raw mut (*this).inner, inner, inner_2);
    }

    #[inline]
    pub unsafe fn init(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32> {
        let mut seed = DomainBaseGenericKind::maybe_get_random_seed_bit_gen_ref_2::<
            OptionalElementOfImplCorpusTypeVariantU32,
        >(this as *mut DomainBaseGenericKind, prng);
        if OptionalElementOfImplCorpusTypeVariantU32::to_bool_2(&raw const seed) {
            return *OptionalElementOfImplCorpusTypeVariantU32::deref_mut_2(&raw mut seed);
        }
        switch_3::<
            VariantOfImplInitClosure<Self>,
            variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
            2,
        >(
            uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(&raw mut prng, 0, 2),
            VariantOfImplInitClosure::<Self> { this_: this, prng: &raw mut prng },
        )
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Flip a coin to choose between generating a value of an alternative type
        // and mutating the value of the current type. Assign more weight to the
        // mutating case in order to explore more on a given type before we start
        // from scratch again.
        if bernoulli(&raw mut prng, 0.2) {
            reconstruct_in_place::<variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>(
                val,
                Self::init(this, prng),
            );
        } else {
            switch::<VariantOfImplMutateClosureGenericKind, 2>(
                (*val).index(),
                VariantOfImplMutateClosureGenericKind {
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
    pub unsafe fn get_printer(this: *const Self) -> VariantPrinter<TupleElementOfImplU32<ElementOfImplGenericKind>> {
        VariantPrinter::<TupleElementOfImplU32<ElementOfImplGenericKind>> { inner: &raw const (*this).inner }
    }

    #[inline]
    pub unsafe fn get_value(
        this: *const Self,
        v: *const variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
    ) -> variant_2<__traits_2<GenericKind, u32>, UnionGenericKind> {
        switch_3::<VariantOfImplGetValueClosureGenericKind, variant_2<__traits_2<GenericKind, u32>, UnionGenericKind>, 2>(
            (*v).index(),
            VariantOfImplGetValueClosureGenericKind { this_: this, v },
        )
    }

    #[inline]
    pub unsafe fn from_value(
        this: *const Self,
        v: *const variant_2<__traits_2<GenericKind, u32>, UnionGenericKind>,
    ) -> OptionalElementOfImplCorpusTypeVariantU32 {
        switch_3::<VariantOfImplFromValueClosure<Self>, OptionalElementOfImplCorpusTypeVariantU32, 2>(
            (*v).index(),
            VariantOfImplFromValueClosure::<Self, variant_2<__traits_2<GenericKind, u32>, UnionGenericKind>> {
                this_: this,
                v,
            },
        )
    }

    #[inline]
    pub unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> OptionalElementOfImplCorpusTypeVariantU32 {
        parse_with_domain_variant::<
            TupleElementOfImplU32<ElementOfImplGenericKind>,
            OptionalElementOfImplCorpusTypeVariantU32,
            2,
        >(&raw const (*this).inner, obj)
    }

    #[inline]
    pub unsafe fn serialize_corpus(
        ret: *mut IRObject,
        this: *const Self,
        v: *const variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
    ) {
        serialize_with_domain_variant_2::<
            TupleElementOfImplU32<ElementOfImplGenericKind>,
            ElementOfImplCorpusType,
            u32,
            UnionElementOfImplCorpusTypeU32,
        >(ret, &raw const (*this).inner, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
    ) {
        switch_2::<Status, VariantOfImplValidateCorpusValueClosureGenericKind, 2>(
            ret,
            (*corpus_value).index(),
            VariantOfImplValidateCorpusValueClosureGenericKind { this_: this, corpus_value },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImplFunctionType {
    pub base: DomainBaseFunctionTypeVariant,
    pub inner: tuple<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>,
}

impl VariantOfImplFunctionType {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBaseFunctionTypeVariant) =
            DomainBaseFunctionTypeVariant::new_copy_domain_base(other as *const DomainBaseFunctionTypeVariant);
        tuple::<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>::construct_copy(
            &raw mut (*this).inner,
            &raw const (*other).inner,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        *(this as *mut DomainBaseFunctionTypeVariant) =
            DomainBaseFunctionTypeVariant::new_move(other as *mut DomainBaseFunctionTypeVariant);
        tuple::<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>::construct_move(
            &raw mut (*this).inner,
            &raw mut (*other).inner,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        tuple::<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>::destroy_struct_type(
            &raw mut (*this).inner,
        );
        DomainBaseFunctionTypeVariant::destroy_2(this as *mut DomainBaseFunctionTypeVariant);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: in_place_t,
        inner: *mut AggregateOfImplValType,
        inner_2: *mut AggregateOfImplFieldType,
        inner_3: *mut AggregateOfImplYes,
    ) {
        *(this as *mut DomainBaseFunctionTypeVariant) = DomainBaseFunctionTypeVariant::new();
        tuple::<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>::construct_with_3_u::<
            *mut AggregateOfImplValType,
            *mut AggregateOfImplFieldType,
            AggregateOfImplValType,
        >(&raw mut (*this).inner, inner, inner_2, inner_3);
    }

    #[inline]
    pub unsafe fn init(ret: *mut VariantElementOfImplCorpusType, this: *mut Self, mut prng: BitGenRef) {
        {
            rt::object!(
                OptionalElementOfImplCorpusTypeVariantVariant,
                seed = DomainBaseFunctionTypeVariant::maybe_get_random_seed_function_type(
                    this as *mut DomainBaseFunctionTypeVariant,
                    prng
                )
            );
            if OptionalElementOfImplCorpusTypeVariantVariant::to_bool_2(seed) {
                VariantElementOfImplCorpusType::construct_copy(
                    ret,
                    OptionalElementOfImplCorpusTypeVariantVariant::deref_mut_2(seed),
                );
                return;
            }
        }
        switch_2::<VariantElementOfImplCorpusType, VariantOfImplInitClosure<Self>, 3>(
            ret,
            uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(&raw mut prng, 0, 3),
            VariantOfImplInitClosure::<Self> { this_: this, prng: &raw mut prng },
        );
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut VariantElementOfImplCorpusType,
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
                rt::temp!(t, VariantElementOfImplCorpusType);
                Self::init(t.p(), this, prng);
                type_support::reconstruct_in_place(val, t.live());
            }
        } else {
            switch::<VariantOfImplMutateClosure<Self, VariantElementOfImplCorpusType>, 3>(
                VariantElementOfImplCorpusType::index(val),
                VariantOfImplMutateClosure::<Self, VariantElementOfImplCorpusType> {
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
    pub unsafe fn get_printer(
        this: *const Self,
    ) -> VariantPrinter<tuple<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>> {
        VariantPrinter::<tuple<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>> {
            inner: &raw const (*this).inner,
        }
    }

    #[inline]
    pub unsafe fn get_value(
        ret: *mut variant_3<8, CopyAssignmentArrayType>,
        this: *const Self,
        v: *const VariantElementOfImplCorpusType,
    ) {
        switch_2::<
            variant_3<8, CopyAssignmentArrayType>,
            VariantOfImplGetValueClosure<Self, VariantElementOfImplCorpusType>,
            3,
        >(
            ret,
            VariantElementOfImplCorpusType::index(v),
            VariantOfImplGetValueClosure::<Self, VariantElementOfImplCorpusType> { this_: this, v },
        );
    }

    #[inline]
    pub unsafe fn from_value(
        ret: *mut OptionalElementOfImplCorpusTypeVariantVariant,
        this: *const Self,
        v: *const variant_3<8, CopyAssignmentArrayType>,
    ) {
        switch_2::<
            OptionalElementOfImplCorpusTypeVariantVariant,
            VariantOfImplFromValueClosure<Self, variant_3<8, CopyAssignmentArrayType>>,
            3,
        >(
            ret,
            variant_3::<8, CopyAssignmentArrayType>::index(v),
            VariantOfImplFromValueClosure::<Self, variant_3<8, CopyAssignmentArrayType>> { this_: this, v },
        );
    }

    #[inline]
    pub unsafe fn parse_corpus(
        ret: *mut OptionalElementOfImplCorpusTypeVariantVariant,
        this: *const Self,
        obj: *const IRObject,
    ) {
        parse_with_domain_variant_2::<
            VariantElementOfImplCorpusType,
            tuple<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>,
            3,
        >(ret, &raw const (*this).inner, obj);
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const VariantElementOfImplCorpusType) {
        serialize_with_domain_variant::<
            tuple<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>,
            VariantElementOfImplCorpusType,
            3,
        >(ret, &raw const (*this).inner, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const VariantElementOfImplCorpusType,
    ) {
        switch_2::<Status, VariantOfImplValidateCorpusValueClosure<Self, VariantElementOfImplCorpusType>, 3>(
            ret,
            VariantElementOfImplCorpusType::index(corpus_value),
            VariantOfImplValidateCorpusValueClosure::<Self, VariantElementOfImplCorpusType> {
                this_: this,
                corpus_value,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImplNumType {
    pub base: DomainBaseNumType,
    pub inner: TupleNumTypeAggregateOfImpl,
}

impl VariantOfImplNumType {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBaseNumType) =
            DomainBaseNumType::new_copy_domain_base_3(other as *const DomainBaseNumType);
        TupleNumTypeAggregateOfImpl::construct_copy(&raw mut (*this).inner, &raw const (*other).inner);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        *(this as *mut DomainBaseNumType) = DomainBaseNumType::new_move(other as *mut DomainBaseNumType);
        TupleNumTypeAggregateOfImpl::construct_move(&raw mut (*this).inner, &raw mut (*other).inner);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleNumTypeAggregateOfImpl::destroy(&raw mut (*this).inner);
        DomainBaseNumType::destroy(this as *mut DomainBaseNumType);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: in_place_t,
        inner: *mut AggregateOfImpl_2,
        inner_2: *mut MapImplSharedFlag,
    ) {
        *(this as *mut DomainBaseNumType) = DomainBaseNumType::new();
        TupleNumTypeAggregateOfImpl::construct(&raw mut (*this).inner, inner, inner_2);
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> variant_3<8, CopyAssignmentElementOfImplCorpusType> {
        let mut seed = DomainBaseNumType::maybe_get_random_seed_bit_gen_ref_6(this as *mut DomainBaseNumType, prng);
        if optional_2::<
            variant_3<8, CopyAssignmentElementOfImplCorpusType>,
            OptionalMoveBaseElementOfImplCorpusTypeVariant,
        >::to_bool(&raw const seed)
        {
            return *optional_2::<
                variant_3<8, CopyAssignmentElementOfImplCorpusType>,
                OptionalMoveBaseElementOfImplCorpusTypeVariant,
            >::deref_mut_2(&raw mut seed);
        }
        switch_3::<VariantOfImplInitClosure<Self>, variant_3<8, CopyAssignmentElementOfImplCorpusType>, 2>(
            uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(&raw mut prng, 0, 2),
            VariantOfImplInitClosure::<Self> { this_: this, prng: &raw mut prng },
        )
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut variant_3<8, CopyAssignmentElementOfImplCorpusType>,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Flip a coin to choose between generating a value of an alternative type
        // and mutating the value of the current type. Assign more weight to the
        // mutating case in order to explore more on a given type before we start
        // from scratch again.
        if bernoulli(&raw mut prng, 0.2) {
            reconstruct_in_place::<variant_3<8, CopyAssignmentElementOfImplCorpusType>>(val, Self::init(this, prng));
        } else {
            switch::<VariantOfImplMutateClosure<Self>, 2>(
                variant_3::<8, CopyAssignmentElementOfImplCorpusType>::index(val),
                VariantOfImplMutateClosure::<Self, variant_3<8, CopyAssignmentElementOfImplCorpusType>> {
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
    pub unsafe fn get_printer(this: *const Self) -> VariantPrinter<TupleNumTypeAggregateOfImpl> {
        VariantPrinter::<TupleNumTypeAggregateOfImpl> { inner: &raw const (*this).inner }
    }

    #[inline]
    pub unsafe fn get_value(
        this: *const Self,
        v: *const variant_3<8, CopyAssignmentElementOfImplCorpusType>,
    ) -> VariantNumType {
        switch_3::<VariantOfImplGetValueClosure<Self>, VariantNumType, 2>(
            variant_3::<8, CopyAssignmentElementOfImplCorpusType>::index(v),
            VariantOfImplGetValueClosure::<Self, variant_3<8, CopyAssignmentElementOfImplCorpusType>> {
                this_: this,
                v,
            },
        )
    }

    #[inline]
    pub unsafe fn from_value(
        this: *const Self,
        v: *const VariantNumType,
    ) -> optional_2<variant_3<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant>
    {
        switch_3::<
            VariantOfImplFromValueClosure<Self, VariantNumType>,
            optional_2<
                variant_3<8, CopyAssignmentElementOfImplCorpusType>,
                OptionalMoveBaseElementOfImplCorpusTypeVariant,
            >,
            2,
        >(VariantNumType::index(v), VariantOfImplFromValueClosure::<Self, VariantNumType> { this_: this, v })
    }

    #[inline]
    pub unsafe fn parse_corpus(
        this: *const Self,
        obj: *const IRObject,
    ) -> optional_2<variant_3<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant>
    {
        parse_with_domain_variant::<
            TupleNumTypeAggregateOfImpl,
            optional_2<
                variant_3<8, CopyAssignmentElementOfImplCorpusType>,
                OptionalMoveBaseElementOfImplCorpusTypeVariant,
            >,
            2,
        >(&raw const (*this).inner, obj)
    }

    #[inline]
    pub unsafe fn serialize_corpus(
        ret: *mut IRObject,
        this: *const Self,
        v: *const variant_3<8, CopyAssignmentElementOfImplCorpusType>,
    ) {
        serialize_with_domain_variant::<
            TupleNumTypeAggregateOfImpl,
            variant_3<8, CopyAssignmentElementOfImplCorpusType>,
            2,
        >(ret, &raw const (*this).inner, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const variant_3<8, CopyAssignmentElementOfImplCorpusType>,
    ) {
        switch_2::<Status, VariantOfImplValidateCorpusValueClosure<Self>, 2>(
            ret,
            variant_3::<8, CopyAssignmentElementOfImplCorpusType>::index(corpus_value),
            VariantOfImplValidateCorpusValueClosure::<Self, variant_3<8, CopyAssignmentElementOfImplCorpusType>> {
                this_: this,
                corpus_value,
            },
        );
    }
}

rt::forward!(VariantOfImplGenericKind as ConstructMove<*const VariantOfImplGenericKind, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);
rt::forward!(VariantOfImplGenericKind as ConstructMove<*mut VariantOfImplGenericKind, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
rt::forward!(VariantOfImplGenericKind as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
rt::forward!(VariantOfImplFunctionType as ConstructMove<*const VariantOfImplFunctionType, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);
rt::forward!(VariantOfImplFunctionType as ConstructMove<*mut VariantOfImplFunctionType, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
rt::forward!(VariantOfImplFunctionType as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
rt::forward!(VariantOfImplNumType as ConstructMove<*const VariantOfImplNumType, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);
rt::forward!(VariantOfImplNumType as ConstructMove<*mut VariantOfImplNumType, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
rt::forward!(VariantOfImplNumType as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImplInitClosure<T> {
    pub this_: *mut T,
    pub prng: *mut BitGenRef,
}

impl VariantOfImplInitClosure<VariantOfImplGenericKind> {
    #[inline]
    pub unsafe fn call_generic_kind(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32> {
        variant_2::<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>::new_in_place_index_t(
            IN_PLACE_INDEX_0,
            ElementOfImplGenericKind::init(
                get_mut_u32_in_range_impl_0::<ElementOfImplGenericKind>(&raw mut (*(*this).this_).inner),
                *(*this).prng,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_generic_kind_2(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32> {
        variant_2::<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>::new_in_place_index_t_1(
            IN_PLACE_INDEX_1,
            InRangeImpl::<u32>::init(
                get_mut_u32_in_range_impl_1::<ElementOfImplGenericKind>(&raw mut (*(*this).this_).inner),
                *(*this).prng,
            ),
        )
    }
}

impl VariantOfImplInitClosure<VariantOfImplFunctionType> {
    #[inline]
    pub unsafe fn call_function_type(
        ret: *mut VariantElementOfImplCorpusType,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        {
            rt::temp!(
                t,
                TupleListList<
                    list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
                >
            );
            AggregateOfImplValType::init_bit_gen_ref(
                t.p(),
                get_mut_0_2::<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>(
                    &raw mut (*(*this).this_).inner,
                ),
                *(*this).prng,
            );
            VariantElementOfImplCorpusType::construct_0(ret, IN_PLACE_INDEX_0, t.live());
        }
    }

    #[inline]
    pub unsafe fn call_function_type_2(
        ret: *mut VariantElementOfImplCorpusType,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        {
            rt::temp!(
                t,
                TupleList<
                    list<
                        TupleElementOfImplCorpusTypeVariantVariant,
                        allocator<TupleElementOfImplCorpusTypeVariantVariant>,
                    >,
                >
            );
            AggregateOfImplFieldType::init(
                t.p(),
                get_mut_1_2::<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>(
                    &raw mut (*(*this).this_).inner,
                ),
                *(*this).prng,
            );
            VariantElementOfImplCorpusType::construct_1(ret, IN_PLACE_INDEX_1, t.live());
        }
    }

    #[inline]
    pub unsafe fn call_function_type_3(
        ret: *mut VariantElementOfImplCorpusType,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        *ret = VariantElementOfImplCorpusType::new_in_place_index_t_2(
            IN_PLACE_INDEX_2,
            &mut AggregateOfImplYes::init(
                get_mut_2::<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes, 2, 3256>(
                    &raw mut (*(*this).this_).inner,
                ),
                *(*this).prng,
            ),
        );
    }
}

impl VariantOfImplInitClosure<VariantOfImplNumType> {
    #[inline]
    pub unsafe fn call_num_type(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> variant_3<8, CopyAssignmentElementOfImplCorpusType> {
        variant_3::<8, CopyAssignmentElementOfImplCorpusType>::new_in_place_index_t::<tuple_1_4, tuple_1_4>(
            IN_PLACE_INDEX_0,
            AggregateOfImpl_2::init(
                get_mut_constructor_of_closure_0_num_type(&raw mut (*(*this).this_).inner),
                *(*this).prng,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_num_type_2(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> variant_3<8, CopyAssignmentElementOfImplCorpusType> {
        variant_3::<8, CopyAssignmentElementOfImplCorpusType>::new_in_place_index_t_element_of_impl_corpus_type_variant(
            IN_PLACE_INDEX_1,
            &mut MapImplSharedFlag::init(
                get_mut_constructor_of_closure_1_num_type(&raw mut (*(*this).this_).inner),
                *(*this).prng,
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImplMutateClosure<
    T,
    U = variant_3<
        8,
        __copy_assignment<
            __traits_2<
                tuple_1_4,
                tuple<
                    variant_2<__traits_2<ElementOfImplCorpusType, u32>, __union<0, ElementOfImplCorpusType, u32, 1, 2>>,
                    ElementOfImplCorpusType,
                    ElementOfImplCorpusType,
                >,
            >,
            __copy_constructor_2<
                __traits_2<
                    tuple_1_4,
                    tuple<
                        variant_2<
                            __traits_2<ElementOfImplCorpusType, u32>,
                            __union<0, ElementOfImplCorpusType, u32, 1, 2>,
                        >,
                        ElementOfImplCorpusType,
                        ElementOfImplCorpusType,
                    >,
                >,
                UnionTriviallyAvailable<
                    UnionTriviallyAvailable_2<
                        1,
                        tuple<
                            variant_2<
                                __traits_2<ElementOfImplCorpusType, u32>,
                                __union<0, ElementOfImplCorpusType, u32, 1, 2>,
                            >,
                            ElementOfImplCorpusType,
                            ElementOfImplCorpusType,
                        >,
                        2,
                    >,
                    0,
                    tuple_1_4,
                >,
            >,
        >,
    >,
> {
    pub this_: *mut T,
    pub val: *mut U,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

impl VariantOfImplMutateClosureGenericKind {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        ElementOfImplGenericKind::mutate(
            get_mut_u32_in_range_impl_0::<ElementOfImplGenericKind>(&raw mut (*(*this).this_).inner),
            get_mut_variant_0::<ElementOfImplCorpusType, u32, UnionElementOfImplCorpusTypeU32>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_generic_kind(this: *const Self, i: integral_constant<usize>) {
        InRangeImpl::<u32>::mutate(
            get_mut_u32_in_range_impl_1::<ElementOfImplGenericKind>(&raw mut (*(*this).this_).inner),
            get_mut_variant_1::<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32, u32, ()>(
                (*this).val,
            ),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl VariantOfImplMutateClosure<VariantOfImplFunctionType, VariantElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        AggregateOfImplValType::mutate::<
            list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
            list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
        >(
            get_mut_0_2::<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>(
                &raw mut (*(*this).this_).inner,
            ),
            get_mut::<
                VariantElementOfImplCorpusType,
                TupleListList<
                    list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
                >,
                0,
                UnionElementOfImplCorpusTypeList,
                *mut UnionElementOfImplCorpusTypeList,
                (),
            >((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_function_type(this: *const Self, i: integral_constant<usize>) {
        AggregateOfImplFieldType::mutate::<
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
        >(
            get_mut_1_2::<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>(
                &raw mut (*(*this).this_).inner,
            ),
            get_mut::<
                VariantElementOfImplCorpusType,
                TupleList<
                    list<
                        TupleElementOfImplCorpusTypeVariantVariant,
                        allocator<TupleElementOfImplCorpusTypeVariantVariant>,
                    >,
                >,
                1,
                UnionElementOfImplCorpusTypeList,
                *mut UnionElementOfImplCorpusTypeList,
                *mut UnionTupleVariant,
            >((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_function_type_2(this: *const Self, i: integral_constant<usize>) {
        AggregateOfImplYes::mutate::<TupleElementOfImplCorpusTypeVariantVariant>(
            get_mut_2::<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes, 2, 3256>(
                &raw mut (*(*this).this_).inner,
            ),
            get_tuple((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl VariantOfImplMutateClosure<VariantOfImplNumType> {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy, const N: usize, W: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        T: Mutate<U, V, (), (), (), false>,
        *mut TupleNumTypeAggregateOfImpl: Get<T, N>,
        __variant: GetAltDuration<
                variant_3<8, CopyAssignmentElementOfImplCorpusType>,
                N,
                U,
                *mut variant_3<8, CopyAssignmentElementOfImplCorpusType>,
                W,
                (),
                (),
                (),
            >,
    {
        <T as Mutate<U, V, (), (), (), false>>::mutate(
            <*mut TupleNumTypeAggregateOfImpl as Get<T, N>>::get(&raw mut (*(*this).this_).inner),
            get_mut::<variant_3<8, CopyAssignmentElementOfImplCorpusType>, U, N, W, (), ()>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImplGetValueClosure<
    T,
    U = variant_3<
        8,
        __copy_assignment<
            __traits_2<
                tuple_1_4,
                tuple<
                    variant_2<__traits_2<ElementOfImplCorpusType, u32>, __union<0, ElementOfImplCorpusType, u32, 1, 2>>,
                    ElementOfImplCorpusType,
                    ElementOfImplCorpusType,
                >,
            >,
            __copy_constructor_2<
                __traits_2<
                    tuple_1_4,
                    tuple<
                        variant_2<
                            __traits_2<ElementOfImplCorpusType, u32>,
                            __union<0, ElementOfImplCorpusType, u32, 1, 2>,
                        >,
                        ElementOfImplCorpusType,
                        ElementOfImplCorpusType,
                    >,
                >,
                UnionTriviallyAvailable<
                    UnionTriviallyAvailable_2<
                        1,
                        tuple<
                            variant_2<
                                __traits_2<ElementOfImplCorpusType, u32>,
                                __union<0, ElementOfImplCorpusType, u32, 1, 2>,
                            >,
                            ElementOfImplCorpusType,
                            ElementOfImplCorpusType,
                        >,
                        2,
                    >,
                    0,
                    tuple_1_4,
                >,
            >,
        >,
    >,
> {
    pub this_: *const T,
    pub v: *const U,
}

impl VariantOfImplGetValueClosureGenericKind {
    #[inline]
    pub unsafe fn call_generic_kind(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> variant_2<__traits_2<GenericKind, u32>, UnionGenericKind> {
        variant_2::<__traits_2<GenericKind, u32>, UnionGenericKind>::new_in_place_index_t(
            IN_PLACE_INDEX_0,
            ElementOfImplGenericKind::get_value(
                get_copy_u32_0::<ElementOfImplGenericKind>(&raw const (*(*this).this_).inner),
                *get_2::<
                    __traits_2<ElementOfImplCorpusType, u32>,
                    UnionElementOfImplCorpusTypeU32,
                    ElementOfImplCorpusType,
                    0,
                >((*this).v),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_generic_kind_2(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> variant_2<__traits_2<GenericKind, u32>, UnionGenericKind> {
        variant_2::<__traits_2<GenericKind, u32>, UnionGenericKind>::new_in_place_index_t_1(
            IN_PLACE_INDEX_1,
            DomainBaseU32InRangeImpl::get_value(
                get_copy_u32_1::<ElementOfImplGenericKind>(&raw const (*(*this).this_).inner)
                    as *const DomainBaseU32InRangeImpl,
                *get_2::<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32, u32, 1>((*this).v),
            ),
        )
    }
}

impl VariantOfImplGetValueClosure<VariantOfImplFunctionType, VariantElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn call_function_type(
        ret: *mut variant_3<8, CopyAssignmentArrayType>,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        *ret = {
            rt::temp!(t, FunctionType);
            AggregateOfImplValType::get_value(
                t.p(),
                get_copy_0_tuple_2::<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>(
                    &raw const (*(*this).this_).inner,
                ),
                get::<
                    VariantElementOfImplCorpusType,
                    TupleListList<
                        list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
                    >,
                    0,
                >((*this).v),
            );
            variant_3::<8, CopyAssignmentArrayType>::new_in_place_index_t::<*mut FunctionType, FunctionType>(
                IN_PLACE_INDEX_0,
                t.live(),
            )
        };
    }

    #[inline]
    pub unsafe fn call_function_type_2(
        ret: *mut variant_3<8, CopyAssignmentArrayType>,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        *ret = {
            rt::temp!(t, StructType);
            AggregateOfImplFieldType::get_value::<(), ()>(
                t.p(),
                get_copy_1_tuple_2::<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>(
                    &raw const (*(*this).this_).inner,
                ),
                get::<
                    VariantElementOfImplCorpusType,
                    TupleList<
                        list<
                            TupleElementOfImplCorpusTypeVariantVariant,
                            allocator<TupleElementOfImplCorpusTypeVariantVariant>,
                        >,
                    >,
                    1,
                >((*this).v),
            );
            variant_3::<8, CopyAssignmentArrayType>::new_in_place_index_t_1::<*mut StructType, StructType>(
                IN_PLACE_INDEX_1,
                t.live(),
            )
        };
    }

    #[inline]
    pub unsafe fn call_function_type_3(
        ret: *mut variant_3<8, CopyAssignmentArrayType>,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        *ret = variant_3::<8, CopyAssignmentArrayType>::new_in_place_index_t_2(
            IN_PLACE_INDEX_2,
            &mut AggregateOfImplYes::get_value_tuple(
                get_copy_2_3::<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes, 3256>(
                    &raw const (*(*this).this_).inner,
                ),
                get::<VariantElementOfImplCorpusType, TupleElementOfImplCorpusTypeTuple, 2>((*this).v),
            ),
        );
    }
}

impl VariantOfImplGetValueClosure<VariantOfImplNumType> {
    #[inline]
    pub unsafe fn call_num_type(this: *const Self, i: integral_constant<usize>) -> VariantNumType {
        VariantNumType::new_in_place_index_t::<NumType, NumType>(
            IN_PLACE_INDEX_0,
            AggregateOfImpl_2::get_value_tuple(
                get_copy_constructor_of_closure_0_num_type(&raw const (*(*this).this_).inner),
                get::<variant_3<8, CopyAssignmentElementOfImplCorpusType>, tuple_1_4, 0>((*this).v),
            ),
        )
    }

    #[inline]
    pub unsafe fn call_num_type_2(this: *const Self, i: integral_constant<usize>) -> VariantNumType {
        VariantNumType::new_in_place_index_t_ref_type(
            IN_PLACE_INDEX_1,
            &mut MapImplSharedFlag::get_value(
                get_copy_constructor_of_closure_1_num_type(&raw const (*(*this).this_).inner),
                get::<
                    variant_3<8, CopyAssignmentElementOfImplCorpusType>,
                    crate::lib::tuple::TupleElementOfImplCorpusTypeVariant,
                    1,
                >((*this).v),
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImplFromValueClosure<
    T,
    T_2 = variant_2<__traits_2<GenericKind, u32>, __union<0, GenericKind, u32, 1, 2>>,
> {
    pub this_: *const T,
    pub v: *const T_2,
}

impl VariantOfImplFromValueClosure<VariantOfImplGenericKind> {
    #[inline]
    pub unsafe fn call_generic_kind(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> OptionalElementOfImplCorpusTypeVariantU32 {
        let mut inner_value = ElementOfImplGenericKind::from_value(
            get_copy_u32_0::<ElementOfImplGenericKind>(&raw const (*(*this).this_).inner),
            *get_2::<__traits_2<GenericKind, u32>, UnionGenericKind, GenericKind, 0>((*this).v),
        );
        if inner_value.to_bool() {
            OptionalElementOfImplCorpusTypeVariantU32::from_v(variant_2::<
                __traits_2<ElementOfImplCorpusType, u32>,
                UnionElementOfImplCorpusTypeU32,
            >::new_in_place_index_t(
                IN_PLACE_INDEX_0,
                *optional::<usize>::deref_move(&raw mut inner_value),
            ))
        } else {
            OptionalElementOfImplCorpusTypeVariantU32::from_nullopt_t(NULLOPT)
        }
    }

    #[inline]
    pub unsafe fn call_generic_kind_2(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> OptionalElementOfImplCorpusTypeVariantU32 {
        let mut inner_value = DomainBaseU32InRangeImpl::from_value(
            get_copy_u32_1::<ElementOfImplGenericKind>(&raw const (*(*this).this_).inner)
                as *const DomainBaseU32InRangeImpl,
            *get_2::<__traits_2<GenericKind, u32>, UnionGenericKind, u32, 1>((*this).v),
        );
        if inner_value.to_bool() {
            OptionalElementOfImplCorpusTypeVariantU32::from_v(variant_2::<
                __traits_2<ElementOfImplCorpusType, u32>,
                UnionElementOfImplCorpusTypeU32,
            >::new_in_place_index_t_1(
                IN_PLACE_INDEX_1,
                *optional::<u32>::deref_move(&raw mut inner_value),
            ))
        } else {
            OptionalElementOfImplCorpusTypeVariantU32::from_nullopt_t(NULLOPT)
        }
    }
}

impl VariantOfImplFromValueClosure<VariantOfImplFunctionType, variant_3<8, CopyAssignmentArrayType>> {
    #[inline]
    pub unsafe fn call_function_type(
        ret: *mut OptionalElementOfImplCorpusTypeVariantVariant,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        let mut inner_value = rt::room!(OptionalElementOfImplCorpusTypeVariant_2);
        AggregateOfImplValType::from_value::<vector<ValType, allocator<ValType>>, MapImplNumTypeVariant>(
            &raw mut inner_value,
            get_copy_0_tuple_2::<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>(
                &raw const (*(*this).this_).inner,
            ),
            get::<variant_3<8, CopyAssignmentArrayType>, FunctionType, 0>((*this).v),
        );
        let _inner_value = rt::guard(&raw mut inner_value);
        if OptionalElementOfImplCorpusTypeVariant_2::to_bool(&raw const inner_value) {
            {
                rt::temp!(t, VariantElementOfImplCorpusType);
                VariantElementOfImplCorpusType::construct_0(
                    t.p(),
                    IN_PLACE_INDEX_0,
                    OptionalElementOfImplCorpusTypeVariant_2::deref_move(&raw mut inner_value),
                );
                OptionalElementOfImplCorpusTypeVariantVariant::construct_from_v(ret, t.live());
            }
        } else {
            *ret = OptionalElementOfImplCorpusTypeVariantVariant::from_nullopt_t(NULLOPT);
        }
    }

    #[inline]
    pub unsafe fn call_function_type_2(
        ret: *mut OptionalElementOfImplCorpusTypeVariantVariant,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        let mut inner_value = rt::room!(OptionalTupleVariantVariant);
        AggregateOfImplFieldType::from_value(
            &raw mut inner_value,
            get_copy_1_tuple_2::<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>(
                &raw const (*(*this).this_).inner,
            ),
            get::<variant_3<8, CopyAssignmentArrayType>, StructType, 1>((*this).v),
        );
        let _inner_value = rt::guard(&raw mut inner_value);
        if OptionalTupleVariantVariant::to_bool(&raw const inner_value) {
            {
                rt::temp!(t, VariantElementOfImplCorpusType);
                VariantElementOfImplCorpusType::construct_1(
                    t.p(),
                    IN_PLACE_INDEX_1,
                    OptionalTupleVariantVariant::deref_move(&raw mut inner_value),
                );
                OptionalElementOfImplCorpusTypeVariantVariant::construct_from_v(ret, t.live());
            }
        } else {
            *ret = OptionalElementOfImplCorpusTypeVariantVariant::from_nullopt_t(NULLOPT);
        }
    }

    #[inline]
    pub unsafe fn call_function_type_3(
        ret: *mut OptionalElementOfImplCorpusTypeVariantVariant,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        let mut inner_value = AggregateOfImplYes::from_value_2::<FieldType, OptionalElementOfImplCorpusTypeVariant_4>(
            get_copy_2_3::<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes, 3256>(
                &raw const (*(*this).this_).inner,
            ),
            get::<variant_3<8, CopyAssignmentArrayType>, ArrayType, 2>((*this).v),
        );
        if OptionalElementOfImplCorpusTypeVariantTuple::to_bool_3(&raw const inner_value) {
            OptionalElementOfImplCorpusTypeVariantVariant::construct_from_v(
                ret,
                &mut rt::scoped(VariantElementOfImplCorpusType::new_in_place_index_t_2(
                    IN_PLACE_INDEX_2,
                    OptionalElementOfImplCorpusTypeVariantTuple::deref_move_3(&raw mut inner_value),
                ))
                .0,
            );
        } else {
            *ret = OptionalElementOfImplCorpusTypeVariantVariant::from_nullopt_t(NULLOPT);
        }
    }
}

impl VariantOfImplFromValueClosure<VariantOfImplNumType, VariantNumType> {
    #[inline]
    pub unsafe fn call_num_type(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<variant_3<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant>
    {
        let mut inner_value = AggregateOfImpl_2::from_value_2::<ValueType, optional<usize>>(
            get_copy_constructor_of_closure_0_num_type(&raw const (*(*this).this_).inner),
            get::<VariantNumType, NumType, 0>((*this).v),
        );
        if inner_value.to_bool_2() {
            optional_2::<
                variant_3<8, CopyAssignmentElementOfImplCorpusType>,
                OptionalMoveBaseElementOfImplCorpusTypeVariant,
            >::from_v_3(&mut variant_3::<8, CopyAssignmentElementOfImplCorpusType>::new_in_place_index_t::<
                tuple_1_4,
                tuple_1_4,
            >(
                IN_PLACE_INDEX_0,
                *OptionalElementOfImplCorpusTypeTuple::deref_move_2(&raw mut inner_value),
            ))
        } else {
            optional_2::<
                variant_3<8, CopyAssignmentElementOfImplCorpusType>,
                OptionalMoveBaseElementOfImplCorpusTypeVariant,
            >::from_nullopt_t(NULLOPT)
        }
    }

    #[inline]
    pub unsafe fn call_num_type_2(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> optional_2<variant_3<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant>
    {
        let mut inner_value = MapImplSharedFlag::from_value(
            get_copy_constructor_of_closure_1_num_type(&raw const (*(*this).this_).inner),
            get::<VariantNumType, RefType, 1>((*this).v),
        );
        if OptionalElementOfImplCorpusTypeTuple_2::to_bool(&raw const inner_value) {
            optional_2::<variant_3<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant>::from_v_3(&mut variant_3::<8, CopyAssignmentElementOfImplCorpusType>::new_in_place_index_t_element_of_impl_corpus_type_variant(IN_PLACE_INDEX_1, OptionalElementOfImplCorpusTypeTuple_2::deref_move(&raw mut inner_value)))
        } else {
            optional_2::<
                variant_3<8, CopyAssignmentElementOfImplCorpusType>,
                OptionalMoveBaseElementOfImplCorpusTypeVariant,
            >::from_nullopt_t(NULLOPT)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImplValidateCorpusValueClosure<
    T,
    U = variant_3<
        8,
        __copy_assignment<
            __traits_2<
                tuple_1_4,
                tuple<
                    variant_2<__traits_2<ElementOfImplCorpusType, u32>, __union<0, ElementOfImplCorpusType, u32, 1, 2>>,
                    ElementOfImplCorpusType,
                    ElementOfImplCorpusType,
                >,
            >,
            __copy_constructor_2<
                __traits_2<
                    tuple_1_4,
                    tuple<
                        variant_2<
                            __traits_2<ElementOfImplCorpusType, u32>,
                            __union<0, ElementOfImplCorpusType, u32, 1, 2>,
                        >,
                        ElementOfImplCorpusType,
                        ElementOfImplCorpusType,
                    >,
                >,
                UnionTriviallyAvailable<
                    UnionTriviallyAvailable_2<
                        1,
                        tuple<
                            variant_2<
                                __traits_2<ElementOfImplCorpusType, u32>,
                                __union<0, ElementOfImplCorpusType, u32, 1, 2>,
                            >,
                            ElementOfImplCorpusType,
                            ElementOfImplCorpusType,
                        >,
                        2,
                    >,
                    0,
                    tuple_1_4,
                >,
            >,
        >,
    >,
> {
    pub this_: *const T,
    pub corpus_value: *const U,
}

impl VariantOfImplValidateCorpusValueClosureGenericKind {
    #[inline]
    pub unsafe fn call(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        let mut s = rt::room!(Status);
        ElementOfImplGenericKind::validate_corpus_value(
            &raw mut s,
            get_copy_u32_0::<ElementOfImplGenericKind>(&raw const (*(*this).this_).inner),
            *get_2::<
                __traits_2<ElementOfImplCorpusType, u32>,
                UnionElementOfImplCorpusTypeU32,
                ElementOfImplCorpusType,
                0,
            >((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(ret, &raw const s, string_view::of(c"Invalid value for variant domain"));
    }

    #[inline]
    pub unsafe fn call_generic_kind(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        let mut s = rt::room!(Status);
        InRangeImpl::<u32>::validate_corpus_value(
            &raw mut s,
            get_copy_u32_1::<ElementOfImplGenericKind>(&raw const (*(*this).this_).inner),
            get_2::<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32, u32, 1>(
                (*this).corpus_value,
            ),
        );
        let _s = rt::guard(&raw mut s);
        prefix(ret, &raw const s, string_view::of(c"Invalid value for variant domain"));
    }
}

impl VariantOfImplValidateCorpusValueClosure<VariantOfImplFunctionType, VariantElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn call(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        let mut s = rt::room!(Status);
        AggregateOfImplValType::validate_corpus_value::<
            vector<ValType, allocator<ValType>>,
            MapImplNumTypeVariant,
            list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
            bool,
            optional<bool>,
            (),
        >(
            &raw mut s,
            get_copy_0_tuple_2::<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>(
                &raw const (*(*this).this_).inner,
            ),
            get::<
                VariantElementOfImplCorpusType,
                TupleListList<
                    list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
                >,
                0,
            >((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(ret, &raw const s, string_view::of(c"Invalid value for variant domain"));
    }

    #[inline]
    pub unsafe fn call_function_type(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        let mut s = rt::room!(Status);
        AggregateOfImplFieldType::validate_corpus_value::<
            vector<FieldType, allocator<FieldType>>,
            AggregateOfImplConstructorOfClosure,
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            bool,
            optional<bool>,
            (),
        >(
            &raw mut s,
            get_copy_1_tuple_2::<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>(
                &raw const (*(*this).this_).inner,
            ),
            get::<
                VariantElementOfImplCorpusType,
                TupleList<
                    list<
                        TupleElementOfImplCorpusTypeVariantVariant,
                        allocator<TupleElementOfImplCorpusTypeVariantVariant>,
                    >,
                >,
                1,
            >((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(ret, &raw const s, string_view::of(c"Invalid value for variant domain"));
    }

    #[inline]
    pub unsafe fn call_function_type_2(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        let mut s = rt::room!(Status);
        AggregateOfImplYes::validate_corpus_value_array_type(
            &raw mut s,
            get_copy_2_3::<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes, 3256>(
                &raw const (*(*this).this_).inner,
            ),
            get::<VariantElementOfImplCorpusType, TupleElementOfImplCorpusTypeTuple, 2>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(ret, &raw const s, string_view::of(c"Invalid value for variant domain"));
    }
}

impl VariantOfImplValidateCorpusValueClosure<VariantOfImplNumType> {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, const N: usize>(
        ret: *mut Status,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        T: ValidateCorpusValue<U, (), (), (), (), ()>,
        *const TupleNumTypeAggregateOfImpl: one_of_impl::Get<T, N, AggregateOfImpl_2, MapImplSharedFlag>,
        AccessBase:
            GetAlt<CopyAssignmentElementOfImplCorpusType, N, U, *const __impl<CopyAssignmentElementOfImplCorpusType>>,
    {
        let mut s = rt::room!(Status);
        <T as ValidateCorpusValue<U, (), (), (), (), ()>>::validate_corpus_value(
            &raw mut s,
            <*const TupleNumTypeAggregateOfImpl as one_of_impl::Get<T, N, AggregateOfImpl_2, MapImplSharedFlag>>::get(
                &raw const (*(*this).this_).inner,
            ),
            get::<variant_3<8, CopyAssignmentElementOfImplCorpusType>, U, N>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(ret, &raw const s, string_view::of(c"Invalid value for variant domain"));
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

rt::forward!(VariantOfImplGenericKind as Init<variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>: init(this: *mut Self, prng: BitGenRef) -> variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32> = Self::init);
rt::forward!(VariantOfImplFunctionType as container_of_impl::Init<VariantElementOfImplCorpusType, (), ()>: init(ret: *mut VariantElementOfImplCorpusType, this: *mut Self, prng: BitGenRef) = Self::init);
rt::forward!(VariantOfImplNumType as Init<variant_3<8, CopyAssignmentElementOfImplCorpusType>>: init(this: *mut Self, prng: BitGenRef) -> variant_3<8, CopyAssignmentElementOfImplCorpusType> = Self::init);
rt::forward!(VariantOfImplInitClosure<VariantOfImplGenericKind> as Call_3<variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>, (), (), 0>: call(this: *const Self, i: integral_constant<usize>) -> variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32> = VariantOfImplInitClosure::<VariantOfImplGenericKind>::call_generic_kind);
rt::forward!(VariantOfImplInitClosure<VariantOfImplFunctionType> as Call_8<VariantElementOfImplCorpusType, (), 0, ()>: call(ret: *mut VariantElementOfImplCorpusType, this: *const Self, i: integral_constant<usize>) = VariantOfImplInitClosure::<VariantOfImplFunctionType>::call_function_type);
rt::forward!(VariantOfImplInitClosure<VariantOfImplNumType> as Call_3<variant_3<8, CopyAssignmentElementOfImplCorpusType>, (), (), 0>: call(this: *const Self, i: integral_constant<usize>) -> variant_3<8, CopyAssignmentElementOfImplCorpusType> = VariantOfImplInitClosure::<VariantOfImplNumType>::call_num_type);
rt::forward!(VariantOfImplGenericKind as Mutate<variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>, (), (), (), (), false>: mutate(this: *mut Self, val: *mut variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);
rt::forward!(VariantOfImplFunctionType as Mutate<VariantElementOfImplCorpusType, (), (), (), (), false>: mutate(this: *mut Self, val: *mut VariantElementOfImplCorpusType, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);
rt::forward!(VariantOfImplNumType as Mutate<variant_3<8, CopyAssignmentElementOfImplCorpusType>, (), (), (), (), false>: mutate(this: *mut Self, val: *mut variant_3<8, CopyAssignmentElementOfImplCorpusType>, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);

pub type VariantOfImplMutateClosureGenericKind = VariantOfImplMutateClosure<
    VariantOfImplGenericKind,
    variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

pub trait Get<T, const IP: usize>: Sized {
    unsafe fn get(__t: *mut TupleNumTypeAggregateOfImpl) -> *mut T;
}

rt::forward!(VariantOfImplMutateClosureGenericKind as Call_4<(), (), (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0>: call(this: *const Self, i: integral_constant<usize>) = Self::call);
rt::forward!(VariantOfImplMutateClosure<VariantOfImplFunctionType, VariantElementOfImplCorpusType> as Call_6<(), (), (), (), 0, (), (), (), 0>: call(this: *const Self, i: integral_constant<usize>) = VariantOfImplMutateClosure::<VariantOfImplFunctionType, VariantElementOfImplCorpusType>::call);

impl<T: Copy, U: Copy, V: Copy, const N: usize, W: Copy>
    Call_4<T, U, V, W, 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), N>
    for VariantOfImplMutateClosure<VariantOfImplNumType>
where
    T: Mutate<U, V, (), (), (), false>,
    *mut TupleNumTypeAggregateOfImpl: Get<T, N>,
    __variant: GetAltDuration<
            variant_3<8, CopyAssignmentElementOfImplCorpusType>,
            N,
            U,
            *mut variant_3<8, CopyAssignmentElementOfImplCorpusType>,
            W,
            (),
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        <VariantOfImplMutateClosure<VariantOfImplNumType>>::call::<T, U, V, N, W>(this, i)
    }
}

rt::forward!(VariantOfImplGenericKind as GetPrinter_3<TupleElementOfImplU32<ElementOfImplGenericKind>>: get_printer(this: *const Self) -> VariantPrinter<TupleElementOfImplU32<ElementOfImplGenericKind>> = Self::get_printer);
rt::forward!(VariantOfImplFunctionType as GetPrinter_2<VariantPrinter<tuple<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>>>: get_printer(this: *const Self) -> VariantPrinter<tuple<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>> = Self::get_printer);
rt::forward!(VariantOfImplNumType as GetPrinter_2<VariantPrinter<TupleNumTypeAggregateOfImpl>>: get_printer(this: *const Self) -> VariantPrinter<TupleNumTypeAggregateOfImpl> = Self::get_printer);
rt::forward!(VariantOfImplGenericKind as GetValue<variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>, variant_2<__traits_2<GenericKind, u32>, UnionGenericKind>, ()>: get_value(this: *const Self, v: *const variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>) -> variant_2<__traits_2<GenericKind, u32>, UnionGenericKind> = Self::get_value);
rt::forward!(VariantOfImplFunctionType as aggregate_of_impl::GetValue<variant_3<8, CopyAssignmentArrayType>, VariantElementOfImplCorpusType, ()>: get_value(ret: *mut variant_3<8, CopyAssignmentArrayType>, this: *const Self, v: *const VariantElementOfImplCorpusType) = Self::get_value);
rt::forward!(VariantOfImplNumType as GetValue<variant_3<8, CopyAssignmentElementOfImplCorpusType>, VariantNumType, ()>: get_value(this: *const Self, v: *const variant_3<8, CopyAssignmentElementOfImplCorpusType>) -> VariantNumType = Self::get_value);

pub type VariantOfImplGetValueClosureGenericKind = VariantOfImplGetValueClosure<
    VariantOfImplGenericKind,
    variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

rt::forward!(VariantOfImplGetValueClosureGenericKind as Call_3<variant_2<__traits_2<GenericKind, u32>, UnionGenericKind>, (), (), 0>: call(this: *const Self, i: integral_constant<usize>) -> variant_2<__traits_2<GenericKind, u32>, UnionGenericKind> = Self::call_generic_kind);
rt::forward!(VariantOfImplGetValueClosure<VariantOfImplFunctionType, VariantElementOfImplCorpusType> as Call_8<variant_3<8, CopyAssignmentArrayType>, (), 0, ()>: call(ret: *mut variant_3<8, CopyAssignmentArrayType>, this: *const Self, i: integral_constant<usize>) = VariantOfImplGetValueClosure::<VariantOfImplFunctionType, VariantElementOfImplCorpusType>::call_function_type);
rt::forward!(VariantOfImplGetValueClosure<VariantOfImplNumType> as Call_3<VariantNumType, (), (), 0>: call(this: *const Self, i: integral_constant<usize>) -> VariantNumType = <VariantOfImplGetValueClosure<VariantOfImplNumType>>::call_num_type);
rt::forward!(VariantOfImplGenericKind as FromValueI32<variant_2<__traits_2<GenericKind, u32>, UnionGenericKind>, ElementOfImplCorpusType, u32, UnionElementOfImplCorpusTypeU32>: from_value(this: *const Self, v: *const variant_2<__traits_2<GenericKind, u32>, UnionGenericKind>) -> OptionalElementOfImplCorpusTypeVariantU32 = Self::from_value);
rt::forward!(VariantOfImplFunctionType as FromValueWithValueWasmOpcode<VariantElementOfImplCorpusType, variant_3<8, CopyAssignmentArrayType>>: from_value(ret: *mut OptionalElementOfImplCorpusTypeVariantVariant, this: *const Self, v: *const variant_3<8, CopyAssignmentArrayType>) = Self::from_value);
rt::forward!(VariantOfImplNumType as FromValueValue<VariantNumType, optional_2<variant_3<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant>, (), ()>: from_value(this: *const Self, v: *const VariantNumType) -> optional_2<variant_3<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant> = Self::from_value);
rt::forward!(VariantOfImplFromValueClosure<VariantOfImplGenericKind> as Call_3<OptionalElementOfImplCorpusTypeVariantU32, (), (), 0>: call(this: *const Self, i: integral_constant<usize>) -> OptionalElementOfImplCorpusTypeVariantU32 = <VariantOfImplFromValueClosure<VariantOfImplGenericKind>>::call_generic_kind);
rt::forward!(VariantOfImplFromValueClosure<VariantOfImplFunctionType, variant_3<8, CopyAssignmentArrayType>> as Call_8<OptionalElementOfImplCorpusTypeVariantVariant, (), 0, ()>: call(ret: *mut OptionalElementOfImplCorpusTypeVariantVariant, this: *const Self, i: integral_constant<usize>) = VariantOfImplFromValueClosure::<VariantOfImplFunctionType, variant_3<8, CopyAssignmentArrayType>>::call_function_type);
rt::forward!(VariantOfImplFromValueClosure<VariantOfImplNumType, VariantNumType> as Call_3<optional_2<variant_3<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant>, (), (), 0>: call(this: *const Self, i: integral_constant<usize>) -> optional_2<variant_3<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant> = VariantOfImplFromValueClosure::<VariantOfImplNumType, VariantNumType>::call_num_type);
rt::forward!(VariantOfImplGenericKind as ParseCorpus_5: parse_corpus(this: *const Self, obj: *const IRObject) -> OptionalElementOfImplCorpusTypeVariantU32 = Self::parse_corpus);
rt::forward!(VariantOfImplNumType as ParseCorpus<optional_2<variant_3<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant>>: parse_corpus(this: *const Self, obj: *const IRObject) -> optional_2<variant_3<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant> = Self::parse_corpus);
rt::forward!(VariantOfImplNumType as SerializeCorpus<variant_3<8, CopyAssignmentElementOfImplCorpusType>>: serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const variant_3<8, CopyAssignmentElementOfImplCorpusType>) = Self::serialize_corpus);
rt::forward!(VariantOfImplGenericKind as ValidateCorpusValue<variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>) = Self::validate_corpus_value);
rt::forward!(VariantOfImplFunctionType as ValidateCorpusValueElementOfImplCorpusType<VariantElementOfImplCorpusType>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const VariantElementOfImplCorpusType) = Self::validate_corpus_value);
rt::forward!(VariantOfImplNumType as ValidateCorpusValue<variant_3<8, CopyAssignmentElementOfImplCorpusType>, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const variant_3<8, CopyAssignmentElementOfImplCorpusType>) = Self::validate_corpus_value);

pub type VariantOfImplValidateCorpusValueClosureGenericKind = VariantOfImplValidateCorpusValueClosure<
    VariantOfImplGenericKind,
    variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

rt::forward!(VariantOfImplValidateCorpusValueClosureGenericKind as Call_5<Status, 0, (), (), ()>: call(ret: *mut Status, this: *const Self, i: integral_constant<usize>) = Self::call);
rt::forward!(VariantOfImplValidateCorpusValueClosure<VariantOfImplFunctionType, VariantElementOfImplCorpusType> as Call_8<Status, (), 0, ()>: call(ret: *mut Status, this: *const Self, i: integral_constant<usize>) = VariantOfImplValidateCorpusValueClosure::<VariantOfImplFunctionType, VariantElementOfImplCorpusType>::call);

impl<T: Copy, U: Copy, const N: usize> Call_5<Status, N, T, U, ()>
    for VariantOfImplValidateCorpusValueClosure<VariantOfImplNumType>
where
    T: ValidateCorpusValue<U, (), (), (), (), ()>,
    *const TupleNumTypeAggregateOfImpl: one_of_impl::Get<T, N, AggregateOfImpl_2, MapImplSharedFlag>,
    AccessBase:
        GetAlt<CopyAssignmentElementOfImplCorpusType, N, U, *const __impl<CopyAssignmentElementOfImplCorpusType>>,
{
    #[inline(always)]
    unsafe fn call(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        <VariantOfImplValidateCorpusValueClosure<VariantOfImplNumType>>::call::<T, U, N>(ret, this, i)
    }
}
