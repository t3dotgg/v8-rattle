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

use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::{bernoulli, uniform_bit_gen_ref};
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::list::list;
use crate::lib::memory::allocator;
use crate::lib::optional::{
    NULLOPT, OptionalElementOfImplCorpusTypeVariantU32, OptionalElementOfImplCorpusTypeVariantVariant,
    OptionalElementOfImplCorpusTypeVariant_2, OptionalMoveBaseElementOfImplCorpusTypeVariant,
    OptionalTupleVariantVariant, optional,
};
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleElementOfImplU32, TupleList, TupleListList, get_copy_0_tuple_2, get_copy_1_tuple_2, get_copy_2_3,
    get_copy_u32_0, get_copy_u32_1, get_mut_0_3, get_mut_1_3, get_mut_2_3, get_mut_u32_in_range_impl_0,
    get_mut_u32_in_range_impl_1, tuple, tuple_1_3,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::in_place_t;
use crate::lib::variant::{
    CopyAssignmentArrayType, CopyAssignmentElementOfImplCorpusType, UnionElementOfImplCorpusTypeU32, UnionGenericKind,
    UnionTriviallyAvailable, UnionTriviallyAvailable_2, UnionTriviallyAvailable_3, VariantElementOfImplCorpusType,
    VariantNumType, __copy_assignment, __copy_constructor_2, __traits_2, get, get_mut, variant_2, variant_3,
};
use crate::lib::vector::vector;
use crate::src::copies::lib::utility::{IN_PLACE_INDEX_0, IN_PLACE_INDEX_1, IN_PLACE_INDEX_2};
use crate::src::wasm::value_type::GenericKind;
use crate::test_::unittests::copies::lib::tuple::{
    TupleElementOfImplCorpusTypeTuple, TupleElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeVariantVariant,
    TupleNumTypeAggregateOfImpl, get_copy_constructor_of_closure_0_num_type,
    get_copy_constructor_of_closure_1_num_type, get_mut_constructor_of_closure_0_num_type,
    get_mut_constructor_of_closure_1_num_type,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::type_support;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplGenericKind;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FunctionType, NumType, RefType, StructType, ValType,
};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::domain_core::ConstructMove;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplFieldType, AggregateOfImplValType, AggregateOfImplYes, AggregateOfImpl_2,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBaseFunctionTypeVariant, DomainBaseGenericKind, DomainBaseNumType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{MapImplNumTypeVariant, MapImplSharedFlag};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers::{
    parse_with_domain_variant, parse_with_domain_variant_2, serialize_with_domain_variant,
    serialize_with_domain_variant_tuple,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    Call_43, Call_44, Call_45, Call_46, Call_47, switch, switch_2, switch_3,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::status::prefix;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{VariantPrinter, reconstruct_in_place};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImplGenericKind {
    pub base: DomainBaseGenericKind,
    pub inner: TupleElementOfImplU32<ElementOfImplGenericKind>,
}

rt::derives!(VariantOfImplGenericKind, base: DomainBaseGenericKind);

impl VariantOfImplGenericKind {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseGenericKind>().m() = DomainBaseGenericKind::new_copy_domain_base(other.cast());
        self.inner.construct_copy(other.inner.p());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseGenericKind>().m() = DomainBaseGenericKind::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        DomainBaseGenericKind::destroy_2(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        p1: in_place_t,
        inner: Ptr<ElementOfImplGenericKind>,
        inner_2: Ptr<InRangeImpl<u32>>,
    ) {
        *self.p().cast::<DomainBaseGenericKind>().m() = DomainBaseGenericKind::new();
        self.inner.construct(inner, inner_2);
    }

    #[inline]
    pub unsafe fn init(
        &self,
        mut prng: BitGenRef,
    ) -> variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32> {
        let seed = self.maybe_get_random_seed_bit_gen_ref_5(prng);
        if seed.to_bool_2() {
            return *seed.deref_mut();
        }
        switch_3::<2, _, _>(
            uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(prng.p(), 0, 2),
            VariantOfImplInitClosure::<Self> { this_: self.p(), prng: prng.p() },
        )
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) {
        // Flip a coin to choose between generating a value of an alternative type
        // and mutating the value of the current type. Assign more weight to the
        // mutating case in order to explore more on a given type before we start
        // from scratch again.
        if bernoulli(prng.p(), 0.2) {
            reconstruct_in_place(val, self.init(prng));
        } else {
            switch::<2, _>(
                val.index(),
                VariantOfImplMutateClosureGenericKind {
                    this_: self.p(),
                    val,
                    prng: prng.p(),
                    metadata,
                    only_shrink: only_shrink.p(),
                },
            );
        }
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> VariantPrinter<TupleElementOfImplU32<ElementOfImplGenericKind>> {
        VariantPrinter::<TupleElementOfImplU32<ElementOfImplGenericKind>> { inner: self.inner.p() }
    }

    #[inline]
    pub unsafe fn get_value(
        &self,
        v: Ptr<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>,
    ) -> variant_3<__traits_2<GenericKind, u32>, UnionGenericKind> {
        switch_3::<2, _, _>(v.index(), VariantOfImplGetValueClosureGenericKind { this_: self.p(), v })
    }

    #[inline]
    pub unsafe fn from_value(
        &self,
        v: Ptr<variant_3<__traits_2<GenericKind, u32>, UnionGenericKind>>,
    ) -> OptionalElementOfImplCorpusTypeVariantU32 {
        switch_3::<2, _, _>(
            v.index(),
            VariantOfImplFromValueClosure::<Self, variant_3<__traits_2<GenericKind, u32>, UnionGenericKind>> {
                this_: self.p(),
                v,
            },
        )
    }

    #[inline]
    pub unsafe fn parse_corpus(&self, obj: Ptr<IRObject>) -> OptionalElementOfImplCorpusTypeVariantU32 {
        parse_with_domain_variant::<_, _, 2>(self.inner.p(), obj)
    }

    #[inline]
    pub unsafe fn serialize_corpus(
        &self,
        ret: Ptr<IRObject>,
        v: Ptr<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>,
    ) {
        serialize_with_domain_variant(ret, self.inner.p(), v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        &self,
        ret: Ptr<Status>,
        corpus_value: Ptr<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>,
    ) {
        switch_2::<2, _, _>(
            ret,
            corpus_value.index(),
            VariantOfImplValidateCorpusValueClosureGenericKind { this_: self.p(), corpus_value },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImplFunctionType {
    pub base: DomainBaseFunctionTypeVariant,
    pub inner: tuple<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>,
}

rt::derives!(VariantOfImplFunctionType, base: DomainBaseFunctionTypeVariant);

impl VariantOfImplFunctionType {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseFunctionTypeVariant>().m() = DomainBaseFunctionTypeVariant::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseFunctionTypeVariant>().m() = DomainBaseFunctionTypeVariant::new_copy(other.cast());
        self.inner.construct_copy(other.inner.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        DomainBaseFunctionTypeVariant::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        p1: in_place_t,
        inner: Ptr<AggregateOfImplValType>,
        inner_2: Ptr<AggregateOfImplFieldType>,
        inner_3: Ptr<AggregateOfImplYes>,
    ) {
        *self.p().cast::<DomainBaseFunctionTypeVariant>().m() = DomainBaseFunctionTypeVariant::new();
        self.inner.construct_with_3_values::<AggregateOfImplValType, _, _>(inner, inner_2, inner_3);
    }

    #[inline]
    pub unsafe fn init(&self, ret: Ptr<VariantElementOfImplCorpusType>, mut prng: BitGenRef) {
        {
            rt::object!(OptionalElementOfImplCorpusTypeVariantVariant, seed = self.maybe_get_random_seed(prng));
            if seed.to_bool_2() {
                ret.construct_copy((*seed).deref_mut_2());
                return;
            }
        }
        switch_2::<3, _, _>(
            ret,
            uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(prng.p(), 0, 3),
            VariantOfImplInitClosure::<Self> { this_: self.p(), prng: prng.p() },
        );
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<VariantElementOfImplCorpusType>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) {
        // Flip a coin to choose between generating a value of an alternative type
        // and mutating the value of the current type. Assign more weight to the
        // mutating case in order to explore more on a given type before we start
        // from scratch again.
        if bernoulli(prng.p(), 0.2) {
            rt::object!(VariantElementOfImplCorpusType, t = self.init(prng));
            type_support::reconstruct_in_place(val, t);
        } else {
            switch::<3, _>(
                val.index(),
                VariantOfImplMutateClosure::<Self, VariantElementOfImplCorpusType> {
                    this_: self.p(),
                    val,
                    prng: prng.p(),
                    metadata,
                    only_shrink: only_shrink.p(),
                },
            );
        }
    }

    #[inline]
    pub unsafe fn get_printer(
        &self,
    ) -> VariantPrinter<tuple<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>> {
        VariantPrinter::<tuple<AggregateOfImplValType, AggregateOfImplFieldType, AggregateOfImplYes>> {
            inner: self.inner.p(),
        }
    }

    #[inline]
    pub unsafe fn get_value(
        &self,
        ret: Ptr<variant_2<8, CopyAssignmentArrayType>>,
        v: Ptr<VariantElementOfImplCorpusType>,
    ) {
        switch_2::<3, _, _>(
            ret,
            v.index(),
            VariantOfImplGetValueClosure::<Self, VariantElementOfImplCorpusType> { this_: self.p(), v },
        );
    }

    #[inline]
    pub unsafe fn from_value(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeVariantVariant>,
        v: Ptr<variant_2<8, CopyAssignmentArrayType>>,
    ) {
        switch_2::<3, _, _>(
            ret,
            v.index(),
            VariantOfImplFromValueClosure::<Self, variant_2<8, CopyAssignmentArrayType>> { this_: self.p(), v },
        );
    }

    #[inline]
    pub unsafe fn parse_corpus(&self, ret: Ptr<OptionalElementOfImplCorpusTypeVariantVariant>, obj: Ptr<IRObject>) {
        parse_with_domain_variant_2::<_, _, 3>(ret, self.inner.p(), obj);
    }

    #[inline]
    pub unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<VariantElementOfImplCorpusType>) {
        serialize_with_domain_variant_tuple::<_, _, _, 3>(ret, self.inner.p(), v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<VariantElementOfImplCorpusType>) {
        switch_2::<3, _, _>(
            ret,
            corpus_value.index(),
            VariantOfImplValidateCorpusValueClosure::<Self, VariantElementOfImplCorpusType> {
                this_: self.p(),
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

rt::derives!(VariantOfImplNumType, base: DomainBaseNumType);

impl VariantOfImplNumType {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseNumType>().m() = DomainBaseNumType::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseNumType>().m() = DomainBaseNumType::new_copy(other.cast());
        self.inner.construct_copy(other.inner.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        DomainBaseNumType::destroy_2(self);
    }

    #[inline]
    pub unsafe fn construct(&self, p1: in_place_t, inner: Ptr<AggregateOfImpl_2>, inner_2: Ptr<MapImplSharedFlag>) {
        *self.p().cast::<DomainBaseNumType>().m() = DomainBaseNumType::new();
        self.inner.construct(inner, inner_2);
    }

    #[inline]
    pub unsafe fn init(&self, mut prng: BitGenRef) -> variant_2<8, CopyAssignmentElementOfImplCorpusType> {
        let seed = self.maybe_get_random_seed_bit_gen_ref(prng);
        if seed.to_bool() {
            return *seed.deref_mut_2();
        }
        switch_3::<2, _, _>(
            uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(prng.p(), 0, 2),
            VariantOfImplInitClosure::<Self> { this_: self.p(), prng: prng.p() },
        )
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusType>>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) {
        // Flip a coin to choose between generating a value of an alternative type
        // and mutating the value of the current type. Assign more weight to the
        // mutating case in order to explore more on a given type before we start
        // from scratch again.
        if bernoulli(prng.p(), 0.2) {
            reconstruct_in_place(val, self.init(prng));
        } else {
            switch::<2, _>(
                val.index(),
                VariantOfImplMutateClosure::<Self, variant_2<8, CopyAssignmentElementOfImplCorpusType>> {
                    this_: self.p(),
                    val,
                    prng: prng.p(),
                    metadata,
                    only_shrink: only_shrink.p(),
                },
            );
        }
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> VariantPrinter<TupleNumTypeAggregateOfImpl> {
        VariantPrinter::<TupleNumTypeAggregateOfImpl> { inner: self.inner.p() }
    }

    #[inline]
    pub unsafe fn get_value(&self, v: Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusType>>) -> VariantNumType {
        switch_3::<2, _, _>(
            v.index(),
            VariantOfImplGetValueClosure::<Self, variant_2<8, CopyAssignmentElementOfImplCorpusType>> {
                this_: self.p(),
                v,
            },
        )
    }

    #[inline]
    pub unsafe fn from_value(
        &self,
        v: Ptr<VariantNumType>,
    ) -> optional<variant_2<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant>
    {
        switch_3::<2, _, _>(v.index(), VariantOfImplFromValueClosure::<Self, VariantNumType> { this_: self.p(), v })
    }

    #[inline]
    pub unsafe fn parse_corpus(
        &self,
        obj: Ptr<IRObject>,
    ) -> optional<variant_2<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant>
    {
        parse_with_domain_variant::<_, _, 2>(self.inner.p(), obj)
    }

    #[inline]
    pub unsafe fn serialize_corpus(
        &self,
        ret: Ptr<IRObject>,
        v: Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusType>>,
    ) {
        serialize_with_domain_variant_tuple::<_, _, _, 2>(ret, self.inner.p(), v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        &self,
        ret: Ptr<Status>,
        corpus_value: Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusType>>,
    ) {
        switch_2::<2, _, _>(
            ret,
            corpus_value.index(),
            VariantOfImplValidateCorpusValueClosure::<Self, variant_2<8, CopyAssignmentElementOfImplCorpusType>> {
                this_: self.p(),
                corpus_value,
            },
        );
    }
}

rt::forward!(VariantOfImplNumType as ConstructMove: construct_move(&self, other: Ptr<VariantOfImplNumType>) = Self::construct_move);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImplInitClosure<T> {
    pub this_: Ptr<T>,
    pub prng: Ptr<BitGenRef>,
}

impl VariantOfImplInitClosure<VariantOfImplGenericKind> {
    #[inline]
    pub unsafe fn call_generic_kind(
        &self,
        i: integral_constant<usize>,
    ) -> variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32> {
        variant_3::new_in_place_index_t(
            IN_PLACE_INDEX_0,
            get_mut_u32_in_range_impl_0(self.this_.inner.p()).init(*self.prng),
        )
    }

    #[inline]
    pub unsafe fn call_generic_kind_2(
        &self,
        i: integral_constant<usize>,
    ) -> variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32> {
        variant_3::new_in_place_index_t_1(
            IN_PLACE_INDEX_1,
            get_mut_u32_in_range_impl_1(self.this_.inner.p()).init(*self.prng),
        )
    }
}

impl VariantOfImplInitClosure<VariantOfImplFunctionType> {
    #[inline]
    pub unsafe fn call_function_type(&self, ret: Ptr<VariantElementOfImplCorpusType>, i: integral_constant<usize>) {
        rt::object!(
            TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
            t = get_mut_0_3(self.this_.inner.p()).init_bit_gen_ref_2(*self.prng)
        );
        ret.construct_0(IN_PLACE_INDEX_0, t);
    }

    #[inline]
    pub unsafe fn call_function_type_2(&self, ret: Ptr<VariantElementOfImplCorpusType>, i: integral_constant<usize>) {
        rt::object!(
            TupleList<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >,
            t = get_mut_1_3(self.this_.inner.p()).init_bit_gen_ref(*self.prng)
        );
        ret.construct_1(IN_PLACE_INDEX_1, t);
    }

    #[inline]
    pub unsafe fn call_function_type_3(&self, ret: Ptr<VariantElementOfImplCorpusType>, i: integral_constant<usize>) {
        *ret.m() = VariantElementOfImplCorpusType::new_in_place_index_t_2(
            IN_PLACE_INDEX_2,
            Ptr::to(&mut get_mut_2_3::<_, _, _, 3256>(self.this_.inner.p()).init(*self.prng)),
        );
    }
}

impl VariantOfImplInitClosure<VariantOfImplNumType> {
    #[inline]
    pub unsafe fn call_num_type(
        &self,
        i: integral_constant<usize>,
    ) -> variant_2<8, CopyAssignmentElementOfImplCorpusType> {
        variant_2::new_in_place_index_t::<tuple_1_3, _>(
            IN_PLACE_INDEX_0,
            get_mut_constructor_of_closure_0_num_type(self.this_.inner.p()).init(*self.prng),
        )
    }

    #[inline]
    pub unsafe fn call_num_type_2(
        &self,
        i: integral_constant<usize>,
    ) -> variant_2<8, CopyAssignmentElementOfImplCorpusType> {
        variant_2::<8, CopyAssignmentElementOfImplCorpusType>::new_in_place_index_t_element_of_impl_corpus_type_variant(
            IN_PLACE_INDEX_1,
            Ptr::to(&mut get_mut_constructor_of_closure_1_num_type(self.this_.inner.p()).init::<352>(*self.prng)),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImplMutateClosure<
    T,
    U = variant_2<
        8,
        __copy_assignment<
            __traits_2<
                tuple_1_3,
                tuple<
                    variant_3<
                        __traits_2<ElementOfImplCorpusType, u32>,
                        UnionTriviallyAvailable<0, ElementOfImplCorpusType, u32, 1, 2>,
                    >,
                    ElementOfImplCorpusType,
                    ElementOfImplCorpusType,
                >,
            >,
            __copy_constructor_2<
                __traits_2<
                    tuple_1_3,
                    tuple<
                        variant_3<
                            __traits_2<ElementOfImplCorpusType, u32>,
                            UnionTriviallyAvailable<0, ElementOfImplCorpusType, u32, 1, 2>,
                        >,
                        ElementOfImplCorpusType,
                        ElementOfImplCorpusType,
                    >,
                >,
                UnionTriviallyAvailable_2<
                    UnionTriviallyAvailable_3<
                        1,
                        tuple<
                            variant_3<
                                __traits_2<ElementOfImplCorpusType, u32>,
                                UnionTriviallyAvailable<0, ElementOfImplCorpusType, u32, 1, 2>,
                            >,
                            ElementOfImplCorpusType,
                            ElementOfImplCorpusType,
                        >,
                        2,
                    >,
                    0,
                    tuple_1_3,
                >,
            >,
        >,
    >,
> {
    pub this_: Ptr<T>,
    pub val: Ptr<U>,
    pub prng: Ptr<BitGenRef>,
    pub metadata: Ptr<MutationMetadata>,
    pub only_shrink: Ptr<bool>,
}

impl VariantOfImplMutateClosureGenericKind {
    #[inline]
    pub unsafe fn call_generic_kind(&self, i: integral_constant<usize>) {
        get_mut_u32_in_range_impl_0(self.this_.inner.p()).mutate(
            get_mut::<0, _, ElementOfImplCorpusType, ()>(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_generic_kind_2(&self, i: integral_constant<usize>) {
        get_mut_u32_in_range_impl_1(self.this_.inner.p()).mutate(
            get_mut::<1, _, u32, ()>(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl VariantOfImplMutateClosure<VariantOfImplFunctionType, VariantElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn call_function_type(&self, i: integral_constant<usize>) {
        get_mut_0_3(self.this_.inner.p()).mutate::<list<
            TupleElementOfImplCorpusTypeVariant,
            allocator<TupleElementOfImplCorpusTypeVariant>,
        >, list<
            TupleElementOfImplCorpusTypeVariant,
            allocator<TupleElementOfImplCorpusTypeVariant>,
        >>(
            get_mut::<
                0,
                _,
                TupleListList<
                    list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
                >,
                _,
            >(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_function_type_2(&self, i: integral_constant<usize>) {
        get_mut_1_3(self.this_.inner.p()).mutate::<list<
            TupleElementOfImplCorpusTypeVariantVariant,
            allocator<TupleElementOfImplCorpusTypeVariantVariant>,
        >>(
            get_mut::<
                1,
                _,
                TupleList<
                    list<
                        TupleElementOfImplCorpusTypeVariantVariant,
                        allocator<TupleElementOfImplCorpusTypeVariantVariant>,
                    >,
                >,
                _,
            >(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_function_type_3(&self, i: integral_constant<usize>) {
        get_mut_2_3::<_, _, _, 3256>(self.this_.inner.p()).mutate::<TupleElementOfImplCorpusTypeVariantVariant>(
            get_mut::<2, _, TupleElementOfImplCorpusTypeTuple, _>(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl VariantOfImplMutateClosure<VariantOfImplNumType> {
    #[inline]
    pub unsafe fn call_num_type(&self, i: integral_constant<usize>) {
        get_mut_constructor_of_closure_0_num_type(self.this_.inner.p()).mutate::<ElementOfImplCorpusType>(
            get_mut::<0, _, tuple_1_3, _>(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_num_type_2(&self, i: integral_constant<usize>) {
        get_mut_constructor_of_closure_1_num_type(self.this_.inner.p()).mutate(
            get_mut::<1, _, crate::lib::tuple::TupleElementOfImplCorpusTypeVariant, _>(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImplGetValueClosure<
    T,
    U = variant_2<
        8,
        __copy_assignment<
            __traits_2<
                tuple_1_3,
                tuple<
                    variant_3<
                        __traits_2<ElementOfImplCorpusType, u32>,
                        UnionTriviallyAvailable<0, ElementOfImplCorpusType, u32, 1, 2>,
                    >,
                    ElementOfImplCorpusType,
                    ElementOfImplCorpusType,
                >,
            >,
            __copy_constructor_2<
                __traits_2<
                    tuple_1_3,
                    tuple<
                        variant_3<
                            __traits_2<ElementOfImplCorpusType, u32>,
                            UnionTriviallyAvailable<0, ElementOfImplCorpusType, u32, 1, 2>,
                        >,
                        ElementOfImplCorpusType,
                        ElementOfImplCorpusType,
                    >,
                >,
                UnionTriviallyAvailable_2<
                    UnionTriviallyAvailable_3<
                        1,
                        tuple<
                            variant_3<
                                __traits_2<ElementOfImplCorpusType, u32>,
                                UnionTriviallyAvailable<0, ElementOfImplCorpusType, u32, 1, 2>,
                            >,
                            ElementOfImplCorpusType,
                            ElementOfImplCorpusType,
                        >,
                        2,
                    >,
                    0,
                    tuple_1_3,
                >,
            >,
        >,
    >,
> {
    pub this_: Ptr<T>,
    pub v: Ptr<U>,
}

impl VariantOfImplGetValueClosureGenericKind {
    #[inline]
    pub unsafe fn call_generic_kind(
        &self,
        i: integral_constant<usize>,
    ) -> variant_3<__traits_2<GenericKind, u32>, UnionGenericKind> {
        variant_3::new_in_place_index_t(
            IN_PLACE_INDEX_0,
            get_copy_u32_0(self.this_.inner.p()).get_value(*get::<0, _, ElementOfImplCorpusType, ()>(self.v)),
        )
    }

    #[inline]
    pub unsafe fn call_generic_kind_2(
        &self,
        i: integral_constant<usize>,
    ) -> variant_3<__traits_2<GenericKind, u32>, UnionGenericKind> {
        variant_3::new_in_place_index_t_1(
            IN_PLACE_INDEX_1,
            get_copy_u32_1(self.this_.inner.p()).get_value(*get::<1, _, u32, ()>(self.v)),
        )
    }
}

impl VariantOfImplGetValueClosure<VariantOfImplFunctionType, VariantElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn call_function_type(
        &self,
        ret: Ptr<variant_2<8, CopyAssignmentArrayType>>,
        i: integral_constant<usize>,
    ) {
        *ret.m() = {
            rt::object!(
                FunctionType,
                t = get_copy_0_tuple_2(self.this_.inner.p()).get_value(get::<
                    0,
                    _,
                    TupleListList<
                        list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
                    >,
                    _,
                >(self.v))
            );
            variant_2::<8, CopyAssignmentArrayType>::new_in_place_index_t::<FunctionType, _>(IN_PLACE_INDEX_0, t)
        };
    }

    #[inline]
    pub unsafe fn call_function_type_2(
        &self,
        ret: Ptr<variant_2<8, CopyAssignmentArrayType>>,
        i: integral_constant<usize>,
    ) {
        *ret.m() = {
            rt::object!(
                StructType,
                t = get_copy_1_tuple_2(self.this_.inner.p()).get_value_tuple(get::<
                    1,
                    _,
                    TupleList<
                        list<
                            TupleElementOfImplCorpusTypeVariantVariant,
                            allocator<TupleElementOfImplCorpusTypeVariantVariant>,
                        >,
                    >,
                    _,
                >(self.v))
            );
            variant_2::<8, CopyAssignmentArrayType>::new_in_place_index_t_1::<StructType, _>(IN_PLACE_INDEX_1, t)
        };
    }

    #[inline]
    pub unsafe fn call_function_type_3(
        &self,
        ret: Ptr<variant_2<8, CopyAssignmentArrayType>>,
        i: integral_constant<usize>,
    ) {
        *ret.m() = variant_2::new_in_place_index_t_2(
            IN_PLACE_INDEX_2,
            Ptr::to(&mut get_copy_2_3::<_, _, _, 3256>(self.this_.inner.p()).get_value(get::<
                2,
                _,
                TupleElementOfImplCorpusTypeTuple,
                _,
            >(self.v))),
        );
    }
}

impl VariantOfImplGetValueClosure<VariantOfImplNumType> {
    #[inline]
    pub unsafe fn call_num_type(&self, i: integral_constant<usize>) -> VariantNumType {
        VariantNumType::new_in_place_index_t::<NumType, _>(
            IN_PLACE_INDEX_0,
            get_copy_constructor_of_closure_0_num_type(self.this_.inner.p())
                .get_value(get::<0, _, tuple_1_3, _>(self.v)),
        )
    }

    #[inline]
    pub unsafe fn call_num_type_2(&self, i: integral_constant<usize>) -> VariantNumType {
        VariantNumType::new_in_place_index_t_ref_type(
            IN_PLACE_INDEX_1,
            Ptr::to(&mut get_copy_constructor_of_closure_1_num_type(self.this_.inner.p()).get_value(get::<
                1,
                _,
                crate::lib::tuple::TupleElementOfImplCorpusTypeVariant,
                _,
            >(
                self.v
            ))),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImplFromValueClosure<
    T,
    T_2 = variant_3<__traits_2<GenericKind, u32>, UnionTriviallyAvailable<0, GenericKind, u32, 1, 2>>,
> {
    pub this_: Ptr<T>,
    pub v: Ptr<T_2>,
}

impl VariantOfImplFromValueClosure<VariantOfImplGenericKind> {
    #[inline]
    pub unsafe fn call_generic_kind(&self, i: integral_constant<usize>) -> OptionalElementOfImplCorpusTypeVariantU32 {
        let inner_value = get_copy_u32_0(self.this_.inner.p()).from_value(*get::<0, _, GenericKind, ()>(self.v));
        if inner_value.to_bool() {
            OptionalElementOfImplCorpusTypeVariantU32::from_value(variant_3::<
                __traits_2<ElementOfImplCorpusType, u32>,
                UnionElementOfImplCorpusTypeU32,
            >::new_in_place_index_t(
                IN_PLACE_INDEX_0, *inner_value.deref_move()
            ))
        } else {
            OptionalElementOfImplCorpusTypeVariantU32::from_nullopt_t(NULLOPT)
        }
    }

    #[inline]
    pub unsafe fn call_generic_kind_2(&self, i: integral_constant<usize>) -> OptionalElementOfImplCorpusTypeVariantU32 {
        let inner_value = get_copy_u32_1(self.this_.inner.p()).from_value(*get::<1, _, u32, ()>(self.v));
        if inner_value.to_bool() {
            OptionalElementOfImplCorpusTypeVariantU32::from_value(variant_3::<
                __traits_2<ElementOfImplCorpusType, u32>,
                UnionElementOfImplCorpusTypeU32,
            >::new_in_place_index_t_1(
                IN_PLACE_INDEX_1, *inner_value.deref_move()
            ))
        } else {
            OptionalElementOfImplCorpusTypeVariantU32::from_nullopt_t(NULLOPT)
        }
    }
}

impl VariantOfImplFromValueClosure<VariantOfImplFunctionType, variant_2<8, CopyAssignmentArrayType>> {
    #[inline]
    pub unsafe fn call_function_type(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeVariantVariant>,
        i: integral_constant<usize>,
    ) {
        rt::object!(OptionalElementOfImplCorpusTypeVariant_2, mut inner_value = get_copy_0_tuple_2(self.this_.inner.p()).from_value::<vector<ValType, allocator<ValType>>, MapImplNumTypeVariant>(get::<0, _, FunctionType, _>(self.v)));
        if inner_value.to_bool() {
            rt::object!(t = VariantElementOfImplCorpusType::construct_0(IN_PLACE_INDEX_0, inner_value.deref_move()));
            ret.construct_from_value(t);
        } else {
            *ret.m() = OptionalElementOfImplCorpusTypeVariantVariant::from_nullopt_t(NULLOPT);
        }
    }

    #[inline]
    pub unsafe fn call_function_type_2(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeVariantVariant>,
        i: integral_constant<usize>,
    ) {
        rt::object!(OptionalTupleVariantVariant, mut inner_value = get_copy_1_tuple_2(self.this_.inner.p()).from_value(get::<1, _, StructType, _>(self.v)));
        if inner_value.to_bool() {
            rt::object!(t = VariantElementOfImplCorpusType::construct_1(IN_PLACE_INDEX_1, inner_value.deref_move()));
            ret.construct_from_value(t);
        } else {
            *ret.m() = OptionalElementOfImplCorpusTypeVariantVariant::from_nullopt_t(NULLOPT);
        }
    }

    #[inline]
    pub unsafe fn call_function_type_3(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeVariantVariant>,
        i: integral_constant<usize>,
    ) {
        let inner_value =
            get_copy_2_3::<_, _, _, 3256>(self.this_.inner.p()).from_value_2(get::<2, _, ArrayType, _>(self.v));
        if inner_value.to_bool_3() {
            ret.construct_from_value(Ptr::to(
                &mut rt::scoped(VariantElementOfImplCorpusType::new_in_place_index_t_2(
                    IN_PLACE_INDEX_2,
                    inner_value.deref_move_3(),
                ))
                .0,
            ));
        } else {
            *ret.m() = OptionalElementOfImplCorpusTypeVariantVariant::from_nullopt_t(NULLOPT);
        }
    }
}

impl VariantOfImplFromValueClosure<VariantOfImplNumType, VariantNumType> {
    #[inline]
    pub unsafe fn call_num_type(
        &self,
        i: integral_constant<usize>,
    ) -> optional<variant_2<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant>
    {
        let inner_value =
            get_copy_constructor_of_closure_0_num_type(self.this_.inner.p())
                .from_value_2(get::<0, _, NumType, _>(self.v));
        if inner_value.to_bool_2() {
            optional::<
                variant_2<8, CopyAssignmentElementOfImplCorpusType>,
                OptionalMoveBaseElementOfImplCorpusTypeVariant,
            >::from_value_2(Ptr::to(
                &mut variant_2::<8, CopyAssignmentElementOfImplCorpusType>::new_in_place_index_t::<tuple_1_3, _>(
                    IN_PLACE_INDEX_0,
                    *inner_value.deref_move_2(),
                ),
            ))
        } else {
            optional::<
                variant_2<8, CopyAssignmentElementOfImplCorpusType>,
                OptionalMoveBaseElementOfImplCorpusTypeVariant,
            >::from_nullopt_t(NULLOPT)
        }
    }

    #[inline]
    pub unsafe fn call_num_type_2(
        &self,
        i: integral_constant<usize>,
    ) -> optional<variant_2<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant>
    {
        let inner_value =
            get_copy_constructor_of_closure_1_num_type(self.this_.inner.p())
                .from_value(get::<1, _, RefType, _>(self.v));
        if inner_value.to_bool() {
            optional::<variant_2<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant>::from_value_2(Ptr::to(&mut variant_2::<8, CopyAssignmentElementOfImplCorpusType>::new_in_place_index_t_element_of_impl_corpus_type_variant(IN_PLACE_INDEX_1, inner_value.deref_move())))
        } else {
            optional::<
                variant_2<8, CopyAssignmentElementOfImplCorpusType>,
                OptionalMoveBaseElementOfImplCorpusTypeVariant,
            >::from_nullopt_t(NULLOPT)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariantOfImplValidateCorpusValueClosure<
    T,
    U = variant_2<
        8,
        __copy_assignment<
            __traits_2<
                tuple_1_3,
                tuple<
                    variant_3<
                        __traits_2<ElementOfImplCorpusType, u32>,
                        UnionTriviallyAvailable<0, ElementOfImplCorpusType, u32, 1, 2>,
                    >,
                    ElementOfImplCorpusType,
                    ElementOfImplCorpusType,
                >,
            >,
            __copy_constructor_2<
                __traits_2<
                    tuple_1_3,
                    tuple<
                        variant_3<
                            __traits_2<ElementOfImplCorpusType, u32>,
                            UnionTriviallyAvailable<0, ElementOfImplCorpusType, u32, 1, 2>,
                        >,
                        ElementOfImplCorpusType,
                        ElementOfImplCorpusType,
                    >,
                >,
                UnionTriviallyAvailable_2<
                    UnionTriviallyAvailable_3<
                        1,
                        tuple<
                            variant_3<
                                __traits_2<ElementOfImplCorpusType, u32>,
                                UnionTriviallyAvailable<0, ElementOfImplCorpusType, u32, 1, 2>,
                            >,
                            ElementOfImplCorpusType,
                            ElementOfImplCorpusType,
                        >,
                        2,
                    >,
                    0,
                    tuple_1_3,
                >,
            >,
        >,
    >,
> {
    pub this_: Ptr<T>,
    pub corpus_value: Ptr<U>,
}

impl VariantOfImplValidateCorpusValueClosureGenericKind {
    #[inline]
    pub unsafe fn call_generic_kind(&self, ret: Ptr<Status>, i: integral_constant<usize>) {
        rt::object!(Status, mut s = get_copy_u32_0(self.this_.inner.p()).validate_corpus_value(*get::<0, _, ElementOfImplCorpusType, ()>(self.corpus_value)));
        prefix(ret, s.p(), string_view::of(c"Invalid value for variant domain"));
    }

    #[inline]
    pub unsafe fn call_generic_kind_2(&self, ret: Ptr<Status>, i: integral_constant<usize>) {
        rt::object!(Status, mut s = get_copy_u32_1(self.this_.inner.p()).validate_corpus_value(get::<1, _, u32, ()>(self.corpus_value)));
        prefix(ret, s.p(), string_view::of(c"Invalid value for variant domain"));
    }
}

impl VariantOfImplValidateCorpusValueClosure<VariantOfImplFunctionType, VariantElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn call_function_type(&self, ret: Ptr<Status>, i: integral_constant<usize>) {
        rt::object!(Status, mut s = get_copy_0_tuple_2(self.this_.inner.p()).validate_corpus_value(get::<0, _, TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>, _>(self.corpus_value)));
        prefix(ret, s.p(), string_view::of(c"Invalid value for variant domain"));
    }

    #[inline]
    pub unsafe fn call_function_type_2(&self, ret: Ptr<Status>, i: integral_constant<usize>) {
        rt::object!(Status, mut s = get_copy_1_tuple_2(self.this_.inner.p()).validate_corpus_value(get::<1, _, TupleList<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>, _>(self.corpus_value)));
        prefix(ret, s.p(), string_view::of(c"Invalid value for variant domain"));
    }

    #[inline]
    pub unsafe fn call_function_type_3(&self, ret: Ptr<Status>, i: integral_constant<usize>) {
        rt::object!(Status, mut s = get_copy_2_3::<_, _, _, 3256>(self.this_.inner.p()).validate_corpus_value(get::<2, _, TupleElementOfImplCorpusTypeTuple, _>(self.corpus_value)));
        prefix(ret, s.p(), string_view::of(c"Invalid value for variant domain"));
    }
}

impl VariantOfImplValidateCorpusValueClosure<VariantOfImplNumType> {
    #[inline]
    pub unsafe fn call_num_type(&self, ret: Ptr<Status>, i: integral_constant<usize>) {
        rt::object!(Status, mut s = get_copy_constructor_of_closure_0_num_type(self.this_.inner.p()).validate_corpus_value(get::<0, _, tuple_1_3, _>(self.corpus_value)));
        prefix(ret, s.p(), string_view::of(c"Invalid value for variant domain"));
    }

    #[inline]
    pub unsafe fn call_num_type_2(&self, ret: Ptr<Status>, i: integral_constant<usize>) {
        rt::object!(Status, mut s = get_copy_constructor_of_closure_1_num_type(self.this_.inner.p()).validate_corpus_value(get::<1, _, crate::lib::tuple::TupleElementOfImplCorpusTypeVariant, _>(self.corpus_value)));
        prefix(ret, s.p(), string_view::of(c"Invalid value for variant domain"));
    }
}

impl rt::Destroy for VariantOfImplGenericKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VariantOfImplGenericKind) { VariantOfImplGenericKind::destroy(&*this) }
}

impl rt::Destroy for VariantOfImplFunctionType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VariantOfImplFunctionType) { VariantOfImplFunctionType::destroy(&*this) }
}

impl rt::Destroy for VariantOfImplNumType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VariantOfImplNumType) { VariantOfImplNumType::destroy(&*this) }
}

rt::forward!(VariantOfImplInitClosure<VariantOfImplGenericKind> as Call_45<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>: call(&self, i: integral_constant<usize>) -> variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32> = Self::call_generic_kind);
rt::forward!(VariantOfImplInitClosure<VariantOfImplNumType> as Call_45<variant_2<8, CopyAssignmentElementOfImplCorpusType>>: call(&self, i: integral_constant<usize>) -> variant_2<8, CopyAssignmentElementOfImplCorpusType> = Self::call_num_type);

pub type VariantOfImplMutateClosureGenericKind = VariantOfImplMutateClosure<
    VariantOfImplGenericKind,
    variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

rt::forward!(VariantOfImplMutateClosureGenericKind as Call_46: call(&self, i: integral_constant<usize>) = Self::call_generic_kind);
rt::forward!(VariantOfImplMutateClosure<VariantOfImplNumType> as Call_46: call(&self, i: integral_constant<usize>) = Self::call_num_type);

pub type VariantOfImplGetValueClosureGenericKind = VariantOfImplGetValueClosure<
    VariantOfImplGenericKind,
    variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

rt::forward!(VariantOfImplGetValueClosureGenericKind as Call_44<variant_3<__traits_2<GenericKind, u32>, UnionGenericKind>>: call(&self, i: integral_constant<usize>) -> variant_3<__traits_2<GenericKind, u32>, UnionGenericKind> = Self::call_generic_kind);
rt::forward!(VariantOfImplGetValueClosure<VariantOfImplNumType> as Call_44<VariantNumType>: call(&self, i: integral_constant<usize>) -> VariantNumType = Self::call_num_type);
rt::forward!(VariantOfImplFromValueClosure<VariantOfImplGenericKind> as Call_43<OptionalElementOfImplCorpusTypeVariantU32>: call(&self, i: integral_constant<usize>) -> OptionalElementOfImplCorpusTypeVariantU32 = Self::call_generic_kind);
rt::forward!(VariantOfImplFromValueClosure<VariantOfImplNumType, VariantNumType> as Call_43<optional<variant_2<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant>>: call(&self, i: integral_constant<usize>) -> optional<variant_2<8, CopyAssignmentElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariant> = Self::call_num_type);

pub type VariantOfImplValidateCorpusValueClosureGenericKind = VariantOfImplValidateCorpusValueClosure<
    VariantOfImplGenericKind,
    variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

rt::forward!(VariantOfImplValidateCorpusValueClosureGenericKind as Call_47: call(&self, ret: Ptr<Status>, i: integral_constant<usize>) = Self::call_generic_kind);
rt::forward!(VariantOfImplValidateCorpusValueClosure<VariantOfImplNumType> as Call_47: call(&self, ret: Ptr<Status>, i: integral_constant<usize>) = Self::call_num_type);
