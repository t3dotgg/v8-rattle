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
use crate::lib::memory::allocator;
use crate::lib::optional::{
    OptionalCopyableAny, OptionalCopyableAnyListTuple, OptionalCopyableAnyVariant, OptionalDestructBaseTrue,
    OptionalElementOfImplCorpusTypeVariantI32, OptionalElementOfImplCorpusTypeVariantU32, OptionalFlag,
    OptionalI8Variant, OptionalList, OptionalMoveBaseCopyableAnyVariant,
    OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    OptionalMoveBaseElementOfImplCorpusTypeVariantVariant, OptionalStorageBaseCopyableAnyListTuple,
    OptionalStorageBaseElementOfImplCorpusTypeTupleU8U8, OptionalStorageBaseStringTuple, OptionalStringTupleList,
    OptionalTupleList, __optional_destruct_base, __optional_storage_base, optional,
};
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleElementOfImplArbitraryImpl, TupleElementOfImplU32, TupleList, TupleTuple, get_copy_0_2, get_copy_0_tuple_2,
    get_copy_1_2, get_copy_1_tuple_2, get_copy_2_3, get_copy_2_tuple, get_copy_3_2, get_copy_arbitrary_impl_0,
    get_copy_arbitrary_impl_1, get_copy_u32_0, get_copy_u32_1, get_mut_0_3, get_mut_0_tuple, get_mut_1_3,
    get_mut_1_tuple, get_mut_2_3, get_mut_2_tuple, get_mut_3_tuple, get_mut_arbitrary_impl_0, get_mut_arbitrary_impl_1,
    get_mut_u32_in_range_impl_0, get_mut_u32_in_range_impl_1, tuple_13, tuple_1_3,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::in_place_index_t;
use crate::lib::variant::{
    CopyAssignmentElementOfImplCorpusTypeTuple, CopyConstructorElementOfImplCorpusType, CopyConstructorStringTuple,
    TraitsElementOfImplCorpusType, TraitsString, UnionCopyableAnyList, UnionElementOfImplCorpusTypeI32,
    UnionElementOfImplCorpusTypeU32, UnionFlag, UnionI8, UnionTriviallyAvailable_3, VariantCopyableAny, VariantVariant,
    __traits_2, get, get_mut, variant, variant_2, variant_3,
};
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
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzExtMulPairwiseTree;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{RecursionGroup, ValType};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplStringValue, AggregateOfImplSubType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseConstructorOfClosureOneOfImpl, DomainBaseFlagOneOfImpl, DomainBaseFuzzExtMulPairwiseTree,
    DomainBaseI32ElementOfImpl, DomainBaseI8OneOfImpl, DomainBaseU32ElementOfImpl, DomainBaseValueDomain,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::TypedDomainConcept;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImplNumType, MapImplNumTypeVariant, MapImplStringMap, MapImplValueVector,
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
    OneOfImplValidateCorpusValueClosure, OneOfImplValidateCorpusValueClosureFlag,
    OneOfImplValidateCorpusValueClosureI32, OneOfImplValidateCorpusValueClosureI8,
    OneOfImplValidateCorpusValueClosureU32, OneOfImplValidateCorpusValueClosureValue, OneOfImplValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers::{
    parse_with_domain_variant, parse_with_domain_variant_2, serialize_with_domain_variant,
    serialize_with_domain_variant_tuple, serialize_with_domain_variant_variant,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    apply_index_3, apply_index_from_value_closure, apply_index_from_value_closure_2, apply_index_from_value_closure_3,
    apply_index_from_value_closure_4, apply_index_from_value_closure_5, apply_index_from_value_closure_6, switch,
    switch_2, switch_3,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::status::prefix;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{VariantPrinter, VariantPrinterI32};
use rt::{Place as _, Ptr, Text as _};

impl OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.domains.destroy();
        DomainBaseValueDomain::destroy(self);
    }

    #[inline]
    pub unsafe fn init(&self, ret: Ptr<variant<TraitsString, CopyConstructorStringTuple>>, mut prng: BitGenRef) {
        {
            rt::object!(optional<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>, mut seed = self.maybe_get_random_seed(prng));
            if seed.to_bool() {
                ret.construct_copy(seed.deref_mut());
                return;
            }
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        switch_2::<3, _, _>(
            ret,
            uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 0, NUM_DOMAINS_MAP_IMPL),
            OneOfImplInitClosureValue { this_: self.p(), prng: prng.p() },
        );
    }

    #[inline]
    pub unsafe fn get_value(&self, ret: Ptr<Value>, v: Ptr<variant<TraitsString, CopyConstructorStringTuple>>) {
        switch_2::<3, _, _>(ret, v.index(), OneOfImplGetValueClosureValue { this_: self.p(), v });
    }

    #[inline]
    pub unsafe fn from_value(
        &self,
        ret: Ptr<optional<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>>,
        v: Ptr<Value>,
    ) {
        *ret.m() = optional::new();
        let _res = rt::guard(ret);
        let try_one_corpus = OneOfImplFromValueClosureValue { this_: self.p(), v, res: ret };
        apply_index_3::<_, (), (), (), 0, (), (), (), (), (), (), (), (), (), (), (), 0, 0>(
            OneOfImplFromValueClosureValue_2 { try_one_corpus: try_one_corpus.p() },
        );
        core::mem::forget(_res);
    }

    #[inline]
    pub unsafe fn parse_corpus(
        &self,
        ret: Ptr<optional<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>>,
        obj: Ptr<IRObject>,
    ) {
        parse_with_domain_variant_2::<_, _, 3>(ret, self.domains.p(), obj);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplRecursionGroup {
    pub base: DomainBase<OneOfImplRecursionGroup, RecursionGroup, VariantVariant>,
    pub domains: TupleRecursionGroup,
}

rt::derives!(OneOfImplRecursionGroup, base: DomainBase<OneOfImplRecursionGroup, RecursionGroup, VariantVariant>);

impl OneOfImplRecursionGroup {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, RecursionGroup, VariantVariant>>().m() = DomainBase::new_move(other.cast());
        self.domains.construct_move(other.domains.p());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, RecursionGroup, VariantVariant>>().m() = DomainBase::new_copy(other.cast());
        self.domains.construct_copy(other.domains.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.domains.destroy();
        <DomainBase<Self, RecursionGroup, VariantVariant>>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, domains: Ptr<AggregateOfImplSubType>, domains_2: Ptr<AggregateOfImplSubType>) {
        *self.p().cast::<DomainBase<Self, RecursionGroup, VariantVariant>>().m() = DomainBase::new();
        self.domains.construct(domains, domains_2);
    }

    #[inline]
    pub unsafe fn init(&self, ret: Ptr<VariantVariant>, mut prng: BitGenRef) {
        {
            rt::object!(OptionalList, mut seed = self.maybe_get_random_seed(prng));
            if seed.to_bool() {
                ret.construct_copy(seed.deref_mut());
                return;
            }
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        switch_2::<2, _, _>(
            ret,
            uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 0, NUM_DOMAINS),
            OneOfImplInitClosure::<Self> { this_: self.p(), prng: prng.p() },
        );
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<VariantVariant>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if NUM_DOMAINS > 1 && !only_shrink && bernoulli(prng.p(), 0.01) {
            // Choose a different index.
            let offset = uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 1, NUM_DOMAINS);
            let mut index = val.index();
            index = index.wrapping_add(offset);
            if index >= NUM_DOMAINS {
                index = index.wrapping_sub(NUM_DOMAINS);
            }
            switch::<2, _>(
                index,
                OneOfImplMutateClosure::<Self, VariantVariant> { this_: self.p(), val, prng: prng.p() },
            );
        } else {
            switch::<2, _>(
                val.index(),
                OneOfImplMutateClosure_2::<Self, VariantVariant> {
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
    pub unsafe fn get_value(&self, ret: Ptr<RecursionGroup>, v: Ptr<VariantVariant>) {
        switch_2::<2, _, _>(ret, v.index(), OneOfImplGetValueClosure::<Self, VariantVariant> { this_: self.p(), v });
    }

    #[inline]
    pub unsafe fn from_value(&self, ret: Ptr<OptionalList>, v: Ptr<RecursionGroup>) {
        *ret.m() = OptionalList::new();
        let _res = rt::guard(ret);
        let try_one_corpus =
            OneOfImplFromValueClosure::<Self, RecursionGroup, OptionalList> { this_: self.p(), v, res: ret };
        apply_index_from_value_closure_6(OneOfImplFromValueClosure_2::<Self, RecursionGroup, OptionalList> {
            try_one_corpus: try_one_corpus.p(),
        });
        core::mem::forget(_res);
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> VariantPrinter<TupleRecursionGroup> {
        VariantPrinter::<TupleRecursionGroup> { inner: self.domains.p() }
    }

    #[inline]
    pub unsafe fn parse_corpus(&self, ret: Ptr<OptionalList>, obj: Ptr<IRObject>) {
        parse_with_domain_variant_2::<_, _, 2>(ret, self.domains.p(), obj);
    }

    #[inline]
    pub unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<VariantVariant>) {
        serialize_with_domain_variant_variant::<_, _, _, 2>(ret, self.domains.p(), v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<VariantVariant>) {
        switch_2::<2, _, _>(
            ret,
            corpus_value.index(),
            OneOfImplValidateCorpusValueClosure::<Self, VariantVariant> { this_: self.p(), corpus_value },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplFlag {
    pub base: DomainBaseFlagOneOfImpl,
    pub domains: TupleFlagBitFlagCombinationOfImpl,
}

rt::derives!(OneOfImplFlag, base: DomainBaseFlagOneOfImpl);

impl OneOfImplFlag {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseFlagOneOfImpl>().m() = DomainBaseFlagOneOfImpl::new_copy_domain_base_3(other.cast());
        self.domains.construct_copy(other.domains.p());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseFlagOneOfImpl>().m() =
            DomainBaseFlagOneOfImpl::new_move_domain_base_move(other.cast());
        self.domains.construct_move(other.domains.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.domains.destroy();
        DomainBaseFlagOneOfImpl::destroy_3(self);
    }

    #[inline]
    pub unsafe fn construct(&self, domains: Ptr<BitFlagCombinationOfImpl>, domains_2: Ptr<BitFlagCombinationOfImpl>) {
        *self.p().cast::<DomainBaseFlagOneOfImpl>().m() = DomainBaseFlagOneOfImpl::new_flag_one_of_impl();
        self.domains.construct(domains, domains_2);
    }

    #[inline]
    pub unsafe fn init(&self, mut prng: BitGenRef) -> variant_3<__traits_2<Flag, Flag>, UnionFlag> {
        let seed = self.maybe_get_random_seed_flag_one_of_impl(prng);
        if seed.to_bool() {
            return *seed.deref_mut_2();
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        switch_3::<2, _, _>(
            uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 0, NUM_DOMAINS),
            OneOfImplInitClosure::<Self> { this_: self.p(), prng: prng.p() },
        )
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<variant_3<__traits_2<Flag, Flag>, UnionFlag>>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if NUM_DOMAINS > 1 && !only_shrink && bernoulli(prng.p(), 0.01) {
            // Choose a different index.
            let offset = uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 1, NUM_DOMAINS);
            let mut index = val.index();
            index = index.wrapping_add(offset);
            if index >= NUM_DOMAINS {
                index = index.wrapping_sub(NUM_DOMAINS);
            }
            switch::<2, _>(index, OneOfImplMutateClosureFlag { this_: self.p(), val, prng: prng.p() });
        } else {
            switch::<2, _>(
                val.index(),
                OneOfImplMutateClosureFlag_2 {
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
    pub unsafe fn get_value(&self, v: Ptr<variant_3<__traits_2<Flag, Flag>, UnionFlag>>) -> Flag {
        switch_3::<2, _, _>(v.index(), OneOfImplGetValueClosureFlag { this_: self.p(), v })
    }

    #[inline]
    pub unsafe fn from_value(&self, v: Ptr<Flag>) -> OptionalFlag {
        let mut res = OptionalFlag::new();
        let try_one_corpus = OneOfImplFromValueClosure::<Self, Flag, OptionalFlag> { this_: self.p(), v, res: res.p() };
        apply_index_from_value_closure_4(OneOfImplFromValueClosure_2::<Self, Flag, OptionalFlag> {
            try_one_corpus: try_one_corpus.p(),
        });
        res
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> VariantPrinter<TupleFlagBitFlagCombinationOfImpl> {
        VariantPrinter::<TupleFlagBitFlagCombinationOfImpl> { inner: self.domains.p() }
    }

    #[inline]
    pub unsafe fn parse_corpus(&self, obj: Ptr<IRObject>) -> OptionalFlag {
        parse_with_domain_variant::<_, _, 2>(self.domains.p(), obj)
    }

    #[inline]
    pub unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<variant_3<__traits_2<Flag, Flag>, UnionFlag>>) {
        serialize_with_domain_variant(ret, self.domains.p(), v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        &self,
        ret: Ptr<Status>,
        corpus_value: Ptr<variant_3<__traits_2<Flag, Flag>, UnionFlag>>,
    ) {
        switch_2::<2, _, _>(
            ret,
            corpus_value.index(),
            OneOfImplValidateCorpusValueClosureFlag { this_: self.p(), corpus_value },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplI32 {
    pub base: DomainBaseI32ElementOfImpl,
    pub domains: TupleElementOfImplArbitraryImpl<ElementOfImpl<i32>, ArbitraryImpl<i32>>,
}

rt::derives!(OneOfImplI32, base: DomainBaseI32ElementOfImpl);

impl OneOfImplI32 {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseI32ElementOfImpl>().m() =
            DomainBaseI32ElementOfImpl::new_copy_domain_base(other.cast());
        self.domains.construct_copy(other.domains.p());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseI32ElementOfImpl>().m() = DomainBaseI32ElementOfImpl::new_move(other.cast());
        self.domains.construct_move(other.domains.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.domains.destroy();
        DomainBaseI32ElementOfImpl::destroy_2(self);
    }

    #[inline]
    pub unsafe fn construct(&self, domains: Ptr<ElementOfImpl<i32>>, domains_2: Ptr<ArbitraryImpl<i32>>) {
        *self.p().cast::<DomainBaseI32ElementOfImpl>().m() = DomainBaseI32ElementOfImpl::new();
        self.domains.construct(domains, domains_2);
    }

    #[inline]
    pub unsafe fn init(
        &self,
        mut prng: BitGenRef,
    ) -> variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32> {
        let seed = self.maybe_get_random_seed_bit_gen_ref_5(prng);
        if seed.to_bool_2() {
            return *seed.deref_mut();
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        switch_3::<2, _, _>(
            uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 0, NUM_DOMAINS),
            OneOfImplInitClosure::<Self> { this_: self.p(), prng: prng.p() },
        )
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if NUM_DOMAINS > 1 && !only_shrink && bernoulli(prng.p(), 0.01) {
            // Choose a different index.
            let offset = uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 1, NUM_DOMAINS);
            let mut index = val.index();
            index = index.wrapping_add(offset);
            if index >= NUM_DOMAINS {
                index = index.wrapping_sub(NUM_DOMAINS);
            }
            switch::<2, _>(index, OneOfImplMutateClosureI32 { this_: self.p(), val, prng: prng.p() });
        } else {
            switch::<2, _>(
                val.index(),
                OneOfImplMutateClosureI32_2 {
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
    pub unsafe fn get_value(
        &self,
        v: Ptr<variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>,
    ) -> i32 {
        switch_3::<2, _, _>(v.index(), OneOfImplGetValueClosureI32 { this_: self.p(), v })
    }

    #[inline]
    pub unsafe fn from_value(&self, v: Ptr<i32>) -> OptionalElementOfImplCorpusTypeVariantI32 {
        let mut res = OptionalElementOfImplCorpusTypeVariantI32::new();
        let try_one_corpus = OneOfImplFromValueClosure::<Self, i32, OptionalElementOfImplCorpusTypeVariantI32> {
            this_: self.p(),
            v,
            res: res.p(),
        };
        apply_index_from_value_closure_3(OneOfImplFromValueClosure_2::<
            Self,
            i32,
            OptionalElementOfImplCorpusTypeVariantI32,
        > {
            try_one_corpus: try_one_corpus.p(),
        });
        res
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> VariantPrinterI32 { VariantPrinterI32 { inner: self.domains.p() } }

    #[inline]
    pub unsafe fn parse_corpus(&self, obj: Ptr<IRObject>) -> OptionalElementOfImplCorpusTypeVariantI32 {
        parse_with_domain_variant::<_, _, 2>(self.domains.p(), obj)
    }

    #[inline]
    pub unsafe fn serialize_corpus(
        &self,
        ret: Ptr<IRObject>,
        v: Ptr<variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>,
    ) {
        serialize_with_domain_variant(ret, self.domains.p(), v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        &self,
        ret: Ptr<Status>,
        corpus_value: Ptr<variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>,
    ) {
        switch_2::<2, _, _>(
            ret,
            corpus_value.index(),
            OneOfImplValidateCorpusValueClosureI32 { this_: self.p(), corpus_value },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplU32 {
    pub base: DomainBaseU32ElementOfImpl,
    pub domains: TupleElementOfImplU32<ElementOfImpl<u32>>,
}

rt::derives!(OneOfImplU32, base: DomainBaseU32ElementOfImpl);

impl OneOfImplU32 {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseU32ElementOfImpl>().m() =
            DomainBaseU32ElementOfImpl::new_copy_domain_base(other.cast());
        self.domains.construct_copy(other.domains.p());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseU32ElementOfImpl>().m() = DomainBaseU32ElementOfImpl::new_move(other.cast());
        self.domains.construct_move(other.domains.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.domains.destroy();
        DomainBaseU32ElementOfImpl::destroy_2(self);
    }

    #[inline]
    pub unsafe fn construct(&self, domains: Ptr<ElementOfImpl<u32>>, domains_2: Ptr<InRangeImpl<u32>>) {
        *self.p().cast::<DomainBaseU32ElementOfImpl>().m() = DomainBaseU32ElementOfImpl::new();
        self.domains.construct(domains, domains_2);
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
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        switch_3::<2, _, _>(
            uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 0, NUM_DOMAINS),
            OneOfImplInitClosure::<Self> { this_: self.p(), prng: prng.p() },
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
        // Switch to another domain 1% of the time when not reducing.
        if NUM_DOMAINS > 1 && !only_shrink && bernoulli(prng.p(), 0.01) {
            // Choose a different index.
            let offset = uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 1, NUM_DOMAINS);
            let mut index = val.index();
            index = index.wrapping_add(offset);
            if index >= NUM_DOMAINS {
                index = index.wrapping_sub(NUM_DOMAINS);
            }
            switch::<2, _>(index, OneOfImplMutateClosureU32 { this_: self.p(), val, prng: prng.p() });
        } else {
            switch::<2, _>(
                val.index(),
                OneOfImplMutateClosureU32_2 {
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
    pub unsafe fn get_value(
        &self,
        v: Ptr<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>,
    ) -> u32 {
        switch_3::<2, _, _>(v.index(), OneOfImplGetValueClosureU32 { this_: self.p(), v })
    }

    #[inline]
    pub unsafe fn from_value(&self, v: Ptr<u32>) -> OptionalElementOfImplCorpusTypeVariantU32 {
        let mut res = OptionalElementOfImplCorpusTypeVariantU32::new();
        let try_one_corpus = OneOfImplFromValueClosure::<Self, u32, OptionalElementOfImplCorpusTypeVariantU32> {
            this_: self.p(),
            v,
            res: res.p(),
        };
        apply_index_from_value_closure_2(OneOfImplFromValueClosure_2::<
            Self,
            u32,
            OptionalElementOfImplCorpusTypeVariantU32,
        > {
            try_one_corpus: try_one_corpus.p(),
        });
        res
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> VariantPrinter<TupleElementOfImplU32<ElementOfImpl<u32>>> {
        VariantPrinter::<TupleElementOfImplU32<ElementOfImpl<u32>>> { inner: self.domains.p() }
    }

    #[inline]
    pub unsafe fn parse_corpus(&self, obj: Ptr<IRObject>) -> OptionalElementOfImplCorpusTypeVariantU32 {
        parse_with_domain_variant::<_, _, 2>(self.domains.p(), obj)
    }

    #[inline]
    pub unsafe fn serialize_corpus(
        &self,
        ret: Ptr<IRObject>,
        v: Ptr<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>,
    ) {
        serialize_with_domain_variant(ret, self.domains.p(), v);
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
            OneOfImplValidateCorpusValueClosureU32 { this_: self.p(), corpus_value },
        );
    }
}

impl OneOfImplExtMulPairwiseTreeClosure {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.domains.destroy();
        DomainBaseFuzzExtMulPairwiseTree::destroy_2(self);
    }

    #[inline]
    pub unsafe fn init(
        &self,
        mut prng: BitGenRef,
    ) -> variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType> {
        let seed = DomainBaseFuzzExtMulPairwiseTree::maybe_get_random_seed_bit_gen_ref(self, prng);
        if seed.to_bool_3() {
            return *seed.deref_mut_3();
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        switch_3::<3, _, _>(
            uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 0, NUM_DOMAINS_MAP_IMPL),
            OneOfImplInitClosure::<Self> { this_: self.p(), prng: prng.p() },
        )
    }

    #[inline]
    pub unsafe fn get_value(
        &self,
        v: Ptr<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>,
    ) -> FuzzExtMulPairwiseTree {
        switch_3::<3, _, _>(
            v.index(),
            OneOfImplGetValueClosure::<
                Self,
                variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
            > {
                this_: self.p(),
                v,
            },
        )
    }

    #[inline]
    pub unsafe fn from_value(
        &self,
        v: Ptr<FuzzExtMulPairwiseTree>,
    ) -> optional<
        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
        OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    > {
        let mut res = optional::<
            variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
            OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
        >::new();
        let try_one_corpus = OneOfImplFromValueClosureFuzzExtMulPairwiseTree { this_: self.p(), v, res: res.p() };
        apply_index_3(OneOfImplFromValueClosureFuzzExtMulPairwiseTree_2 { try_one_corpus: try_one_corpus.p() });
        res
    }

    #[inline]
    pub unsafe fn parse_corpus(
        &self,
        obj: Ptr<IRObject>,
    ) -> optional<
        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
        OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    > {
        parse_with_domain_variant::<_, _, 3>(self.domains.p(), obj)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplI8 {
    pub base: DomainBaseI8OneOfImpl,
    pub domains: TupleI8InRangeImpl,
}

rt::derives!(OneOfImplI8, base: DomainBaseI8OneOfImpl);

impl OneOfImplI8 {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseI8OneOfImpl>().m() = DomainBaseI8OneOfImpl::new_move(other.cast());
        self.domains.construct_move(other.domains.p());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseI8OneOfImpl>().m() = DomainBaseI8OneOfImpl::new_copy_domain_base(other.cast());
        self.domains.construct_copy(other.domains.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.domains.destroy();
        DomainBaseI8OneOfImpl::destroy_2(self);
    }

    #[inline]
    pub unsafe fn construct(&self, domains: Ptr<InRangeImpl<i8>>, domains_2: Ptr<ElementOfImpl<i8>>) {
        *self.p().cast::<DomainBaseI8OneOfImpl>().m() = DomainBaseI8OneOfImpl::new();
        self.domains.construct(domains, domains_2);
    }

    #[inline]
    pub unsafe fn init(&self, mut prng: BitGenRef) -> variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8> {
        let seed = self.maybe_get_random_seed_bit_gen_ref_5(prng);
        if seed.to_bool_2() {
            return *seed.deref_mut();
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        switch_3::<2, _, _>(
            uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 0, NUM_DOMAINS),
            OneOfImplInitClosure::<Self> { this_: self.p(), prng: prng.p() },
        )
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if NUM_DOMAINS > 1 && !only_shrink && bernoulli(prng.p(), 0.01) {
            // Choose a different index.
            let offset = uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 1, NUM_DOMAINS);
            let mut index = val.index();
            index = index.wrapping_add(offset);
            if index >= NUM_DOMAINS {
                index = index.wrapping_sub(NUM_DOMAINS);
            }
            switch::<2, _>(index, OneOfImplMutateClosureI8 { this_: self.p(), val, prng: prng.p() });
        } else {
            switch::<2, _>(
                val.index(),
                OneOfImplMutateClosureI8_2 {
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
    pub unsafe fn get_value(&self, v: Ptr<variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>) -> i8 {
        switch_3::<2, _, _>(v.index(), OneOfImplGetValueClosureI8 { this_: self.p(), v })
    }

    #[inline]
    pub unsafe fn from_value(&self, v: Ptr<i8>) -> OptionalI8Variant {
        let mut res = OptionalI8Variant::new();
        let try_one_corpus =
            OneOfImplFromValueClosure::<Self, i8, OptionalI8Variant> { this_: self.p(), v, res: res.p() };
        apply_index_from_value_closure(OneOfImplFromValueClosure_2::<Self, i8, OptionalI8Variant> {
            try_one_corpus: try_one_corpus.p(),
        });
        res
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> VariantPrinter<TupleI8InRangeImpl> {
        VariantPrinter::<TupleI8InRangeImpl> { inner: self.domains.p() }
    }

    #[inline]
    pub unsafe fn parse_corpus(&self, obj: Ptr<IRObject>) -> OptionalI8Variant {
        parse_with_domain_variant::<_, _, 2>(self.domains.p(), obj)
    }

    #[inline]
    pub unsafe fn serialize_corpus(
        &self,
        ret: Ptr<IRObject>,
        v: Ptr<variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>,
    ) {
        serialize_with_domain_variant(ret, self.domains.p(), v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        &self,
        ret: Ptr<Status>,
        corpus_value: Ptr<variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>,
    ) {
        switch_2::<2, _, _>(
            ret,
            corpus_value.index(),
            OneOfImplValidateCorpusValueClosureI8 { this_: self.p(), corpus_value },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplConstructorOfClosure {
    pub base: DomainBaseConstructorOfClosureOneOfImpl,
    pub domains: TupleConstructorOfClosure,
}

rt::derives!(OneOfImplConstructorOfClosure, base: DomainBaseConstructorOfClosureOneOfImpl);

impl OneOfImplConstructorOfClosure {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseConstructorOfClosureOneOfImpl>().m() =
            DomainBaseConstructorOfClosureOneOfImpl::new_move(other.cast());
        self.domains.construct_move(other.domains.p());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseConstructorOfClosureOneOfImpl>().m() =
            DomainBaseConstructorOfClosureOneOfImpl::new_copy(other.cast());
        self.domains.construct_copy(other.domains.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.domains.destroy();
        DomainBaseConstructorOfClosureOneOfImpl::destroy_2(self);
    }

    #[inline]
    pub unsafe fn construct(&self, domains: Ptr<MapImplNumTypeVariant>, domains_2: Ptr<MapImplNumType>) {
        *self.p().cast::<DomainBaseConstructorOfClosureOneOfImpl>().m() =
            DomainBaseConstructorOfClosureOneOfImpl::new();
        self.domains.construct(domains, domains_2);
    }

    #[inline]
    pub unsafe fn init(&self, mut prng: BitGenRef) -> variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple> {
        let seed = self.maybe_get_random_seed_bit_gen_ref(prng);
        if seed.to_bool_3() {
            return *seed.deref_mut_3();
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        switch_3::<2, _, _>(
            uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 0, NUM_DOMAINS),
            OneOfImplInitClosure::<Self> { this_: self.p(), prng: prng.p() },
        )
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if NUM_DOMAINS > 1 && !only_shrink && bernoulli(prng.p(), 0.01) {
            // Choose a different index.
            let offset = uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 1, NUM_DOMAINS);
            let mut index = val.index();
            index = index.wrapping_add(offset);
            if index >= NUM_DOMAINS {
                index = index.wrapping_sub(NUM_DOMAINS);
            }
            switch::<2, _>(
                index,
                OneOfImplMutateClosure::<Self, variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>> {
                    this_: self.p(),
                    val,
                    prng: prng.p(),
                },
            );
        } else {
            switch::<2, _>(
                val.index(),
                OneOfImplMutateClosure_2::<Self, variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>> {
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
    pub unsafe fn get_value(&self, v: Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>) -> ValType {
        switch_3::<2, _, _>(
            v.index(),
            OneOfImplGetValueClosure::<Self, variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>> {
                this_: self.p(),
                v,
            },
        )
    }

    #[inline]
    pub unsafe fn from_value(
        &self,
        v: Ptr<ValType>,
    ) -> optional<
        variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
        OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
    > {
        let mut res = optional::<
            variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
            OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
        >::new();
        let try_one_corpus = OneOfImplFromValueClosureConstructorOfClosure { this_: self.p(), v, res: res.p() };
        apply_index_from_value_closure_5(OneOfImplFromValueClosureConstructorOfClosure_2 {
            try_one_corpus: try_one_corpus.p(),
        });
        res
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> VariantPrinter<TupleConstructorOfClosure> {
        VariantPrinter::<TupleConstructorOfClosure> { inner: self.domains.p() }
    }

    #[inline]
    pub unsafe fn parse_corpus(
        &self,
        obj: Ptr<IRObject>,
    ) -> optional<
        variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
        OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
    > {
        parse_with_domain_variant::<_, _, 2>(self.domains.p(), obj)
    }

    #[inline]
    pub unsafe fn serialize_corpus(
        &self,
        ret: Ptr<IRObject>,
        v: Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>,
    ) {
        serialize_with_domain_variant_tuple::<_, _, _, 2>(ret, self.domains.p(), v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        &self,
        ret: Ptr<Status>,
        corpus_value: Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>,
    ) {
        switch_2::<2, _, _>(
            ret,
            corpus_value.index(),
            OneOfImplValidateCorpusValueClosure::<Self, variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>> {
                this_: self.p(),
                corpus_value,
            },
        );
    }
}

impl OneOfImplInitClosure<OneOfImplValue> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<VariantCopyableAny>, i: integral_constant<usize>) {
        *ret.m() = {
            rt::object!(CopyableAny, t = get_mut_0_tuple(self.this_.domains.p()).init(*self.prng));
            VariantCopyableAny::with_in_place_index_t::<CopyableAny, _>(IN_PLACE_INDEX_0, t)
        };
    }

    #[inline]
    pub unsafe fn call_value(&self, ret: Ptr<VariantCopyableAny>, i: integral_constant<usize>) {
        *ret.m() = {
            rt::object!(CopyableAny, t = get_mut_1_tuple(self.this_.domains.p()).init(*self.prng));
            VariantCopyableAny::with_in_place_index_t_1::<CopyableAny, _>(IN_PLACE_INDEX_1, t)
        };
    }

    #[inline]
    pub unsafe fn call_value_2(&self, ret: Ptr<VariantCopyableAny>, i: integral_constant<usize>) {
        *ret.m() = {
            rt::object!(CopyableAny, t = get_mut_2_tuple(self.this_.domains.p()).init(*self.prng));
            VariantCopyableAny::with_in_place_index_t_2(IN_PLACE_INDEX_2, t)
        };
    }

    #[inline]
    pub unsafe fn call_value_3(&self, ret: Ptr<VariantCopyableAny>, i: integral_constant<usize>) {
        *ret.m() = {
            rt::object!(CopyableAny, t = get_mut_3_tuple(self.this_.domains.p()).init(*self.prng));
            VariantCopyableAny::with_in_place_index_t_3(IN_PLACE_INDEX_3, t)
        };
    }
}

impl OneOfImplInitClosureValue {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<variant<TraitsString, CopyConstructorStringTuple>>,
        i: integral_constant<usize>,
    ) {
        *ret.m() = {
            rt::object!(CopyableAny, t = get_mut_0_3(self.this_.domains.p()).init(*self.prng));
            variant::<TraitsString, CopyConstructorStringTuple>::with_in_place_index_t_0(IN_PLACE_INDEX_0, t)
        };
    }

    #[inline]
    pub unsafe fn call_fn(
        &self,
        ret: Ptr<variant<TraitsString, CopyConstructorStringTuple>>,
        i: integral_constant<usize>,
    ) {
        rt::object!(
            TupleList<list<CopyableAny, allocator<CopyableAny>>>,
            t = get_mut_1_3(self.this_.domains.p()).init_2(*self.prng)
        );
        ret.construct(IN_PLACE_INDEX_1, t);
    }

    #[inline]
    pub unsafe fn call_fn_2(
        &self,
        ret: Ptr<variant<TraitsString, CopyConstructorStringTuple>>,
        i: integral_constant<usize>,
    ) {
        rt::object!(
            TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
            t = get_mut_2_3::<_, _, _, 232>(self.this_.domains.p()).init_2(*self.prng)
        );
        ret.construct_2(IN_PLACE_INDEX_2, t);
    }
}

impl OneOfImplInitClosure<OneOfImplRecursionGroup> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<VariantVariant>, i: integral_constant<usize>) {
        rt::object!(
            TupleVariant,
            t = get_mut_recursion_group_0(self.this_.domains.p()).init_recursion_group(*self.prng)
        );
        ret.construct_0(IN_PLACE_INDEX_0, t);
    }

    #[inline]
    pub unsafe fn call_recursion_group(&self, ret: Ptr<VariantVariant>, i: integral_constant<usize>) {
        rt::object!(
            TupleVariant,
            t = get_mut_recursion_group_1(self.this_.domains.p()).init_recursion_group(*self.prng)
        );
        ret.construct(IN_PLACE_INDEX_1, t);
    }
}

impl OneOfImplInitClosure<OneOfImplFlag> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> variant_3<__traits_2<Flag, Flag>, UnionFlag> {
        variant_3::new_in_place_index_t(IN_PLACE_INDEX_0, get_mut_flag_0(self.this_.domains.p()).init(*self.prng))
    }

    #[inline]
    pub unsafe fn call_flag(&self, i: integral_constant<usize>) -> variant_3<__traits_2<Flag, Flag>, UnionFlag> {
        variant_3::new_in_place_index_t_1(IN_PLACE_INDEX_1, get_mut_flag_1(self.this_.domains.p()).init(*self.prng))
    }
}

impl OneOfImplInitClosure<OneOfImplI32> {
    #[inline]
    pub unsafe fn call(
        &self,
        i: integral_constant<usize>,
    ) -> variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32> {
        variant_3::new_in_place_index_t(
            IN_PLACE_INDEX_0,
            get_mut_arbitrary_impl_0(self.this_.domains.p()).init(*self.prng),
        )
    }

    #[inline]
    pub unsafe fn call_i32(
        &self,
        i: integral_constant<usize>,
    ) -> variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32> {
        variant_3::new_in_place_index_t_1(
            IN_PLACE_INDEX_1,
            get_mut_arbitrary_impl_1(self.this_.domains.p()).init(*self.prng),
        )
    }
}

impl OneOfImplInitClosure<OneOfImplU32> {
    #[inline]
    pub unsafe fn call(
        &self,
        i: integral_constant<usize>,
    ) -> variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32> {
        variant_3::new_in_place_index_t(
            IN_PLACE_INDEX_0,
            get_mut_u32_in_range_impl_0(self.this_.domains.p()).init(*self.prng),
        )
    }

    #[inline]
    pub unsafe fn call_u32(
        &self,
        i: integral_constant<usize>,
    ) -> variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32> {
        variant_3::new_in_place_index_t_1(
            IN_PLACE_INDEX_1,
            get_mut_u32_in_range_impl_1(self.this_.domains.p()).init(*self.prng),
        )
    }
}

impl OneOfImplInitClosure<OneOfImplExtMulPairwiseTreeClosure> {
    #[inline]
    pub unsafe fn call(
        &self,
        i: integral_constant<usize>,
    ) -> variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType> {
        variant::with_in_place_index_t::<ElementOfImplCorpusType, _>(
            IN_PLACE_INDEX_0,
            get_mut_0_3(self.this_.domains.p()).init_2(*self.prng),
        )
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree(
        &self,
        i: integral_constant<usize>,
    ) -> variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType> {
        variant::with_in_place_index_t_1::<ElementOfImplCorpusType, _>(
            IN_PLACE_INDEX_1,
            get_mut_1_3(self.this_.domains.p()).init_2(*self.prng),
        )
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree_2(
        &self,
        i: integral_constant<usize>,
    ) -> variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType> {
        variant::with_in_place_index_t_2(
            IN_PLACE_INDEX_2,
            Ptr::to(&mut get_mut_2_3::<_, _, _, 160>(self.this_.domains.p()).init(*self.prng)),
        )
    }
}

impl OneOfImplInitClosure<OneOfImplI8> {
    #[inline]
    pub unsafe fn call(
        &self,
        i: integral_constant<usize>,
    ) -> variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8> {
        variant_3::new_in_place_index_t(
            IN_PLACE_INDEX_0,
            get_mut_i8_element_of_impl_0(self.this_.domains.p()).init(*self.prng),
        )
    }

    #[inline]
    pub unsafe fn call_i8(
        &self,
        i: integral_constant<usize>,
    ) -> variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8> {
        variant_3::new_in_place_index_t_1(
            IN_PLACE_INDEX_1,
            get_mut_i8_element_of_impl_1(self.this_.domains.p()).init(*self.prng),
        )
    }
}

impl OneOfImplInitClosure<OneOfImplConstructorOfClosure> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple> {
        variant_2::<8, CopyAssignmentElementOfImplCorpusTypeTuple>::new_in_place_index_t_element_of_impl_corpus_type_tuple(IN_PLACE_INDEX_0, Ptr::to(&mut get_mut_constructor_of_closure_0_constructor_of_closure(self.this_.domains.p()).init(*self.prng)))
    }

    #[inline]
    pub unsafe fn call_constructor_of_closure(
        &self,
        i: integral_constant<usize>,
    ) -> variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple> {
        variant_2::new_in_place_index_t_1::<TupleTuple<tuple_1_3>, _>(
            IN_PLACE_INDEX_1,
            get_mut_constructor_of_closure_1_constructor_of_closure(self.this_.domains.p()).init(*self.prng),
        )
    }
}

impl OneOfImplMutateClosure<OneOfImplValue, VariantCopyableAny> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) {
        let domain = get_mut_0_tuple(self.this_.domains.p());
        rt::temp!(t, CopyableAny);
        self.val.emplace_with_args_0({
            domain.init(t.p(), *self.prng);
            t.live()
        });
    }

    #[inline]
    pub unsafe fn call_value(&self, i: integral_constant<usize>) {
        let domain = get_mut_1_tuple(self.this_.domains.p());
        rt::temp!(t, CopyableAny);
        self.val.emplace_with_args::<CopyableAny, 1>({
            domain.init(t.p(), *self.prng);
            t.live()
        });
    }

    #[inline]
    pub unsafe fn call_value_2(&self, i: integral_constant<usize>) {
        let domain = get_mut_2_tuple(self.this_.domains.p());
        rt::temp!(t, CopyableAny);
        self.val.emplace_with_args::<CopyableAny, 2>({
            domain.init(t.p(), *self.prng);
            t.live()
        });
    }

    #[inline]
    pub unsafe fn call_value_3(&self, i: integral_constant<usize>) {
        let domain = get_mut_3_tuple(self.this_.domains.p());
        rt::temp!(t, CopyableAny);
        self.val.emplace_with_args::<CopyableAny, 3>({
            domain.init(t.p(), *self.prng);
            t.live()
        });
    }
}

impl OneOfImplMutateClosureValue {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) {
        let domain = get_mut_0_3(self.this_.domains.p());
        rt::temp!(t, CopyableAny);
        self.val.emplace_with_args_0({
            domain.init(t.p(), *self.prng);
            t.live()
        });
    }

    #[inline]
    pub unsafe fn call_fn(&self, i: integral_constant<usize>) {
        let domain = get_mut_1_3(self.this_.domains.p());
        rt::temp!(t, TupleList<list<CopyableAny, allocator<CopyableAny>>>);
        self.val
            .emplace_with_args_1::<TupleList<list<CopyableAny, allocator<CopyableAny>>>, Ptr<UnionCopyableAnyList>>({
                domain.init_2(t.p(), *self.prng);
                t.live()
            });
    }

    #[inline]
    pub unsafe fn call_fn_2(&self, i: integral_constant<usize>) {
        let domain = get_mut_2_3::<_, _, _, 232>(self.this_.domains.p());
        rt::temp!(t, TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>);
        self.val.emplace_with_args_2::<TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>({
            domain.init_2(t.p(), *self.prng);
            t.live()
        });
    }
}

impl OneOfImplMutateClosureI32 {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) {
        let domain = get_mut_arbitrary_impl_0(self.this_.domains.p());
        self.val.emplace::<0, _, ()>(Ptr::to(&mut domain.init(*self.prng)));
    }

    #[inline]
    pub unsafe fn call_i32(&self, i: integral_constant<usize>) {
        let domain = get_mut_arbitrary_impl_1(self.this_.domains.p());
        self.val.emplace::<1, _, ()>(Ptr::to(&mut domain.init(*self.prng)));
    }
}

impl OneOfImplMutateClosureU32 {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) {
        let domain = get_mut_u32_in_range_impl_0(self.this_.domains.p());
        self.val.emplace::<0, _, ()>(Ptr::to(&mut domain.init(*self.prng)));
    }

    #[inline]
    pub unsafe fn call_u32(&self, i: integral_constant<usize>) {
        let domain = get_mut_u32_in_range_impl_1(self.this_.domains.p());
        self.val.emplace::<1, _, ()>(Ptr::to(&mut domain.init(*self.prng)));
    }
}

impl
    OneOfImplMutateClosure<
        OneOfImplExtMulPairwiseTreeClosure,
        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
    >
{
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) {
        let domain = get_mut_0_3(self.this_.domains.p());
        self.val.emplace_with_args::<_, 0>(Ptr::to(&mut domain.init_2(*self.prng)));
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree(&self, i: integral_constant<usize>) {
        let domain = get_mut_1_3(self.this_.domains.p());
        self.val.emplace_with_args::<_, 1>(Ptr::to(&mut domain.init_2(*self.prng)));
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree_2(&self, i: integral_constant<usize>) {
        let domain = get_mut_2_3::<_, _, _, 160>(self.this_.domains.p());
        self.val.emplace_with_args::<_, 2>(Ptr::to(&mut domain.init(*self.prng)));
    }
}

impl OneOfImplMutateClosureI8 {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) {
        let domain = get_mut_i8_element_of_impl_0(self.this_.domains.p());
        self.val.emplace::<0, _, ()>(Ptr::to(&mut domain.init(*self.prng)));
    }

    #[inline]
    pub unsafe fn call_i8(&self, i: integral_constant<usize>) {
        let domain = get_mut_i8_element_of_impl_1(self.this_.domains.p());
        self.val.emplace::<1, _, Ptr<UnionTriviallyAvailable_3<1, ElementOfImplCorpusType, 2>>>(Ptr::to(
            &mut domain.init(*self.prng),
        ));
    }
}

impl OneOfImplMutateClosure_2<OneOfImplValue, VariantCopyableAny> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) {
        let domain = get_mut_0_tuple(self.this_.domains.p());
        domain.mutate(get_mut::<0, _, CopyableAny, ()>(self.val), *self.prng, self.metadata, *self.only_shrink);
    }

    #[inline]
    pub unsafe fn call_value(&self, i: integral_constant<usize>) {
        let domain = get_mut_1_tuple(self.this_.domains.p());
        domain.mutate(get_mut::<1, _, CopyableAny, ()>(self.val), *self.prng, self.metadata, *self.only_shrink);
    }

    #[inline]
    pub unsafe fn call_value_2(&self, i: integral_constant<usize>) {
        let domain = get_mut_2_tuple(self.this_.domains.p());
        domain.mutate(get_mut::<2, _, CopyableAny, ()>(self.val), *self.prng, self.metadata, *self.only_shrink);
    }

    #[inline]
    pub unsafe fn call_value_3(&self, i: integral_constant<usize>) {
        let domain = get_mut_3_tuple(self.this_.domains.p());
        domain.mutate(get_mut::<3, _, CopyableAny, ()>(self.val), *self.prng, self.metadata, *self.only_shrink);
    }
}

impl OneOfImplMutateClosureValue_2 {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) {
        let domain = get_mut_0_3(self.this_.domains.p());
        domain.mutate(get_mut::<0, _, CopyableAny, ()>(self.val), *self.prng, self.metadata, *self.only_shrink);
    }

    #[inline]
    pub unsafe fn call_fn(&self, i: integral_constant<usize>) {
        let domain = get_mut_1_3(self.this_.domains.p());
        domain.mutate(
            get_mut::<1, _, TupleList<list<CopyableAny, allocator<CopyableAny>>>, Ptr<UnionCopyableAnyList>>(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_fn_2(&self, i: integral_constant<usize>) {
        let domain = get_mut_2_3::<_, _, _, 232>(self.this_.domains.p());
        domain.mutate(
            get_mut::<
                2,
                _,
                TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
                Ptr<UnionCopyableAnyList>,
            >(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl OneOfImplMutateClosureI32_2 {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) {
        let domain = get_mut_arbitrary_impl_0(self.this_.domains.p());
        domain.mutate(
            get_mut::<0, _, ElementOfImplCorpusType, ()>(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_i32(&self, i: integral_constant<usize>) {
        let domain = get_mut_arbitrary_impl_1(self.this_.domains.p());
        domain.mutate(get_mut::<1, _, i32, ()>(self.val), *self.prng, self.metadata, *self.only_shrink);
    }
}

impl OneOfImplMutateClosureU32_2 {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) {
        let domain = get_mut_u32_in_range_impl_0(self.this_.domains.p());
        domain.mutate(
            get_mut::<0, _, ElementOfImplCorpusType, ()>(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_u32(&self, i: integral_constant<usize>) {
        let domain = get_mut_u32_in_range_impl_1(self.this_.domains.p());
        domain.mutate(get_mut::<1, _, u32, ()>(self.val), *self.prng, self.metadata, *self.only_shrink);
    }
}

impl
    OneOfImplMutateClosure_2<
        OneOfImplExtMulPairwiseTreeClosure,
        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
    >
{
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) {
        let domain = get_mut_0_3(self.this_.domains.p());
        domain.mutate(
            get_mut::<0, _, ElementOfImplCorpusType, ()>(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree(&self, i: integral_constant<usize>) {
        let domain = get_mut_1_3(self.this_.domains.p());
        domain.mutate(
            get_mut::<1, _, ElementOfImplCorpusType, ()>(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree_2(&self, i: integral_constant<usize>) {
        let domain = get_mut_2_3::<_, _, _, 160>(self.this_.domains.p());
        domain.mutate(
            get_mut::<2, _, tuple_13<ElementOfImplCorpusType, u8, bool>, ()>(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl OneOfImplMutateClosureI8_2 {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) {
        let domain = get_mut_i8_element_of_impl_0(self.this_.domains.p());
        domain.mutate(get_mut::<0, _, i8, ()>(self.val), *self.prng, self.metadata, *self.only_shrink);
    }

    #[inline]
    pub unsafe fn call_i8(&self, i: integral_constant<usize>) {
        let domain = get_mut_i8_element_of_impl_1(self.this_.domains.p());
        domain.mutate(
            get_mut::<1, _, ElementOfImplCorpusType, Ptr<UnionTriviallyAvailable_3<1, ElementOfImplCorpusType, 2>>>(
                self.val,
            ),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl OneOfImplGetValueClosure<OneOfImplValue, VariantCopyableAny> {
    #[inline]
    pub unsafe fn call_value(&self, ret: Ptr<Value>, i: integral_constant<usize>) {
        let domain = get_copy_0_2(self.this_.domains.p());
        domain.get_value_copyable_any(ret, get::<0, _, CopyableAny, ()>(self.v));
    }
}

impl OneOfImplGetValueClosureValue {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<Value>, i: integral_constant<usize>) {
        let domain = get_copy_0_tuple_2(self.this_.domains.p());
        domain.get_value_copyable_any(ret, get::<0, _, CopyableAny, ()>(self.v));
    }

    #[inline]
    pub unsafe fn call_fn(&self, ret: Ptr<Value>, i: integral_constant<usize>) {
        let domain = get_copy_1_tuple_2(self.this_.domains.p());
        domain.get_value_2::<Domain<Value>>(
            ret,
            get::<1, _, TupleList<list<CopyableAny, allocator<CopyableAny>>>, Ptr<UnionCopyableAnyList>>(self.v),
        );
    }

    #[inline]
    pub unsafe fn call_fn_2(&self, ret: Ptr<Value>, i: integral_constant<usize>) {
        let domain = get_copy_2_3::<_, _, _, 232>(self.this_.domains.p());
        domain.get_value_2::<AggregateOfImplStringValue>(
            ret,
            get::<
                2,
                _,
                TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
                Ptr<UnionCopyableAnyList>,
            >(self.v),
        );
    }
}

impl OneOfImplGetValueClosureI32 {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> i32 {
        let domain = get_copy_arbitrary_impl_0(self.this_.domains.p());
        domain.get_value(*get::<0, _, ElementOfImplCorpusType, ()>(self.v))
    }

    #[inline]
    pub unsafe fn call_i32(&self, i: integral_constant<usize>) -> i32 {
        let domain = get_copy_arbitrary_impl_1(self.this_.domains.p());
        domain.get_value(*get::<1, _, i32, ()>(self.v))
    }
}

impl OneOfImplGetValueClosureU32 {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> u32 {
        let domain = get_copy_u32_0(self.this_.domains.p());
        domain.get_value(*get::<0, _, ElementOfImplCorpusType, ()>(self.v))
    }

    #[inline]
    pub unsafe fn call_u32(&self, i: integral_constant<usize>) -> u32 {
        let domain = get_copy_u32_1(self.this_.domains.p());
        domain.get_value(*get::<1, _, u32, ()>(self.v))
    }
}

impl
    OneOfImplGetValueClosure<
        OneOfImplExtMulPairwiseTreeClosure,
        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
    >
{
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> FuzzExtMulPairwiseTree {
        let domain = get_copy_0_tuple_2(self.this_.domains.p());
        domain.get_value(*get::<0, _, ElementOfImplCorpusType, ()>(self.v))
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree(&self, i: integral_constant<usize>) -> FuzzExtMulPairwiseTree {
        let domain = get_copy_1_tuple_2(self.this_.domains.p());
        domain.get_value(*get::<1, _, ElementOfImplCorpusType, ()>(self.v))
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree_2(&self, i: integral_constant<usize>) -> FuzzExtMulPairwiseTree {
        let domain = get_copy_2_3::<_, _, _, 160>(self.this_.domains.p());
        domain.get_value(get::<2, _, tuple_13<ElementOfImplCorpusType, u8, bool>, ()>(self.v))
    }
}

impl OneOfImplGetValueClosureI8 {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> i8 {
        let domain = get_copy_i8_element_of_impl_0(self.this_.domains.p());
        domain.get_value(*get::<0, _, i8, ()>(self.v))
    }

    #[inline]
    pub unsafe fn call_i8(&self, i: integral_constant<usize>) -> i8 {
        let domain = get_copy_i8_element_of_impl_1(self.this_.domains.p());
        domain.get_value(*get::<
            1,
            _,
            ElementOfImplCorpusType,
            Ptr<UnionTriviallyAvailable_3<1, ElementOfImplCorpusType, 2>>,
        >(self.v))
    }
}

impl OneOfImplFromValueClosure<OneOfImplValue, Value, OptionalCopyableAnyVariant> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> bool {
        rt::object!(OptionalCopyableAny, mut corpus_value = get_copy_0_2(self.this_.domains.p()).from_value_2::<unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef), unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny)>(self.v));
        if !__optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::has_value(&corpus_value.base)
        {
            return false;
        }
        rt::object!(Status, mut valid = get_copy_0_2(self.this_.domains.p()).validate_corpus_value_2(corpus_value.deref_mut()));
        if !valid.ok() {
            return false;
        }
        self.res.emplace_in_place_index_t::<_, 0>(IN_PLACE_INDEX_0_STATIC.p(), corpus_value.deref_move());
        true
    }

    #[inline]
    pub unsafe fn call_value(&self, i: integral_constant<usize>) -> bool {
        rt::object!(OptionalCopyableAny, mut corpus_value = get_copy_1_2(self.this_.domains.p()).from_value_2::<unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef), unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny)>(self.v));
        if !__optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::has_value(&corpus_value.base)
        {
            return false;
        }
        rt::object!(Status, mut valid = get_copy_1_2(self.this_.domains.p()).validate_corpus_value_2(corpus_value.deref_mut()));
        if !valid.ok() {
            return false;
        }
        self.res.emplace_in_place_index_t::<_, 1>(IN_PLACE_INDEX_1_STATIC.p(), corpus_value.deref_move());
        true
    }

    #[inline]
    pub unsafe fn call_value_2(&self, i: integral_constant<usize>) -> bool {
        rt::object!(OptionalCopyableAny, mut corpus_value = get_copy_2_tuple(self.this_.domains.p()).from_value_2::<unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef), unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny)>(self.v));
        if !__optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::has_value(&corpus_value.base)
        {
            return false;
        }
        rt::object!(Status, mut valid = get_copy_2_tuple(self.this_.domains.p()).validate_corpus_value_2(corpus_value.deref_mut()));
        if !valid.ok() {
            return false;
        }
        self.res.emplace_in_place_index_t::<_, 2>(IN_PLACE_INDEX_2_STATIC.p(), corpus_value.deref_move());
        true
    }

    #[inline]
    pub unsafe fn call_value_3(&self, i: integral_constant<usize>) -> bool {
        rt::object!(OptionalCopyableAny, mut corpus_value = get_copy_3_2(self.this_.domains.p()).from_value_2::<unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef), unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny)>(self.v));
        if !__optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::has_value(&corpus_value.base)
        {
            return false;
        }
        rt::object!(Status, mut valid = get_copy_3_2(self.this_.domains.p()).validate_corpus_value_2(corpus_value.deref_mut()));
        if !valid.ok() {
            return false;
        }
        self.res.emplace_in_place_index_t::<_, 3>(IN_PLACE_INDEX_3_STATIC.p(), corpus_value.deref_move());
        true
    }
}

impl OneOfImplFromValueClosureValue {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> bool {
        rt::object!(OptionalCopyableAny, mut corpus_value = get_copy_0_tuple_2(self.this_.domains.p()).from_value_2::<unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef), unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny)>(self.v));
        if !__optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::has_value(&corpus_value.base)
        {
            return false;
        }
        rt::object!(Status, mut valid = get_copy_0_tuple_2(self.this_.domains.p()).validate_corpus_value_2(corpus_value.deref_mut()));
        if !valid.ok() {
            return false;
        }
        self.res.emplace_in_place_index_t::<_, 0>(IN_PLACE_INDEX_0_STATIC.p(), corpus_value.deref_move());
        true
    }

    #[inline]
    pub unsafe fn call_fn(&self, i: integral_constant<usize>) -> bool {
        rt::object!(OptionalCopyableAnyListTuple, mut corpus_value = get_copy_1_tuple_2(self.this_.domains.p()).from_value_2(self.v));
        if !OptionalStorageBaseCopyableAnyListTuple::has_value(&corpus_value.base) {
            return false;
        }
        rt::object!(Status, mut valid = get_copy_1_tuple_2(self.this_.domains.p()).validate_corpus_value(corpus_value.deref_mut()));
        if !valid.ok() {
            return false;
        }
        self.res.emplace::<_, 1>(IN_PLACE_INDEX_1_STATIC.p(), corpus_value.deref_move());
        true
    }

    #[inline]
    pub unsafe fn call_fn_2(&self, i: integral_constant<usize>) -> bool {
        rt::object!(OptionalStringTupleList, mut corpus_value = get_copy_2_3::<_, _, _, 232>(self.this_.domains.p()).from_value_2(self.v));
        if !OptionalStorageBaseStringTuple::has_value(&corpus_value.base) {
            return false;
        }
        rt::object!(Status, mut valid = get_copy_2_3::<_, _, _, 232>(self.this_.domains.p()).validate_corpus_value(corpus_value.deref_mut()));
        if !valid.ok() {
            return false;
        }
        self.res.emplace::<_, 2>(IN_PLACE_INDEX_2_STATIC.p(), corpus_value.deref_move());
        true
    }
}

impl OneOfImplFromValueClosure<OneOfImplRecursionGroup, RecursionGroup, OptionalList> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> bool {
        rt::object!(OptionalTupleList, mut corpus_value = get_copy_recursion_group_0(self.this_.domains.p()).from_value::<(), ()>(self.v));
        if !__optional_storage_base::<TupleVariant, __optional_destruct_base<TupleVariant>>::has_value(
            &corpus_value.base,
        ) {
            return false;
        }
        rt::object!(Status, mut valid = get_copy_recursion_group_0(self.this_.domains.p()).validate_corpus_value(corpus_value.deref_mut()));
        if !valid.ok() {
            return false;
        }
        self.res.emplace::<_, 0>(IN_PLACE_INDEX_0_STATIC.p(), corpus_value.deref_move());
        true
    }

    #[inline]
    pub unsafe fn call_recursion_group(&self, i: integral_constant<usize>) -> bool {
        rt::object!(OptionalTupleList, mut corpus_value = get_copy_recursion_group_1(self.this_.domains.p()).from_value::<(), ()>(self.v));
        if !__optional_storage_base::<TupleVariant, __optional_destruct_base<TupleVariant>>::has_value(
            &corpus_value.base,
        ) {
            return false;
        }
        rt::object!(Status, mut valid = get_copy_recursion_group_1(self.this_.domains.p()).validate_corpus_value(corpus_value.deref_mut()));
        if !valid.ok() {
            return false;
        }
        self.res.emplace::<_, 1>(IN_PLACE_INDEX_1_STATIC.p(), corpus_value.deref_move());
        true
    }
}

impl OneOfImplFromValueClosure<OneOfImplFlag, Flag, OptionalFlag> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> bool {
        let corpus_value = get_copy_flag_0(self.this_.domains.p()).from_value(*self.v);
        if !corpus_value.has_value() {
            return false;
        }
        rt::object!(Status, mut valid = get_copy_flag_0(self.this_.domains.p()).validate_corpus_value(*corpus_value.deref_mut()));
        if !valid.ok() {
            return false;
        }
        self.res.emplace_3::<Ptr<in_place_index_t<0>>, _, in_place_index_t<0>>(
            IN_PLACE_INDEX_0_STATIC.p(),
            corpus_value.deref_move(),
        );
        true
    }

    #[inline]
    pub unsafe fn call_flag(&self, i: integral_constant<usize>) -> bool {
        let corpus_value = get_copy_flag_1(self.this_.domains.p()).from_value(*self.v);
        if !corpus_value.has_value() {
            return false;
        }
        rt::object!(Status, mut valid = get_copy_flag_1(self.this_.domains.p()).validate_corpus_value(*corpus_value.deref_mut()));
        if !valid.ok() {
            return false;
        }
        self.res.emplace_3::<Ptr<in_place_index_t<1>>, _, in_place_index_t<1>>(
            IN_PLACE_INDEX_1_STATIC.p(),
            corpus_value.deref_move(),
        );
        true
    }
}

impl OneOfImplFromValueClosure<OneOfImplI32, i32, OptionalElementOfImplCorpusTypeVariantI32> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> bool {
        let corpus_value = get_copy_arbitrary_impl_0(self.this_.domains.p()).from_value(*self.v);
        if !corpus_value.has_value() {
            return false;
        }
        rt::object!(Status, mut valid = get_copy_arbitrary_impl_0(self.this_.domains.p()).validate_corpus_value(*corpus_value.deref_mut()));
        if !valid.ok() {
            return false;
        }
        self.res.emplace_3::<Ptr<in_place_index_t<0>>, _, in_place_index_t<0>>(
            IN_PLACE_INDEX_0_STATIC.p(),
            corpus_value.deref_move(),
        );
        true
    }

    #[inline]
    pub unsafe fn call_i32(&self, i: integral_constant<usize>) -> bool {
        let corpus_value = get_copy_arbitrary_impl_1(self.this_.domains.p()).from_value(*self.v);
        if !corpus_value.has_value() {
            return false;
        }
        rt::object!(Status, mut valid = get_copy_arbitrary_impl_1(self.this_.domains.p()).validate_corpus_value(corpus_value.deref_mut()));
        if !valid.ok() {
            return false;
        }
        self.res.emplace_3::<Ptr<in_place_index_t<1>>, _, in_place_index_t<1>>(
            IN_PLACE_INDEX_1_STATIC.p(),
            corpus_value.deref_move(),
        );
        true
    }
}

impl OneOfImplFromValueClosure<OneOfImplU32, u32, OptionalElementOfImplCorpusTypeVariantU32> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> bool {
        let corpus_value = get_copy_u32_0(self.this_.domains.p()).from_value(*self.v);
        if !corpus_value.has_value() {
            return false;
        }
        rt::object!(Status, mut valid = get_copy_u32_0(self.this_.domains.p()).validate_corpus_value(*corpus_value.deref_mut()));
        if !valid.ok() {
            return false;
        }
        self.res.emplace_3::<Ptr<in_place_index_t<0>>, _, in_place_index_t<0>>(
            IN_PLACE_INDEX_0_STATIC.p(),
            corpus_value.deref_move(),
        );
        true
    }

    #[inline]
    pub unsafe fn call_u32(&self, i: integral_constant<usize>) -> bool {
        let corpus_value = get_copy_u32_1(self.this_.domains.p()).from_value(*self.v);
        if !corpus_value.has_value() {
            return false;
        }
        rt::object!(Status, mut valid = get_copy_u32_1(self.this_.domains.p()).validate_corpus_value(corpus_value.deref_mut()));
        if !valid.ok() {
            return false;
        }
        self.res.emplace_3::<Ptr<in_place_index_t<1>>, _, in_place_index_t<1>>(
            IN_PLACE_INDEX_1_STATIC.p(),
            corpus_value.deref_move(),
        );
        true
    }
}

impl OneOfImplFromValueClosureFuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> bool {
        let corpus_value = get_copy_0_tuple_2(self.this_.domains.p()).from_value_2(self.v);
        if !corpus_value.has_value() {
            return false;
        }
        rt::object!(Status, mut valid = get_copy_0_tuple_2(self.this_.domains.p()).validate_corpus_value(*corpus_value.deref_mut()));
        if !valid.ok() {
            return false;
        }
        self.res.emplace::<_, 0>(IN_PLACE_INDEX_0_STATIC.p(), corpus_value.deref_move());
        true
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree(&self, i: integral_constant<usize>) -> bool {
        let corpus_value = get_copy_1_tuple_2(self.this_.domains.p()).from_value_2(self.v);
        if !corpus_value.has_value() {
            return false;
        }
        rt::object!(Status, mut valid = get_copy_1_tuple_2(self.this_.domains.p()).validate_corpus_value(*corpus_value.deref_mut()));
        if !valid.ok() {
            return false;
        }
        self.res.emplace::<_, 1>(IN_PLACE_INDEX_1_STATIC.p(), corpus_value.deref_move());
        true
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree_2(&self, i: integral_constant<usize>) -> bool {
        let corpus_value = get_copy_2_3::<_, _, _, 160>(self.this_.domains.p()).from_value(self.v);
        if !OptionalStorageBaseElementOfImplCorpusTypeTupleU8U8::has_value_2(&corpus_value.base) {
            return false;
        }
        rt::object!(Status, mut valid = get_copy_2_3::<_, _, _, 160>(self.this_.domains.p()).validate_corpus_value(corpus_value.deref_mut_3()));
        if !valid.ok() {
            return false;
        }
        self.res.emplace_in_place_index_t_tuple::<_, 2>(IN_PLACE_INDEX_2_STATIC.p(), corpus_value.deref_move_3());
        true
    }
}

impl OneOfImplFromValueClosure<OneOfImplI8, i8, OptionalI8Variant> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> bool {
        let corpus_value = get_copy_i8_element_of_impl_0(self.this_.domains.p()).from_value(*self.v);
        if !corpus_value.has_value() {
            return false;
        }
        rt::object!(Status, mut valid = get_copy_i8_element_of_impl_0(self.this_.domains.p()).validate_corpus_value(corpus_value.deref_mut()));
        if !valid.ok() {
            return false;
        }
        self.res.emplace_3::<Ptr<in_place_index_t<0>>, _, in_place_index_t<0>>(
            IN_PLACE_INDEX_0_STATIC.p(),
            corpus_value.deref_move(),
        );
        true
    }

    #[inline]
    pub unsafe fn call_i8(&self, i: integral_constant<usize>) -> bool {
        let corpus_value = get_copy_i8_element_of_impl_1(self.this_.domains.p()).from_value(*self.v);
        if !corpus_value.has_value() {
            return false;
        }
        rt::object!(Status, mut valid = get_copy_i8_element_of_impl_1(self.this_.domains.p()).validate_corpus_value(*corpus_value.deref_mut()));
        if !valid.ok() {
            return false;
        }
        self.res.emplace_3::<Ptr<in_place_index_t<1>>, _, in_place_index_t<1>>(
            IN_PLACE_INDEX_1_STATIC.p(),
            corpus_value.deref_move(),
        );
        true
    }
}

impl OneOfImplFromValueClosureConstructorOfClosure {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> bool {
        let corpus_value =
            get_copy_constructor_of_closure_0_constructor_of_closure(self.this_.domains.p()).from_value(self.v);
        if !__optional_storage_base::<
            TupleElementOfImplCorpusTypeVariant,
            OptionalDestructBaseTrue<TupleElementOfImplCorpusTypeVariant>,
        >::has_value_2(&corpus_value.base)
        {
            return false;
        }
        rt::object!(Status, mut valid = get_copy_constructor_of_closure_0_constructor_of_closure(self.this_.domains.p()).validate_corpus_value(corpus_value.deref_mut_2()));
        if !valid.ok() {
            return false;
        }
        self.res.emplace_in_place_index_t_tuple::<_, 0>(IN_PLACE_INDEX_0_STATIC.p(), corpus_value.deref_move());
        true
    }

    #[inline]
    pub unsafe fn call_constructor_of_closure(&self, i: integral_constant<usize>) -> bool {
        let corpus_value =
            get_copy_constructor_of_closure_1_constructor_of_closure(self.this_.domains.p()).from_value(self.v);
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        rt::object!(Status, mut valid = get_copy_constructor_of_closure_1_constructor_of_closure(self.this_.domains.p()).validate_corpus_value(corpus_value.deref_mut()));
        if !valid.ok() {
            return false;
        }
        self.res.emplace::<_, 1>(IN_PLACE_INDEX_1_STATIC.p(), corpus_value.deref_move_2());
        true
    }
}

impl OneOfImplValidateCorpusValueClosure<OneOfImplValue, VariantCopyableAny> {
    #[inline]
    pub unsafe fn call_value(&self, ret: Ptr<Status>, i: integral_constant<usize>) {
        rt::object!(Status, mut s = get_copy_0_2(self.this_.domains.p()).validate_corpus_value_2(get::<0, _, CopyableAny, ()>(self.corpus_value)));
        prefix(ret, s.p(), string_view::of(c"Invalid value for OneOf() domain"));
    }
}

impl OneOfImplValidateCorpusValueClosureValue {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<Status>, i: integral_constant<usize>) {
        rt::object!(Status, mut s = get_copy_0_tuple_2(self.this_.domains.p()).validate_corpus_value_2(get::<0, _, CopyableAny, ()>(self.corpus_value)));
        prefix(ret, s.p(), string_view::of(c"Invalid value for OneOf() domain"));
    }

    #[inline]
    pub unsafe fn call_fn(&self, ret: Ptr<Status>, i: integral_constant<usize>) {
        rt::object!(Status, mut s = get_copy_1_tuple_2(self.this_.domains.p()).validate_corpus_value(get::<1, _, TupleList<list<CopyableAny, allocator<CopyableAny>>>, Ptr<UnionCopyableAnyList>>(self.corpus_value)));
        prefix(ret, s.p(), string_view::of(c"Invalid value for OneOf() domain"));
    }

    #[inline]
    pub unsafe fn call_fn_2(&self, ret: Ptr<Status>, i: integral_constant<usize>) {
        rt::object!(Status, mut s = get_copy_2_3::<_, _, _, 232>(self.this_.domains.p()).validate_corpus_value(get::<2, _, TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>, Ptr<UnionCopyableAnyList>>(self.corpus_value)));
        prefix(ret, s.p(), string_view::of(c"Invalid value for OneOf() domain"));
    }
}

impl OneOfImplValidateCorpusValueClosureI32 {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<Status>, i: integral_constant<usize>) {
        rt::object!(Status, mut s = get_copy_arbitrary_impl_0(self.this_.domains.p()).validate_corpus_value(*get::<0, _, ElementOfImplCorpusType, ()>(self.corpus_value)));
        prefix(ret, s.p(), string_view::of(c"Invalid value for OneOf() domain"));
    }

    #[inline]
    pub unsafe fn call_i32(&self, ret: Ptr<Status>, i: integral_constant<usize>) {
        rt::object!(Status, mut s = get_copy_arbitrary_impl_1(self.this_.domains.p()).validate_corpus_value(get::<1, _, i32, ()>(self.corpus_value)));
        prefix(ret, s.p(), string_view::of(c"Invalid value for OneOf() domain"));
    }
}

impl OneOfImplValidateCorpusValueClosureU32 {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<Status>, i: integral_constant<usize>) {
        rt::object!(Status, mut s = get_copy_u32_0(self.this_.domains.p()).validate_corpus_value(*get::<0, _, ElementOfImplCorpusType, ()>(self.corpus_value)));
        prefix(ret, s.p(), string_view::of(c"Invalid value for OneOf() domain"));
    }

    #[inline]
    pub unsafe fn call_u32(&self, ret: Ptr<Status>, i: integral_constant<usize>) {
        rt::object!(Status, mut s = get_copy_u32_1(self.this_.domains.p()).validate_corpus_value(get::<1, _, u32, ()>(self.corpus_value)));
        prefix(ret, s.p(), string_view::of(c"Invalid value for OneOf() domain"));
    }
}

impl
    OneOfImplValidateCorpusValueClosure<
        OneOfImplExtMulPairwiseTreeClosure,
        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
    >
{
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<Status>, i: integral_constant<usize>) {
        rt::object!(Status, mut s = get_copy_0_tuple_2(self.this_.domains.p()).validate_corpus_value(*get::<0, _, ElementOfImplCorpusType, ()>(self.corpus_value)));
        prefix(ret, s.p(), string_view::of(c"Invalid value for OneOf() domain"));
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree(&self, ret: Ptr<Status>, i: integral_constant<usize>) {
        rt::object!(Status, mut s = get_copy_1_tuple_2(self.this_.domains.p()).validate_corpus_value(*get::<1, _, ElementOfImplCorpusType, ()>(self.corpus_value)));
        prefix(ret, s.p(), string_view::of(c"Invalid value for OneOf() domain"));
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree_2(&self, ret: Ptr<Status>, i: integral_constant<usize>) {
        rt::object!(Status, mut s = get_copy_2_3::<_, _, _, 160>(self.this_.domains.p()).validate_corpus_value(get::<2, _, tuple_13<ElementOfImplCorpusType, u8, bool>, ()>(self.corpus_value)));
        prefix(ret, s.p(), string_view::of(c"Invalid value for OneOf() domain"));
    }
}

impl OneOfImplValidateCorpusValueClosureI8 {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<Status>, i: integral_constant<usize>) {
        rt::object!(Status, mut s = get_copy_i8_element_of_impl_0(self.this_.domains.p()).validate_corpus_value(get::<0, _, i8, ()>(self.corpus_value)));
        prefix(ret, s.p(), string_view::of(c"Invalid value for OneOf() domain"));
    }

    #[inline]
    pub unsafe fn call_i8(&self, ret: Ptr<Status>, i: integral_constant<usize>) {
        rt::object!(Status, mut s = get_copy_i8_element_of_impl_1(self.this_.domains.p()).validate_corpus_value(*get::<1, _, ElementOfImplCorpusType, Ptr<UnionTriviallyAvailable_3<1, ElementOfImplCorpusType, 2>>>(self.corpus_value)));
        prefix(ret, s.p(), string_view::of(c"Invalid value for OneOf() domain"));
    }
}

pub const NUM_DOMAINS_2: usize = 4;

pub const NUM_DOMAINS_MAP_IMPL: usize = 3;

pub const NUM_DOMAINS: usize = 2;

impl rt::Destroy for OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>) {
        <OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>>::destroy(&*this)
    }
}

impl rt::Destroy for OneOfImplRecursionGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImplRecursionGroup) { OneOfImplRecursionGroup::destroy(&*this) }
}

impl rt::Destroy for OneOfImplFlag {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImplFlag) { OneOfImplFlag::destroy(&*this) }
}

impl rt::Destroy for OneOfImplI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImplI32) { OneOfImplI32::destroy(&*this) }
}

impl rt::Destroy for OneOfImplU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImplU32) { OneOfImplU32::destroy(&*this) }
}

impl rt::Destroy for OneOfImplExtMulPairwiseTreeClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImplExtMulPairwiseTreeClosure) {
        OneOfImplExtMulPairwiseTreeClosure::destroy(&*this)
    }
}

impl rt::Destroy for OneOfImplI8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImplI8) { OneOfImplI8::destroy(&*this) }
}

impl rt::Destroy for OneOfImplConstructorOfClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImplConstructorOfClosure) { OneOfImplConstructorOfClosure::destroy(&*this) }
}
