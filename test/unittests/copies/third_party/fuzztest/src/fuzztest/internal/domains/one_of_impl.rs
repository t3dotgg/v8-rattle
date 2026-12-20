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
// From third_party/fuzztest/src/fuzztest/internal/domains/one_of_impl.h

use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::{bernoulli, uniform_bit_gen_ref};
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::json::value::Value;
use crate::lib::list::list;
use crate::lib::map::MapValueString;
use crate::lib::memory::allocator;
use crate::lib::optional::{
    OptionalCopyableAny, OptionalCopyableAnyListTuple, OptionalCopyableAnyVariant,
    OptionalElementOfImplCorpusTypeTupleU8U8, OptionalElementOfImplCorpusTypeVariantI32,
    OptionalElementOfImplCorpusTypeVariantU32, OptionalElementOfImplCorpusTypeVariant_3, OptionalFlag,
    OptionalI8Variant, OptionalList, OptionalMoveBaseCopyableAnyVariant, OptionalMoveBaseElementOfImplCorpusTypeTuple,
    OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    OptionalMoveBaseElementOfImplCorpusTypeVariantVariant, OptionalStorageBaseCopyableAnyListTuple,
    OptionalStorageBaseElementOfImplCorpusTypeTupleU8U8, OptionalStorageBaseStringTuple, OptionalStringTupleList,
    OptionalTupleList, __optional_destruct_base, __optional_storage_base, optional, optional_2,
};
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleElementOfImplArbitraryImpl, TupleElementOfImplCorpusTypeVariantList, TupleElementOfImplU32,
    TupleFuzzExtMulPairwiseTree, TupleList, TupleTuple, TupleValueDomainDomain, get_copy_0_3, get_copy_0_tuple_2,
    get_copy_1_3, get_copy_1_tuple_2, get_copy_2_3, get_copy_2_tuple, get_copy_3_2, get_copy_arbitrary_impl_0,
    get_copy_arbitrary_impl_1, get_copy_u32_0, get_copy_u32_1, get_mut_0_2, get_mut_0_tuple, get_mut_1_2,
    get_mut_1_tuple, get_mut_2, get_mut_2_tuple, get_mut_3_tuple, get_mut_arbitrary_impl_0, get_mut_arbitrary_impl_1,
    get_mut_u32_in_range_impl_0, get_mut_u32_in_range_impl_1, tuple, tuple_13, tuple_1_4,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::variant::{
    CopyAssignmentElementOfImplCorpusTypeTuple, CopyConstructorElementOfImplCorpusType, CopyConstructorStringTuple,
    TraitsElementOfImplCorpusType, TraitsString, UnionCopyableAnyList, UnionElementOfImplCorpusTypeI32,
    UnionElementOfImplCorpusTypeTuple2, UnionElementOfImplCorpusTypeU32, UnionFlag, UnionI8, UnionTriviallyAvailable_3,
    VariantCopyableAny, VariantVariant, __copy_assignment, __impl, __traits, __union_0, get_2, get_mut,
    get_mut_variant_0, get_mut_variant_0_2, get_mut_variant_1, get_mut_variant_1_2, variant, variant_2, variant_3,
};
use crate::lib::vector::vector;
use crate::src::copies::lib::utility::{IN_PLACE_INDEX_0, IN_PLACE_INDEX_1, IN_PLACE_INDEX_2, IN_PLACE_INDEX_3};
use crate::src::regexp::regexp_flags::Flag;
use crate::test_::unittests::copies::lib::tuple::{
    TupleConstructorOfClosure, TupleElementOfImplCorpusTypeVariant, TupleFlagBitFlagCombinationOfImpl,
    TupleI8InRangeImpl, TupleRecursionGroup, TupleStringBasicStringCopyableAny, TupleVariant,
    get_copy_constructor_of_closure_0_constructor_of_closure, get_copy_constructor_of_closure_1_constructor_of_closure,
    get_copy_flag_0, get_copy_flag_1, get_copy_i8_element_of_impl_0, get_copy_i8_element_of_impl_1,
    get_copy_recursion_group_0, get_copy_recursion_group_1, get_mut_constructor_of_closure_0_constructor_of_closure,
    get_mut_constructor_of_closure_1_constructor_of_closure, get_mut_flag_0, get_mut_flag_1,
    get_mut_i8_element_of_impl_0, get_mut_i8_element_of_impl_1, get_mut_recursion_group_0, get_mut_recursion_group_1,
};
use crate::test_::unittests::copies::lib::utility::{
    IN_PLACE_INDEX_0_STATIC, IN_PLACE_INDEX_1_STATIC, IN_PLACE_INDEX_2_STATIC, IN_PLACE_INDEX_3_STATIC,
};
use crate::test_::unittests::copies::lib::variant::get;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::CONTAINER_HAS_MEMORY_DICT;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzExtMulPairwiseTree;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{NumType, RecursionGroup, ValType};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplStringValue, AggregateOfImplSubType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, SequenceContainerOfImplValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseConstructorOfClosureOneOfImpl, DomainBaseFlag, DomainBaseFlagOneOfImpl,
    DomainBaseFuzzExtMulPairwiseTree, DomainBaseI32ArbitraryImpl, DomainBaseI32ElementOfImpl, DomainBaseI8InRangeImpl,
    DomainBaseI8OneOfImpl, DomainBaseU32ElementOfImpl, DomainBaseU32InRangeImpl, DomainBaseValueDomain,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::TypedDomainConcept;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImplNumType, MapImplNumTypeVariant, MapImplStringMap, MapImplValueVector, MapImplWasmOpcode,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplExtMulPairwiseTreeClosure, OneOfImplFromValueClosure, OneOfImplFromValueClosureConstructorOfClosure,
    OneOfImplFromValueClosureConstructorOfClosure_2, OneOfImplFromValueClosureFuzzExtMulPairwiseTree,
    OneOfImplFromValueClosureFuzzExtMulPairwiseTree_2, OneOfImplFromValueClosureValue,
    OneOfImplFromValueClosureValue_2, OneOfImplFromValueClosure_2, OneOfImplGetValueClosure,
    OneOfImplGetValueClosureFlag, OneOfImplGetValueClosureI32, OneOfImplGetValueClosureI8, OneOfImplGetValueClosureU32,
    OneOfImplGetValueClosureValue, OneOfImplInitClosure, OneOfImplInitClosureValue, OneOfImplMapImpl,
    OneOfImplMutateClosure, OneOfImplMutateClosureFlag, OneOfImplMutateClosureFlag_2, OneOfImplMutateClosureI32,
    OneOfImplMutateClosureI32_2, OneOfImplMutateClosureI8, OneOfImplMutateClosureI8_2, OneOfImplMutateClosureU32,
    OneOfImplMutateClosureU32_2, OneOfImplMutateClosureValue, OneOfImplMutateClosureValue_2, OneOfImplMutateClosure_2,
    OneOfImplU16, OneOfImplU8, OneOfImplValidateCorpusValueClosure, OneOfImplValidateCorpusValueClosureFlag,
    OneOfImplValidateCorpusValueClosureI32, OneOfImplValidateCorpusValueClosureI8,
    OneOfImplValidateCorpusValueClosureU32, OneOfImplValidateCorpusValueClosureValue, OneOfImplValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers::{
    parse_with_domain_variant, parse_with_domain_variant_2, serialize_with_domain_variant,
    serialize_with_domain_variant_2,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    apply_index_from_value_closure_2, apply_index_from_value_closure_2_2, apply_index_from_value_closure_2_3,
    apply_index_from_value_closure_2_4, apply_index_from_value_closure_2_5, apply_index_from_value_closure_2_6,
    apply_index_from_value_closure_3_2, apply_index_from_value_closure_3_3, switch, switch_2, switch_3,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::status::prefix;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{VariantPrinter, VariantPrinterI32};

impl OneOfImplValue {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleValueDomainDomain::destroy(&raw mut (*this).domains);
        DomainBase::destroy_2(this as *mut DomainBase<Self, Value, VariantCopyableAny>);
    }
}

impl OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBaseValueDomain) =
            DomainBaseValueDomain::new_copy_domain_base(other as *const DomainBaseValueDomain);
        tuple::<Domain<Value>, MapImplValueVector, MapImplStringMap>::construct_copy_value(
            &raw mut (*this).domains,
            &raw const (*other).domains,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        tuple::<Domain<Value>, MapImplValueVector, MapImplStringMap>::destroy_fn_map_impl(&raw mut (*this).domains);
        DomainBaseValueDomain::destroy_2(this as *mut DomainBaseValueDomain);
    }

    #[inline]
    pub unsafe fn init(
        ret: *mut variant<TraitsString, CopyConstructorStringTuple>,
        this: *mut Self,
        mut prng: BitGenRef,
    ) {
        {
            let mut seed = rt::room!(
                optional_2<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>
            );
            DomainBaseValueDomain::maybe_get_random_seed_bit_gen_ref::<()>(
                &raw mut seed,
                this as *mut DomainBaseValueDomain,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>::to_bool(&raw const seed) {
                variant::construct_copy(ret, optional_2::<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>::deref_mut(&raw mut seed));
                return;
            }
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        switch_2::<3, _, _>(
            ret,
            uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(&raw mut prng, 0, NUM_DOMAINS_MAP_IMPL),
            OneOfImplInitClosureValue { this_: this, prng: &raw mut prng },
        );
    }

    #[inline]
    pub unsafe fn get_value(
        ret: *mut Value,
        this: *const Self,
        v: *const variant<TraitsString, CopyConstructorStringTuple>,
    ) {
        switch_2::<3, _, _>(
            ret,
            variant::<TraitsString, CopyConstructorStringTuple>::index(v),
            OneOfImplGetValueClosureValue { this_: this, v },
        );
    }

    #[inline]
    pub unsafe fn from_value(
        ret: *mut optional_2<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>,
        this: *const Self,
        v: *const Value,
    ) {
        *ret = optional_2::new();
        let _res = rt::guard(ret);
        let try_one_corpus = OneOfImplFromValueClosureValue { this_: this, v, res: ret };
        apply_index_from_value_closure_3_3(OneOfImplFromValueClosureValue_2 {
            try_one_corpus: &raw const try_one_corpus,
        });
        core::mem::forget(_res);
    }

    #[inline]
    pub unsafe fn parse_corpus(
        ret: *mut optional_2<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        parse_with_domain_variant_2::<_, _, 3>(ret, &raw const (*this).domains, obj);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplRecursionGroup {
    pub base: DomainBase<OneOfImplRecursionGroup, RecursionGroup, VariantVariant>,
    pub domains: TupleRecursionGroup,
}

impl OneOfImplRecursionGroup {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBase<Self, RecursionGroup, VariantVariant>) =
            DomainBase::new_copy_domain_base(other as *const DomainBase<Self, RecursionGroup, VariantVariant>);
        TupleRecursionGroup::construct_copy(&raw mut (*this).domains, &raw const (*other).domains);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        *(this as *mut DomainBase<Self, RecursionGroup, VariantVariant>) =
            DomainBase::new_move(other as *mut DomainBase<Self, RecursionGroup, VariantVariant>);
        TupleRecursionGroup::construct_move(&raw mut (*this).domains, &raw mut (*other).domains);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleRecursionGroup::destroy(&raw mut (*this).domains);
        DomainBase::destroy_2(this as *mut DomainBase<Self, RecursionGroup, VariantVariant>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domains: *mut AggregateOfImplSubType,
        domains_2: *mut AggregateOfImplSubType,
    ) {
        *(this as *mut DomainBase<Self, RecursionGroup, VariantVariant>) = DomainBase::new();
        TupleRecursionGroup::construct(&raw mut (*this).domains, domains, domains_2);
    }

    #[inline]
    pub unsafe fn init(ret: *mut VariantVariant, this: *mut Self, mut prng: BitGenRef) {
        {
            let mut seed = rt::room!(OptionalList);
            DomainBase::maybe_get_random_seed_bit_gen_ref::<()>(
                &raw mut seed,
                this as *mut DomainBase<Self, RecursionGroup, VariantVariant>,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if OptionalList::to_bool(&raw const seed) {
                VariantVariant::construct_copy(ret, OptionalList::deref_mut(&raw mut seed));
                return;
            }
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        switch_2::<2, _, _>(
            ret,
            uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(&raw mut prng, 0, NUM_DOMAINS),
            OneOfImplInitClosure::<Self> { this_: this, prng: &raw mut prng },
        );
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut VariantVariant,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if NUM_DOMAINS > 1 && !only_shrink && bernoulli(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(&raw mut prng, 1, NUM_DOMAINS);
            let mut index = VariantVariant::index(val);
            index = index.wrapping_add(offset);
            if index >= NUM_DOMAINS {
                index = index.wrapping_sub(NUM_DOMAINS);
            }
            switch::<2, _>(
                index,
                OneOfImplMutateClosure_2::<Self, VariantVariant> { this_: this, val, prng: &raw mut prng },
            );
        } else {
            switch::<2, _>(
                VariantVariant::index(val),
                OneOfImplMutateClosure::<Self, VariantVariant> {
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
    pub unsafe fn get_value(ret: *mut RecursionGroup, this: *const Self, v: *const VariantVariant) {
        switch_2::<2, _, _>(
            ret,
            VariantVariant::index(v),
            OneOfImplGetValueClosure::<Self, VariantVariant> { this_: this, v },
        );
    }

    #[inline]
    pub unsafe fn from_value(ret: *mut OptionalList, this: *const Self, v: *const RecursionGroup) {
        *ret = OptionalList::new();
        let _res = rt::guard(ret);
        let try_one_corpus =
            OneOfImplFromValueClosure::<Self, RecursionGroup, OptionalList> { this_: this, v, res: ret };
        apply_index_from_value_closure_2_6(OneOfImplFromValueClosure_2::<Self, RecursionGroup, OptionalList> {
            try_one_corpus: &raw const try_one_corpus,
        });
        core::mem::forget(_res);
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> VariantPrinter<TupleRecursionGroup> {
        VariantPrinter::<TupleRecursionGroup> { inner: &raw const (*this).domains }
    }

    #[inline]
    pub unsafe fn parse_corpus(ret: *mut OptionalList, this: *const Self, obj: *const IRObject) {
        parse_with_domain_variant_2::<_, _, 2>(ret, &raw const (*this).domains, obj);
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const VariantVariant) {
        serialize_with_domain_variant::<_, _, 2>(ret, &raw const (*this).domains, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const VariantVariant) {
        switch_2::<2, _, _>(
            ret,
            VariantVariant::index(corpus_value),
            OneOfImplValidateCorpusValueClosure::<Self, VariantVariant> { this_: this, corpus_value },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplFlag {
    pub base: DomainBaseFlagOneOfImpl,
    pub domains: TupleFlagBitFlagCombinationOfImpl,
}

impl OneOfImplFlag {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBaseFlagOneOfImpl) =
            DomainBaseFlagOneOfImpl::new_copy_domain_base_6(other as *const DomainBaseFlagOneOfImpl);
        TupleFlagBitFlagCombinationOfImpl::construct_copy(&raw mut (*this).domains, &raw const (*other).domains);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        *(this as *mut DomainBaseFlagOneOfImpl) =
            DomainBaseFlagOneOfImpl::new_move_domain_base_move(other as *mut DomainBaseFlagOneOfImpl);
        TupleFlagBitFlagCombinationOfImpl::construct_move(&raw mut (*this).domains, &raw mut (*other).domains);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleFlagBitFlagCombinationOfImpl::destroy(&raw mut (*this).domains);
        DomainBaseFlagOneOfImpl::destroy_4(this as *mut DomainBaseFlagOneOfImpl);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domains: *mut BitFlagCombinationOfImpl,
        domains_2: *mut BitFlagCombinationOfImpl,
    ) {
        *(this as *mut DomainBaseFlagOneOfImpl) = DomainBaseFlagOneOfImpl::new_flag_one_of_impl();
        TupleFlagBitFlagCombinationOfImpl::construct(&raw mut (*this).domains, domains, domains_2);
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> variant_2<__traits<Flag, Flag>, UnionFlag> {
        let mut seed =
            DomainBaseFlagOneOfImpl::maybe_get_random_seed_flag_one_of_impl(this as *mut DomainBaseFlagOneOfImpl, prng);
        if seed.to_bool() {
            return *OptionalFlag::deref_mut(&raw mut seed);
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        switch_3::<2, _, _>(
            uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(&raw mut prng, 0, NUM_DOMAINS),
            OneOfImplInitClosure::<Self> { this_: this, prng: &raw mut prng },
        )
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut variant_2<__traits<Flag, Flag>, UnionFlag>,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if NUM_DOMAINS > 1 && !only_shrink && bernoulli(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(&raw mut prng, 1, NUM_DOMAINS);
            let mut index = (*val).index();
            index = index.wrapping_add(offset);
            if index >= NUM_DOMAINS {
                index = index.wrapping_sub(NUM_DOMAINS);
            }
            switch::<2, _>(index, OneOfImplMutateClosureFlag { this_: this, val, prng: &raw mut prng });
        } else {
            switch::<2, _>(
                (*val).index(),
                OneOfImplMutateClosureFlag_2 {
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
    pub unsafe fn get_value(this: *const Self, v: *const variant_2<__traits<Flag, Flag>, UnionFlag>) -> Flag {
        switch_3::<2, _, _>((*v).index(), OneOfImplGetValueClosureFlag { this_: this, v })
    }

    #[inline]
    pub unsafe fn from_value(this: *const Self, v: *const Flag) -> OptionalFlag {
        let mut res = OptionalFlag::new();
        let try_one_corpus =
            OneOfImplFromValueClosure::<Self, Flag, OptionalFlag> { this_: this, v, res: &raw mut res };
        apply_index_from_value_closure_2_4(OneOfImplFromValueClosure_2::<Self, Flag, OptionalFlag> {
            try_one_corpus: &raw const try_one_corpus,
        });
        res
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> VariantPrinter<TupleFlagBitFlagCombinationOfImpl> {
        VariantPrinter::<TupleFlagBitFlagCombinationOfImpl> { inner: &raw const (*this).domains }
    }

    #[inline]
    pub unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> OptionalFlag {
        parse_with_domain_variant::<_, _, 2>(&raw const (*this).domains, obj)
    }

    #[inline]
    pub unsafe fn serialize_corpus(
        ret: *mut IRObject,
        this: *const Self,
        v: *const variant_2<__traits<Flag, Flag>, UnionFlag>,
    ) {
        serialize_with_domain_variant_2(ret, &raw const (*this).domains, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const variant_2<__traits<Flag, Flag>, UnionFlag>,
    ) {
        switch_2::<2, _, _>(
            ret,
            (*corpus_value).index(),
            OneOfImplValidateCorpusValueClosureFlag { this_: this, corpus_value },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplI32 {
    pub base: DomainBaseI32ElementOfImpl,
    pub domains: TupleElementOfImplArbitraryImpl<ElementOfImpl<i32>, ArbitraryImpl<i32>>,
}

impl OneOfImplI32 {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBaseI32ElementOfImpl) =
            DomainBaseI32ElementOfImpl::new_copy(other as *const DomainBaseI32ElementOfImpl);
        TupleElementOfImplArbitraryImpl::construct_copy(&raw mut (*this).domains, &raw const (*other).domains);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        *(this as *mut DomainBaseI32ElementOfImpl) =
            DomainBaseI32ElementOfImpl::new_move(other as *mut DomainBaseI32ElementOfImpl);
        TupleElementOfImplArbitraryImpl::construct_move(&raw mut (*this).domains, &raw mut (*other).domains);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleElementOfImplArbitraryImpl::destroy(&raw mut (*this).domains);
        DomainBaseI32ElementOfImpl::destroy(this as *mut DomainBaseI32ElementOfImpl);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, domains: *mut ElementOfImpl<i32>, domains_2: *mut ArbitraryImpl<i32>) {
        *(this as *mut DomainBaseI32ElementOfImpl) = DomainBaseI32ElementOfImpl::new();
        TupleElementOfImplArbitraryImpl::construct(&raw mut (*this).domains, domains, domains_2);
    }

    #[inline]
    pub unsafe fn init(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> variant_2<__traits<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32> {
        let mut seed = DomainBaseI32ElementOfImpl::maybe_get_random_seed_bit_gen_ref_2::<
            OptionalElementOfImplCorpusTypeVariantI32,
        >(this as *mut DomainBaseI32ElementOfImpl, prng);
        if OptionalElementOfImplCorpusTypeVariantI32::to_bool_2(&raw const seed) {
            return *OptionalElementOfImplCorpusTypeVariantI32::deref_mut_2(&raw mut seed);
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        switch_3::<2, _, _>(
            uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(&raw mut prng, 0, NUM_DOMAINS),
            OneOfImplInitClosure::<Self> { this_: this, prng: &raw mut prng },
        )
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut variant_2<__traits<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if NUM_DOMAINS > 1 && !only_shrink && bernoulli(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(&raw mut prng, 1, NUM_DOMAINS);
            let mut index = (*val).index();
            index = index.wrapping_add(offset);
            if index >= NUM_DOMAINS {
                index = index.wrapping_sub(NUM_DOMAINS);
            }
            switch::<2, _>(index, OneOfImplMutateClosureI32 { this_: this, val, prng: &raw mut prng });
        } else {
            switch::<2, _>(
                (*val).index(),
                OneOfImplMutateClosureI32_2 {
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
    pub unsafe fn get_value(
        this: *const Self,
        v: *const variant_2<__traits<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
    ) -> i32 {
        switch_3::<2, _, _>((*v).index(), OneOfImplGetValueClosureI32 { this_: this, v })
    }

    #[inline]
    pub unsafe fn from_value(this: *const Self, v: *const i32) -> OptionalElementOfImplCorpusTypeVariantI32 {
        let mut res = OptionalElementOfImplCorpusTypeVariantI32::new();
        let try_one_corpus = OneOfImplFromValueClosure::<Self, i32, OptionalElementOfImplCorpusTypeVariantI32> {
            this_: this,
            v,
            res: &raw mut res,
        };
        apply_index_from_value_closure_2_3(OneOfImplFromValueClosure_2::<
            Self,
            i32,
            OptionalElementOfImplCorpusTypeVariantI32,
        > {
            try_one_corpus: &raw const try_one_corpus,
        });
        res
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> VariantPrinterI32 {
        VariantPrinterI32 { inner: &raw const (*this).domains }
    }

    #[inline]
    pub unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> OptionalElementOfImplCorpusTypeVariantI32 {
        parse_with_domain_variant::<_, _, 2>(&raw const (*this).domains, obj)
    }

    #[inline]
    pub unsafe fn serialize_corpus(
        ret: *mut IRObject,
        this: *const Self,
        v: *const variant_2<__traits<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
    ) {
        serialize_with_domain_variant_2(ret, &raw const (*this).domains, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const variant_2<__traits<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
    ) {
        switch_2::<2, _, _>(
            ret,
            (*corpus_value).index(),
            OneOfImplValidateCorpusValueClosureI32 { this_: this, corpus_value },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplU32 {
    pub base: DomainBaseU32ElementOfImpl,
    pub domains: TupleElementOfImplU32<ElementOfImpl<u32>>,
}

impl OneOfImplU32 {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBaseU32ElementOfImpl) =
            DomainBaseU32ElementOfImpl::new_copy(other as *const DomainBaseU32ElementOfImpl);
        TupleElementOfImplU32::<ElementOfImpl<u32>>::construct_copy(
            &raw mut (*this).domains,
            &raw const (*other).domains,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        *(this as *mut DomainBaseU32ElementOfImpl) =
            DomainBaseU32ElementOfImpl::new_move(other as *mut DomainBaseU32ElementOfImpl);
        TupleElementOfImplU32::construct_move(&raw mut (*this).domains, &raw mut (*other).domains);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleElementOfImplU32::destroy(&raw mut (*this).domains);
        DomainBaseU32ElementOfImpl::destroy(this as *mut DomainBaseU32ElementOfImpl);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, domains: *mut ElementOfImpl<u32>, domains_2: *mut InRangeImpl<u32>) {
        *(this as *mut DomainBaseU32ElementOfImpl) = DomainBaseU32ElementOfImpl::new();
        TupleElementOfImplU32::construct(&raw mut (*this).domains, domains, domains_2);
    }

    #[inline]
    pub unsafe fn init(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> variant_2<__traits<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32> {
        let mut seed = DomainBaseU32ElementOfImpl::maybe_get_random_seed_u32_one_of_impl(
            this as *mut DomainBaseU32ElementOfImpl,
            prng,
        );
        if OptionalElementOfImplCorpusTypeVariantU32::to_bool_2(&raw const seed) {
            return *OptionalElementOfImplCorpusTypeVariantU32::deref_mut_2(&raw mut seed);
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        switch_3::<2, _, _>(
            uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(&raw mut prng, 0, NUM_DOMAINS),
            OneOfImplInitClosure::<Self> { this_: this, prng: &raw mut prng },
        )
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut variant_2<__traits<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if NUM_DOMAINS > 1 && !only_shrink && bernoulli(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(&raw mut prng, 1, NUM_DOMAINS);
            let mut index = (*val).index();
            index = index.wrapping_add(offset);
            if index >= NUM_DOMAINS {
                index = index.wrapping_sub(NUM_DOMAINS);
            }
            switch::<2, _>(index, OneOfImplMutateClosureU32 { this_: this, val, prng: &raw mut prng });
        } else {
            switch::<2, _>(
                (*val).index(),
                OneOfImplMutateClosureU32_2 {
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
    pub unsafe fn get_value(
        this: *const Self,
        v: *const variant_2<__traits<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
    ) -> u32 {
        switch_3::<2, _, _>((*v).index(), OneOfImplGetValueClosureU32 { this_: this, v })
    }

    #[inline]
    pub unsafe fn from_value(this: *const Self, v: *const u32) -> OptionalElementOfImplCorpusTypeVariantU32 {
        let mut res = OptionalElementOfImplCorpusTypeVariantU32::new();
        let try_one_corpus = OneOfImplFromValueClosure::<Self, u32, OptionalElementOfImplCorpusTypeVariantU32> {
            this_: this,
            v,
            res: &raw mut res,
        };
        apply_index_from_value_closure_2_2(OneOfImplFromValueClosure_2::<
            Self,
            u32,
            OptionalElementOfImplCorpusTypeVariantU32,
        > {
            try_one_corpus: &raw const try_one_corpus,
        });
        res
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> VariantPrinter<TupleElementOfImplU32<ElementOfImpl<u32>>> {
        VariantPrinter::<TupleElementOfImplU32<ElementOfImpl<u32>>> { inner: &raw const (*this).domains }
    }

    #[inline]
    pub unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> OptionalElementOfImplCorpusTypeVariantU32 {
        parse_with_domain_variant::<_, _, 2>(&raw const (*this).domains, obj)
    }

    #[inline]
    pub unsafe fn serialize_corpus(
        ret: *mut IRObject,
        this: *const Self,
        v: *const variant_2<__traits<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
    ) {
        serialize_with_domain_variant_2(ret, &raw const (*this).domains, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const variant_2<__traits<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
    ) {
        switch_2::<2, _, _>(
            ret,
            (*corpus_value).index(),
            OneOfImplValidateCorpusValueClosureU32 { this_: this, corpus_value },
        );
    }
}

impl OneOfImplExtMulPairwiseTreeClosure {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBaseFuzzExtMulPairwiseTree) =
            DomainBaseFuzzExtMulPairwiseTree::new_copy_domain_base_3(other as *const DomainBaseFuzzExtMulPairwiseTree);
        TupleFuzzExtMulPairwiseTree::construct_copy_tuple_3(&raw mut (*this).domains, &raw const (*other).domains);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleFuzzExtMulPairwiseTree::destroy_2(&raw mut (*this).domains);
        DomainBaseFuzzExtMulPairwiseTree::destroy(this as *mut DomainBaseFuzzExtMulPairwiseTree);
    }

    #[inline]
    pub unsafe fn init(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType> {
        let mut seed = DomainBaseFuzzExtMulPairwiseTree::maybe_get_random_seed_bit_gen_ref_5::<(), ()>(
            this as *mut DomainBaseFuzzExtMulPairwiseTree,
            prng,
        );
        if optional_2::to_bool_3(&raw const seed) {
            return *optional_2::deref_mut_3(&raw mut seed);
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        switch_3::<3, _, _>(
            uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(&raw mut prng, 0, NUM_DOMAINS_MAP_IMPL),
            OneOfImplInitClosure::<Self> { this_: this, prng: &raw mut prng },
        )
    }

    #[inline]
    pub unsafe fn get_value(
        this: *const Self,
        v: *const variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
    ) -> FuzzExtMulPairwiseTree {
        switch_3::<3, _, _>(
            variant::<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>::index(v),
            OneOfImplGetValueClosure::<
                Self,
                variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
            > {
                this_: this,
                v,
            },
        )
    }

    #[inline]
    pub unsafe fn from_value(
        this: *const Self,
        v: *const FuzzExtMulPairwiseTree,
    ) -> optional_2<
        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
        OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    > {
        let mut res = optional_2::<
            variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
            OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
        >::new();
        let try_one_corpus = OneOfImplFromValueClosureFuzzExtMulPairwiseTree { this_: this, v, res: &raw mut res };
        apply_index_from_value_closure_3_2(OneOfImplFromValueClosureFuzzExtMulPairwiseTree_2 {
            try_one_corpus: &raw const try_one_corpus,
        });
        res
    }

    #[inline]
    pub unsafe fn parse_corpus(
        this: *const Self,
        obj: *const IRObject,
    ) -> optional_2<
        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
        OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    > {
        parse_with_domain_variant::<_, _, 3>(&raw const (*this).domains, obj)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplI8 {
    pub base: DomainBaseI8OneOfImpl,
    pub domains: TupleI8InRangeImpl,
}

impl OneOfImplI8 {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBaseI8OneOfImpl) = DomainBaseI8OneOfImpl::new_copy(other as *const DomainBaseI8OneOfImpl);
        TupleI8InRangeImpl::construct_copy(&raw mut (*this).domains, &raw const (*other).domains);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        *(this as *mut DomainBaseI8OneOfImpl) = DomainBaseI8OneOfImpl::new_move(other as *mut DomainBaseI8OneOfImpl);
        TupleI8InRangeImpl::construct_move(&raw mut (*this).domains, &raw mut (*other).domains);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleI8InRangeImpl::destroy(&raw mut (*this).domains);
        DomainBaseI8OneOfImpl::destroy(this as *mut DomainBaseI8OneOfImpl);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, domains: *mut InRangeImpl<i8>, domains_2: *mut ElementOfImpl<i8>) {
        *(this as *mut DomainBaseI8OneOfImpl) = DomainBaseI8OneOfImpl::new();
        TupleI8InRangeImpl::construct(&raw mut (*this).domains, domains, domains_2);
    }

    #[inline]
    pub unsafe fn init(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> variant_2<__traits<i8, ElementOfImplCorpusType>, UnionI8> {
        let mut seed = DomainBaseI8OneOfImpl::maybe_get_random_seed_bit_gen_ref_2::<OptionalI8Variant>(
            this as *mut DomainBaseI8OneOfImpl,
            prng,
        );
        if OptionalI8Variant::to_bool_2(&raw const seed) {
            return *OptionalI8Variant::deref_mut_2(&raw mut seed);
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        switch_3::<2, _, _>(
            uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(&raw mut prng, 0, NUM_DOMAINS),
            OneOfImplInitClosure::<Self> { this_: this, prng: &raw mut prng },
        )
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut variant_2<__traits<i8, ElementOfImplCorpusType>, UnionI8>,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if NUM_DOMAINS > 1 && !only_shrink && bernoulli(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(&raw mut prng, 1, NUM_DOMAINS);
            let mut index = (*val).index();
            index = index.wrapping_add(offset);
            if index >= NUM_DOMAINS {
                index = index.wrapping_sub(NUM_DOMAINS);
            }
            switch::<2, _>(index, OneOfImplMutateClosureI8 { this_: this, val, prng: &raw mut prng });
        } else {
            switch::<2, _>(
                (*val).index(),
                OneOfImplMutateClosureI8_2 {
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
    pub unsafe fn get_value(
        this: *const Self,
        v: *const variant_2<__traits<i8, ElementOfImplCorpusType>, UnionI8>,
    ) -> i8 {
        switch_3::<2, _, _>((*v).index(), OneOfImplGetValueClosureI8 { this_: this, v })
    }

    #[inline]
    pub unsafe fn from_value(this: *const Self, v: *const i8) -> OptionalI8Variant {
        let mut res = OptionalI8Variant::new();
        let try_one_corpus =
            OneOfImplFromValueClosure::<Self, i8, OptionalI8Variant> { this_: this, v, res: &raw mut res };
        apply_index_from_value_closure_2(OneOfImplFromValueClosure_2::<Self, i8, OptionalI8Variant> {
            try_one_corpus: &raw const try_one_corpus,
        });
        res
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> VariantPrinter<TupleI8InRangeImpl> {
        VariantPrinter::<TupleI8InRangeImpl> { inner: &raw const (*this).domains }
    }

    #[inline]
    pub unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> OptionalI8Variant {
        parse_with_domain_variant::<_, _, 2>(&raw const (*this).domains, obj)
    }

    #[inline]
    pub unsafe fn serialize_corpus(
        ret: *mut IRObject,
        this: *const Self,
        v: *const variant_2<__traits<i8, ElementOfImplCorpusType>, UnionI8>,
    ) {
        serialize_with_domain_variant_2(ret, &raw const (*this).domains, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const variant_2<__traits<i8, ElementOfImplCorpusType>, UnionI8>,
    ) {
        switch_2::<2, _, _>(
            ret,
            (*corpus_value).index(),
            OneOfImplValidateCorpusValueClosureI8 { this_: this, corpus_value },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplConstructorOfClosure {
    pub base: DomainBaseConstructorOfClosureOneOfImpl,
    pub domains: TupleConstructorOfClosure,
}

impl OneOfImplConstructorOfClosure {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBaseConstructorOfClosureOneOfImpl) =
            DomainBaseConstructorOfClosureOneOfImpl::new_copy_domain_base_3(
                other as *const DomainBaseConstructorOfClosureOneOfImpl,
            );
        TupleConstructorOfClosure::construct_copy(&raw mut (*this).domains, &raw const (*other).domains);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        *(this as *mut DomainBaseConstructorOfClosureOneOfImpl) =
            DomainBaseConstructorOfClosureOneOfImpl::new_move(other as *mut DomainBaseConstructorOfClosureOneOfImpl);
        TupleConstructorOfClosure::construct_move(&raw mut (*this).domains, &raw mut (*other).domains);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleConstructorOfClosure::destroy(&raw mut (*this).domains);
        DomainBaseConstructorOfClosureOneOfImpl::destroy(this as *mut DomainBaseConstructorOfClosureOneOfImpl);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, domains: *mut MapImplNumTypeVariant, domains_2: *mut MapImplNumType) {
        *(this as *mut DomainBaseConstructorOfClosureOneOfImpl) = DomainBaseConstructorOfClosureOneOfImpl::new();
        TupleConstructorOfClosure::construct(&raw mut (*this).domains, domains, domains_2);
    }

    #[inline]
    pub unsafe fn init(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple> {
        let mut seed = DomainBaseConstructorOfClosureOneOfImpl::maybe_get_random_seed_bit_gen_ref_5::<(), ()>(
            this as *mut DomainBaseConstructorOfClosureOneOfImpl,
            prng,
        );
        if optional_2::to_bool_3(&raw const seed) {
            return *optional_2::deref_mut_3(&raw mut seed);
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        switch_3::<2, _, _>(
            uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(&raw mut prng, 0, NUM_DOMAINS),
            OneOfImplInitClosure::<Self> { this_: this, prng: &raw mut prng },
        )
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if NUM_DOMAINS > 1 && !only_shrink && bernoulli(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(&raw mut prng, 1, NUM_DOMAINS);
            let mut index = variant_3::<8, CopyAssignmentElementOfImplCorpusTypeTuple>::index(val);
            index = index.wrapping_add(offset);
            if index >= NUM_DOMAINS {
                index = index.wrapping_sub(NUM_DOMAINS);
            }
            switch::<2, _>(
                index,
                OneOfImplMutateClosure_2::<Self, variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>> {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                },
            );
        } else {
            switch::<2, _>(
                variant_3::<8, CopyAssignmentElementOfImplCorpusTypeTuple>::index(val),
                OneOfImplMutateClosure::<Self, variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>> {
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
    pub unsafe fn get_value(
        this: *const Self,
        v: *const variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
    ) -> ValType {
        switch_3::<2, _, _>(
            variant_3::<8, CopyAssignmentElementOfImplCorpusTypeTuple>::index(v),
            OneOfImplGetValueClosure::<Self, variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>> {
                this_: this,
                v,
            },
        )
    }

    #[inline]
    pub unsafe fn from_value(
        this: *const Self,
        v: *const ValType,
    ) -> optional_2<
        variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
        OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
    > {
        let mut res = optional_2::<
            variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
            OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
        >::new();
        let try_one_corpus = OneOfImplFromValueClosureConstructorOfClosure { this_: this, v, res: &raw mut res };
        apply_index_from_value_closure_2_5(OneOfImplFromValueClosureConstructorOfClosure_2 {
            try_one_corpus: &raw const try_one_corpus,
        });
        res
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> VariantPrinter<TupleConstructorOfClosure> {
        VariantPrinter::<TupleConstructorOfClosure> { inner: &raw const (*this).domains }
    }

    #[inline]
    pub unsafe fn parse_corpus(
        this: *const Self,
        obj: *const IRObject,
    ) -> optional_2<
        variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
        OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
    > {
        parse_with_domain_variant::<_, _, 2>(&raw const (*this).domains, obj)
    }

    #[inline]
    pub unsafe fn serialize_corpus(
        ret: *mut IRObject,
        this: *const Self,
        v: *const variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
    ) {
        serialize_with_domain_variant::<_, _, 2>(ret, &raw const (*this).domains, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
    ) {
        switch_2::<2, _, _>(
            ret,
            variant_3::<8, CopyAssignmentElementOfImplCorpusTypeTuple>::index(corpus_value),
            OneOfImplValidateCorpusValueClosure::<Self, variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>> {
                this_: this,
                corpus_value,
            },
        );
    }
}

impl OneOfImplInitClosure<OneOfImplValue> {
    #[inline]
    pub unsafe fn call(ret: *mut VariantCopyableAny, this: *const Self, i: integral_constant<usize>) {
        *ret = {
            rt::temp!(t, CopyableAny);
            Domain::init(t.p(), get_mut_0_tuple(&raw mut (*(*this).this_).domains), *(*this).prng);
            VariantCopyableAny::with_in_place_index_t::<CopyableAny, *mut CopyableAny>(IN_PLACE_INDEX_0, t.live())
        };
    }

    #[inline]
    pub unsafe fn call_value(ret: *mut VariantCopyableAny, this: *const Self, i: integral_constant<usize>) {
        *ret = {
            rt::temp!(t, CopyableAny);
            Domain::init(t.p(), get_mut_1_tuple(&raw mut (*(*this).this_).domains), *(*this).prng);
            VariantCopyableAny::with_in_place_index_t_1::<CopyableAny, *mut CopyableAny>(IN_PLACE_INDEX_1, t.live())
        };
    }

    #[inline]
    pub unsafe fn call_value_2(ret: *mut VariantCopyableAny, this: *const Self, i: integral_constant<usize>) {
        *ret = {
            rt::temp!(t, CopyableAny);
            Domain::init(t.p(), get_mut_2_tuple(&raw mut (*(*this).this_).domains), *(*this).prng);
            VariantCopyableAny::with_in_place_index_t_2::<CopyableAny>(IN_PLACE_INDEX_2, t.live())
        };
    }

    #[inline]
    pub unsafe fn call_value_3(ret: *mut VariantCopyableAny, this: *const Self, i: integral_constant<usize>) {
        *ret = {
            rt::temp!(t, CopyableAny);
            Domain::init(t.p(), get_mut_3_tuple(&raw mut (*(*this).this_).domains), *(*this).prng);
            VariantCopyableAny::with_in_place_index_t_3(IN_PLACE_INDEX_3, t.live())
        };
    }
}

impl OneOfImplInitClosureValue {
    #[inline]
    pub unsafe fn call(
        ret: *mut variant<TraitsString, CopyConstructorStringTuple>,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        *ret = {
            rt::temp!(t, CopyableAny);
            Domain::init(t.p(), get_mut_0_2(&raw mut (*(*this).this_).domains), *(*this).prng);
            variant::<TraitsString, CopyConstructorStringTuple>::with_in_place_index_t_0(IN_PLACE_INDEX_0, t.live())
        };
    }

    #[inline]
    pub unsafe fn call_fn(
        ret: *mut variant<TraitsString, CopyConstructorStringTuple>,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, TupleList<list<CopyableAny, allocator<CopyableAny>>>);
            MapImplValueVector::init_bit_gen_ref::<Domain<Value>>(
                t.p(),
                get_mut_1_2(&raw mut (*(*this).this_).domains),
                *(*this).prng,
            );
            variant::construct::<TupleList<list<CopyableAny, allocator<CopyableAny>>>>(ret, IN_PLACE_INDEX_1, t.live());
        }
    }

    #[inline]
    pub unsafe fn call_fn_2(
        ret: *mut variant<TraitsString, CopyConstructorStringTuple>,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        {
            rt::temp!(
                t,
                TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>
            );
            MapImplStringMap::init_bit_gen_ref::<AggregateOfImplStringValue>(
                t.p(),
                get_mut_2::<2, _, _, _, 232>(&raw mut (*(*this).this_).domains),
                *(*this).prng,
            );
            variant::construct_2::<
                TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
            >(ret, IN_PLACE_INDEX_2, t.live());
        }
    }
}

impl OneOfImplInitClosure<OneOfImplRecursionGroup> {
    #[inline]
    pub unsafe fn call(ret: *mut VariantVariant, this: *const Self, i: integral_constant<usize>) {
        {
            rt::temp!(t, TupleVariant);
            AggregateOfImplSubType::init_bit_gen_ref(
                t.p(),
                get_mut_recursion_group_0(&raw mut (*(*this).this_).domains),
                *(*this).prng,
            );
            VariantVariant::construct_0(ret, IN_PLACE_INDEX_0, t.live());
        }
    }

    #[inline]
    pub unsafe fn call_recursion_group(ret: *mut VariantVariant, this: *const Self, i: integral_constant<usize>) {
        {
            rt::temp!(t, TupleVariant);
            AggregateOfImplSubType::init_bit_gen_ref(
                t.p(),
                get_mut_recursion_group_1(&raw mut (*(*this).this_).domains),
                *(*this).prng,
            );
            VariantVariant::construct::<TupleVariant>(ret, IN_PLACE_INDEX_1, t.live());
        }
    }
}

impl OneOfImplInitClosure<OneOfImplFlag> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> variant_2<__traits<Flag, Flag>, UnionFlag> {
        variant_2::new_in_place_index_t(
            IN_PLACE_INDEX_0,
            BitFlagCombinationOfImpl::init(get_mut_flag_0(&raw mut (*(*this).this_).domains), *(*this).prng),
        )
    }

    #[inline]
    pub unsafe fn call_flag(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> variant_2<__traits<Flag, Flag>, UnionFlag> {
        variant_2::new_in_place_index_t_1(
            IN_PLACE_INDEX_1,
            BitFlagCombinationOfImpl::init(get_mut_flag_1(&raw mut (*(*this).this_).domains), *(*this).prng),
        )
    }
}

impl OneOfImplInitClosure<OneOfImplI32> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> variant_2<__traits<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32> {
        variant_2::new_in_place_index_t(
            IN_PLACE_INDEX_0,
            ElementOfImpl::init(get_mut_arbitrary_impl_0(&raw mut (*(*this).this_).domains), *(*this).prng),
        )
    }

    #[inline]
    pub unsafe fn call_i32(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> variant_2<__traits<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32> {
        variant_2::new_in_place_index_t_1(
            IN_PLACE_INDEX_1,
            ArbitraryImpl::init(get_mut_arbitrary_impl_1(&raw mut (*(*this).this_).domains), *(*this).prng),
        )
    }
}

impl OneOfImplInitClosure<OneOfImplU32> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> variant_2<__traits<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32> {
        variant_2::new_in_place_index_t(
            IN_PLACE_INDEX_0,
            <ElementOfImpl<u32>>::init_u32(
                get_mut_u32_in_range_impl_0(&raw mut (*(*this).this_).domains),
                *(*this).prng,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_u32(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> variant_2<__traits<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32> {
        variant_2::new_in_place_index_t_1(
            IN_PLACE_INDEX_1,
            InRangeImpl::<u32>::init(get_mut_u32_in_range_impl_1(&raw mut (*(*this).this_).domains), *(*this).prng),
        )
    }
}

impl OneOfImplInitClosure<OneOfImplExtMulPairwiseTreeClosure> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType> {
        variant::with_in_place_index_t::<ElementOfImplCorpusType, _>(
            IN_PLACE_INDEX_0,
            ElementOfImpl::init_bit_gen_ref(get_mut_0_2(&raw mut (*(*this).this_).domains), *(*this).prng),
        )
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType> {
        variant::with_in_place_index_t_1::<ElementOfImplCorpusType, _>(
            IN_PLACE_INDEX_1,
            ElementOfImpl::init_bit_gen_ref(get_mut_1_2(&raw mut (*(*this).this_).domains), *(*this).prng),
        )
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree_2(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType> {
        variant::with_in_place_index_t_2(
            IN_PLACE_INDEX_2,
            &mut MapImplWasmOpcode::init(
                get_mut_2::<2, _, _, _, 160>(&raw mut (*(*this).this_).domains),
                *(*this).prng,
            ),
        )
    }
}

impl OneOfImplInitClosure<OneOfImplI8> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> variant_2<__traits<i8, ElementOfImplCorpusType>, UnionI8> {
        variant_2::new_in_place_index_t(
            IN_PLACE_INDEX_0,
            InRangeImpl::<i8>::init(get_mut_i8_element_of_impl_0(&raw mut (*(*this).this_).domains), *(*this).prng),
        )
    }

    #[inline]
    pub unsafe fn call_i8(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> variant_2<__traits<i8, ElementOfImplCorpusType>, UnionI8> {
        variant_2::new_in_place_index_t_1(
            IN_PLACE_INDEX_1,
            ElementOfImpl::init(get_mut_i8_element_of_impl_1(&raw mut (*(*this).this_).domains), *(*this).prng),
        )
    }
}

impl OneOfImplInitClosure<OneOfImplConstructorOfClosure> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple> {
        variant_3::<8, CopyAssignmentElementOfImplCorpusTypeTuple>::new_in_place_index_t_element_of_impl_corpus_type_tuple(IN_PLACE_INDEX_0, &mut MapImplNumTypeVariant::init_constructor_of_closure(get_mut_constructor_of_closure_0_constructor_of_closure(&raw mut (*(*this).this_).domains), *(*this).prng))
    }

    #[inline]
    pub unsafe fn call_constructor_of_closure(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple> {
        variant_3::new_in_place_index_t_1::<TupleTuple<tuple_1_4>, _>(
            IN_PLACE_INDEX_1,
            MapImplNumType::init::<tuple_1_4>(
                get_mut_constructor_of_closure_1_constructor_of_closure(&raw mut (*(*this).this_).domains),
                *(*this).prng,
            ),
        )
    }
}

impl OneOfImplMutateClosureValue {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        let domain = get_mut_0_2(&raw mut (*(*this).this_).domains);
        {
            rt::temp!(t, CopyableAny);
            variant::<TraitsString, CopyConstructorStringTuple>::emplace_with_args::<CopyableAny, 0>((*this).val, {
                Domain::init(t.p(), domain, *(*this).prng);
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_value(this: *const Self, i: integral_constant<usize>) {
        let domain = get_mut_1_2(&raw mut (*(*this).this_).domains);
        {
            rt::temp!(t, TupleList<list<CopyableAny, allocator<CopyableAny>>>);
            variant::emplace_with_args_1::<
                TupleList<list<CopyableAny, allocator<CopyableAny>>>,
                *mut UnionCopyableAnyList,
            >((*this).val, {
                MapImplValueVector::init_bit_gen_ref::<Domain<Value>>(t.p(), domain, *(*this).prng);
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn call_value_2(this: *const Self, i: integral_constant<usize>) {
        let domain = get_mut_2::<2, _, _, _, 232>(&raw mut (*(*this).this_).domains);
        {
            rt::temp!(
                t,
                TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>
            );
            variant::emplace_with_args_2::<
                TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
            >((*this).val, {
                MapImplStringMap::init_bit_gen_ref::<AggregateOfImplStringValue>(t.p(), domain, *(*this).prng);
                t.live()
            });
        }
    }
}

impl
    OneOfImplMutateClosure_2<
        OneOfImplExtMulPairwiseTreeClosure,
        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        let domain = get_mut_0_2(&raw mut (*(*this).this_).domains);
        variant::<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>::emplace_with_args::<
            ElementOfImplCorpusType,
            0,
        >((*this).val, &mut ElementOfImpl::init_bit_gen_ref(domain, *(*this).prng));
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree(this: *const Self, i: integral_constant<usize>) {
        let domain = get_mut_1_2(&raw mut (*(*this).this_).domains);
        variant::<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>::emplace_with_args::<
            ElementOfImplCorpusType,
            1,
        >((*this).val, &mut ElementOfImpl::init_bit_gen_ref(domain, *(*this).prng));
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree_2(this: *const Self, i: integral_constant<usize>) {
        let domain = get_mut_2::<2, _, _, _, 160>(&raw mut (*(*this).this_).domains);
        variant::<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>::emplace_with_args::<
            tuple_13<ElementOfImplCorpusType, u8, bool>,
            2,
        >((*this).val, &mut MapImplWasmOpcode::init(domain, *(*this).prng));
    }
}

impl OneOfImplMutateClosure<OneOfImplValue, VariantCopyableAny> {
    #[inline]
    pub unsafe fn call_value(this: *const Self, i: integral_constant<usize>) {
        let domain = get_mut_1_tuple(&raw mut (*(*this).this_).domains);
        Domain::mutate(domain, get_mut_variant_1_2((*this).val), *(*this).prng, (*this).metadata, *(*this).only_shrink);
    }
}

impl OneOfImplMutateClosureValue_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        let domain = get_mut_0_2(&raw mut (*(*this).this_).domains);
        Domain::mutate(domain, get_mut_variant_0_2((*this).val), *(*this).prng, (*this).metadata, *(*this).only_shrink);
    }

    #[inline]
    pub unsafe fn call_fn(this: *const Self, i: integral_constant<usize>) {
        let domain = get_mut_1_2(&raw mut (*(*this).this_).domains);
        MapImplValueVector::mutate::<
            SequenceContainerOfImplValue,
            vector<Value, allocator<Value>>,
            Domain<Value>,
            list<CopyableAny, allocator<CopyableAny>>,
            bool,
            optional<bool>,
            false,
        >(
            domain,
            get_mut_variant_1_2::<TupleList<list<CopyableAny, allocator<CopyableAny>>>, _, _, *mut UnionCopyableAnyList>(
                (*this).val,
            ),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_fn_2(this: *const Self, i: integral_constant<usize>) {
        let domain = get_mut_2::<2, _, _, _, 232>(&raw mut (*(*this).this_).domains);
        MapImplStringMap::mutate::<
            AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>,
            MapValueString,
            AggregateOfImplStringValue,
            list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
            bool,
            optional<bool>,
            { CONTAINER_HAS_MEMORY_DICT },
        >(
            domain,
            get_mut::<
                2,
                _,
                TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
                *mut __impl<__copy_assignment<TraitsString, CopyConstructorStringTuple>>,
                *mut UnionCopyableAnyList,
                (),
            >((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl OneOfImplMutateClosure<OneOfImplRecursionGroup, VariantVariant> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        let domain = get_mut_recursion_group_0(&raw mut (*(*this).this_).domains);
        AggregateOfImplSubType::mutate::<
            list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
            ElementOfImplCorpusType,
        >(domain, get_mut_variant_0_2((*this).val), *(*this).prng, (*this).metadata, *(*this).only_shrink);
    }

    #[inline]
    pub unsafe fn call_recursion_group(this: *const Self, i: integral_constant<usize>) {
        let domain = get_mut_recursion_group_1(&raw mut (*(*this).this_).domains);
        AggregateOfImplSubType::mutate::<
            list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
            ElementOfImplCorpusType,
        >(domain, get_mut_variant_1_2((*this).val), *(*this).prng, (*this).metadata, *(*this).only_shrink);
    }
}

impl OneOfImplMutateClosureFlag_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        let domain = get_mut_flag_0(&raw mut (*(*this).this_).domains);
        BitFlagCombinationOfImpl::mutate(
            domain,
            get_mut_variant_0((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_flag(this: *const Self, i: integral_constant<usize>) {
        let domain = get_mut_flag_1(&raw mut (*(*this).this_).domains);
        BitFlagCombinationOfImpl::mutate(
            domain,
            get_mut_variant_1((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl OneOfImplMutateClosureI32_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        let domain = get_mut_arbitrary_impl_0(&raw mut (*(*this).this_).domains);
        ElementOfImpl::mutate(
            domain,
            get_mut_variant_0((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_i32(this: *const Self, i: integral_constant<usize>) {
        let domain = get_mut_arbitrary_impl_1(&raw mut (*(*this).this_).domains);
        ArbitraryImpl::<i32>::mutate(
            domain,
            get_mut_variant_1((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl OneOfImplMutateClosureU32_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        let domain = get_mut_u32_in_range_impl_0(&raw mut (*(*this).this_).domains);
        <ElementOfImpl<u32>>::mutate_u32(
            domain,
            get_mut_variant_0((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_u32(this: *const Self, i: integral_constant<usize>) {
        let domain = get_mut_u32_in_range_impl_1(&raw mut (*(*this).this_).domains);
        InRangeImpl::<u32>::mutate(
            domain,
            get_mut_variant_1((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl
    OneOfImplMutateClosure<
        OneOfImplExtMulPairwiseTreeClosure,
        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        let domain = get_mut_0_2(&raw mut (*(*this).this_).domains);
        ElementOfImpl::mutate(
            domain,
            get_mut::<
                0,
                _,
                ElementOfImplCorpusType,
                *mut __impl<__copy_assignment<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>,
                __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>,
                *mut __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>,
            >((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree(this: *const Self, i: integral_constant<usize>) {
        let domain = get_mut_1_2(&raw mut (*(*this).this_).domains);
        ElementOfImpl::mutate(
            domain,
            get_mut::<
                1,
                _,
                ElementOfImplCorpusType,
                *mut __impl<__copy_assignment<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>,
                __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>,
                *mut __union_0<UnionElementOfImplCorpusTypeTuple2, ElementOfImplCorpusType, ElementOfImplCorpusType>,
            >((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree_2(this: *const Self, i: integral_constant<usize>) {
        let domain = get_mut_2::<2, _, _, _, 160>(&raw mut (*(*this).this_).domains);
        MapImplWasmOpcode::mutate(domain, get((*this).val), *(*this).prng, (*this).metadata, *(*this).only_shrink);
    }
}

impl OneOfImplMutateClosureI8_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        let domain = get_mut_i8_element_of_impl_0(&raw mut (*(*this).this_).domains);
        InRangeImpl::<i8>::mutate(
            domain,
            get_mut_variant_0((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_i8(this: *const Self, i: integral_constant<usize>) {
        let domain = get_mut_i8_element_of_impl_1(&raw mut (*(*this).this_).domains);
        ElementOfImpl::mutate(
            domain,
            get_mut_variant_1::<
                ElementOfImplCorpusType,
                _,
                _,
                *mut UnionTriviallyAvailable_3<1, ElementOfImplCorpusType, 2>,
            >((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl OneOfImplGetValueClosureValue {
    #[inline]
    pub unsafe fn call(ret: *mut Value, this: *const Self, i: integral_constant<usize>) {
        let domain = get_copy_0_tuple_2(&raw const (*(*this).this_).domains);
        Domain::get_value_copyable_any(ret, domain, crate::lib::variant::get::<0, _, CopyableAny>((*this).v));
    }

    #[inline]
    pub unsafe fn call_value(ret: *mut Value, this: *const Self, i: integral_constant<usize>) {
        let domain = get_copy_1_tuple_2(&raw const (*(*this).this_).domains);
        MapImplValueVector::get_value_tuple::<Domain<Value>>(
            ret,
            domain,
            crate::lib::variant::get::<1, _, TupleList<list<CopyableAny, allocator<CopyableAny>>>>((*this).v),
        );
    }

    #[inline]
    pub unsafe fn call_value_2(ret: *mut Value, this: *const Self, i: integral_constant<usize>) {
        let domain = get_copy_2_3::<_, _, _, 232>(&raw const (*(*this).this_).domains);
        MapImplStringMap::get_value_tuple::<AggregateOfImplStringValue>(
            ret,
            domain,
            crate::lib::variant::get::<
                2,
                _,
                TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
            >((*this).v),
        );
    }
}

impl OneOfImplGetValueClosureI32 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> i32 {
        let domain = get_copy_arbitrary_impl_0(&raw const (*(*this).this_).domains);
        <ElementOfImpl<i32>>::get_value(domain, *get_2::<0, _, _, ElementOfImplCorpusType>((*this).v))
    }

    #[inline]
    pub unsafe fn call_i32(this: *const Self, i: integral_constant<usize>) -> i32 {
        let domain = get_copy_arbitrary_impl_1(&raw const (*(*this).this_).domains);
        DomainBaseI32ArbitraryImpl::get_value(
            domain as *const DomainBaseI32ArbitraryImpl,
            *get_2::<1, _, _, i32>((*this).v),
        )
    }
}

impl OneOfImplGetValueClosureU32 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> u32 {
        let domain = get_copy_u32_0(&raw const (*(*this).this_).domains);
        <ElementOfImpl<u32>>::get_value_u32(domain, *get_2::<0, _, _, ElementOfImplCorpusType>((*this).v))
    }

    #[inline]
    pub unsafe fn call_u32(this: *const Self, i: integral_constant<usize>) -> u32 {
        let domain = get_copy_u32_1(&raw const (*(*this).this_).domains);
        DomainBaseU32InRangeImpl::get_value(
            domain as *const DomainBaseU32InRangeImpl,
            *get_2::<1, _, _, u32>((*this).v),
        )
    }
}

impl
    OneOfImplGetValueClosure<
        OneOfImplExtMulPairwiseTreeClosure,
        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> FuzzExtMulPairwiseTree {
        let domain = get_copy_0_tuple_2(&raw const (*(*this).this_).domains);
        <ElementOfImpl<FuzzExtMulPairwiseTree>>::get_value(domain, *crate::lib::variant::get::<0, _, _>((*this).v))
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> FuzzExtMulPairwiseTree {
        let domain = get_copy_1_tuple_2(&raw const (*(*this).this_).domains);
        <ElementOfImpl<FuzzExtMulPairwiseTree>>::get_value(domain, *crate::lib::variant::get::<1, _, _>((*this).v))
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree_2(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> FuzzExtMulPairwiseTree {
        let domain = get_copy_2_3::<_, _, _, 160>(&raw const (*(*this).this_).domains);
        MapImplWasmOpcode::get_value(domain, crate::lib::variant::get::<2, _, _>((*this).v))
    }
}

impl OneOfImplGetValueClosureI8 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> i8 {
        let domain = get_copy_i8_element_of_impl_0(&raw const (*(*this).this_).domains);
        DomainBaseI8InRangeImpl::get_value(domain as *const DomainBaseI8InRangeImpl, *get_2::<0, _, _, i8>((*this).v))
    }

    #[inline]
    pub unsafe fn call_i8(this: *const Self, i: integral_constant<usize>) -> i8 {
        let domain = get_copy_i8_element_of_impl_1(&raw const (*(*this).this_).domains);
        <ElementOfImpl<i8>>::get_value(domain, *get_2::<1, _, _, ElementOfImplCorpusType>((*this).v))
    }
}

impl OneOfImplGetValueClosure<OneOfImplConstructorOfClosure, variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> ValType {
        let domain = get_copy_constructor_of_closure_0_constructor_of_closure(&raw const (*(*this).this_).domains);
        MapImplNumTypeVariant::get_value(
            domain,
            crate::lib::variant::get::<0, _, TupleElementOfImplCorpusTypeVariant>((*this).v),
        )
    }

    #[inline]
    pub unsafe fn call_constructor_of_closure(this: *const Self, i: integral_constant<usize>) -> ValType {
        let domain = get_copy_constructor_of_closure_1_constructor_of_closure(&raw const (*(*this).this_).domains);
        MapImplNumType::get_value_tuple_2::<NumType, tuple_1_4>(
            domain,
            crate::lib::variant::get::<1, _, TupleTuple<tuple_1_4>>((*this).v),
        )
    }
}

impl OneOfImplFromValueClosure<OneOfImplValue, Value, OptionalCopyableAnyVariant> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = rt::room!(OptionalCopyableAny);
        Domain::from_value_2::<
            unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef),
            unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny),
        >(&raw mut corpus_value, get_copy_0_3(&raw const (*(*this).this_).domains), (*this).v);
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::has_value(
            &raw const corpus_value.base.base.base.base.base,
        ) {
            return false;
        }
        let mut valid = rt::room!(Status);
        Domain::validate_corpus_value(
            &raw mut valid,
            get_copy_0_3(&raw const (*(*this).this_).domains),
            OptionalCopyableAny::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        OptionalCopyableAnyVariant::emplace_in_place_index_t::<CopyableAny, 0>(
            (*this).res,
            IN_PLACE_INDEX_0_STATIC.p(),
            OptionalCopyableAny::deref_move(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_value(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = rt::room!(OptionalCopyableAny);
        Domain::from_value_2::<
            unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef),
            unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny),
        >(&raw mut corpus_value, get_copy_1_3(&raw const (*(*this).this_).domains), (*this).v);
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::has_value(
            &raw const corpus_value.base.base.base.base.base,
        ) {
            return false;
        }
        let mut valid = rt::room!(Status);
        Domain::validate_corpus_value(
            &raw mut valid,
            get_copy_1_3(&raw const (*(*this).this_).domains),
            OptionalCopyableAny::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        OptionalCopyableAnyVariant::emplace_in_place_index_t::<CopyableAny, 1>(
            (*this).res,
            IN_PLACE_INDEX_1_STATIC.p(),
            OptionalCopyableAny::deref_move(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_value_2(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = rt::room!(OptionalCopyableAny);
        Domain::from_value_2::<
            unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef),
            unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny),
        >(&raw mut corpus_value, get_copy_2_tuple(&raw const (*(*this).this_).domains), (*this).v);
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::has_value(
            &raw const corpus_value.base.base.base.base.base,
        ) {
            return false;
        }
        let mut valid = rt::room!(Status);
        Domain::validate_corpus_value(
            &raw mut valid,
            get_copy_2_tuple(&raw const (*(*this).this_).domains),
            OptionalCopyableAny::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        OptionalCopyableAnyVariant::emplace_in_place_index_t::<CopyableAny, 2>(
            (*this).res,
            IN_PLACE_INDEX_2_STATIC.p(),
            OptionalCopyableAny::deref_move(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_value_3(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = rt::room!(OptionalCopyableAny);
        Domain::from_value_2::<
            unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef),
            unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny),
        >(&raw mut corpus_value, get_copy_3_2(&raw const (*(*this).this_).domains), (*this).v);
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::has_value(
            &raw const corpus_value.base.base.base.base.base,
        ) {
            return false;
        }
        let mut valid = rt::room!(Status);
        Domain::validate_corpus_value(
            &raw mut valid,
            get_copy_3_2(&raw const (*(*this).this_).domains),
            OptionalCopyableAny::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        OptionalCopyableAnyVariant::emplace_in_place_index_t::<CopyableAny, 3>(
            (*this).res,
            IN_PLACE_INDEX_3_STATIC.p(),
            OptionalCopyableAny::deref_move(&raw mut corpus_value),
        );
        true
    }
}

impl OneOfImplFromValueClosureValue {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = rt::room!(OptionalCopyableAny);
        Domain::from_value_2::<
            unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef),
            unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny),
        >(&raw mut corpus_value, get_copy_0_tuple_2(&raw const (*(*this).this_).domains), (*this).v);
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::has_value(
            &raw const corpus_value.base.base.base.base.base,
        ) {
            return false;
        }
        let mut valid = rt::room!(Status);
        Domain::validate_corpus_value(
            &raw mut valid,
            get_copy_0_tuple_2(&raw const (*(*this).this_).domains),
            OptionalCopyableAny::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>::emplace_in_place_index_t::<CopyableAny, 0>((*this).res, IN_PLACE_INDEX_0_STATIC.p(), OptionalCopyableAny::deref_move(&raw mut corpus_value));
        true
    }

    #[inline]
    pub unsafe fn call_fn(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = rt::room!(OptionalCopyableAnyListTuple);
        MapImplValueVector::from_value_2(
            &raw mut corpus_value,
            get_copy_1_tuple_2(&raw const (*(*this).this_).domains),
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !OptionalStorageBaseCopyableAnyListTuple::has_value(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        MapImplValueVector::validate_corpus_value::<
            SequenceContainerOfImplValue,
            vector<Value, allocator<Value>>,
            Domain<Value>,
            list<CopyableAny, allocator<CopyableAny>>,
            bool,
            optional<bool>,
            (),
        >(
            &raw mut valid,
            get_copy_1_tuple_2(&raw const (*(*this).this_).domains),
            OptionalCopyableAnyListTuple::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>::emplace_in_place_index_t::<TupleList<list<CopyableAny, allocator<CopyableAny>>>, 1>((*this).res, IN_PLACE_INDEX_1_STATIC.p(), OptionalCopyableAnyListTuple::deref_move(&raw mut corpus_value));
        true
    }

    #[inline]
    pub unsafe fn call_fn_2(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = rt::room!(OptionalStringTupleList);
        MapImplStringMap::from_value_2(
            &raw mut corpus_value,
            get_copy_2_3::<_, _, _, 232>(&raw const (*(*this).this_).domains),
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !OptionalStorageBaseStringTuple::has_value(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        MapImplStringMap::validate_corpus_value::<
            AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>,
            MapValueString,
            AggregateOfImplStringValue,
            list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
            bool,
            optional<bool>,
            (),
        >(
            &raw mut valid,
            get_copy_2_3::<_, _, _, 232>(&raw const (*(*this).this_).domains),
            OptionalStringTupleList::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>::emplace_in_place_index_t::<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>, 2>((*this).res, IN_PLACE_INDEX_2_STATIC.p(), OptionalStringTupleList::deref_move(&raw mut corpus_value));
        true
    }
}

impl OneOfImplFromValueClosure<OneOfImplRecursionGroup, RecursionGroup, OptionalList> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = rt::room!(OptionalTupleList);
        AggregateOfImplSubType::from_value::<(), ()>(
            &raw mut corpus_value,
            get_copy_recursion_group_0(&raw const (*(*this).this_).domains),
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base::<TupleVariant, __optional_destruct_base<TupleVariant>>::has_value(
            &raw const corpus_value.base.base.base.base.base,
        ) {
            return false;
        }
        let mut valid = rt::room!(Status);
        AggregateOfImplSubType::validate_corpus_value_recursion_group(
            &raw mut valid,
            get_copy_recursion_group_0(&raw const (*(*this).this_).domains),
            OptionalTupleList::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        OptionalList::emplace_in_place_index_t::<TupleVariant, 0>(
            (*this).res,
            IN_PLACE_INDEX_0_STATIC.p(),
            OptionalTupleList::deref_move(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_recursion_group(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = rt::room!(OptionalTupleList);
        AggregateOfImplSubType::from_value::<(), ()>(
            &raw mut corpus_value,
            get_copy_recursion_group_1(&raw const (*(*this).this_).domains),
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base::<TupleVariant, __optional_destruct_base<TupleVariant>>::has_value(
            &raw const corpus_value.base.base.base.base.base,
        ) {
            return false;
        }
        let mut valid = rt::room!(Status);
        AggregateOfImplSubType::validate_corpus_value_recursion_group(
            &raw mut valid,
            get_copy_recursion_group_1(&raw const (*(*this).this_).domains),
            OptionalTupleList::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        OptionalList::emplace_in_place_index_t::<TupleVariant, 1>(
            (*this).res,
            IN_PLACE_INDEX_1_STATIC.p(),
            OptionalTupleList::deref_move(&raw mut corpus_value),
        );
        true
    }
}

impl OneOfImplFromValueClosure<OneOfImplFlag, Flag, OptionalFlag> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = DomainBaseFlag::from_value(
            get_copy_flag_0(&raw const (*(*this).this_).domains) as *const DomainBaseFlag,
            *(*this).v,
        );
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        BitFlagCombinationOfImpl::validate_corpus_value(
            &raw mut valid,
            get_copy_flag_0(&raw const (*(*this).this_).domains),
            *optional::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        OptionalFlag::emplace_in_place_index_t::<_, 0>(
            (*this).res,
            IN_PLACE_INDEX_0_STATIC.p(),
            optional::deref_move(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_flag(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = DomainBaseFlag::from_value(
            get_copy_flag_1(&raw const (*(*this).this_).domains) as *const DomainBaseFlag,
            *(*this).v,
        );
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        BitFlagCombinationOfImpl::validate_corpus_value(
            &raw mut valid,
            get_copy_flag_1(&raw const (*(*this).this_).domains),
            *optional::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        OptionalFlag::emplace_in_place_index_t::<_, 1>(
            (*this).res,
            IN_PLACE_INDEX_1_STATIC.p(),
            optional::deref_move(&raw mut corpus_value),
        );
        true
    }
}

impl OneOfImplFromValueClosure<OneOfImplI32, i32, OptionalElementOfImplCorpusTypeVariantI32> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value =
            ElementOfImpl::from_value_3(get_copy_arbitrary_impl_0(&raw const (*(*this).this_).domains), *(*this).v);
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        ElementOfImpl::validate_corpus_value(
            &raw mut valid,
            get_copy_arbitrary_impl_0(&raw const (*(*this).this_).domains),
            *optional::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        OptionalElementOfImplCorpusTypeVariantI32::emplace_in_place_index_t::<_, 0>(
            (*this).res,
            IN_PLACE_INDEX_0_STATIC.p(),
            optional::deref_move(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_i32(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = DomainBaseI32ArbitraryImpl::from_value(
            get_copy_arbitrary_impl_1(&raw const (*(*this).this_).domains) as *const DomainBaseI32ArbitraryImpl,
            *(*this).v,
        );
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        ArbitraryImpl::validate_corpus_value(
            &raw mut valid,
            get_copy_arbitrary_impl_1(&raw const (*(*this).this_).domains),
            optional::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        OptionalElementOfImplCorpusTypeVariantI32::emplace_in_place_index_t::<_, 1>(
            (*this).res,
            IN_PLACE_INDEX_1_STATIC.p(),
            optional::deref_move(&raw mut corpus_value),
        );
        true
    }
}

impl OneOfImplFromValueClosure<OneOfImplU32, u32, OptionalElementOfImplCorpusTypeVariantU32> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value =
            ElementOfImpl::from_value_3(get_copy_u32_0(&raw const (*(*this).this_).domains), *(*this).v);
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        <ElementOfImpl<u32>>::validate_corpus_value_u32(
            &raw mut valid,
            get_copy_u32_0(&raw const (*(*this).this_).domains),
            *optional::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        OptionalElementOfImplCorpusTypeVariantU32::emplace_in_place_index_t::<_, 0>(
            (*this).res,
            IN_PLACE_INDEX_0_STATIC.p(),
            optional::deref_move(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_u32(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = DomainBaseU32InRangeImpl::from_value(
            get_copy_u32_1(&raw const (*(*this).this_).domains) as *const DomainBaseU32InRangeImpl,
            *(*this).v,
        );
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        InRangeImpl::<u32>::validate_corpus_value(
            &raw mut valid,
            get_copy_u32_1(&raw const (*(*this).this_).domains),
            optional::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        OptionalElementOfImplCorpusTypeVariantU32::emplace_in_place_index_t::<_, 1>(
            (*this).res,
            IN_PLACE_INDEX_1_STATIC.p(),
            optional::deref_move(&raw mut corpus_value),
        );
        true
    }
}

impl OneOfImplFromValueClosureFuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value =
            ElementOfImpl::from_value_2(get_copy_0_tuple_2(&raw const (*(*this).this_).domains), (*this).v);
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        ElementOfImpl::validate_corpus_value(
            &raw mut valid,
            get_copy_0_tuple_2(&raw const (*(*this).this_).domains),
            *optional::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<
            variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
            OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
        >::emplace_in_place_index_t::<ElementOfImplCorpusType, 0>(
            (*this).res,
            IN_PLACE_INDEX_0_STATIC.p(),
            optional::deref_move(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value =
            ElementOfImpl::from_value_2(get_copy_1_tuple_2(&raw const (*(*this).this_).domains), (*this).v);
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        ElementOfImpl::validate_corpus_value(
            &raw mut valid,
            get_copy_1_tuple_2(&raw const (*(*this).this_).domains),
            *optional::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<
            variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
            OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
        >::emplace_in_place_index_t::<ElementOfImplCorpusType, 1>(
            (*this).res,
            IN_PLACE_INDEX_1_STATIC.p(),
            optional::deref_move(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree_2(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value =
            MapImplWasmOpcode::from_value(get_copy_2_3::<_, _, _, 160>(&raw const (*(*this).this_).domains), (*this).v);
        if !OptionalStorageBaseElementOfImplCorpusTypeTupleU8U8::has_value_2(
            &raw const corpus_value.base.base.base.base.base,
        ) {
            return false;
        }
        let mut valid = rt::room!(Status);
        MapImplWasmOpcode::validate_corpus_value(
            &raw mut valid,
            get_copy_2_3::<_, _, _, 160>(&raw const (*(*this).this_).domains),
            OptionalElementOfImplCorpusTypeTupleU8U8::deref_mut_3(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<
            variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
            OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
        >::emplace_in_place_index_t_tuple::<tuple_13<ElementOfImplCorpusType, u8, bool>, 2>(
            (*this).res,
            IN_PLACE_INDEX_2_STATIC.p(),
            OptionalElementOfImplCorpusTypeTupleU8U8::deref_move_3(&raw mut corpus_value),
        );
        true
    }
}

impl OneOfImplFromValueClosure<OneOfImplI8, i8, OptionalI8Variant> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = DomainBaseI8InRangeImpl::from_value(
            get_copy_i8_element_of_impl_0(&raw const (*(*this).this_).domains) as *const DomainBaseI8InRangeImpl,
            *(*this).v,
        );
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        InRangeImpl::<i8>::validate_corpus_value(
            &raw mut valid,
            get_copy_i8_element_of_impl_0(&raw const (*(*this).this_).domains),
            optional::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        OptionalI8Variant::emplace_in_place_index_t::<_, 0>(
            (*this).res,
            IN_PLACE_INDEX_0_STATIC.p(),
            optional::deref_move(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_i8(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = <ElementOfImpl<i8>>::from_value_i8(
            get_copy_i8_element_of_impl_1(&raw const (*(*this).this_).domains),
            *(*this).v,
        );
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        ElementOfImpl::validate_corpus_value(
            &raw mut valid,
            get_copy_i8_element_of_impl_1(&raw const (*(*this).this_).domains),
            *optional::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        OptionalI8Variant::emplace_in_place_index_t::<_, 1>(
            (*this).res,
            IN_PLACE_INDEX_1_STATIC.p(),
            optional::deref_move(&raw mut corpus_value),
        );
        true
    }
}

impl OneOfImplFromValueClosureConstructorOfClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = MapImplNumTypeVariant::from_value(
            get_copy_constructor_of_closure_0_constructor_of_closure(&raw const (*(*this).this_).domains),
            (*this).v,
        );
        if !__optional_storage_base::has_value_2(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        MapImplNumTypeVariant::validate_corpus_value(
            &raw mut valid,
            get_copy_constructor_of_closure_0_constructor_of_closure(&raw const (*(*this).this_).domains),
            OptionalElementOfImplCorpusTypeVariant_3::deref_mut_2(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<
            variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
            OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
        >::emplace_in_place_index_t_tuple::<TupleElementOfImplCorpusTypeVariant, 0>(
            (*this).res,
            IN_PLACE_INDEX_0_STATIC.p(),
            OptionalElementOfImplCorpusTypeVariant_3::deref_move(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_constructor_of_closure(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = MapImplNumType::from_value(
            get_copy_constructor_of_closure_1_constructor_of_closure(&raw const (*(*this).this_).domains),
            (*this).v,
        );
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        MapImplNumType::validate_corpus_value(
            &raw mut valid,
            get_copy_constructor_of_closure_1_constructor_of_closure(&raw const (*(*this).this_).domains),
            optional_2::<TupleTuple<tuple_1_4>, OptionalMoveBaseElementOfImplCorpusTypeTuple>::deref_mut(
                &raw mut corpus_value,
            ),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<
            variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
            OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
        >::emplace_in_place_index_t::<TupleTuple<tuple_1_4>, 1>(
            (*this).res,
            IN_PLACE_INDEX_1_STATIC.p(),
            optional_2::<TupleTuple<tuple_1_4>, OptionalMoveBaseElementOfImplCorpusTypeTuple>::deref_move_2(
                &raw mut corpus_value,
            ),
        );
        true
    }
}

impl OneOfImplValidateCorpusValueClosureValue {
    #[inline]
    pub unsafe fn call_value(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        let mut s = rt::room!(Status);
        Domain::validate_corpus_value(
            &raw mut s,
            get_copy_0_tuple_2(&raw const (*(*this).this_).domains),
            crate::lib::variant::get::<0, _, CopyableAny>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(ret, &raw const s, string_view::of(c"Invalid value for OneOf() domain"));
    }

    #[inline]
    pub unsafe fn call_value_2(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        let mut s = rt::room!(Status);
        MapImplValueVector::validate_corpus_value::<
            SequenceContainerOfImplValue,
            vector<Value, allocator<Value>>,
            Domain<Value>,
            list<CopyableAny, allocator<CopyableAny>>,
            bool,
            optional<bool>,
            (),
        >(
            &raw mut s,
            get_copy_1_tuple_2(&raw const (*(*this).this_).domains),
            crate::lib::variant::get::<1, _, TupleList<list<CopyableAny, allocator<CopyableAny>>>>(
                (*this).corpus_value,
            ),
        );
        let _s = rt::guard(&raw mut s);
        prefix(ret, &raw const s, string_view::of(c"Invalid value for OneOf() domain"));
    }
}

impl OneOfImplValidateCorpusValueClosureI32 {
    #[inline]
    pub unsafe fn call(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        let mut s = rt::room!(Status);
        ElementOfImpl::validate_corpus_value(
            &raw mut s,
            get_copy_arbitrary_impl_0(&raw const (*(*this).this_).domains),
            *get_2::<0, _, _, ElementOfImplCorpusType>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(ret, &raw const s, string_view::of(c"Invalid value for OneOf() domain"));
    }

    #[inline]
    pub unsafe fn call_i32(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        let mut s = rt::room!(Status);
        ArbitraryImpl::validate_corpus_value(
            &raw mut s,
            get_copy_arbitrary_impl_1(&raw const (*(*this).this_).domains),
            get_2::<1, _, _, i32>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(ret, &raw const s, string_view::of(c"Invalid value for OneOf() domain"));
    }
}

impl OneOfImplValidateCorpusValueClosureU32 {
    #[inline]
    pub unsafe fn call(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        let mut s = rt::room!(Status);
        <ElementOfImpl<u32>>::validate_corpus_value_u32(
            &raw mut s,
            get_copy_u32_0(&raw const (*(*this).this_).domains),
            *get_2::<0, _, _, ElementOfImplCorpusType>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(ret, &raw const s, string_view::of(c"Invalid value for OneOf() domain"));
    }

    #[inline]
    pub unsafe fn call_u32(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        let mut s = rt::room!(Status);
        InRangeImpl::<u32>::validate_corpus_value(
            &raw mut s,
            get_copy_u32_1(&raw const (*(*this).this_).domains),
            get_2::<1, _, _, u32>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(ret, &raw const s, string_view::of(c"Invalid value for OneOf() domain"));
    }
}

impl
    OneOfImplValidateCorpusValueClosure<
        OneOfImplExtMulPairwiseTreeClosure,
        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
    >
{
    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        let mut s = rt::room!(Status);
        ElementOfImpl::validate_corpus_value(
            &raw mut s,
            get_copy_0_tuple_2(&raw const (*(*this).this_).domains),
            *crate::lib::variant::get::<0, _, _>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(ret, &raw const s, string_view::of(c"Invalid value for OneOf() domain"));
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree_2(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        let mut s = rt::room!(Status);
        ElementOfImpl::validate_corpus_value(
            &raw mut s,
            get_copy_1_tuple_2(&raw const (*(*this).this_).domains),
            *crate::lib::variant::get::<1, _, _>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(ret, &raw const s, string_view::of(c"Invalid value for OneOf() domain"));
    }
}

impl OneOfImplValidateCorpusValueClosureI8 {
    #[inline]
    pub unsafe fn call(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        let mut s = rt::room!(Status);
        InRangeImpl::<i8>::validate_corpus_value(
            &raw mut s,
            get_copy_i8_element_of_impl_0(&raw const (*(*this).this_).domains),
            get_2::<0, _, _, i8>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(ret, &raw const s, string_view::of(c"Invalid value for OneOf() domain"));
    }

    #[inline]
    pub unsafe fn call_i8(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        let mut s = rt::room!(Status);
        ElementOfImpl::validate_corpus_value(
            &raw mut s,
            get_copy_i8_element_of_impl_1(&raw const (*(*this).this_).domains),
            *get_2::<1, _, _, ElementOfImplCorpusType>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(ret, &raw const s, string_view::of(c"Invalid value for OneOf() domain"));
    }
}

pub const NUM_DOMAINS_2: usize = 4;

pub const NUM_DOMAINS_MAP_IMPL: usize = 3;

pub const NUM_DOMAINS: usize = 2;

impl rt::Destroy for OneOfImplValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImplValue) { OneOfImplValue::destroy(this) }
}

impl rt::Destroy for OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>) {
        <OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>>::destroy(this)
    }
}

impl rt::Destroy for OneOfImplRecursionGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImplRecursionGroup) { OneOfImplRecursionGroup::destroy(this) }
}

impl rt::Destroy for OneOfImplFlag {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImplFlag) { OneOfImplFlag::destroy(this) }
}

impl rt::Destroy for OneOfImplI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImplI32) { OneOfImplI32::destroy(this) }
}

impl rt::Destroy for OneOfImplU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImplU8) { OneOfImplU8::destroy(this) }
}

impl rt::Destroy for OneOfImplU16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImplU16) { OneOfImplU16::destroy(this) }
}

impl rt::Destroy for OneOfImplU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImplU32) { OneOfImplU32::destroy(this) }
}

impl rt::Destroy for OneOfImplExtMulPairwiseTreeClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImplExtMulPairwiseTreeClosure) {
        OneOfImplExtMulPairwiseTreeClosure::destroy(this)
    }
}

impl rt::Destroy for OneOfImplI8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImplI8) { OneOfImplI8::destroy(this) }
}

impl rt::Destroy for OneOfImplConstructorOfClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImplConstructorOfClosure) { OneOfImplConstructorOfClosure::destroy(this) }
}
