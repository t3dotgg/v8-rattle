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

use crate::lib::type_traits::integral_constant;
use crate::lib::variant::get;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "unittests")]
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
#[cfg(feature = "unittests")]
use crate::lib::absl::random::distributions::{bernoulli, uniform_bit_gen_ref};
#[cfg(feature = "unittests")]
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
#[cfg(feature = "unittests")]
use crate::lib::json::value::Value;
#[cfg(feature = "unittests")]
use crate::lib::optional::{
    OptionalCopyableAnyVariant, OptionalElementOfImplCorpusTypeVariantI32, OptionalElementOfImplCorpusTypeVariantI8U16,
    OptionalElementOfImplCorpusTypeVariantI8U8, OptionalElementOfImplCorpusTypeVariantU32, OptionalFlag,
    OptionalI8List, OptionalI8TupleList, OptionalI8Variant, OptionalList, OptionalMoveBaseCopyableAnyVariant,
    OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
};
#[cfg(feature = "unittests")]
use crate::lib::tuple::{TupleElementOfImplCorpusTypeVariantList, TupleI8Variant, TupleValueDomainDomain};
#[cfg(feature = "unittests")]
use crate::lib::variant::{
    CopyAssignmentCopyableAny, CopyAssignmentElementOfImplCorpusTypeTuple, CopyAssignmentVariant,
    CopyConstructorStringTuple, TraitsString, VariantCopyableAny, VariantVariant,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleConstructorOfClosure, TupleFlagBitFlagCombinationOfImpl, TupleI8, TupleRecursionGroup,
    TupleStringBasicStringCopyableAny,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::utility::{
    IN_PLACE_INDEX_0_STATIC, IN_PLACE_INDEX_1_STATIC, IN_PLACE_INDEX_2_STATIC, IN_PLACE_INDEX_3_STATIC,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::variant::UnionCopyableAny0;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    NUM_DOMAINS_2, NUM_DOMAINS_MAP_IMPL, OneOfImplConstructorOfClosure, OneOfImplFlag, OneOfImplI32, OneOfImplI8,
    OneOfImplRecursionGroup, OneOfImplU32,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::regexp::regexp_fuzzer::ArbitraryBytesClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzExtMulPairwiseTree;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{RecursionGroup, ValType};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::domain_core::{ConstructorOfClosureValType, Ctor};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::meta;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{container_of_impl, map_impl};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplSubType, MaybeGetRandomSeed, Mutate,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    ContainerOfImplBase, Init, SequenceContainerOfImpl, SequenceContainerOfImplArbitraryBytesClosureU16,
    SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl, SequenceContainerOfImplArbitraryBytesClosureU8,
    SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl, SequenceContainerOfImplBase, SequenceContainerOfImplU16,
    SequenceContainerOfImplU8, ValidateCorpusValue,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    Construct, DomainBase, GetValue, HasProbabilityToReturnSeed, HasProbabilityToReturnSeed_2,
    HasProbabilityToReturnSeed_5, HasProbabilityToReturnSeed_6, HasProbabilityToReturnSeed_8, PrintUserValueI32,
    ReportBadSeedAndExit,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl, MapImplGetValueClosure, MapImplInitClosure, MapImplNumType, MapImplNumTypeVariant, MapImplStringMap,
    MapImplValueVector, MapImplWasmOpcode,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers::{
    ParseWithDomainVariantClosure, SerializeWithDomainVariantClosure, parse_with_domain_variant_2,
    serialize_with_domain_variant_variant,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    CallWith2Values, CallWith3Values, Call_15, Call_16, Call_17, Call_20, Call_21, Call_32, Call_33, Call_34, Call_35,
    Call_36, Call_37, Call_38, Call_39, SwitchClosure, apply_index_4, switch, switch_2,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::status::prefix;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::{Assign, Destroy, NewCopy, NewMove, __policy_func, __policy_storage};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::list::list;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{ConstructAtChunkSourceChunk, allocator};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::{
    OptionalMoveBaseTrue, __optional_copy_base, __optional_destruct_base, __optional_move_base, optional,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::split_buffer::__split_buffer;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::{
    ConstructCopyUsize, ConstructCopyUsize_2, ConstructForwardArgs, ConstructForwardArgsI32, ConstructMoveUsize,
    ConstructMoveUsize_2, Destroy_3, TupleImplUsize_2, TupleInRangeImpl, TupleList, TupleOneOfImpl, TupleVariant,
    __tuple_impl_3, get_copy_0_3, get_copy_1_3, get_copy_2, get_mut_0_tuple_3, get_mut_1_tuple_3, get_mut_2, tuple,
    tuple_13, tuple_4,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::type_traits::CallWithInner;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::variant::{
    AccessBase, AssignmentFlag, CopyConstructorElementOfImplCorpusType, DestroyClosure, EmplaceI8,
    GenericConstructClosure, GetAlt, GetAltVariant, ImplFlag, New, TraitsElementOfImplCorpusType, UnionAvailable,
    UnionElementOfImplCorpusTypeI32, UnionElementOfImplCorpusTypeU32, UnionFlag, UnionI8, UnionTriviallyAvailable_2,
    UnionTriviallyAvailable_3, VisitAlt, VisitAltAt, VisitAltAtCopyableAny, VisitationBase, __base, __copy_assignment,
    __copy_assignment_2, __copy_constructor, __dtor, __impl, __move_constructor, __traits, __traits_2, __traits_3,
    __union, __union_1, __variant, get_mut, variant, variant_2, variant_3,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::{VectorConstructTransaction, vector};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::fast_hash;
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::lib::utility::{IN_PLACE_INDEX_0, IN_PLACE_INDEX_1, IN_PLACE_INDEX_2, IN_PLACE_INDEX_3};
#[cfg(not(feature = "libv8.so"))]
use crate::src::regexp::regexp_flags::Flag;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::status::status::Status;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{Deref, GetSimd128, ToBool};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{Destroy_6, DomainModel};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{IntegralPrinter, VariantPrinter};
#[cfg(not(feature = "libv8.so"))]
use std::marker::PhantomData;

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl<
    Inner0,
    Inner1,
    Inner2,
    Inner3,
    T = Value,
    U = ElementOfImplCorpusType,
    V = list<
        TupleVariant<
            variant_3<__traits_2<i8, U>, UnionTriviallyAvailable_2<UnionTriviallyAvailable_3<1, U, 2>, 0, i8>>,
        >,
        allocator<
            TupleVariant<
                variant_3<__traits_2<i8, U>, UnionTriviallyAvailable_2<UnionTriviallyAvailable_3<1, U, 2>, 0, i8>>,
            >,
        >,
    >,
    W = list<TupleI8, allocator<TupleI8>>,
    X = T,
    Y = UnionAvailable<__union_1<V, W, T>, 0, U>,
> {
    pub base: DomainBase<
        OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
        T,
        variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
    >,
    pub domains: tuple_4<Inner0, Inner1, Inner2, Inner3>,
    pub _of: PhantomData<(T, U, V, W, X, Y)>,
}

#[cfg(feature = "unittests")]
rt::derives!([Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy] OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>, base: DomainBase<OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>, T, variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>>);

#[cfg(feature = "unittests")]
pub type OneOfImplValue = OneOfImpl<
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    Value,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    UnionCopyableAny0,
>;

#[cfg(feature = "unittests")]
impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>
{
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        VectorConstructTransaction<
            variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
            allocator<variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>>,
            vector<
                variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                allocator<variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>>,
            >,
        >: rt::Destroy,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
        TupleImplUsize_2<Inner0, Inner1, Inner2, Inner3>: ConstructCopyUsize_2,
        Y: New,
        VisitationBase: VisitAlt<
                __traits<U, V, W, X>,
                Y,
                DestroyClosure<__traits<U, V, W, X>>,
                Ptr<__dtor<__traits<U, V, W, X>, Y>>,
            > + VisitAltAtCopyableAny<
                __traits<U, V, W, X>,
                Y,
                GenericConstructClosure<__traits<U, V, W, X>, Ptr<__copy_constructor<__traits<U, V, W, X>, Y>>, Y>,
            >,
    {
        *self
            .p()
            .cast::<DomainBase<Self, T, variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>>>()
            .m() = <DomainBase<
            OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
            T,
            variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
        >>::new_copy(other.cast());
        self.domains.construct_copy(other.domains.p());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        TupleImplUsize_2<Inner0, Inner1, Inner2, Inner3>: ConstructMoveUsize_2,
    {
        *self
            .p()
            .cast::<DomainBase<Self, T, variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>>>()
            .m() = <DomainBase<
            OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
            T,
            variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
        >>::new_move(other.cast());
        self.domains.construct_move(other.domains.p());
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        TupleImplUsize_2<Inner0, Inner1, Inner2, Inner3>: Destroy_3,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Destroy,
        VisitationBase: VisitAlt<
                __traits<U, V, W, X>,
                Y,
                DestroyClosure<__traits<U, V, W, X>>,
                Ptr<__dtor<__traits<U, V, W, X>, Y>>,
            >,
        __base<Y>: crate::lib::variant::Destroy,
    {
        self.domains.destroy();
        <DomainBase<
            OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
            T,
            variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
        >>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        domains: Ptr<Inner0>,
        domains_2: Ptr<Inner1>,
        domains_3: Ptr<Inner2>,
        domains_4: Ptr<Inner3>,
    ) where
        DomainModel<Self, T>: rt::Destroy + Construct<Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
        TupleImplUsize_2<Inner0, Inner1, Inner2, Inner3>:
            ConstructForwardArgsI32<Ptr<Inner0>, Ptr<Inner1>, Inner2, Inner3>,
    {
        *self
            .p()
            .cast::<DomainBase<Self, T, variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>>>()
            .m() = <DomainBase<
            OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
            T,
            variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
        >>::new();
        self.domains.construct::<Ptr<Inner0>, Ptr<Inner1>>(domains, domains_2, domains_3, domains_4);
    }

    #[inline]
    pub unsafe fn init(
        &self,
        ret: Ptr<variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>>,
        mut prng: BitGenRef,
    ) where
        vector<T, allocator<T>>: rt::Destroy,
        __split_buffer<variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>>: rt::Destroy,
        optional<
            variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
            __optional_move_base<
                variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                __optional_destruct_base<variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>>,
            >,
        >: rt::Destroy,
        VisitationBase: VisitAlt<
                __traits<U, V, W, X>,
                Y,
                DestroyClosure<__traits<U, V, W, X>>,
                Ptr<__dtor<__traits<U, V, W, X>, Y>>,
            > + VisitAltAt<
                __traits<U, V, W, X>,
                __move_constructor<__traits<U, V, W, X>, Y>,
                Y,
                __move_constructor<__traits<U, V, W, X>, Y>,
                GenericConstructClosure<__traits<U, V, W, X>, __move_constructor<__traits<U, V, W, X>, Y>, Y>,
            > + VisitAltAtCopyableAny<
                __traits<U, V, W, X>,
                Y,
                GenericConstructClosure<__traits<U, V, W, X>, Ptr<__copy_constructor<__traits<U, V, W, X>, Y>>, Y>,
            >,
        __base<Y>: crate::lib::variant::Destroy,
        DomainBase<Self, T, variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>>:
            ReportBadSeedAndExit<T>,
        SwitchClosure<
            4,
            OneOfImplValidateCorpusValueClosure<
                Self,
                variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
            >,
        >: CallWith3Values<
            unsafe fn(
                *mut Status,
                *mut OneOfImplValidateCorpusValueClosure<
                    Self,
                    variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                >,
            ),
        >,
        OneOfImplFromValueClosure<
            Self,
            T,
            optional<
                variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                __optional_move_base<
                    variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                    __optional_destruct_base<
                        variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                    >,
                >,
            >,
        >: Call + Call_2 + Call_3 + Call_4,
        Y: New,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        Self: HasProbabilityToReturnSeed<T, variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>>,
        SwitchClosure<4, OneOfImplInitClosure<Self>>: CallWith3Values<
            unsafe fn(
                *mut variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                *mut OneOfImplInitClosure<Self>,
            ),
        >,
    {
        {
            rt::object!(optional<variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>, __optional_move_base<variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>, __optional_destruct_base<variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>>>>, mut seed = self.maybe_get_random_seed(prng));
            if seed.to_bool() {
                ret.construct_copy(seed.deref_mut());
                return;
            }
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        switch_2::<4, _, _>(
            ret,
            uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 0, NUM_DOMAINS_2),
            OneOfImplInitClosure::<OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>> {
                this_: self.p(),
                prng: prng.p(),
            },
        );
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) where
        SwitchClosure<
            4,
            OneOfImplMutateClosure<Self, variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>>,
        >: CallWith3Values<
            unsafe fn(
                *mut OneOfImplMutateClosure<
                    Self,
                    variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                >,
            ),
        >,
        SwitchClosure<
            4,
            OneOfImplMutateClosure_2<Self, variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>>,
        >: CallWith3Values<
            unsafe fn(
                *mut OneOfImplMutateClosure_2<
                    Self,
                    variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                >,
            ),
        >,
    {
        // Switch to another domain 1% of the time when not reducing.
        if NUM_DOMAINS_2 > 1 && !only_shrink && bernoulli(prng.p(), 0.01) {
            // Choose a different index.
            let offset = uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 1, NUM_DOMAINS_2);
            let mut index = val.index();
            index = index.wrapping_add(offset);
            if index >= NUM_DOMAINS_2 {
                index = index.wrapping_sub(NUM_DOMAINS_2);
            }
            switch::<4, _>(
                index,
                OneOfImplMutateClosure::<
                    OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
                    variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                > {
                    this_: self.p(),
                    val,
                    prng: prng.p(),
                },
            );
        } else {
            switch::<4, _>(
                val.index(),
                OneOfImplMutateClosure_2::<
                    OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
                    variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                > {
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
        ret: Ptr<T>,
        v: Ptr<variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>>,
    ) where
        SwitchClosure<
            4,
            OneOfImplGetValueClosure<Self, variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>>,
        >: CallWith3Values<
            unsafe fn(
                *mut T,
                *mut OneOfImplGetValueClosure<
                    Self,
                    variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                >,
            ),
        >,
    {
        switch_2::<4, _, _>(
            ret,
            v.index(),
            OneOfImplGetValueClosure::<
                OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
                variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
            > {
                this_: self.p(),
                v,
            },
        );
    }

    #[inline]
    pub unsafe fn from_value(
        &self,
        ret: Ptr<
            optional<
                variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                __optional_move_base<
                    variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                    __optional_destruct_base<
                        variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                    >,
                >,
            >,
        >,
        v: Ptr<T>,
    ) where
        optional<
            variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
            __optional_move_base<
                variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                __optional_destruct_base<variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>>,
            >,
        >: rt::Destroy,
        OneOfImplFromValueClosure<
            Self,
            T,
            optional<
                variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                __optional_move_base<
                    variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                    __optional_destruct_base<
                        variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                    >,
                >,
            >,
        >: Call + Call_2 + Call_3 + Call_4,
    {
        *ret.m() = optional::new();
        let _res = rt::guard(ret);
        let try_one_corpus = OneOfImplFromValueClosure::<
            OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
            T,
            optional<
                variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                __optional_move_base<
                    variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                    __optional_destruct_base<
                        variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                    >,
                >,
            >,
        > {
            this_: self.p(),
            v,
            res: ret,
        };
        apply_index_4(OneOfImplFromValueClosure_2::<
            OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
            T,
            optional<
                variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                __optional_move_base<
                    variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                    __optional_destruct_base<
                        variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                    >,
                >,
            >,
        > {
            try_one_corpus: try_one_corpus.p(),
        });
        core::mem::forget(_res);
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> VariantPrinter<tuple_4<Inner0, Inner1, Inner2, Inner3>> {
        VariantPrinter::<tuple_4<Inner0, Inner1, Inner2, Inner3>> { inner: self.domains.p() }
    }

    #[inline]
    pub unsafe fn parse_corpus(
        &self,
        ret: Ptr<
            optional<
                variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                __optional_move_base<
                    variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                    __optional_destruct_base<
                        variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                    >,
                >,
            >,
        >,
        obj: Ptr<IRObject>,
    ) where
        SwitchClosure<4, ParseWithDomainVariantClosure<tuple_4<Inner0, Inner1, Inner2, Inner3>>>: CallWith3Values<
            unsafe fn(
                *mut optional<
                    variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                    __optional_move_base<
                        variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                        __optional_destruct_base<
                            variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                        >,
                    >,
                >,
                *mut ParseWithDomainVariantClosure<tuple_4<Inner0, Inner1, Inner2, Inner3>>,
            ),
        >,
    {
        parse_with_domain_variant_2::<_, _, 4>(ret, self.domains.p(), obj);
    }

    #[inline]
    pub unsafe fn serialize_corpus(
        &self,
        ret: Ptr<IRObject>,
        v: Ptr<variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>>,
    ) where
        SwitchClosure<
            4,
            SerializeWithDomainVariantClosure<
                tuple_4<Inner0, Inner1, Inner2, Inner3>,
                variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
            >,
        >: CallWith3Values<
            unsafe fn(
                *mut SerializeWithDomainVariantClosure<
                    tuple_4<Inner0, Inner1, Inner2, Inner3>,
                    variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                >,
            ),
        >,
    {
        serialize_with_domain_variant_variant::<_, _, _, 4>(ret, self.domains.p(), v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        &self,
        ret: Ptr<Status>,
        corpus_value: Ptr<variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>>,
    ) where
        SwitchClosure<
            4,
            OneOfImplValidateCorpusValueClosure<
                Self,
                variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
            >,
        >: CallWith3Values<
            unsafe fn(
                *mut Status,
                *mut OneOfImplValidateCorpusValueClosure<
                    Self,
                    variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                >,
            ),
        >,
    {
        switch_2::<4, _, _>(
            ret,
            corpus_value.index(),
            OneOfImplValidateCorpusValueClosure::<
                OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
                variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
            > {
                this_: self.p(),
                corpus_value,
            },
        );
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplMapImpl<
    Inner0,
    Inner1,
    Inner2,
    T = Value,
    U = CopyableAny,
    V = TupleList<list<U, allocator<U>>>,
    W = TupleList<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
    X = __copy_constructor<__traits_3<U, V, W>, UnionAvailable<__union<1, V, W, 2, 3>, 0, U>>,
> {
    pub base: DomainBase<OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>, T, variant<__traits_3<U, V, W>, X>>,
    pub domains: tuple<Inner0, Inner1, Inner2>,
    pub _of: PhantomData<(T, U, V, W, X)>,
}

#[cfg(feature = "unittests")]
rt::derives!([Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy] OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>, base: DomainBase<OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>, T, variant<__traits_3<U, V, W>, X>>);

#[cfg(feature = "unittests")]
impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>
{
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        __tuple_impl_3<Inner0, Inner1, Inner2>: ConstructMoveUsize,
    {
        *self.p().cast::<DomainBase<Self, T, variant<__traits_3<U, V, W>, X>>>().m() = <DomainBase<
            OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
            T,
            variant<__traits_3<U, V, W>, X>,
        >>::new_move(
            other.cast()
        );
        self.domains.construct_move(other.domains.p());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        VectorConstructTransaction<
            variant<__traits_3<U, V, W>, X>,
            allocator<variant<__traits_3<U, V, W>, X>>,
            vector<variant<__traits_3<U, V, W>, X>, allocator<variant<__traits_3<U, V, W>, X>>>,
        >: rt::Destroy,
        Ptr<variant<__traits_3<U, V, W>, X>>: ConstructAtChunkSourceChunk<
                Ptr<variant<__traits_3<U, V, W>, X>>,
                Ptr<variant<__traits_3<U, V, W>, X>>,
                0,
                0,
                false,
            >,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
        __tuple_impl_3<Inner0, Inner1, Inner2>: ConstructCopyUsize,
    {
        *self.p().cast::<DomainBase<Self, T, variant<__traits_3<U, V, W>, X>>>().m() = <DomainBase<
            OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
            T,
            variant<__traits_3<U, V, W>, X>,
        >>::new_copy(
            other.cast()
        );
        self.domains.construct_copy(other.domains.p());
    }

    #[inline]
    pub unsafe fn construct(&self, domains: Ptr<Inner0>, domains_2: Ptr<Inner1>, domains_3: Ptr<Inner2>)
    where
        DomainModel<Self, T>: rt::Destroy + Construct<Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
        __tuple_impl_3<Inner0, Inner1, Inner2>: ConstructForwardArgs<Ptr<Inner0>, Ptr<Inner1>, Inner2, Inner0>,
    {
        *self.p().cast::<DomainBase<Self, T, variant<__traits_3<U, V, W>, X>>>().m() = <DomainBase<
            OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
            T,
            variant<__traits_3<U, V, W>, X>,
        >>::new();
        self.domains.construct_with_3_values::<Inner0, Ptr<Inner0>, Ptr<Inner1>>(domains, domains_2, domains_3);
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<variant<__traits_3<U, V, W>, X>>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) where
        variant<__traits_3<U, V, W>, X>: Index,
        SwitchClosure<3, OneOfImplMutateClosure<Self, variant<__traits_3<U, V, W>, X>>>:
            CallWith2Values<unsafe fn(*mut OneOfImplMutateClosure<Self, variant<__traits_3<U, V, W>, X>>)>,
        SwitchClosure<3, OneOfImplMutateClosure_2<Self, variant<__traits_3<U, V, W>, X>>>:
            CallWith2Values<unsafe fn(*mut OneOfImplMutateClosure_2<Self, variant<__traits_3<U, V, W>, X>>)>,
    {
        // Switch to another domain 1% of the time when not reducing.
        if NUM_DOMAINS_MAP_IMPL > 1 && !only_shrink && bernoulli(prng.p(), 0.01) {
            // Choose a different index.
            let offset = uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(prng.p(), 1, NUM_DOMAINS_MAP_IMPL);
            let mut index = <variant<__traits_3<U, V, W>, X> as Index>::index(&val);
            index = index.wrapping_add(offset);
            if index >= NUM_DOMAINS_MAP_IMPL {
                index = index.wrapping_sub(NUM_DOMAINS_MAP_IMPL);
            }
            switch::<3, _>(
                index,
                OneOfImplMutateClosure::<
                    OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
                    variant<__traits_3<U, V, W>, X>,
                > {
                    this_: self.p(),
                    val,
                    prng: prng.p(),
                },
            );
        } else {
            switch::<3, _>(
                <variant<__traits_3<U, V, W>, X> as Index>::index(&val),
                OneOfImplMutateClosure_2::<
                    OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
                    variant<__traits_3<U, V, W>, X>,
                > {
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
    pub unsafe fn get_printer(&self) -> VariantPrinter<tuple<Inner0, Inner1, Inner2>> {
        VariantPrinter::<tuple<Inner0, Inner1, Inner2>> { inner: self.domains.p() }
    }

    #[inline]
    pub unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<variant<__traits_3<U, V, W>, X>>)
    where
        variant<__traits_3<U, V, W>, X>: Index,
        SwitchClosure<
            3,
            SerializeWithDomainVariantClosure<tuple<Inner0, Inner1, Inner2>, variant<__traits_3<U, V, W>, X>>,
        >: CallWith2Values<
            unsafe fn(
                *mut SerializeWithDomainVariantClosure<tuple<Inner0, Inner1, Inner2>, variant<__traits_3<U, V, W>, X>>,
            ),
        >,
    {
        serialize_with_domain_variant_variant::<_, _, _, 3>(ret, self.domains.p(), v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<variant<__traits_3<U, V, W>, X>>)
    where
        variant<__traits_3<U, V, W>, X>: Index,
        SwitchClosure<3, OneOfImplValidateCorpusValueClosure<Self, variant<__traits_3<U, V, W>, X>>>: CallWith2Values<
            unsafe fn(*mut Status, *mut OneOfImplValidateCorpusValueClosure<Self, variant<__traits_3<U, V, W>, X>>),
        >,
    {
        switch_2::<3, _, _>(
            ret,
            <variant<__traits_3<U, V, W>, X> as Index>::index(&corpus_value),
            OneOfImplValidateCorpusValueClosure::<
                OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
                variant<__traits_3<U, V, W>, X>,
            > {
                this_: self.p(),
                corpus_value,
            },
        );
    }
}

#[cfg(feature = "unittests")]
pub type OneOfImplU8 = OneOfImpl<
    ElementOfImpl<vector<u8, allocator<u8>>>,
    SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU8,
    SequenceContainerOfImplU8,
    vector<u8, allocator<u8>>,
>;

#[cfg(feature = "unittests")]
pub type OneOfImplU16 = OneOfImpl<
    ElementOfImpl<vector<u16, allocator<u16>>>,
    SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU16,
    SequenceContainerOfImplU16,
    vector<u16, allocator<u16>>,
>;

#[cfg(feature = "unittests")]
pub type OneOfImplExtMulPairwiseTreeClosure = OneOfImplMapImpl<
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    MapImplWasmOpcode,
    FuzzExtMulPairwiseTree,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    tuple_13<ElementOfImplCorpusType, u8, bool>,
    CopyConstructorElementOfImplCorpusType,
>;

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap> as Destroy_6: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplRecursionGroup as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>: ctor(&self, other: Ptr<OneOfImplRecursionGroup>) = Self::construct_move);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFlag as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>: ctor(&self, other: Ptr<OneOfImplFlag>) = Self::construct_move);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplExtMulPairwiseTreeClosure as Destroy_6: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplI8 as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>: ctor(&self, other: Ptr<OneOfImplI8>) = Self::construct_move);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplConstructorOfClosure as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>: ctor(&self, other: Ptr<OneOfImplConstructorOfClosure>) = Self::construct_move);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplInitClosure<T> {
    pub this_: Ptr<T>,
    pub prng: Ptr<BitGenRef>,
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    OneOfImplInitClosure<
        OneOfImpl<
            ElementOfImpl<vector<T, allocator<T>>>,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            vector<T, allocator<T>>,
        >,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<
            variant<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
        >,
        i: integral_constant<usize>,
    ) where
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        DomainBase<ElementOfImpl<vector<T, allocator<T>>>, vector<T, allocator<T>>, ElementOfImplCorpusType>:
            ReportBadSeedAndExit<vector<T, allocator<T>>>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: Assign,
        ElementOfImpl<vector<T, allocator<T>>>: HasProbabilityToReturnSeed_5,
    {
        *ret.m() = variant::with_in_place_index_t::<ElementOfImplCorpusType, _>(
            IN_PLACE_INDEX_0,
            get_mut_0_tuple_3(self.this_.domains.p()).init_2(*self.prng),
        );
    }

    #[inline]
    pub unsafe fn call_2(
        &self,
        ret: Ptr<
            variant<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
        >,
        i: integral_constant<usize>,
    ) where
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        IntegralPrinter: PrintUserValueI32<T>,
        MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >: ValidateCorpusValue<TupleI8Variant> + HasProbabilityToReturnSeed_6,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        DomainBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >,
            vector<T, allocator<T>>,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
        >: ReportBadSeedAndExit<vector<T, allocator<T>>>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: Assign,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                TupleI8Variant,
                TupleOneOfImpl<OneOfImplI8>,
                vector<T, allocator<T>>,
            >,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
        >: HasProbabilityToReturnSeed<vector<T, allocator<T>>, list<TupleI8Variant, allocator<TupleI8Variant>>>,
    {
        rt::object!(list<TupleI8Variant, allocator<TupleI8Variant>>, t = get_mut_1_tuple_3(self.this_.domains.p()).init(*self.prng));
        ret.construct(IN_PLACE_INDEX_1, t);
    }

    #[inline]
    pub unsafe fn call_3(
        &self,
        ret: Ptr<
            variant<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
        >,
        i: integral_constant<usize>,
    ) where
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        DomainBase<
            MapImpl<
                ArbitraryBytesClosure<T>,
                InRangeImpl<i8>,
                T,
                TupleI8,
                TupleInRangeImpl<InRangeImpl<i8>>,
                vector<T, allocator<T>>,
            >,
            T,
            TupleI8,
            vector<TupleI8, allocator<TupleI8>>,
            vector<T, allocator<T>>,
        >: ReportBadSeedAndExit<T>,
        MapImpl<
            ArbitraryBytesClosure<T>,
            InRangeImpl<i8>,
            T,
            TupleI8,
            TupleInRangeImpl<InRangeImpl<i8>>,
            vector<T, allocator<T>>,
        >: ValidateCorpusValue<TupleI8> + HasProbabilityToReturnSeed_2<T, TupleI8>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        DomainBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >,
            vector<T, allocator<T>>,
            list<TupleI8, allocator<TupleI8>>,
        >: ReportBadSeedAndExit<vector<T, allocator<T>>>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: Assign,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                InRangeImpl<i8>,
                T,
                TupleI8,
                TupleInRangeImpl<InRangeImpl<i8>>,
                vector<T, allocator<T>>,
            >,
            list<TupleI8, allocator<TupleI8>>,
        >: HasProbabilityToReturnSeed<vector<T, allocator<T>>, list<TupleI8, allocator<TupleI8>>>,
    {
        rt::object!(list<TupleI8, allocator<TupleI8>>, t = get_mut_2::<2, _, _, _, _, SequenceContainerOfImpl<vector<T, allocator<T>>, MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, TupleI8, TupleInRangeImpl<InRangeImpl<i8>>, vector<T, allocator<T>>>, list<TupleI8, allocator<TupleI8>>>, 568>(self.this_.domains.p()).init(*self.prng));
        ret.construct_2(IN_PLACE_INDEX_2, t);
    }

    #[inline]
    pub unsafe fn call_4(
        &self,
        ret: Ptr<
            variant<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
        >,
        i: integral_constant<usize>,
    ) where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        __split_buffer<vector<T, allocator<T>>>: rt::Destroy,
        optional<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy + crate::lib::vector::Emplace<T, T>,
        DomainBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            vector<T, allocator<T>>,
            vector<T, allocator<T>>,
            vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
            vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
        >: ReportBadSeedAndExit<vector<T, allocator<T>>>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: Assign,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            ArbitraryImpl<T>,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >: HasProbabilityToReturnSeed_8<vector<T, allocator<T>>, vector<T, allocator<T>>>,
        ArbitraryImpl<T>: Init<T>,
    {
        *ret.m() = {
            rt::object!(vector<T, allocator<T>>, t = get_mut_2::<3, _, _, _, _, SequenceContainerOfImpl<vector<T, allocator<T>>, ArbitraryImpl<T>, vector<T, allocator<T>>, ContainerDictionary<vector<T, allocator<T>>>, optional<DictionaryEntry<vector<T, allocator<T>>>, __optional_move_base<DictionaryEntry<vector<T, allocator<T>>>, __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>>>>, 920>(self.this_.domains.p()).init(*self.prng));
            variant::<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >::with_in_place_index_t_3(IN_PLACE_INDEX_3, t)
        };
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplMutateClosure<T, U> {
    pub this_: Ptr<T>,
    pub val: Ptr<U>,
    pub prng: Ptr<BitGenRef>,
}

#[cfg(feature = "unittests")]
impl OneOfImplMutateClosure<OneOfImplRecursionGroup, VariantVariant> {
    #[inline]
    pub unsafe fn call<const N: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<TupleRecursionGroup>: GetRecursionGroup<N>,
        VariantVariant: Emplace<crate::test_::unittests::copies::lib::tuple::TupleVariant, N>,
    {
        let domain = <Ptr<TupleRecursionGroup> as GetRecursionGroup<N>>::get(self.this_.domains.p());
        rt::temp!(t, crate::test_::unittests::copies::lib::tuple::TupleVariant);
        <VariantVariant as Emplace<crate::test_::unittests::copies::lib::tuple::TupleVariant, N>>::emplace(
            &self.val,
            {
                domain.init_recursion_group(t.p(), *self.prng);
                t.live()
            },
        );
    }
}

#[cfg(feature = "unittests")]
impl OneOfImplMutateClosureFlag {
    #[inline]
    pub unsafe fn call<const N: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<TupleFlagBitFlagCombinationOfImpl>: GetFlag<N>,
        AssignmentFlag: EmplaceI8<Flag, N, Flag, ()>,
    {
        let domain = <Ptr<TupleFlagBitFlagCombinationOfImpl> as GetFlag<N>>::get(self.this_.domains.p());
        self.val.emplace::<N, Flag, ()>(Ptr::to(&mut domain.init(*self.prng)));
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    OneOfImplMutateClosure<
        OneOfImpl<
            ElementOfImpl<vector<T, allocator<T>>>,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            vector<T, allocator<T>>,
        >,
        variant<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn call_2(&self, i: integral_constant<usize>)
    where
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        VisitationBase: VisitAlt<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
                DestroyClosure<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                >,
                Ptr<
                    __dtor<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
            >,
        DomainBase<ElementOfImpl<vector<T, allocator<T>>>, vector<T, allocator<T>>, ElementOfImplCorpusType>:
            ReportBadSeedAndExit<vector<T, allocator<T>>>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: Assign,
        ElementOfImpl<vector<T, allocator<T>>>: HasProbabilityToReturnSeed_5,
    {
        let domain = get_mut_0_tuple_3(self.this_.domains.p());
        self.val.emplace_with_args::<_, 0>(Ptr::to(&mut domain.init_2(*self.prng)));
    }

    #[inline]
    pub unsafe fn call<U: Copy, V: Copy, W: Copy, X: Copy, const N: usize, const M: usize>(
        &self,
        i: integral_constant<usize>,
    ) where
        V: rt::Destroy,
        Ptr<
            tuple_4<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        TupleI8Variant,
                        TupleOneOfImpl<OneOfImplI8>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        InRangeImpl<i8>,
                        T,
                        TupleI8,
                        TupleInRangeImpl<InRangeImpl<i8>>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8, allocator<TupleI8>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
            >,
        >: GetSimd128<SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>, N, M>,
        variant<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
            >,
        >: Emplace<V, N>,
        SequenceContainerOfImplBase<vector<T, allocator<T>>, U, V, W, X>: aggregate_of_impl::Init<V>,
    {
        let domain = <Ptr<
            tuple_4<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        TupleI8Variant,
                        TupleOneOfImpl<OneOfImplI8>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        InRangeImpl<i8>,
                        T,
                        TupleI8,
                        TupleInRangeImpl<InRangeImpl<i8>>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8, allocator<TupleI8>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
            >,
        > as GetSimd128<SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>, N, M>>::get(
            self.this_.domains.p(),
        );
        rt::temp!(t, V);
        <variant<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
            >,
        > as Emplace<V, N>>::emplace(&self.val, {
            <SequenceContainerOfImplBase<vector<T, allocator<T>>, U, V, W, X> as aggregate_of_impl::Init<V>>::init(
                &domain,
                t.p(),
                *self.prng,
            );
            t.live()
        });
    }
}

#[cfg(feature = "unittests")]
impl OneOfImplMutateClosure<OneOfImplConstructorOfClosure, variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>> {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy, const N: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<TupleConstructorOfClosure>: GetConstructorOfClosure<T, U, V, N>,
        variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>: EmplaceElementOfImplCorpusType<U, N>,
        DomainBase<MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V>, ValType, U>: MaybeGetRandomSeed<U>,
        optional<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>: ToBool + Deref<U>,
        MapImplInitClosure<ConstructorOfClosureValType<T>, T>: CallWithInner<T, U>,
        Ptr<V>: fast_hash::Get<T, T>,
    {
        let domain =
            <Ptr<TupleConstructorOfClosure> as GetConstructorOfClosure<T, U, V, N>>::get(self.this_.domains.p());
        <variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple> as EmplaceElementOfImplCorpusType<U, N>>::emplace(
            &self.val,
            Ptr::to(&mut domain.init(*self.prng)),
        );
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplMutateClosure_2<T, U> {
    pub this_: Ptr<T>,
    pub val: Ptr<U>,
    pub prng: Ptr<BitGenRef>,
    pub metadata: Ptr<MutationMetadata>,
    pub only_shrink: Ptr<bool>,
}

#[cfg(feature = "unittests")]
impl OneOfImplMutateClosure_2<OneOfImplRecursionGroup, VariantVariant> {
    #[inline]
    pub unsafe fn call<const N: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<TupleRecursionGroup>: GetRecursionGroup<N>,
        AccessBase: GetAlt<
                CopyAssignmentVariant,
                N,
                crate::test_::unittests::copies::lib::tuple::TupleVariant,
                Ptr<__impl<CopyAssignmentVariant>>,
                (),
            >,
    {
        let domain = <Ptr<TupleRecursionGroup> as GetRecursionGroup<N>>::get(self.this_.domains.p());
        domain.mutate::<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>, ElementOfImplCorpusType>(get_mut::<N, _, crate::test_::unittests::copies::lib::tuple::TupleVariant, ()>(self.val), *self.prng, self.metadata, *self.only_shrink);
    }
}

#[cfg(feature = "unittests")]
impl OneOfImplMutateClosureFlag_2 {
    #[inline]
    pub unsafe fn call<const N: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<TupleFlagBitFlagCombinationOfImpl>: GetFlag<N>,
        AccessBase: GetAlt<__copy_assignment_2<__traits_2<Flag, Flag>, UnionFlag>, N, Flag, Ptr<ImplFlag>, ()>,
    {
        let domain = <Ptr<TupleFlagBitFlagCombinationOfImpl> as GetFlag<N>>::get(self.this_.domains.p());
        domain.mutate(get_mut::<N, _, Flag, ()>(self.val), *self.prng, self.metadata, *self.only_shrink);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    OneOfImplMutateClosure_2<
        OneOfImpl<
            ElementOfImpl<vector<T, allocator<T>>>,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            vector<T, allocator<T>>,
        >,
        variant<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn call_2(&self, i: integral_constant<usize>) {
        let domain = get_mut_0_tuple_3(self.this_.domains.p());
        domain.mutate(
            get_mut::<0, _, ElementOfImplCorpusType, ()>(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call<
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        const N: usize,
        const M: usize,
        const K: bool,
        const L: usize,
        Y: Copy,
    >(
        &self,
        i: integral_constant<usize>,
    ) where
        Ptr<
            tuple_4<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        TupleI8Variant,
                        TupleOneOfImpl<OneOfImplI8>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        InRangeImpl<i8>,
                        T,
                        TupleI8,
                        TupleInRangeImpl<InRangeImpl<i8>>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8, allocator<TupleI8>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
            >,
        >: GetSimd128<SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>, N, M>,
        ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
            vector<T, allocator<T>>,
            U,
            V,
            W,
            X,
        >: Mutate<V, (), (), (), K, L>,
        AccessBase: GetAlt<
                __copy_assignment<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
                N,
                V,
                Ptr<
                    __impl<
                        __copy_assignment<
                            __traits<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits<
                                    ElementOfImplCorpusType,
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                UnionAvailable<
                                    __union_1<
                                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                                        list<TupleI8, allocator<TupleI8>>,
                                        vector<T, allocator<T>>,
                                    >,
                                    0,
                                >,
                            >,
                        >,
                    >,
                >,
                Y,
            >,
    {
        let domain = <Ptr<
            tuple_4<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        TupleI8Variant,
                        TupleOneOfImpl<OneOfImplI8>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        InRangeImpl<i8>,
                        T,
                        TupleI8,
                        TupleInRangeImpl<InRangeImpl<i8>>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8, allocator<TupleI8>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
            >,
        > as GetSimd128<SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>, N, M>>::get(
            self.this_.domains.p(),
        );
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
            vector<T, allocator<T>>,
            U,
            V,
            W,
            X,
        > as Mutate<V, (), (), (), K, L>>::mutate(
            &domain,
            get_mut::<N, _, V, Y>(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

#[cfg(feature = "unittests")]
impl OneOfImplMutateClosure_2<OneOfImplConstructorOfClosure, variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>> {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy, const N: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<TupleConstructorOfClosure>: GetConstructorOfClosure<T, U, V, N>,
        MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V>: container_of_impl::Mutate<U>,
        __variant: GetAltVariant<
                variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
                N,
                U,
                Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>,
                (),
                (),
            >,
    {
        let domain =
            <Ptr<TupleConstructorOfClosure> as GetConstructorOfClosure<T, U, V, N>>::get(self.this_.domains.p());
        <MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V> as container_of_impl::Mutate<U>>::mutate(
            &domain,
            get_mut::<N, _, U, _>(self.val),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplGetValueClosure<T, U> {
    pub this_: Ptr<T>,
    pub v: Ptr<U>,
}

#[cfg(feature = "unittests")]
impl OneOfImplGetValueClosure<OneOfImplValue, VariantCopyableAny> {
    #[inline]
    pub unsafe fn call<const N: usize>(&self, ret: Ptr<Value>, i: integral_constant<usize>)
    where
        Ptr<TupleValueDomainDomain>: GetBool<Domain<Value>, N>,
        AccessBase: GetAlt<CopyAssignmentCopyableAny, N, CopyableAny, Ptr<__impl<CopyAssignmentCopyableAny>>, ()>,
    {
        let domain = <Ptr<TupleValueDomainDomain> as GetBool<Domain<Value>, N>>::get(self.this_.domains.p());
        domain.get_value_copyable_any(ret, get::<N, _, CopyableAny, ()>(self.v));
    }
}

#[cfg(feature = "unittests")]
impl OneOfImplGetValueClosure<OneOfImplRecursionGroup, VariantVariant> {
    #[inline]
    pub unsafe fn call<const N: usize>(&self, ret: Ptr<RecursionGroup>, i: integral_constant<usize>)
    where
        Ptr<TupleRecursionGroup>: GetNumType<AggregateOfImplSubType, N, AggregateOfImplSubType, AggregateOfImplSubType>,
        AccessBase: GetAlt<
                CopyAssignmentVariant,
                N,
                crate::test_::unittests::copies::lib::tuple::TupleVariant,
                Ptr<__impl<CopyAssignmentVariant>>,
                (),
            >,
    {
        let domain = <Ptr<TupleRecursionGroup> as GetNumType<
            AggregateOfImplSubType,
            N,
            AggregateOfImplSubType,
            AggregateOfImplSubType,
        >>::get(self.this_.domains.p());
        domain.get_value(ret, get::<N, _, crate::test_::unittests::copies::lib::tuple::TupleVariant, ()>(self.v));
    }
}

#[cfg(feature = "unittests")]
impl OneOfImplGetValueClosureFlag {
    #[inline]
    pub unsafe fn call<const N: usize>(&self, i: integral_constant<usize>) -> Flag
    where
        Ptr<TupleFlagBitFlagCombinationOfImpl>:
            Get<BitFlagCombinationOfImpl, N, BitFlagCombinationOfImpl, BitFlagCombinationOfImpl>,
        AccessBase: GetAlt<__copy_assignment_2<__traits_2<Flag, Flag>, UnionFlag>, N, Flag, Ptr<ImplFlag>, ()>,
    {
        let domain = <Ptr<TupleFlagBitFlagCombinationOfImpl> as Get<
            BitFlagCombinationOfImpl,
            N,
            BitFlagCombinationOfImpl,
            BitFlagCombinationOfImpl,
        >>::get(self.this_.domains.p());
        domain.get_value(*get::<N, _, Flag, ()>(self.v))
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    OneOfImplGetValueClosure<
        OneOfImpl<
            ElementOfImpl<vector<T, allocator<T>>>,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            vector<T, allocator<T>>,
        >,
        variant<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn call_2(&self, ret: Ptr<vector<T, allocator<T>>>, i: integral_constant<usize>)
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        let domain = get_copy_0_3(self.this_.domains.p());
        domain.get_value_element_of_impl_corpus_type(ret, *get::<0, _, ElementOfImplCorpusType, ()>(self.v));
    }

    #[inline]
    pub unsafe fn call_3(&self, ret: Ptr<vector<T, allocator<T>>>, i: integral_constant<usize>)
    where
        vector<T, allocator<T>>: rt::Destroy + crate::lib::vector::Emplace<T, T>,
        ArbitraryBytesClosure<T>: map_impl::Call<T>,
    {
        let domain = get_copy_1_3(self.this_.domains.p());
        domain.get_value(
            ret,
            get::<
                1,
                _,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                Ptr<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                >,
            >(self.v),
        );
    }

    #[inline]
    pub unsafe fn call<U: Copy, V: Copy, W: Copy, X: Copy, const N: usize, const M: usize, Y: Copy>(
        &self,
        ret: Ptr<vector<T, allocator<T>>>,
        i: integral_constant<usize>,
    ) where
        ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
            vector<T, allocator<T>>,
            U,
            V,
            W,
            X,
        >: GetValue<vector<T, allocator<T>>, V>,
        AccessBase: GetAlt<
                __copy_assignment<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
                M,
                V,
                Ptr<
                    __impl<
                        __copy_assignment<
                            __traits<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits<
                                    ElementOfImplCorpusType,
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                UnionAvailable<
                                    __union_1<
                                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                                        list<TupleI8, allocator<TupleI8>>,
                                        vector<T, allocator<T>>,
                                    >,
                                    0,
                                >,
                            >,
                        >,
                    >,
                >,
                Y,
            >,
    {
        let domain = get_copy_2::<M, _, _, _, _, SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>, N>(
            self.this_.domains.p(),
        );
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
            vector<T, allocator<T>>,
            U,
            V,
            W,
            X,
        > as GetValue<vector<T, allocator<T>>, V>>::get_value(&domain, ret, get::<M, _, V, Y>(self.v));
    }
}

#[cfg(feature = "unittests")]
impl OneOfImplGetValueClosure<OneOfImplConstructorOfClosure, variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>> {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy, const N: usize>(&self, i: integral_constant<usize>) -> ValType
    where
        Ptr<TupleConstructorOfClosure>: GetNumType<
                MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V>,
                N,
                MapImplNumTypeVariant,
                MapImplNumType,
            >,
        MapImplGetValueClosure<MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V>, U>: meta::Call_4<ValType>,
        __variant: GetAltVariant<
                variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
                N,
                U,
                Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>,
                (),
                (),
            >,
    {
        let domain = <Ptr<TupleConstructorOfClosure> as GetNumType<
            MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V>,
            N,
            MapImplNumTypeVariant,
            MapImplNumType,
        >>::get(self.this_.domains.p());
        domain.get_value(get::<N, _, U, _>(self.v))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplFromValueClosure<T, U, V> {
    pub this_: Ptr<T>,
    pub v: Ptr<U>,
    pub res: Ptr<V>,
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    OneOfImplFromValueClosure<
        OneOfImpl<
            ElementOfImpl<vector<T, allocator<T>>>,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            vector<T, allocator<T>>,
        >,
        vector<T, allocator<T>>,
        optional<
            variant<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
            __optional_move_base<
                variant<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
                __optional_destruct_base<
                    variant<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            UnionAvailable<
                                __union_1<
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                0,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> bool
    where
        VisitationBase: VisitAlt<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
                DestroyClosure<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                >,
                Ptr<
                    __dtor<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
            >,
    {
        let corpus_value = get_copy_0_3(self.this_.domains.p()).from_value_2(self.v);
        if !corpus_value.has_value() {
            return false;
        }
        rt::object!(Status, mut valid = get_copy_0_3(self.this_.domains.p()).validate_corpus_value(*corpus_value.deref_mut()));
        if !valid.ok() {
            return false;
        }
        self.res.emplace_in_place_index_t_element_of_impl_corpus_type(
            IN_PLACE_INDEX_0_STATIC.p(),
            corpus_value.deref_move(),
        );
        true
    }

    #[inline]
    pub unsafe fn call_2(&self, i: integral_constant<usize>) -> bool
    where
        MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >: ValidateCorpusValue<TupleI8Variant>,
        VisitationBase: VisitAlt<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
                DestroyClosure<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                >,
                Ptr<
                    __dtor<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
            >,
    {
        rt::object!(OptionalI8TupleList, mut corpus_value = get_copy_1_3(self.this_.domains.p()).from_value(self.v));
        if !corpus_value.base.has_value() {
            return false;
        }
        rt::object!(Status, mut valid = get_copy_1_3(self.this_.domains.p()).validate_corpus_value(corpus_value.deref_mut()));
        if !valid.ok() {
            return false;
        }
        self.res.emplace::<list<TupleI8Variant, allocator<TupleI8Variant>>, 1>(
            IN_PLACE_INDEX_1_STATIC.p(),
            corpus_value.deref_move(),
        );
        true
    }

    #[inline]
    pub unsafe fn call_3(&self, i: integral_constant<usize>) -> bool
    where
        MapImpl<
            ArbitraryBytesClosure<T>,
            InRangeImpl<i8>,
            T,
            TupleI8,
            TupleInRangeImpl<InRangeImpl<i8>>,
            vector<T, allocator<T>>,
        >: ValidateCorpusValue<TupleI8>,
        VisitationBase: VisitAlt<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
                DestroyClosure<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                >,
                Ptr<
                    __dtor<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
            >,
    {
        rt::object!(OptionalI8List, mut corpus_value = get_copy_2::<2, _, _, _, _, SequenceContainerOfImpl<vector<T, allocator<T>>, MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, TupleI8, TupleInRangeImpl<InRangeImpl<i8>>, vector<T, allocator<T>>>, list<TupleI8, allocator<TupleI8>>>, 568>(self.this_.domains.p()).from_value(self.v));
        if !corpus_value.base.has_value() {
            return false;
        }
        rt::object!(Status, mut valid = get_copy_2::<2, _, _, _, _, SequenceContainerOfImpl<vector<T, allocator<T>>, MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, TupleI8, TupleInRangeImpl<InRangeImpl<i8>>, vector<T, allocator<T>>>, list<TupleI8, allocator<TupleI8>>>, 568>(self.this_.domains.p()).validate_corpus_value(corpus_value.deref_mut()));
        if !valid.ok() {
            return false;
        }
        self.res
            .emplace::<list<TupleI8, allocator<TupleI8>>, 2>(IN_PLACE_INDEX_2_STATIC.p(), corpus_value.deref_move());
        true
    }

    #[inline]
    pub unsafe fn call_4(&self, i: integral_constant<usize>) -> bool
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        optional<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >: rt::Destroy,
        VisitationBase: VisitAlt<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
                DestroyClosure<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                >,
                Ptr<
                    __dtor<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
            >,
    {
        rt::object!(optional<vector<T, allocator<T>>, __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>>, mut corpus_value = get_copy_2::<3, _, _, _, _, SequenceContainerOfImpl<vector<T, allocator<T>>, ArbitraryImpl<T>, vector<T, allocator<T>>, ContainerDictionary<vector<T, allocator<T>>>, optional<DictionaryEntry<vector<T, allocator<T>>>, __optional_move_base<DictionaryEntry<vector<T, allocator<T>>>, __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>>>>, 920>(self.this_.domains.p()).from_value(self.v));
        if !corpus_value.base.has_value() {
            return false;
        }
        rt::object!(Status, mut valid = get_copy_2::<3, _, _, _, _, SequenceContainerOfImpl<vector<T, allocator<T>>, ArbitraryImpl<T>, vector<T, allocator<T>>, ContainerDictionary<vector<T, allocator<T>>>, optional<DictionaryEntry<vector<T, allocator<T>>>, __optional_move_base<DictionaryEntry<vector<T, allocator<T>>>, __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>>>>, 920>(self.this_.domains.p()).validate_corpus_value(corpus_value.deref_mut()));
        if !valid.ok() {
            return false;
        }
        self.res.emplace_in_place_index_t::<vector<T, allocator<T>>, 3>(
            IN_PLACE_INDEX_3_STATIC.p(),
            corpus_value.deref_move(),
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplFromValueClosure_2<T, U, V> {
    pub try_one_corpus: Ptr<OneOfImplFromValueClosure<T, U, V>>,
}

#[cfg(feature = "unittests")]
impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    OneOfImplFromValueClosure_2<
        OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
        T,
        optional<
            variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
            __optional_move_base<
                variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                __optional_destruct_base<variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) where
        OneOfImplFromValueClosure<
            OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
            T,
            optional<
                variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                __optional_move_base<
                    variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                    __optional_destruct_base<
                        variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                    >,
                >,
            >,
        >: Call + Call_2 + Call_3 + Call_4,
    {
        if !<OneOfImplFromValueClosure<
            OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
            T,
            optional<
                variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                __optional_move_base<
                    variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                    __optional_destruct_base<
                        variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                    >,
                >,
            >,
        > as Call>::call(&self.try_one_corpus, i)
        {
            if !<OneOfImplFromValueClosure<
                OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
                T,
                optional<
                    variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                    __optional_move_base<
                        variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                        __optional_destruct_base<
                            variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                        >,
                    >,
                >,
            > as Call_2>::call(&self.try_one_corpus, i_2)
            {
                if !<OneOfImplFromValueClosure<
                    OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
                    T,
                    optional<
                        variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                        __optional_move_base<
                            variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                            __optional_destruct_base<
                                variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                            >,
                        >,
                    >,
                > as Call_3>::call(&self.try_one_corpus, i_3)
                {
                    <OneOfImplFromValueClosure<
                        OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
                        T,
                        optional<
                            variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                            __optional_move_base<
                                variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                                __optional_destruct_base<
                                    variant<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, Y>>,
                                >,
                            >,
                        >,
                    > as Call_4>::call(&self.try_one_corpus, i_4);
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    OneOfImplFromValueClosure_2<
        OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
        T,
        optional<variant<__traits_3<U, V, W>, X>, Y>,
    >
{
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) where
        OneOfImplFromValueClosure<
            OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
            T,
            optional<variant<__traits_3<U, V, W>, X>, Y>,
        >: Call_7 + Call_8 + Call_9,
    {
        if !<OneOfImplFromValueClosure<
            OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
            T,
            optional<variant<__traits_3<U, V, W>, X>, Y>,
        > as Call_7>::call(&self.try_one_corpus, i)
        {
            if !<OneOfImplFromValueClosure<
                OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
                T,
                optional<variant<__traits_3<U, V, W>, X>, Y>,
            > as Call_8>::call(&self.try_one_corpus, i_2)
            {
                <OneOfImplFromValueClosure<
                    OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
                    T,
                    optional<variant<__traits_3<U, V, W>, X>, Y>,
                > as Call_9>::call(&self.try_one_corpus, i_3);
            }
        }
    }
}

impl<T: Copy, U: Copy, V: Copy> OneOfImplFromValueClosure_2<T, U, V> {
    #[inline]
    pub unsafe fn call_with_2_args(&self, i: integral_constant<usize>, i_2: integral_constant<usize>)
    where
        OneOfImplFromValueClosure<T, U, V>: Call_5 + Call_6,
    {
        if !<OneOfImplFromValueClosure<T, U, V> as Call_5>::call(&self.try_one_corpus, i) {
            <OneOfImplFromValueClosure<T, U, V> as Call_6>::call(&self.try_one_corpus, i_2);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplValidateCorpusValueClosure<T, U> {
    pub this_: Ptr<T>,
    pub corpus_value: Ptr<U>,
}

#[cfg(feature = "unittests")]
impl OneOfImplValidateCorpusValueClosure<OneOfImplValue, VariantCopyableAny> {
    #[inline]
    pub unsafe fn call<const N: usize>(&self, ret: Ptr<Status>, i: integral_constant<usize>)
    where
        Ptr<TupleValueDomainDomain>: GetBool<Domain<Value>, N>,
        AccessBase: GetAlt<CopyAssignmentCopyableAny, N, CopyableAny, Ptr<__impl<CopyAssignmentCopyableAny>>, ()>,
    {
        rt::object!(Status, mut s = <Ptr<TupleValueDomainDomain> as GetBool<Domain<Value>, N>>::get(self.this_.domains.p()).validate_corpus_value_2(get::<N, _, CopyableAny, ()>(self.corpus_value)));
        prefix(ret, s.p(), string_view::of(c"Invalid value for OneOf() domain"));
    }
}

#[cfg(feature = "unittests")]
impl OneOfImplValidateCorpusValueClosure<OneOfImplRecursionGroup, VariantVariant> {
    #[inline]
    pub unsafe fn call<const N: usize>(&self, ret: Ptr<Status>, i: integral_constant<usize>)
    where
        Ptr<TupleRecursionGroup>: GetNumType<AggregateOfImplSubType, N, AggregateOfImplSubType, AggregateOfImplSubType>,
        AccessBase: GetAlt<
                CopyAssignmentVariant,
                N,
                crate::test_::unittests::copies::lib::tuple::TupleVariant,
                Ptr<__impl<CopyAssignmentVariant>>,
                (),
            >,
    {
        rt::object!(Status, mut s = <Ptr<TupleRecursionGroup> as GetNumType<AggregateOfImplSubType, N, AggregateOfImplSubType, AggregateOfImplSubType>>::get(self.this_.domains.p()).validate_corpus_value(get::<N, _, crate::test_::unittests::copies::lib::tuple::TupleVariant, ()>(self.corpus_value)));
        prefix(ret, s.p(), string_view::of(c"Invalid value for OneOf() domain"));
    }
}

#[cfg(feature = "unittests")]
impl OneOfImplValidateCorpusValueClosureFlag {
    #[inline]
    pub unsafe fn call<const N: usize>(&self, ret: Ptr<Status>, i: integral_constant<usize>)
    where
        Ptr<TupleFlagBitFlagCombinationOfImpl>:
            Get<BitFlagCombinationOfImpl, N, BitFlagCombinationOfImpl, BitFlagCombinationOfImpl>,
        AccessBase: GetAlt<__copy_assignment_2<__traits_2<Flag, Flag>, UnionFlag>, N, Flag, Ptr<ImplFlag>, ()>,
    {
        rt::object!(Status, mut s = <Ptr<TupleFlagBitFlagCombinationOfImpl> as Get<BitFlagCombinationOfImpl, N, BitFlagCombinationOfImpl, BitFlagCombinationOfImpl>>::get(self.this_.domains.p()).validate_corpus_value(*get::<N, _, Flag, ()>(self.corpus_value)));
        prefix(ret, s.p(), string_view::of(c"Invalid value for OneOf() domain"));
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    OneOfImplValidateCorpusValueClosure<
        OneOfImpl<
            ElementOfImpl<vector<T, allocator<T>>>,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            vector<T, allocator<T>>,
        >,
        variant<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn call_2(&self, ret: Ptr<Status>, i: integral_constant<usize>) {
        rt::object!(Status, mut s = get_copy_0_3(self.this_.domains.p()).validate_corpus_value(*get::<0, _, ElementOfImplCorpusType, ()>(self.corpus_value)));
        prefix(ret, s.p(), string_view::of(c"Invalid value for OneOf() domain"));
    }

    #[inline]
    pub unsafe fn call_3(&self, ret: Ptr<Status>, i: integral_constant<usize>)
    where
        MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >: ValidateCorpusValue<TupleI8Variant>,
    {
        rt::object!(Status, mut s = get_copy_1_3(self.this_.domains.p()).validate_corpus_value(get::<1, _, list<TupleI8Variant, allocator<TupleI8Variant>>, Ptr<__union_1<list<TupleI8Variant, allocator<TupleI8Variant>>, list<TupleI8, allocator<TupleI8>>, vector<T, allocator<T>>>>>(self.corpus_value)));
        prefix(ret, s.p(), string_view::of(c"Invalid value for OneOf() domain"));
    }

    #[inline]
    pub unsafe fn call<U: Copy, V: Copy, W: Copy, X: Copy, const N: usize, const M: usize, Y: Copy>(
        &self,
        ret: Ptr<Status>,
        i: integral_constant<usize>,
    ) where
        ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
            vector<T, allocator<T>>,
            U,
            V,
            W,
            X,
        >: aggregate_of_impl::ValidateCorpusValue<V>,
        AccessBase: GetAlt<
                __copy_assignment<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
                M,
                V,
                Ptr<
                    __impl<
                        __copy_assignment<
                            __traits<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits<
                                    ElementOfImplCorpusType,
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                UnionAvailable<
                                    __union_1<
                                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                                        list<TupleI8, allocator<TupleI8>>,
                                        vector<T, allocator<T>>,
                                    >,
                                    0,
                                >,
                            >,
                        >,
                    >,
                >,
                Y,
            >,
    {
        rt::object!(Status, mut s => <ContainerOfImplBase<SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>, vector<T, allocator<T>>, U, V, W, X> as aggregate_of_impl::ValidateCorpusValue<V>>::validate_corpus_value(&get_copy_2::<M, _, _, _, _, SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>, N>(self.this_.domains.p()), s.p(), get::<M, _, V, Y>(self.corpus_value)));
        prefix(ret, s.p(), string_view::of(c"Invalid value for OneOf() domain"));
    }
}

#[cfg(feature = "unittests")]
impl
    OneOfImplValidateCorpusValueClosure<
        OneOfImplConstructorOfClosure,
        variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
    >
{
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy, const N: usize>(&self, ret: Ptr<Status>, i: integral_constant<usize>)
    where
        Ptr<TupleConstructorOfClosure>: GetNumType<
                MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V>,
                N,
                MapImplNumTypeVariant,
                MapImplNumType,
            >,
        MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V>: ValidateCorpusValue<U>,
        __variant: GetAltVariant<
                variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
                N,
                U,
                Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>,
                (),
                (),
            >,
    {
        rt::object!(Status, mut s => <MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V> as ValidateCorpusValue<U>>::validate_corpus_value(&<Ptr<TupleConstructorOfClosure> as GetNumType<MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V>, N, MapImplNumTypeVariant, MapImplNumType>>::get(self.this_.domains.p()), s.p(), get::<N, _, U, _>(self.corpus_value)));
        prefix(ret, s.p(), string_view::of(c"Invalid value for OneOf() domain"));
    }
}

#[cfg(feature = "unittests")]
impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    rt::Destroy for OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>
where
    TupleImplUsize_2<Inner0, Inner1, Inner2, Inner3>: Destroy_3,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Destroy,
    VisitationBase:
        VisitAlt<__traits<U, V, W, X>, Y, DestroyClosure<__traits<U, V, W, X>>, Ptr<__dtor<__traits<U, V, W, X>, Y>>>,
    __base<Y>: crate::lib::variant::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>) {
        OneOfImpl::<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>::destroy(&*this)
    }
}

#[cfg(feature = "unittests")]
pub type OneOfImplInitClosureValue =
    OneOfImplInitClosure<OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>>;

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplInitClosure<OneOfImplValue> as Call_36<CopyableAny, CopyableAny, CopyableAny, CopyableAny, UnionCopyableAny0>: call(&self, ret: Ptr<VariantCopyableAny>, i: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplInitClosure<OneOfImplFlag> as Call_21<variant_3<__traits_2<Flag, Flag>, UnionFlag>>: call(&self, i: integral_constant<usize>) -> variant_3<__traits_2<Flag, Flag>, UnionFlag> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplInitClosure<OneOfImplI32> as Call_21<variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>: call(&self, i: integral_constant<usize>) -> variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32> = Self::call);

#[cfg(feature = "unittests")]
impl<T: Copy>
    Call_36<
        ElementOfImplCorpusType,
        list<TupleI8Variant, allocator<TupleI8Variant>>,
        list<TupleI8, allocator<TupleI8>>,
        vector<T, allocator<T>>,
        UnionAvailable<
            __union_1<
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            0,
        >,
    >
    for OneOfImplInitClosure<
        OneOfImpl<
            ElementOfImpl<vector<T, allocator<T>>>,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            vector<T, allocator<T>>,
        >,
    >
where
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
    DomainBase<ElementOfImpl<vector<T, allocator<T>>>, vector<T, allocator<T>>, ElementOfImplCorpusType>:
        ReportBadSeedAndExit<vector<T, allocator<T>>>,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: Assign,
    ElementOfImpl<vector<T, allocator<T>>>: HasProbabilityToReturnSeed_5,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        ret: Ptr<
            variant<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
        >,
        i: integral_constant<usize>,
    ) {
        OneOfImplInitClosure::<
            OneOfImpl<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        TupleI8Variant,
                        TupleOneOfImpl<OneOfImplI8>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        InRangeImpl<i8>,
                        T,
                        TupleI8,
                        TupleInRangeImpl<InRangeImpl<i8>>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8, allocator<TupleI8>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                vector<T, allocator<T>>,
            >,
        >::call(self, ret, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplInitClosure<OneOfImplU32> as Call_21<variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>: call(&self, i: integral_constant<usize>) -> variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplInitClosure<OneOfImplI8> as Call_21<variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>: call(&self, i: integral_constant<usize>) -> variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplInitClosure<OneOfImplConstructorOfClosure> as Call_21<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>: call(&self, i: integral_constant<usize>) -> variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple> = Self::call);

pub trait Index: Sized {
    unsafe fn index(&self) -> usize;
}

#[cfg(feature = "unittests")]
pub type OneOfImplMutateClosureI32 = OneOfImplMutateClosure<
    OneOfImplI32,
    variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
>;

#[cfg(feature = "unittests")]
pub type OneOfImplMutateClosureFlag =
    OneOfImplMutateClosure<OneOfImplFlag, variant_3<__traits_2<Flag, Flag>, UnionFlag>>;

#[cfg(feature = "unittests")]
pub type OneOfImplMutateClosureValue = OneOfImplMutateClosure<
    OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>,
    variant<TraitsString, CopyConstructorStringTuple>,
>;

#[cfg(feature = "unittests")]
pub type OneOfImplMutateClosureI8 =
    OneOfImplMutateClosure<OneOfImplI8, variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type OneOfImplMutateClosureU32 = OneOfImplMutateClosure<
    OneOfImplU32,
    variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

#[cfg(feature = "unittests")]
pub trait GetRecursionGroup<const IP: usize>: Sized {
    unsafe fn get(__t: Ptr<TupleRecursionGroup>) -> Ptr<AggregateOfImplSubType>;
}

#[cfg(feature = "unittests")]
pub trait GetFlag<const IP: usize>: Sized {
    unsafe fn get(__t: Ptr<TupleFlagBitFlagCombinationOfImpl>) -> Ptr<BitFlagCombinationOfImpl>;
}

#[cfg(feature = "unittests")]
pub trait GetConstructorOfClosure<T, U, V, const IP: usize>: Sized {
    unsafe fn get(
        __t: Ptr<TupleConstructorOfClosure>,
    ) -> Ptr<MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V>>;
}

pub trait Emplace<T, const IP: usize>: Sized {
    unsafe fn emplace(&self, __args: Ptr<T>) -> Ptr<T>;
}

pub trait EmplaceElementOfImplCorpusType<_Args0, const IP: usize>: Sized {
    unsafe fn emplace(&self, __args: Ptr<_Args0>) -> Ptr<_Args0>;
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplMutateClosure<OneOfImplValue, VariantCopyableAny> as Call_37<(), (), (), (), 0, 0>: call(&self, i: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplMutateClosureValue as Call_33: call(&self, i: integral_constant<usize>) = Self::call_fn);

#[cfg(feature = "unittests")]
impl<const N: usize> Call_15<N, (), (), ()> for OneOfImplMutateClosure<OneOfImplRecursionGroup, VariantVariant>
where
    Ptr<TupleRecursionGroup>: GetRecursionGroup<N>,
    VariantVariant: Emplace<crate::test_::unittests::copies::lib::tuple::TupleVariant, N>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        OneOfImplMutateClosure::<OneOfImplRecursionGroup, VariantVariant>::call::<N>(self, i)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> Call_15<N, (), (), ()> for OneOfImplMutateClosureFlag
where
    Ptr<TupleFlagBitFlagCombinationOfImpl>: GetFlag<N>,
    AssignmentFlag: EmplaceI8<Flag, N, Flag, ()>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) { OneOfImplMutateClosureFlag::call::<N>(self, i) }
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplMutateClosureI32 as Call_15<0, (), (), ()>: call(&self, i: integral_constant<usize>) = Self::call);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const N: usize, const M: usize> Call_37<U, V, W, X, N, M>
    for OneOfImplMutateClosure<
        OneOfImpl<
            ElementOfImpl<vector<T, allocator<T>>>,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            vector<T, allocator<T>>,
        >,
        variant<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
            >,
        >,
    >
where
    V: rt::Destroy,
    Ptr<
        tuple_4<
            ElementOfImpl<vector<T, allocator<T>>>,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
        >,
    >: GetSimd128<SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>, N, M>,
    variant<
        __traits<
            ElementOfImplCorpusType,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            list<TupleI8, allocator<TupleI8>>,
            vector<T, allocator<T>>,
        >,
        __copy_constructor<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            UnionAvailable<
                __union_1<
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                0,
            >,
        >,
    >: Emplace<V, N>,
    SequenceContainerOfImplBase<vector<T, allocator<T>>, U, V, W, X>: aggregate_of_impl::Init<V>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        OneOfImplMutateClosure::<
            OneOfImpl<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        TupleI8Variant,
                        TupleOneOfImpl<OneOfImplI8>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        InRangeImpl<i8>,
                        T,
                        TupleI8,
                        TupleInRangeImpl<InRangeImpl<i8>>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8, allocator<TupleI8>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                vector<T, allocator<T>>,
            >,
            variant<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
        >::call::<U, V, W, X, N, M>(self, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplMutateClosureU32 as Call_15<0, (), (), ()>: call(&self, i: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplMutateClosure<OneOfImplExtMulPairwiseTreeClosure, variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>> as Call_33: call(&self, i: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplMutateClosureI8 as Call_15<0, (), (), ()>: call(&self, i: integral_constant<usize>) = Self::call);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, const N: usize> Call_15<N, T, U, V>
    for OneOfImplMutateClosure<OneOfImplConstructorOfClosure, variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>
where
    Ptr<TupleConstructorOfClosure>: GetConstructorOfClosure<T, U, V, N>,
    variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>: EmplaceElementOfImplCorpusType<U, N>,
    DomainBase<MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V>, ValType, U>: MaybeGetRandomSeed<U>,
    optional<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>: ToBool + Deref<U>,
    MapImplInitClosure<ConstructorOfClosureValType<T>, T>: CallWithInner<T, U>,
    Ptr<V>: fast_hash::Get<T, T>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        OneOfImplMutateClosure::<OneOfImplConstructorOfClosure, variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>::call::<T, U, V, N>(self, i)
    }
}

#[cfg(feature = "unittests")]
pub type OneOfImplMutateClosureI32_2 = OneOfImplMutateClosure_2<
    OneOfImplI32,
    variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
>;

#[cfg(feature = "unittests")]
pub type OneOfImplMutateClosureFlag_2 =
    OneOfImplMutateClosure_2<OneOfImplFlag, variant_3<__traits_2<Flag, Flag>, UnionFlag>>;

#[cfg(feature = "unittests")]
pub type OneOfImplMutateClosureValue_2 = OneOfImplMutateClosure_2<
    OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>,
    variant<TraitsString, CopyConstructorStringTuple>,
>;

#[cfg(feature = "unittests")]
pub type OneOfImplMutateClosureI8_2 =
    OneOfImplMutateClosure_2<OneOfImplI8, variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type OneOfImplMutateClosureU32_2 = OneOfImplMutateClosure_2<
    OneOfImplU32,
    variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplMutateClosure_2<OneOfImplValue, VariantCopyableAny> as Call_38<(), (), (), (), 0, 0, false, 0, ()>: call(&self, i: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplMutateClosureValue_2 as Call_32: call(&self, i: integral_constant<usize>) = Self::call_fn);

#[cfg(feature = "unittests")]
impl<const N: usize> Call_16<N, (), (), ()> for OneOfImplMutateClosure_2<OneOfImplRecursionGroup, VariantVariant>
where
    Ptr<TupleRecursionGroup>: GetRecursionGroup<N>,
    AccessBase: GetAlt<
            CopyAssignmentVariant,
            N,
            crate::test_::unittests::copies::lib::tuple::TupleVariant,
            Ptr<__impl<CopyAssignmentVariant>>,
            (),
        >,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        OneOfImplMutateClosure_2::<OneOfImplRecursionGroup, VariantVariant>::call::<N>(self, i)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> Call_16<N, (), (), ()> for OneOfImplMutateClosureFlag_2
where
    Ptr<TupleFlagBitFlagCombinationOfImpl>: GetFlag<N>,
    AccessBase: GetAlt<__copy_assignment_2<__traits_2<Flag, Flag>, UnionFlag>, N, Flag, Ptr<ImplFlag>, ()>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) { OneOfImplMutateClosureFlag_2::call::<N>(self, i) }
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplMutateClosureI32_2 as Call_16<0, (), (), ()>: call(&self, i: integral_constant<usize>) = Self::call);

#[cfg(feature = "unittests")]
impl<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    const N: usize,
    const M: usize,
    const K: bool,
    const L: usize,
    Y: Copy,
> Call_38<U, V, W, X, N, M, K, L, Y>
    for OneOfImplMutateClosure_2<
        OneOfImpl<
            ElementOfImpl<vector<T, allocator<T>>>,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            vector<T, allocator<T>>,
        >,
        variant<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
            >,
        >,
    >
where
    Ptr<
        tuple_4<
            ElementOfImpl<vector<T, allocator<T>>>,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
        >,
    >: GetSimd128<SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>, N, M>,
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
        vector<T, allocator<T>>,
        U,
        V,
        W,
        X,
    >: Mutate<V, (), (), (), K, L>,
    AccessBase: GetAlt<
            __copy_assignment<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
            N,
            V,
            Ptr<
                __impl<
                    __copy_assignment<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            UnionAvailable<
                                __union_1<
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                0,
                            >,
                        >,
                    >,
                >,
            >,
            Y,
        >,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        OneOfImplMutateClosure_2::<
            OneOfImpl<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        TupleI8Variant,
                        TupleOneOfImpl<OneOfImplI8>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        InRangeImpl<i8>,
                        T,
                        TupleI8,
                        TupleInRangeImpl<InRangeImpl<i8>>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8, allocator<TupleI8>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                vector<T, allocator<T>>,
            >,
            variant<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
        >::call::<U, V, W, X, N, M, K, L, Y>(self, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplMutateClosureU32_2 as Call_16<0, (), (), ()>: call(&self, i: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplMutateClosure_2<OneOfImplExtMulPairwiseTreeClosure, variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>> as Call_32: call(&self, i: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplMutateClosureI8_2 as Call_16<0, (), (), ()>: call(&self, i: integral_constant<usize>) = Self::call);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, const N: usize> Call_16<N, T, U, V>
    for OneOfImplMutateClosure_2<
        OneOfImplConstructorOfClosure,
        variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
    >
where
    Ptr<TupleConstructorOfClosure>: GetConstructorOfClosure<T, U, V, N>,
    MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V>: container_of_impl::Mutate<U>,
    __variant: GetAltVariant<
            variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
            N,
            U,
            Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>,
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) {
        OneOfImplMutateClosure_2::<
            OneOfImplConstructorOfClosure,
            variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
        >::call::<T, U, V, N>(self, i)
    }
}

#[cfg(feature = "unittests")]
pub type OneOfImplGetValueClosureI32 = OneOfImplGetValueClosure<
    OneOfImplI32,
    variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
>;

#[cfg(feature = "unittests")]
pub type OneOfImplGetValueClosureFlag =
    OneOfImplGetValueClosure<OneOfImplFlag, variant_3<__traits_2<Flag, Flag>, UnionFlag>>;

#[cfg(feature = "unittests")]
pub type OneOfImplGetValueClosureValue = OneOfImplGetValueClosure<
    OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>,
    variant<TraitsString, CopyConstructorStringTuple>,
>;

#[cfg(feature = "unittests")]
pub type OneOfImplGetValueClosureI8 =
    OneOfImplGetValueClosure<OneOfImplI8, variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type OneOfImplGetValueClosureU32 = OneOfImplGetValueClosure<
    OneOfImplU32,
    variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

pub trait GetNumType<T, const IP: usize, _Tp0, _Tp1>: Sized {
    unsafe fn get(__t: Self) -> Ptr<T>;
}

pub trait Get<T, const IP: usize, _Tp0, _Tp1>: Sized {
    unsafe fn get(__t: Self) -> Ptr<T>;
}

pub trait GetBool<T, const IP: usize>: Sized {
    unsafe fn get(__t: Self) -> Ptr<T>;
}

#[cfg(feature = "unittests")]
impl<const N: usize> Call_35<Value, (), (), (), (), N, 0, ()>
    for OneOfImplGetValueClosure<OneOfImplValue, VariantCopyableAny>
where
    Ptr<TupleValueDomainDomain>: GetBool<Domain<Value>, N>,
    AccessBase: GetAlt<CopyAssignmentCopyableAny, N, CopyableAny, Ptr<__impl<CopyAssignmentCopyableAny>>, ()>,
{
    #[inline(always)]
    unsafe fn call(&self, ret: Ptr<Value>, i: integral_constant<usize>) {
        OneOfImplGetValueClosure::<OneOfImplValue, VariantCopyableAny>::call::<N>(self, ret, i)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> Call_20<Flag, N, (), (), ()> for OneOfImplGetValueClosureFlag
where
    Ptr<TupleFlagBitFlagCombinationOfImpl>:
        Get<BitFlagCombinationOfImpl, N, BitFlagCombinationOfImpl, BitFlagCombinationOfImpl>,
    AccessBase: GetAlt<__copy_assignment_2<__traits_2<Flag, Flag>, UnionFlag>, N, Flag, Ptr<ImplFlag>, ()>,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) -> Flag { OneOfImplGetValueClosureFlag::call::<N>(self, i) }
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplGetValueClosureI32 as Call_20<i32, 0, (), (), ()>: call(&self, i: integral_constant<usize>) -> i32 = Self::call);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const N: usize, const M: usize, Y: Copy>
    Call_35<vector<T, allocator<T>>, U, V, W, X, N, M, Y>
    for OneOfImplGetValueClosure<
        OneOfImpl<
            ElementOfImpl<vector<T, allocator<T>>>,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            vector<T, allocator<T>>,
        >,
        variant<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
            >,
        >,
    >
where
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
        vector<T, allocator<T>>,
        U,
        V,
        W,
        X,
    >: GetValue<vector<T, allocator<T>>, V>,
    AccessBase: GetAlt<
            __copy_assignment<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
            M,
            V,
            Ptr<
                __impl<
                    __copy_assignment<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            UnionAvailable<
                                __union_1<
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                0,
                            >,
                        >,
                    >,
                >,
            >,
            Y,
        >,
{
    #[inline(always)]
    unsafe fn call(&self, ret: Ptr<vector<T, allocator<T>>>, i: integral_constant<usize>) {
        OneOfImplGetValueClosure::<
            OneOfImpl<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        TupleI8Variant,
                        TupleOneOfImpl<OneOfImplI8>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        InRangeImpl<i8>,
                        T,
                        TupleI8,
                        TupleInRangeImpl<InRangeImpl<i8>>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8, allocator<TupleI8>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                vector<T, allocator<T>>,
            >,
            variant<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
        >::call::<U, V, W, X, N, M, Y>(self, ret, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplGetValueClosureU32 as Call_20<u32, 0, (), (), ()>: call(&self, i: integral_constant<usize>) -> u32 = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplGetValueClosureI8 as Call_20<i8, 0, (), (), ()>: call(&self, i: integral_constant<usize>) -> i8 = Self::call);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, const N: usize> Call_20<ValType, N, T, U, V>
    for OneOfImplGetValueClosure<
        OneOfImplConstructorOfClosure,
        variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
    >
where
    Ptr<TupleConstructorOfClosure>:
        GetNumType<MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V>, N, MapImplNumTypeVariant, MapImplNumType>,
    MapImplGetValueClosure<MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V>, U>: meta::Call_4<ValType>,
    __variant: GetAltVariant<
            variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
            N,
            U,
            Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>,
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) -> ValType {
        OneOfImplGetValueClosure::<
            OneOfImplConstructorOfClosure,
            variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
        >::call::<T, U, V, N>(self, i)
    }
}

#[cfg(feature = "unittests")]
pub type OneOfImplFromValueClosureU16 =
    OneOfImplFromValueClosure<OneOfImplU16, vector<u16, allocator<u16>>, OptionalElementOfImplCorpusTypeVariantI8U16>;

#[cfg(feature = "unittests")]
pub type OneOfImplFromValueClosureFuzzExtMulPairwiseTree = OneOfImplFromValueClosure<
    OneOfImplExtMulPairwiseTreeClosure,
    FuzzExtMulPairwiseTree,
    optional<
        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
        OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    >,
>;

#[cfg(feature = "unittests")]
pub type OneOfImplFromValueClosureValue = OneOfImplFromValueClosure<
    OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>,
    Value,
    optional<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>,
>;

#[cfg(feature = "unittests")]
pub type OneOfImplFromValueClosureU8 =
    OneOfImplFromValueClosure<OneOfImplU8, vector<u8, allocator<u8>>, OptionalElementOfImplCorpusTypeVariantI8U8>;

#[cfg(feature = "unittests")]
pub type OneOfImplFromValueClosureConstructorOfClosure = OneOfImplFromValueClosure<
    OneOfImplConstructorOfClosure,
    ValType,
    optional<
        variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
        OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
    >,
>;

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosure<OneOfImplValue, Value, OptionalCopyableAnyVariant> as Call: call(&self, i: integral_constant<usize>) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosure<OneOfImplValue, Value, OptionalCopyableAnyVariant> as Call_2: call(&self, i: integral_constant<usize>) -> bool = Self::call_value);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosure<OneOfImplValue, Value, OptionalCopyableAnyVariant> as Call_3: call(&self, i: integral_constant<usize>) -> bool = Self::call_value_2);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosure<OneOfImplValue, Value, OptionalCopyableAnyVariant> as Call_4: call(&self, i: integral_constant<usize>) -> bool = Self::call_value_3);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosureValue as Call_7: call(&self, i: integral_constant<usize>) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosureValue as Call_8: call(&self, i: integral_constant<usize>) -> bool = Self::call_fn);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosureValue as Call_9: call(&self, i: integral_constant<usize>) -> bool = Self::call_fn_2);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosure<OneOfImplRecursionGroup, RecursionGroup, OptionalList> as Call_5: call(&self, i: integral_constant<usize>) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosure<OneOfImplRecursionGroup, RecursionGroup, OptionalList> as Call_6: call(&self, i: integral_constant<usize>) -> bool = Self::call_recursion_group);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosure<OneOfImplFlag, Flag, OptionalFlag> as Call_5: call(&self, i: integral_constant<usize>) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosure<OneOfImplFlag, Flag, OptionalFlag> as Call_6: call(&self, i: integral_constant<usize>) -> bool = Self::call_flag);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosure<OneOfImplI32, i32, OptionalElementOfImplCorpusTypeVariantI32> as Call_5: call(&self, i: integral_constant<usize>) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosure<OneOfImplI32, i32, OptionalElementOfImplCorpusTypeVariantI32> as Call_6: call(&self, i: integral_constant<usize>) -> bool = Self::call_i32);

#[cfg(feature = "unittests")]
impl<T: Copy> Call
    for OneOfImplFromValueClosure<
        OneOfImpl<
            ElementOfImpl<vector<T, allocator<T>>>,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            vector<T, allocator<T>>,
        >,
        vector<T, allocator<T>>,
        optional<
            variant<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
            __optional_move_base<
                variant<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
                __optional_destruct_base<
                    variant<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            UnionAvailable<
                                __union_1<
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                0,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >
where
    VisitationBase: VisitAlt<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            UnionAvailable<
                __union_1<
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                0,
            >,
            DestroyClosure<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
            >,
            Ptr<
                __dtor<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
        >,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) -> bool {
        OneOfImplFromValueClosure::<
            OneOfImpl<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        TupleI8Variant,
                        TupleOneOfImpl<OneOfImplI8>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        InRangeImpl<i8>,
                        T,
                        TupleI8,
                        TupleInRangeImpl<InRangeImpl<i8>>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8, allocator<TupleI8>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                vector<T, allocator<T>>,
            >,
            vector<T, allocator<T>>,
            optional<
                variant<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
                __optional_move_base<
                    variant<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            UnionAvailable<
                                __union_1<
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                0,
                            >,
                        >,
                    >,
                    __optional_destruct_base<
                        variant<
                            __traits<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits<
                                    ElementOfImplCorpusType,
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                UnionAvailable<
                                    __union_1<
                                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                                        list<TupleI8, allocator<TupleI8>>,
                                        vector<T, allocator<T>>,
                                    >,
                                    0,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >::call(self, i)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Call_2
    for OneOfImplFromValueClosure<
        OneOfImpl<
            ElementOfImpl<vector<T, allocator<T>>>,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            vector<T, allocator<T>>,
        >,
        vector<T, allocator<T>>,
        optional<
            variant<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
            __optional_move_base<
                variant<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
                __optional_destruct_base<
                    variant<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            UnionAvailable<
                                __union_1<
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                0,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >
where
    MapImpl<
        ArbitraryBytesClosure<T>,
        OneOfImplI8,
        T,
        TupleI8Variant,
        TupleOneOfImpl<OneOfImplI8>,
        vector<T, allocator<T>>,
    >: ValidateCorpusValue<TupleI8Variant>,
    VisitationBase: VisitAlt<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            UnionAvailable<
                __union_1<
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                0,
            >,
            DestroyClosure<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
            >,
            Ptr<
                __dtor<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
        >,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) -> bool {
        OneOfImplFromValueClosure::<
            OneOfImpl<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        TupleI8Variant,
                        TupleOneOfImpl<OneOfImplI8>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        InRangeImpl<i8>,
                        T,
                        TupleI8,
                        TupleInRangeImpl<InRangeImpl<i8>>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8, allocator<TupleI8>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                vector<T, allocator<T>>,
            >,
            vector<T, allocator<T>>,
            optional<
                variant<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
                __optional_move_base<
                    variant<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            UnionAvailable<
                                __union_1<
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                0,
                            >,
                        >,
                    >,
                    __optional_destruct_base<
                        variant<
                            __traits<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits<
                                    ElementOfImplCorpusType,
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                UnionAvailable<
                                    __union_1<
                                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                                        list<TupleI8, allocator<TupleI8>>,
                                        vector<T, allocator<T>>,
                                    >,
                                    0,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >::call_2(self, i)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Call_3
    for OneOfImplFromValueClosure<
        OneOfImpl<
            ElementOfImpl<vector<T, allocator<T>>>,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            vector<T, allocator<T>>,
        >,
        vector<T, allocator<T>>,
        optional<
            variant<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
            __optional_move_base<
                variant<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
                __optional_destruct_base<
                    variant<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            UnionAvailable<
                                __union_1<
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                0,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >
where
    MapImpl<
        ArbitraryBytesClosure<T>,
        InRangeImpl<i8>,
        T,
        TupleI8,
        TupleInRangeImpl<InRangeImpl<i8>>,
        vector<T, allocator<T>>,
    >: ValidateCorpusValue<TupleI8>,
    VisitationBase: VisitAlt<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            UnionAvailable<
                __union_1<
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                0,
            >,
            DestroyClosure<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
            >,
            Ptr<
                __dtor<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
        >,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) -> bool {
        OneOfImplFromValueClosure::<
            OneOfImpl<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        TupleI8Variant,
                        TupleOneOfImpl<OneOfImplI8>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        InRangeImpl<i8>,
                        T,
                        TupleI8,
                        TupleInRangeImpl<InRangeImpl<i8>>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8, allocator<TupleI8>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                vector<T, allocator<T>>,
            >,
            vector<T, allocator<T>>,
            optional<
                variant<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
                __optional_move_base<
                    variant<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            UnionAvailable<
                                __union_1<
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                0,
                            >,
                        >,
                    >,
                    __optional_destruct_base<
                        variant<
                            __traits<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits<
                                    ElementOfImplCorpusType,
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                UnionAvailable<
                                    __union_1<
                                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                                        list<TupleI8, allocator<TupleI8>>,
                                        vector<T, allocator<T>>,
                                    >,
                                    0,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >::call_3(self, i)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Call_4
    for OneOfImplFromValueClosure<
        OneOfImpl<
            ElementOfImpl<vector<T, allocator<T>>>,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            vector<T, allocator<T>>,
        >,
        vector<T, allocator<T>>,
        optional<
            variant<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
            __optional_move_base<
                variant<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
                __optional_destruct_base<
                    variant<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            UnionAvailable<
                                __union_1<
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                0,
                            >,
                        >,
                    >,
                >,
            >,
        >,
    >
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    optional<
        vector<T, allocator<T>>,
        __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
    >: rt::Destroy,
    VisitationBase: VisitAlt<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            UnionAvailable<
                __union_1<
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                0,
            >,
            DestroyClosure<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
            >,
            Ptr<
                __dtor<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
        >,
{
    #[inline(always)]
    unsafe fn call(&self, i: integral_constant<usize>) -> bool {
        OneOfImplFromValueClosure::<
            OneOfImpl<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        TupleI8Variant,
                        TupleOneOfImpl<OneOfImplI8>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        InRangeImpl<i8>,
                        T,
                        TupleI8,
                        TupleInRangeImpl<InRangeImpl<i8>>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8, allocator<TupleI8>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                vector<T, allocator<T>>,
            >,
            vector<T, allocator<T>>,
            optional<
                variant<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        UnionAvailable<
                            __union_1<
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            0,
                        >,
                    >,
                >,
                __optional_move_base<
                    variant<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            UnionAvailable<
                                __union_1<
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                0,
                            >,
                        >,
                    >,
                    __optional_destruct_base<
                        variant<
                            __traits<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits<
                                    ElementOfImplCorpusType,
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                UnionAvailable<
                                    __union_1<
                                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                                        list<TupleI8, allocator<TupleI8>>,
                                        vector<T, allocator<T>>,
                                    >,
                                    0,
                                >,
                            >,
                        >,
                    >,
                >,
            >,
        >::call_4(self, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosure<OneOfImplU32, u32, OptionalElementOfImplCorpusTypeVariantU32> as Call_5: call(&self, i: integral_constant<usize>) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosure<OneOfImplU32, u32, OptionalElementOfImplCorpusTypeVariantU32> as Call_6: call(&self, i: integral_constant<usize>) -> bool = Self::call_u32);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosureFuzzExtMulPairwiseTree as Call_7: call(&self, i: integral_constant<usize>) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosureFuzzExtMulPairwiseTree as Call_8: call(&self, i: integral_constant<usize>) -> bool = Self::call_fuzz_ext_mul_pairwise_tree);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosureFuzzExtMulPairwiseTree as Call_9: call(&self, i: integral_constant<usize>) -> bool = Self::call_fuzz_ext_mul_pairwise_tree_2);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosure<OneOfImplI8, i8, OptionalI8Variant> as Call_5: call(&self, i: integral_constant<usize>) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosure<OneOfImplI8, i8, OptionalI8Variant> as Call_6: call(&self, i: integral_constant<usize>) -> bool = Self::call_i8);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosureConstructorOfClosure as Call_5: call(&self, i: integral_constant<usize>) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosureConstructorOfClosure as Call_6: call(&self, i: integral_constant<usize>) -> bool = Self::call_constructor_of_closure);

pub trait Call: Sized {
    unsafe fn call(&self, i: integral_constant<usize>) -> bool;
}

pub trait Call_2: Sized {
    unsafe fn call(&self, i: integral_constant<usize>) -> bool;
}

pub trait Call_3: Sized {
    unsafe fn call(&self, i: integral_constant<usize>) -> bool;
}

pub trait Call_4: Sized {
    unsafe fn call(&self, i: integral_constant<usize>) -> bool;
}

pub trait Call_7: Sized {
    unsafe fn call(&self, i: integral_constant<usize>) -> bool;
}

pub trait Call_8: Sized {
    unsafe fn call(&self, i: integral_constant<usize>) -> bool;
}

pub trait Call_9: Sized {
    unsafe fn call(&self, i: integral_constant<usize>) -> bool;
}

pub trait Call_5: Sized {
    unsafe fn call(&self, i: integral_constant<usize>) -> bool;
}

pub trait Call_6: Sized {
    unsafe fn call(&self, i: integral_constant<usize>) -> bool;
}

#[cfg(feature = "unittests")]
pub type OneOfImplFromValueClosureU8_2 =
    OneOfImplFromValueClosure_2<OneOfImplU8, vector<u8, allocator<u8>>, OptionalElementOfImplCorpusTypeVariantI8U8>;

#[cfg(feature = "unittests")]
pub type OneOfImplFromValueClosureU16_2 =
    OneOfImplFromValueClosure_2<OneOfImplU16, vector<u16, allocator<u16>>, OptionalElementOfImplCorpusTypeVariantI8U16>;

#[cfg(feature = "unittests")]
pub type OneOfImplFromValueClosureFuzzExtMulPairwiseTree_2 = OneOfImplFromValueClosure_2<
    OneOfImplExtMulPairwiseTreeClosure,
    FuzzExtMulPairwiseTree,
    optional<
        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
        OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    >,
>;

#[cfg(feature = "unittests")]
pub type OneOfImplFromValueClosureConstructorOfClosure_2 = OneOfImplFromValueClosure_2<
    OneOfImplConstructorOfClosure,
    ValType,
    optional<
        variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
        OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
    >,
>;

#[cfg(feature = "unittests")]
pub type OneOfImplFromValueClosureValue_2 = OneOfImplFromValueClosure_2<
    OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>,
    Value,
    optional<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>,
>;

#[cfg(feature = "unittests")]
pub type OneOfImplValidateCorpusValueClosureI32 = OneOfImplValidateCorpusValueClosure<
    OneOfImplI32,
    variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
>;

#[cfg(feature = "unittests")]
pub type OneOfImplValidateCorpusValueClosureFlag =
    OneOfImplValidateCorpusValueClosure<OneOfImplFlag, variant_3<__traits_2<Flag, Flag>, UnionFlag>>;

#[cfg(feature = "unittests")]
pub type OneOfImplValidateCorpusValueClosureValue = OneOfImplValidateCorpusValueClosure<
    OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>,
    variant<TraitsString, CopyConstructorStringTuple>,
>;

#[cfg(feature = "unittests")]
pub type OneOfImplValidateCorpusValueClosureI8 =
    OneOfImplValidateCorpusValueClosure<OneOfImplI8, variant_3<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type OneOfImplValidateCorpusValueClosureU32 = OneOfImplValidateCorpusValueClosure<
    OneOfImplU32,
    variant_3<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

#[cfg(feature = "unittests")]
impl<const N: usize> Call_39<(), (), (), (), N, 0, ()>
    for OneOfImplValidateCorpusValueClosure<OneOfImplValue, VariantCopyableAny>
where
    Ptr<TupleValueDomainDomain>: GetBool<Domain<Value>, N>,
    AccessBase: GetAlt<CopyAssignmentCopyableAny, N, CopyableAny, Ptr<__impl<CopyAssignmentCopyableAny>>, ()>,
{
    #[inline(always)]
    unsafe fn call(&self, ret: Ptr<Status>, i: integral_constant<usize>) {
        OneOfImplValidateCorpusValueClosure::<OneOfImplValue, VariantCopyableAny>::call::<N>(self, ret, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplValidateCorpusValueClosureValue as Call_34: call(&self, ret: Ptr<Status>, i: integral_constant<usize>) = Self::call_fn);

#[cfg(feature = "unittests")]
impl<const N: usize> Call_17<N, (), (), ()>
    for OneOfImplValidateCorpusValueClosure<OneOfImplRecursionGroup, VariantVariant>
where
    Ptr<TupleRecursionGroup>: GetNumType<AggregateOfImplSubType, N, AggregateOfImplSubType, AggregateOfImplSubType>,
    AccessBase: GetAlt<
            CopyAssignmentVariant,
            N,
            crate::test_::unittests::copies::lib::tuple::TupleVariant,
            Ptr<__impl<CopyAssignmentVariant>>,
            (),
        >,
{
    #[inline(always)]
    unsafe fn call(&self, ret: Ptr<Status>, i: integral_constant<usize>) {
        OneOfImplValidateCorpusValueClosure::<OneOfImplRecursionGroup, VariantVariant>::call::<N>(self, ret, i)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> Call_17<N, (), (), ()> for OneOfImplValidateCorpusValueClosureFlag
where
    Ptr<TupleFlagBitFlagCombinationOfImpl>:
        Get<BitFlagCombinationOfImpl, N, BitFlagCombinationOfImpl, BitFlagCombinationOfImpl>,
    AccessBase: GetAlt<__copy_assignment_2<__traits_2<Flag, Flag>, UnionFlag>, N, Flag, Ptr<ImplFlag>, ()>,
{
    #[inline(always)]
    unsafe fn call(&self, ret: Ptr<Status>, i: integral_constant<usize>) {
        OneOfImplValidateCorpusValueClosureFlag::call::<N>(self, ret, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplValidateCorpusValueClosureI32 as Call_17<0, (), (), ()>: call(&self, ret: Ptr<Status>, i: integral_constant<usize>) = Self::call);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const N: usize, const M: usize, Y: Copy> Call_39<U, V, W, X, N, M, Y>
    for OneOfImplValidateCorpusValueClosure<
        OneOfImpl<
            ElementOfImpl<vector<T, allocator<T>>>,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    OneOfImplI8,
                    T,
                    TupleI8Variant,
                    TupleOneOfImpl<OneOfImplI8>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >,
                list<TupleI8, allocator<TupleI8>>,
            >,
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            vector<T, allocator<T>>,
        >,
        variant<
            __traits<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                UnionAvailable<
                    __union_1<
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    0,
                >,
            >,
        >,
    >
where
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
        vector<T, allocator<T>>,
        U,
        V,
        W,
        X,
    >: aggregate_of_impl::ValidateCorpusValue<V>,
    AccessBase: GetAlt<
            __copy_assignment<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
            M,
            V,
            Ptr<
                __impl<
                    __copy_assignment<
                        __traits<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            UnionAvailable<
                                __union_1<
                                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                                    list<TupleI8, allocator<TupleI8>>,
                                    vector<T, allocator<T>>,
                                >,
                                0,
                            >,
                        >,
                    >,
                >,
            >,
            Y,
        >,
{
    #[inline(always)]
    unsafe fn call(&self, ret: Ptr<Status>, i: integral_constant<usize>) {
        OneOfImplValidateCorpusValueClosure::<
            OneOfImpl<
                ElementOfImpl<vector<T, allocator<T>>>,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        OneOfImplI8,
                        T,
                        TupleI8Variant,
                        TupleOneOfImpl<OneOfImplI8>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<
                        ArbitraryBytesClosure<T>,
                        InRangeImpl<i8>,
                        T,
                        TupleI8,
                        TupleInRangeImpl<InRangeImpl<i8>>,
                        vector<T, allocator<T>>,
                    >,
                    list<TupleI8, allocator<TupleI8>>,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                vector<T, allocator<T>>,
            >,
            variant<
                __traits<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    UnionAvailable<
                        __union_1<
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        0,
                    >,
                >,
            >,
        >::call::<U, V, W, X, N, M, Y>(self, ret, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplValidateCorpusValueClosureU32 as Call_17<0, (), (), ()>: call(&self, ret: Ptr<Status>, i: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplValidateCorpusValueClosure<OneOfImplExtMulPairwiseTreeClosure, variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>> as Call_34: call(&self, ret: Ptr<Status>, i: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplValidateCorpusValueClosureI8 as Call_17<0, (), (), ()>: call(&self, ret: Ptr<Status>, i: integral_constant<usize>) = Self::call);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, const N: usize> Call_17<N, T, U, V>
    for OneOfImplValidateCorpusValueClosure<
        OneOfImplConstructorOfClosure,
        variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
    >
where
    Ptr<TupleConstructorOfClosure>:
        GetNumType<MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V>, N, MapImplNumTypeVariant, MapImplNumType>,
    MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V>: ValidateCorpusValue<U>,
    __variant: GetAltVariant<
            variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
            N,
            U,
            Ptr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>,
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn call(&self, ret: Ptr<Status>, i: integral_constant<usize>) {
        OneOfImplValidateCorpusValueClosure::<
            OneOfImplConstructorOfClosure,
            variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
        >::call::<T, U, V, N>(self, ret, i)
    }
}
