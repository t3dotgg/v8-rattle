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

use crate::include::v8_maybe;
use crate::lib::functional;
use crate::lib::functional::{NewCopy, NewMove, __policy_func, __policy_storage};
use crate::lib::memory::allocator;
use crate::lib::tuple::ConstructMove;
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::in_place_index_t;
use crate::lib::variant::{AccessBase, Destroy, GetAlt, __copy_assignment_2, __impl, __traits_2, get, get_2, variant_2};
use crate::lib::vector::vector;
use crate::src::heap::memory_pool;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::GetI32;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::DomainBase;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::VariantPrinter;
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
    OptionalMoveBaseElementOfImplCorpusTypeVariantVariant, OptionalStorageBaseI8Tuple,
    OptionalStorageBaseI8VariantTuple,
};
#[cfg(feature = "unittests")]
use crate::lib::tuple::{TupleElementOfImplU32, TupleI8Variant, TupleValueDomainDomain};
#[cfg(feature = "unittests")]
use crate::lib::variant::{
    AssignmentCopyableAny, CopyAssignmentCopyableAny, CopyAssignmentElementOfImplCorpusTypeTuple,
    CopyAssignmentVariant, CopyConstructorStringTuple, TraitsString, VariantCopyableAny, VariantVariant,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleConstructorOfClosure, TupleFlagBitFlagCombinationOfImpl, TupleI8, TupleI8InRangeImpl, TupleRecursionGroup,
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
use crate::third_party::fuzztest::src::fuzztest::internal::meta;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplSubType, Mutate, MutateCopyableAny,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    ParseCorpus, ParseCorpus_2, SequenceContainerOfImplArbitraryBytesClosureU16,
    SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl, SequenceContainerOfImplArbitraryBytesClosureU8,
    SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl, SequenceContainerOfImplU16, SequenceContainerOfImplU8,
    SerializeCorpus,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{DomainBaseFlag, FromValueI32, Init};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{DomainModel, ParseCorpus_5};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl, MapImplNumType, MapImplNumTypeVariant, MapImplStringMap, MapImplValueVector, MapImplWasmOpcode,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers::{
    ParseWithDomainVariantClosure, SerializeWithDomainVariantClosure, parse_with_domain_variant_2,
    serialize_with_domain_variant,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    CallWith2I, CallWith3I, CallWith3I_2, CallWithI_2, Call_10, SwitchClosure, apply_index_4, switch, switch_2,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::printer::{GetPrinter_2, GetPrinter_3};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::status::prefix;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::VariantPrinterI32;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::Assign;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::list::list;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::{__optional_destruct_base, __optional_move_base, __optional_storage_base, optional, optional_2};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::split_buffer::__split_buffer;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::{
    TupleElementOfImplArbitraryImpl, TupleImplUsize_2, TupleInRangeImpl, TupleList, TupleOneOfImpl, TupleVariant,
    get_copy_0_4, get_copy_1_4, get_copy_2, get_copy_2_3, get_mut_0_tuple_2, get_mut_1_tuple_2, get_mut_tuple_ref,
    tuple_13, tuple_4,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::variant::{
    AccessUnion, AssignmentElementOfImplCorpusType, AssignmentFlag, AssignmentI32,
    AssignmentU32ElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType, DestroyClosure, EmplaceI8,
    GenericConstructClosure, GetAltDuration, GetAltElementOfImplCorpusType, GetAltUnionMut, GetAltVariant, ImplFlag,
    New, TraitsElementOfImplCorpusType, UnionAvailable, UnionAvailable_2, UnionElementOfImplCorpusTypeI32,
    UnionElementOfImplCorpusTypeU32, UnionFlag, UnionI8, UnionTriviallyAvailable, UnionTriviallyAvailable_2,
    ValuelessByException, VisitAlt, VisitAltAt, VisitAltAtCopyConstructor, VisitationBase, __copy_assignment,
    __copy_constructor, __dtor, __move_constructor, __traits, __traits_4, __union_1, __variant, get_mut,
    get_mut_variant_0_2, get_mut_variant_1_2, variant, variant_3,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::VectorConstructTransaction;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::template_utils;
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::lib::utility::{IN_PLACE_INDEX_0, IN_PLACE_INDEX_1, IN_PLACE_INDEX_2, IN_PLACE_INDEX_3};
#[cfg(not(feature = "libv8.so"))]
use crate::src::regexp::regexp_flags::Flag;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::status::status::Status;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    ConstructWithDomains, ConstructWithDomainsFlag, ConstructorOfClosureValType,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    ConstructBool, ConstructI32ArbitraryImpl, FromValue, FromValueValue, ValidateCorpusValue, ValidateCorpusValueString,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    ContainerOfImplBase, SequenceContainerOfImpl, SequenceContainerOfImplBase,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    Construct, FromValueWithValue, GetValue, GetValueElementOfImplCorpusType_2, ReportBadSeedAndExit,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry,
};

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
        TupleVariant<variant_2<__traits_2<i8, U>, UnionTriviallyAvailable<UnionTriviallyAvailable_2<1, U, 2>, 0, i8>>>,
        allocator<
            TupleVariant<
                variant_2<__traits_2<i8, U>, UnionTriviallyAvailable<UnionTriviallyAvailable_2<1, U, 2>, 0, i8>>,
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
        variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
    >,
    pub domains: tuple_4<Inner0, Inner1, Inner2, Inner3>,
    pub _of: std::marker::PhantomData<(T, U, V, W, X, Y)>,
}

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
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        VectorConstructTransaction<
            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
            allocator<variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>>,
            vector<
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                allocator<variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>>,
            >,
        >: rt::Destroy,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
        TupleImplUsize_2<Inner0, Inner1, Inner2, Inner3>: tuple::ConstructCopy,
        Y: New,
        VisitationBase: VisitAlt<
                __traits_4<U, V, W, X>,
                Y,
                DestroyClosure<__traits_4<U, V, W, X>>,
                *mut __dtor<__traits_4<U, V, W, X>, Y>,
            > + VisitAltAtCopyConstructor<
                __traits_4<U, V, W, X>,
                Y,
                GenericConstructClosure<
                    __traits_4<U, V, W, X>,
                    *const __copy_constructor<__traits_4<U, V, W, X>, Y>,
                    Y,
                >,
            >,
    {
        *(this as *mut DomainBase<
            Self,
            T,
            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
        >) = <DomainBase<
            OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
            T,
            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
        >>::new_copy_domain_base(
            other
                as *const DomainBase<
                    Self,
                    T,
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                >,
        );
        tuple_4::<Inner0, Inner1, Inner2, Inner3>::construct_copy(
            &raw mut (*this).domains,
            &raw const (*other).domains,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        TupleImplUsize_2<Inner0, Inner1, Inner2, Inner3>: ConstructMove,
    {
        *(this as *mut DomainBase<
            Self,
            T,
            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
        >) = <DomainBase<
            OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
            T,
            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
        >>::new_move(
            other
                as *mut DomainBase<
                    Self,
                    T,
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                >,
        );
        tuple_4::<Inner0, Inner1, Inner2, Inner3>::construct_move(&raw mut (*this).domains, &raw mut (*other).domains);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domains: *mut Inner0,
        domains_2: *mut Inner1,
        domains_3: *mut Inner2,
        domains_4: *mut Inner3,
    ) where
        DomainModel<Self, T>: rt::Destroy + Construct<Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
        tuple_4<Inner0, Inner1, Inner2, Inner3>: ConstructI32ArbitraryImpl<*mut Inner0, *mut Inner1, Inner2, Inner3>,
    {
        *(this as *mut DomainBase<
            Self,
            T,
            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
        >) = <DomainBase<
            OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
            T,
            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
        >>::new();
        <tuple_4<Inner0, Inner1, Inner2, Inner3> as ConstructI32ArbitraryImpl<
            *mut Inner0,
            *mut Inner1,
            Inner2,
            Inner3,
        >>::construct(&raw mut (*this).domains, domains, domains_2, domains_3, domains_4);
    }

    #[inline]
    pub unsafe fn init(
        ret: *mut variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
        this: *mut Self,
        mut prng: BitGenRef,
    ) where
        __split_buffer<variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>>: rt::Destroy,
        optional_2<
            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
            __optional_move_base<
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                __optional_destruct_base<
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                >,
            >,
        >: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        VisitationBase: VisitAlt<
                __traits_4<U, V, W, X>,
                Y,
                DestroyClosure<__traits_4<U, V, W, X>>,
                *mut __dtor<__traits_4<U, V, W, X>, Y>,
            > + VisitAltAtCopyConstructor<
                __traits_4<U, V, W, X>,
                Y,
                GenericConstructClosure<
                    __traits_4<U, V, W, X>,
                    *const __copy_constructor<__traits_4<U, V, W, X>, Y>,
                    Y,
                >,
            > + VisitAltAt<
                __traits_4<U, V, W, X>,
                Y,
                GenericConstructClosure<__traits_4<U, V, W, X>, __move_constructor<__traits_4<U, V, W, X>, Y>, Y>,
            >,
        Y: Destroy + New,
        DomainBase<Self, T, variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>>:
            ReportBadSeedAndExit<T>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        SwitchClosure<4, OneOfImplInitClosure<Self>>: CallWith3I<
            *const Option<
                unsafe fn(
                    *mut variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                    *mut OneOfImplInitClosure<Self>,
                ),
            >,
        >,
        OneOfImplFromValueClosure<
            Self,
            T,
            optional_2<
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                __optional_move_base<
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                    __optional_destruct_base<
                        variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                    >,
                >,
            >,
        >: Call + Call_2 + Call_3 + Call_4,
        SwitchClosure<
            4,
            OneOfImplValidateCorpusValueClosure<
                Self,
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
            >,
        >: CallWith3I<
            *const Option<
                unsafe fn(
                    *mut Status,
                    *mut OneOfImplValidateCorpusValueClosure<
                        Self,
                        variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                    >,
                ),
            >,
        >,
    {
        {
            let mut seed = rt::room::<
                optional_2<
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                    __optional_move_base<
                        variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                        __optional_destruct_base<
                            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                        >,
                    >,
                >,
            >();
            <DomainBase<
                OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
                T,
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
            >>::maybe_get_random_seed_bit_gen_ref::<()>(
                &raw mut seed,
                this as *mut DomainBase<
                    Self,
                    T,
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                >,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                __optional_move_base<
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                    __optional_destruct_base<
                        variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                    >,
                >,
            >::to_bool(&raw const seed)
            {
                variant::<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>::construct_copy(
                    ret,
                    optional_2::<
                        variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                        __optional_move_base<
                            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                            __optional_destruct_base<
                                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                            >,
                        >,
                    >::deref_mut(&raw mut seed),
                );
                return;
            }
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        switch_2::<
            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
            OneOfImplInitClosure<OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>>,
            4,
        >(
            ret,
            uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(&raw mut prng, 0, NUM_DOMAINS_2),
            OneOfImplInitClosure::<OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>> {
                this_: this,
                prng: &raw mut prng,
            },
        );
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) where
        SwitchClosure<
            4,
            OneOfImplMutateClosure_2<
                Self,
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
            >,
        >: CallWith3I<
            *const Option<
                unsafe fn(
                    *mut OneOfImplMutateClosure_2<
                        Self,
                        variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                    >,
                ),
            >,
        >,
        SwitchClosure<
            4,
            OneOfImplMutateClosure<
                Self,
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
            >,
        >: CallWith3I<
            *const Option<
                unsafe fn(
                    *mut OneOfImplMutateClosure<
                        Self,
                        variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                    >,
                ),
            >,
        >,
    {
        // Switch to another domain 1% of the time when not reducing.
        if NUM_DOMAINS_2 > 1 && !only_shrink && bernoulli(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(&raw mut prng, 1, NUM_DOMAINS_2);
            let mut index =
                variant::<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>::index(val);
            index = index.wrapping_add(offset);
            if index >= NUM_DOMAINS_2 {
                index -= NUM_DOMAINS_2;
            }
            switch::<
                OneOfImplMutateClosure_2<
                    OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                >,
                4,
            >(
                index,
                OneOfImplMutateClosure_2::<
                    OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                > {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                },
            );
        } else {
            switch::<
                OneOfImplMutateClosure<
                    OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                >,
                4,
            >(
                variant::<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>::index(val),
                OneOfImplMutateClosure::<
                    OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                > {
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
        ret: *mut T,
        this: *const Self,
        v: *const variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
    ) where
        SwitchClosure<
            4,
            OneOfImplGetValueClosure<
                Self,
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
            >,
        >: CallWith3I<
            *const Option<
                unsafe fn(
                    *mut T,
                    *mut OneOfImplGetValueClosure<
                        Self,
                        variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                    >,
                ),
            >,
        >,
    {
        switch_2::<
            T,
            OneOfImplGetValueClosure<
                OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
            >,
            4,
        >(
            ret,
            variant::<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>::index(v),
            OneOfImplGetValueClosure::<
                OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
            > {
                this_: this,
                v,
            },
        );
    }

    #[inline]
    pub unsafe fn from_value(
        ret: *mut optional_2<
            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
            __optional_move_base<
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                __optional_destruct_base<
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                >,
            >,
        >,
        this: *const Self,
        v: *const T,
    ) where
        optional_2<
            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
            __optional_move_base<
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                __optional_destruct_base<
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                >,
            >,
        >: rt::Destroy,
        OneOfImplFromValueClosure<
            Self,
            T,
            optional_2<
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                __optional_move_base<
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                    __optional_destruct_base<
                        variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                    >,
                >,
            >,
        >: Call + Call_2 + Call_3 + Call_4,
    {
        *ret = optional_2::<
            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
            __optional_move_base<
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                __optional_destruct_base<
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                >,
            >,
        >::new();
        let _res = rt::guard(ret);
        let try_one_corpus = OneOfImplFromValueClosure::<
            OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
            T,
            optional_2<
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                __optional_move_base<
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                    __optional_destruct_base<
                        variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                    >,
                >,
            >,
        > {
            this_: this,
            v,
            res: ret,
        };
        apply_index_4::<
            OneOfImplFromValueClosure_2<
                OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
                T,
                optional_2<
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                    __optional_move_base<
                        variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                        __optional_destruct_base<
                            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                        >,
                    >,
                >,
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
        >(OneOfImplFromValueClosure_2::<
            OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
            T,
            optional_2<
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                __optional_move_base<
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                    __optional_destruct_base<
                        variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                    >,
                >,
            >,
        > {
            try_one_corpus: &raw const try_one_corpus,
        });
        core::mem::forget(_res);
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> VariantPrinter<tuple_4<Inner0, Inner1, Inner2, Inner3>> {
        VariantPrinter::<tuple_4<Inner0, Inner1, Inner2, Inner3>> { inner: &raw const (*this).domains }
    }

    #[inline]
    pub unsafe fn parse_corpus(
        ret: *mut optional_2<
            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
            __optional_move_base<
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                __optional_destruct_base<
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                >,
            >,
        >,
        this: *const Self,
        obj: *const IRObject,
    ) where
        SwitchClosure<4, ParseWithDomainVariantClosure<tuple_4<Inner0, Inner1, Inner2, Inner3>>>: CallWith3I<
            *const Option<
                unsafe fn(
                    *mut optional_2<
                        variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                        __optional_move_base<
                            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                            __optional_destruct_base<
                                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                            >,
                        >,
                    >,
                    *mut ParseWithDomainVariantClosure<tuple_4<Inner0, Inner1, Inner2, Inner3>>,
                ),
            >,
        >,
    {
        parse_with_domain_variant_2::<
            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
            tuple_4<Inner0, Inner1, Inner2, Inner3>,
            4,
        >(ret, &raw const (*this).domains, obj);
    }

    #[inline]
    pub unsafe fn serialize_corpus(
        ret: *mut IRObject,
        this: *const Self,
        v: *const variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
    ) where
        SwitchClosure<
            4,
            SerializeWithDomainVariantClosure<
                tuple_4<Inner0, Inner1, Inner2, Inner3>,
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
            >,
        >: CallWith3I<
            *const Option<
                unsafe fn(
                    *mut SerializeWithDomainVariantClosure<
                        tuple_4<Inner0, Inner1, Inner2, Inner3>,
                        variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                    >,
                ),
            >,
        >,
    {
        serialize_with_domain_variant::<
            tuple_4<Inner0, Inner1, Inner2, Inner3>,
            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
            4,
        >(ret, &raw const (*this).domains, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
    ) where
        SwitchClosure<
            4,
            OneOfImplValidateCorpusValueClosure<
                Self,
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
            >,
        >: CallWith3I<
            *const Option<
                unsafe fn(
                    *mut Status,
                    *mut OneOfImplValidateCorpusValueClosure<
                        Self,
                        variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                    >,
                ),
            >,
        >,
    {
        switch_2::<
            Status,
            OneOfImplValidateCorpusValueClosure<
                OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
            >,
            4,
        >(
            ret,
            variant::<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>::index(corpus_value),
            OneOfImplValidateCorpusValueClosure::<
                OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
            > {
                this_: this,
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
    X = __copy_constructor<__traits<U, V, W>, UnionAvailable<UnionAvailable_2<1, V, W, 2, 3>, 0, U>>,
> {
    pub base: DomainBase<OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>, T, variant<__traits<U, V, W>, X>>,
    pub domains: tuple::tuple<Inner0, Inner1, Inner2>,
    pub _of: std::marker::PhantomData<(T, U, V, W, X)>,
}

#[cfg(feature = "unittests")]
impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>
{
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        DomainBase<Self, T, variant<__traits<U, V, W>, X>>: aggregate_of_impl::NewCopy,
        tuple::tuple<Inner0, Inner1, Inner2>: ConstructCopy,
    {
        *(this as *mut DomainBase<Self, T, variant<__traits<U, V, W>, X>>) =
            <DomainBase<Self, T, variant<__traits<U, V, W>, X>> as aggregate_of_impl::NewCopy>::new_copy(
                other as *const DomainBase<Self, T, variant<__traits<U, V, W>, X>>,
            );
        <tuple::tuple<Inner0, Inner1, Inner2> as ConstructCopy>::construct_copy(
            &raw mut (*this).domains,
            &raw const (*other).domains,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        tuple::tuple<Inner0, Inner1, Inner2>: memory_pool::ConstructMove<
                *mut tuple::tuple<Inner0, Inner1, Inner2>,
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
            >,
    {
        *(this as *mut DomainBase<Self, T, variant<__traits<U, V, W>, X>>) = <DomainBase<
            OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
            T,
            variant<__traits<U, V, W>, X>,
        >>::new_move(
            other as *mut DomainBase<Self, T, variant<__traits<U, V, W>, X>>,
        );
        <tuple::tuple<Inner0, Inner1, Inner2> as memory_pool::ConstructMove<
            *mut tuple::tuple<Inner0, Inner1, Inner2>,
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
        >>::construct_move(&raw mut (*this).domains, &raw mut (*other).domains);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, domains: *mut Inner0, domains_2: *mut Inner1, domains_3: *mut Inner2)
    where
        DomainModel<Self, T>: rt::Destroy + Construct<Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
        tuple::tuple<Inner0, Inner1, Inner2>: ConstructBool<*mut Inner0, *mut Inner1, Inner2, Inner0>,
    {
        *(this as *mut DomainBase<Self, T, variant<__traits<U, V, W>, X>>) = <DomainBase<
            OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
            T,
            variant<__traits<U, V, W>, X>,
        >>::new();
        <tuple::tuple<Inner0, Inner1, Inner2> as ConstructBool<*mut Inner0, *mut Inner1, Inner2, Inner0>>::construct(
            &raw mut (*this).domains,
            domains,
            domains_2,
            domains_3,
        );
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut variant<__traits<U, V, W>, X>,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) where
        variant<__traits<U, V, W>, X>: Index,
        SwitchClosure<3, OneOfImplMutateClosure_2<Self, variant<__traits<U, V, W>, X>>>:
            CallWith2I<*const Option<unsafe fn(*mut OneOfImplMutateClosure_2<Self, variant<__traits<U, V, W>, X>>)>>,
        SwitchClosure<3, OneOfImplMutateClosure<Self, variant<__traits<U, V, W>, X>>>:
            CallWith2I<*const Option<unsafe fn(*mut OneOfImplMutateClosure<Self, variant<__traits<U, V, W>, X>>)>>,
    {
        // Switch to another domain 1% of the time when not reducing.
        if NUM_DOMAINS_MAP_IMPL > 1 && !only_shrink && bernoulli(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset =
                uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(&raw mut prng, 1, NUM_DOMAINS_MAP_IMPL);
            let mut index = <variant<__traits<U, V, W>, X> as Index>::index(val);
            index = index.wrapping_add(offset);
            if index >= NUM_DOMAINS_MAP_IMPL {
                index -= NUM_DOMAINS_MAP_IMPL;
            }
            switch::<
                OneOfImplMutateClosure_2<
                    OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
                    variant<__traits<U, V, W>, X>,
                >,
                3,
            >(
                index,
                OneOfImplMutateClosure_2::<
                    OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
                    variant<__traits<U, V, W>, X>,
                > {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                },
            );
        } else {
            switch::<
                OneOfImplMutateClosure<
                    OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
                    variant<__traits<U, V, W>, X>,
                >,
                3,
            >(
                <variant<__traits<U, V, W>, X> as Index>::index(val),
                OneOfImplMutateClosure::<
                    OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
                    variant<__traits<U, V, W>, X>,
                > {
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
    pub unsafe fn get_printer(this: *const Self) -> VariantPrinter<tuple::tuple<Inner0, Inner1, Inner2>> {
        VariantPrinter::<tuple::tuple<Inner0, Inner1, Inner2>> { inner: &raw const (*this).domains }
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const variant<__traits<U, V, W>, X>)
    where
        variant<__traits<U, V, W>, X>: Index,
        SwitchClosure<
            3,
            SerializeWithDomainVariantClosure<tuple::tuple<Inner0, Inner1, Inner2>, variant<__traits<U, V, W>, X>>,
        >: CallWith2I<
            *const Option<
                unsafe fn(
                    *mut SerializeWithDomainVariantClosure<
                        tuple::tuple<Inner0, Inner1, Inner2>,
                        variant<__traits<U, V, W>, X>,
                    >,
                ),
            >,
        >,
    {
        serialize_with_domain_variant::<tuple::tuple<Inner0, Inner1, Inner2>, variant<__traits<U, V, W>, X>, 3>(
            ret,
            &raw const (*this).domains,
            v,
        );
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const variant<__traits<U, V, W>, X>,
    ) where
        SwitchClosure<3, OneOfImplValidateCorpusValueClosure<Self, variant<__traits<U, V, W>, X>>>: CallWith2I<
            *const Option<
                unsafe fn(*mut Status, *mut OneOfImplValidateCorpusValueClosure<Self, variant<__traits<U, V, W>, X>>),
            >,
        >,
        variant<__traits<U, V, W>, X>: Index,
    {
        switch_2::<
            Status,
            OneOfImplValidateCorpusValueClosure<
                OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
                variant<__traits<U, V, W>, X>,
            >,
            3,
        >(
            ret,
            <variant<__traits<U, V, W>, X> as Index>::index(corpus_value),
            OneOfImplValidateCorpusValueClosure::<
                OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
                variant<__traits<U, V, W>, X>,
            > {
                this_: this,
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
impl<T: Copy>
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
            optional_2<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >,
        vector<T, allocator<T>>,
    >
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: functional::Destroy,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
        VisitationBase: VisitAlt<
                __traits_4<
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
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                >,
                *mut __dtor<
                    __traits_4<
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
    {
        tuple_4::<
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
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
        >::destroy_5(&raw mut (*this).domains);
        <DomainBase<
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
                    optional_2<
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
            variant<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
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
        >>::destroy_2(
            this as *mut DomainBase<
                Self,
                vector<T, allocator<T>>,
                variant<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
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
        );
    }
}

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

pub trait ConstructCopy: Sized {
    unsafe fn construct_copy(this: *mut Self, other: *const Self);
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplRecursionGroup as memory_pool::ConstructMove<*const OneOfImplRecursionGroup, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplRecursionGroup as memory_pool::ConstructMove<*mut OneOfImplRecursionGroup, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplRecursionGroup as v8_maybe::Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFlag as memory_pool::ConstructMove<*const OneOfImplFlag, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFlag as memory_pool::ConstructMove<*mut OneOfImplFlag, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFlag as v8_maybe::Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplI32 as memory_pool::ConstructMove<*const OneOfImplI32, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplI32 as memory_pool::ConstructMove<*mut OneOfImplI32, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplI32 as v8_maybe::Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplU32 as memory_pool::ConstructMove<*const OneOfImplU32, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplU32 as memory_pool::ConstructMove<*mut OneOfImplU32, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplU32 as v8_maybe::Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplI8 as memory_pool::ConstructMove<*const OneOfImplI8, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplI8 as memory_pool::ConstructMove<*mut OneOfImplI8, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplI8 as v8_maybe::Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplConstructorOfClosure as memory_pool::ConstructMove<*const OneOfImplConstructorOfClosure, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplConstructorOfClosure as memory_pool::ConstructMove<*mut OneOfImplConstructorOfClosure, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplConstructorOfClosure as v8_maybe::Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplInitClosure<T> {
    pub this_: *mut T,
    pub prng: *mut BitGenRef,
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
                optional_2<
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
        ret: *mut variant<
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits_4<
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
        this: *const Self,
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
    {
        *ret = variant::<
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits_4<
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
        >::with_in_place_index_t::<ElementOfImplCorpusType, ElementOfImplCorpusType>(
            IN_PLACE_INDEX_0,
            <ElementOfImpl<vector<T, allocator<T>>>>::init_2(
                get_mut_0_tuple_2::<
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
                        optional_2<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_move_base<
                                DictionaryEntry<vector<T, allocator<T>>>,
                                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                            >,
                        >,
                    >,
                >(&raw mut (*(*this).this_).domains),
                *(*this).prng,
            ),
        );
    }

    #[inline]
    pub unsafe fn call_2(
        ret: *mut variant<
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits_4<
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
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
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
        MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >: ValidateCorpusValue<TupleI8Variant, (), (), (), (), ()>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: Assign,
        DomainBase<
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
        >: ReportBadSeedAndExit<T>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
    {
        {
            rt::temp!(t, list<TupleI8Variant, allocator<TupleI8Variant>>);
            <SequenceContainerOfImplBase<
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
            >>::init(
                t.p(),
                get_mut_1_tuple_2::<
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
                        optional_2<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_move_base<
                                DictionaryEntry<vector<T, allocator<T>>>,
                                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                            >,
                        >,
                    >,
                >(&raw mut (*(*this).this_).domains)
                    as *mut SequenceContainerOfImplBase<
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
                *(*this).prng,
            );
            variant::<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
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
            >::construct::<list<TupleI8Variant, allocator<TupleI8Variant>>>(ret, IN_PLACE_INDEX_1, t.live());
        }
    }

    #[inline]
    pub unsafe fn call_3(
        ret: *mut variant<
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits_4<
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
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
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
        MapImpl<
            ArbitraryBytesClosure<T>,
            InRangeImpl<i8>,
            T,
            TupleI8,
            TupleInRangeImpl<InRangeImpl<i8>>,
            vector<T, allocator<T>>,
        >: ValidateCorpusValue<TupleI8, (), (), (), (), ()>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: Assign,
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
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
    {
        {
            rt::temp!(t, list<TupleI8, allocator<TupleI8>>);
            <SequenceContainerOfImplBase<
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
            >>::init(
                t.p(),
                get_mut_tuple_ref::<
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
                        optional_2<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_move_base<
                                DictionaryEntry<vector<T, allocator<T>>>,
                                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                            >,
                        >,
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
                    2,
                    568,
                >(&raw mut (*(*this).this_).domains)
                    as *mut SequenceContainerOfImplBase<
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
                *(*this).prng,
            );
            variant::<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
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
            >::construct_2::<list<TupleI8, allocator<TupleI8>>>(ret, IN_PLACE_INDEX_2, t.live());
        }
    }

    #[inline]
    pub unsafe fn call_4(
        ret: *mut variant<
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits_4<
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
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        vector<T, allocator<T>>: rt::Destroy,
        SequenceContainerOfImplBase<
            vector<T, allocator<T>>,
            ArbitraryImpl<T>,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional_2<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >: Init<vector<T, allocator<T>>>,
    {
        *ret = {
            rt::temp!(t, vector<T, allocator<T>>);
            <SequenceContainerOfImplBase<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            > as Init<vector<T, allocator<T>>>>::init(
                t.p(),
                get_mut_tuple_ref::<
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
                        optional_2<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_move_base<
                                DictionaryEntry<vector<T, allocator<T>>>,
                                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                            >,
                        >,
                    >,
                    SequenceContainerOfImpl<
                        vector<T, allocator<T>>,
                        ArbitraryImpl<T>,
                        vector<T, allocator<T>>,
                        ContainerDictionary<vector<T, allocator<T>>>,
                        optional_2<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_move_base<
                                DictionaryEntry<vector<T, allocator<T>>>,
                                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                            >,
                        >,
                    >,
                    3,
                    920,
                >(&raw mut (*(*this).this_).domains)
                    as *mut SequenceContainerOfImplBase<
                        vector<T, allocator<T>>,
                        ArbitraryImpl<T>,
                        vector<T, allocator<T>>,
                        ContainerDictionary<vector<T, allocator<T>>>,
                        optional_2<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_move_base<
                                DictionaryEntry<vector<T, allocator<T>>>,
                                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                            >,
                        >,
                    >,
                *(*this).prng,
            );
            variant::<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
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
            >::with_in_place_index_t_3(IN_PLACE_INDEX_3, t.live())
        };
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplMutateClosure_2<T, U> {
    pub this_: *mut T,
    pub val: *mut U,
    pub prng: *mut BitGenRef,
}

#[cfg(feature = "unittests")]
impl OneOfImplMutateClosure_2<OneOfImplValue, VariantCopyableAny> {
    #[inline]
    pub unsafe fn call<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *mut TupleValueDomainDomain:
            template_utils::Get<*mut Domain<Value>, N, Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>, 0>,
        AssignmentCopyableAny: crate::lib::variant::Emplace<CopyableAny, N, ()>,
    {
        let domain = <*mut TupleValueDomainDomain as template_utils::Get<
            *mut Domain<Value>,
            N,
            Domain<Value>,
            Domain<Value>,
            Domain<Value>,
            Domain<Value>,
            0,
        >>::get(&raw mut (*(*this).this_).domains);
        {
            rt::temp!(t, CopyableAny);
            VariantCopyableAny::emplace_with_args::<CopyableAny, N>((*this).val, {
                Domain::<Value>::init(t.p(), domain, *(*this).prng);
                t.live()
            });
        }
    }
}

#[cfg(feature = "unittests")]
impl OneOfImplMutateClosure_2<OneOfImplRecursionGroup, VariantVariant> {
    #[inline]
    pub unsafe fn call<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *mut TupleRecursionGroup: GetRecursionGroup<N>,
        VariantVariant: Emplace<crate::test_::unittests::copies::lib::tuple::TupleVariant, N>,
    {
        let domain = <*mut TupleRecursionGroup as GetRecursionGroup<N>>::get(&raw mut (*(*this).this_).domains);
        {
            rt::temp!(t, crate::test_::unittests::copies::lib::tuple::TupleVariant);
            <VariantVariant as Emplace<crate::test_::unittests::copies::lib::tuple::TupleVariant, N>>::emplace(
                (*this).val,
                {
                    AggregateOfImplSubType::init_bit_gen_ref(t.p(), domain, *(*this).prng);
                    t.live()
                },
            );
        }
    }
}

#[cfg(feature = "unittests")]
impl OneOfImplMutateClosureFlag {
    #[inline]
    pub unsafe fn call<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *mut TupleFlagBitFlagCombinationOfImpl: GetFlag<N>,
        AssignmentFlag: EmplaceI8<Flag, N, Flag, ()>,
    {
        let domain = <*mut TupleFlagBitFlagCombinationOfImpl as GetFlag<N>>::get(&raw mut (*(*this).this_).domains);
        variant_2::<__traits_2<Flag, Flag>, UnionFlag>::emplace::<Flag, N, ()>(
            (*this).val,
            &mut BitFlagCombinationOfImpl::init(domain, *(*this).prng),
        );
    }
}

#[cfg(feature = "unittests")]
impl OneOfImplMutateClosureI32 {
    #[inline]
    pub unsafe fn call<T: Copy, const N: usize, U: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        *mut TupleElementOfImplArbitraryImpl<ElementOfImpl<i32>, ArbitraryImpl<i32>>:
            aggregate_of_impl::Get<*mut T, N, ElementOfImpl<i32>, ArbitraryImpl<i32>>,
        AssignmentI32: EmplaceI8<U, N, U, ()>,
        T: aggregate_of_impl::Init<U>,
    {
        let domain =
            <*mut TupleElementOfImplArbitraryImpl<ElementOfImpl<i32>, ArbitraryImpl<i32>> as aggregate_of_impl::Get<
                *mut T,
                N,
                ElementOfImpl<i32>,
                ArbitraryImpl<i32>,
            >>::get(&raw mut (*(*this).this_).domains);
        variant_2::<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>::emplace::<U, N, ()>(
            (*this).val,
            &mut <T as aggregate_of_impl::Init<U>>::init(domain, *(*this).prng),
        );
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
                optional_2<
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
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits_4<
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
    pub unsafe fn call_usize(this: *const Self, i: integral_constant<usize>)
    where
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        VisitationBase: VisitAlt<
                __traits_4<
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
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                >,
                *mut __dtor<
                    __traits_4<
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
        DomainBase<ElementOfImpl<vector<T, allocator<T>>>, vector<T, allocator<T>>, ElementOfImplCorpusType>:
            ReportBadSeedAndExit<vector<T, allocator<T>>>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: Assign,
    {
        let domain = get_mut_0_tuple_2::<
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
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
        >(&raw mut (*(*this).this_).domains);
        variant::<
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits_4<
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
        >::emplace_with_args_0(
            (*this).val,
            &mut <ElementOfImpl<vector<T, allocator<T>>>>::init_2(domain, *(*this).prng),
        );
    }

    #[inline]
    pub unsafe fn call<U: Copy, V: Copy, W: Copy, X: Copy, const N: usize, const M: usize>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        V: rt::Destroy,
        *mut tuple_4<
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
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
        >: template_utils::Get<
                *mut SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
                N,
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
                    optional_2<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                M,
            >,
        variant<
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits_4<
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
        SequenceContainerOfImplBase<vector<T, allocator<T>>, U, V, W, X>: Init<V>,
    {
        let domain = <*mut tuple_4<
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
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
        > as template_utils::Get<
            *mut SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
            N,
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
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            M,
        >>::get(&raw mut (*(*this).this_).domains);
        {
            rt::temp!(t, V);
            <variant<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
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
            > as Emplace<V, N>>::emplace((*this).val, {
                <SequenceContainerOfImplBase<vector<T, allocator<T>>, U, V, W, X> as Init<V>>::init(
                    t.p(),
                    domain as *mut SequenceContainerOfImplBase<vector<T, allocator<T>>, U, V, W, X>,
                    *(*this).prng,
                );
                t.live()
            });
        }
    }
}

#[cfg(feature = "unittests")]
impl OneOfImplMutateClosureU32 {
    #[inline]
    pub unsafe fn call<T: Copy, const N: usize, U: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        *mut TupleElementOfImplU32<ElementOfImpl<u32>>: GetU32<T, N>,
        AssignmentU32ElementOfImplCorpusType: EmplaceI8<U, N, U, ()>,
        T: aggregate_of_impl::Init<U>,
    {
        let domain =
            <*mut TupleElementOfImplU32<ElementOfImpl<u32>> as GetU32<T, N>>::get(&raw mut (*(*this).this_).domains);
        variant_2::<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>::emplace::<U, N, ()>(
            (*this).val,
            &mut <T as aggregate_of_impl::Init<U>>::init(domain, *(*this).prng),
        );
    }
}

#[cfg(feature = "unittests")]
impl OneOfImplMutateClosureI8 {
    #[inline]
    pub unsafe fn call<T: Copy, const N: usize, U: Copy, V: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        *mut TupleI8InRangeImpl: GetI8<T, N>,
        AssignmentElementOfImplCorpusType: EmplaceI8<U, N, U, V>,
        T: aggregate_of_impl::Init<U>,
    {
        let domain = <*mut TupleI8InRangeImpl as GetI8<T, N>>::get(&raw mut (*(*this).this_).domains);
        variant_2::<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>::emplace::<U, N, V>(
            (*this).val,
            &mut <T as aggregate_of_impl::Init<U>>::init(domain, *(*this).prng),
        );
    }
}

#[cfg(feature = "unittests")]
impl OneOfImplMutateClosure_2<OneOfImplConstructorOfClosure, variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>> {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy, const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *mut TupleConstructorOfClosure: GetConstructorOfClosure<T, U, V, N>,
        variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>: EmplaceElementOfImplCorpusType<U, N>,
        MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V>: aggregate_of_impl::Init<U>,
    {
        let domain = <*mut TupleConstructorOfClosure as GetConstructorOfClosure<T, U, V, N>>::get(
            &raw mut (*(*this).this_).domains,
        );
        <variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple> as EmplaceElementOfImplCorpusType<U, N>>::emplace(
            (*this).val,
            &mut <MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V> as aggregate_of_impl::Init<U>>::init(
                domain,
                *(*this).prng,
            ),
        );
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplMutateClosure<T, U> {
    pub this_: *mut T,
    pub val: *mut U,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[cfg(feature = "unittests")]
impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    OneOfImplMutateClosure<
        OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
        variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>)
    where
        *mut tuple_4<Inner0, Inner1, Inner2, Inner3>:
            template_utils::Get<*mut Inner0, 0, Inner0, Inner1, Inner2, Inner3, 0>,
        Inner0: Mutate<U, (), (), (), (), false>,
        AccessUnion: GetAltUnionMut<Y, 0, U, *mut Y>,
    {
        let domain = <*mut tuple_4<Inner0, Inner1, Inner2, Inner3> as template_utils::Get<
            *mut Inner0,
            0,
            Inner0,
            Inner1,
            Inner2,
            Inner3,
            0,
        >>::get(&raw mut (*(*this).this_).domains);
        <Inner0 as Mutate<U, (), (), (), (), false>>::mutate(
            domain,
            get_mut_variant_0_2::<__traits_4<U, V, W, X>, Y, U>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

#[cfg(feature = "unittests")]
impl OneOfImplMutateClosure<OneOfImplValue, VariantCopyableAny> {
    #[inline]
    pub unsafe fn call_2<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *mut TupleValueDomainDomain:
            template_utils::Get<*mut Domain<Value>, N, Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>, 0>,
        AccessBase: GetAltElementOfImplCorpusType<
                __impl<CopyAssignmentCopyableAny>,
                N,
                CopyableAny,
                *mut __impl<CopyAssignmentCopyableAny>,
                (),
                (),
                (),
            >,
    {
        let domain = <*mut TupleValueDomainDomain as template_utils::Get<
            *mut Domain<Value>,
            N,
            Domain<Value>,
            Domain<Value>,
            Domain<Value>,
            Domain<Value>,
            0,
        >>::get(&raw mut (*(*this).this_).domains);
        Domain::<Value>::mutate(
            domain,
            get_mut::<VariantCopyableAny, CopyableAny, N, *mut __impl<CopyAssignmentCopyableAny>, (), ()>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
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
                optional_2<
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
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits_4<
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
    pub unsafe fn call_3(this: *const Self, i: integral_constant<usize>)
    where
        vector<T, allocator<T>>: rt::Destroy,
        DomainBase<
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
        >: ReportBadSeedAndExit<T>,
        MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >: ValidateCorpusValue<TupleI8Variant, (), (), (), (), ()> + Mutate<TupleI8Variant, (), (), (), (), false>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
    {
        let domain = get_mut_1_tuple_2::<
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
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
        >(&raw mut (*(*this).this_).domains);
        <ContainerOfImplBase<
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
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                TupleI8Variant,
                TupleOneOfImpl<OneOfImplI8>,
                vector<T, allocator<T>>,
            >,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
        >>::mutate::<(), ()>(
            domain
                as *mut ContainerOfImplBase<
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
            get_mut_variant_1_2::<
                __traits_4<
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
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                *mut __union_1<
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
            >((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_2<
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
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
            vector<T, allocator<T>>,
            U,
            V,
            W,
            X,
        >: MutateCopyableAny<V, (), (), K, L>,
        AccessBase: GetAltElementOfImplCorpusType<
                __impl<
                    __copy_assignment<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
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
                N,
                V,
                *mut __impl<
                    __copy_assignment<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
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
                Y,
                (),
                (),
            >,
    {
        let domain = get_mut_tuple_ref::<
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
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
            N,
            M,
        >(&raw mut (*(*this).this_).domains);
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
            vector<T, allocator<T>>,
            U,
            V,
            W,
            X,
        > as MutateCopyableAny<V, (), (), K, L>>::mutate(
            domain
                as *mut ContainerOfImplBase<
                    SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
                    vector<T, allocator<T>>,
                    U,
                    V,
                    W,
                    X,
                >,
            get_mut::<
                variant<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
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
                V,
                N,
                *mut __impl<
                    __copy_assignment<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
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
                Y,
                (),
            >((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

#[cfg(feature = "unittests")]
impl OneOfImplMutateClosure<OneOfImplConstructorOfClosure, variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>> {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy, const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *mut TupleConstructorOfClosure: GetConstructorOfClosure<T, U, V, N>,
        MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V>: Mutate<U, (), (), (), (), false>,
        __variant: GetAltDuration<
                variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
                N,
                U,
                *mut variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
                (),
                (),
                (),
                (),
            >,
    {
        let domain = <*mut TupleConstructorOfClosure as GetConstructorOfClosure<T, U, V, N>>::get(
            &raw mut (*(*this).this_).domains,
        );
        <MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V> as Mutate<U, (), (), (), (), false>>::mutate(
            domain,
            get_mut::<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, U, N, (), (), ()>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplGetValueClosure<T, U> {
    pub this_: *const T,
    pub v: *const U,
}

#[cfg(feature = "unittests")]
impl OneOfImplGetValueClosure<OneOfImplValue, VariantCopyableAny> {
    #[inline]
    pub unsafe fn call<const N: usize>(ret: *mut Value, this: *const Self, i: integral_constant<usize>)
    where
        *const TupleValueDomainDomain:
            template_utils::Get<*const Domain<Value>, N, Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>, 0>,
        AccessBase: GetAlt<CopyAssignmentCopyableAny, N, CopyableAny, *const __impl<CopyAssignmentCopyableAny>>,
    {
        let domain = <*const TupleValueDomainDomain as template_utils::Get<
            *const Domain<Value>,
            N,
            Domain<Value>,
            Domain<Value>,
            Domain<Value>,
            Domain<Value>,
            0,
        >>::get(&raw const (*(*this).this_).domains);
        Domain::<Value>::get_value_copyable_any(ret, domain, get::<VariantCopyableAny, CopyableAny, N>((*this).v));
    }
}

#[cfg(feature = "unittests")]
impl OneOfImplGetValueClosure<OneOfImplRecursionGroup, VariantVariant> {
    #[inline]
    pub unsafe fn call<const N: usize>(ret: *mut RecursionGroup, this: *const Self, i: integral_constant<usize>)
    where
        *const TupleRecursionGroup: Get<AggregateOfImplSubType, N, AggregateOfImplSubType, AggregateOfImplSubType>,
        AccessBase: GetAlt<
                CopyAssignmentVariant,
                N,
                crate::test_::unittests::copies::lib::tuple::TupleVariant,
                *const __impl<CopyAssignmentVariant>,
            >,
    {
        let domain = <*const TupleRecursionGroup as Get<
            AggregateOfImplSubType,
            N,
            AggregateOfImplSubType,
            AggregateOfImplSubType,
        >>::get(&raw const (*(*this).this_).domains);
        AggregateOfImplSubType::get_value(
            ret,
            domain,
            get::<VariantVariant, crate::test_::unittests::copies::lib::tuple::TupleVariant, N>((*this).v),
        );
    }
}

#[cfg(feature = "unittests")]
impl OneOfImplGetValueClosureFlag {
    #[inline]
    pub unsafe fn call<const N: usize>(this: *const Self, i: integral_constant<usize>) -> Flag
    where
        *const TupleFlagBitFlagCombinationOfImpl:
            GetI32<BitFlagCombinationOfImpl, N, BitFlagCombinationOfImpl, BitFlagCombinationOfImpl>,
        AccessBase: GetAlt<__copy_assignment_2<__traits_2<Flag, Flag>, UnionFlag>, N, Flag, *const ImplFlag>,
    {
        let domain = <*const TupleFlagBitFlagCombinationOfImpl as GetI32<
            BitFlagCombinationOfImpl,
            N,
            BitFlagCombinationOfImpl,
            BitFlagCombinationOfImpl,
        >>::get(&raw const (*(*this).this_).domains);
        DomainBaseFlag::get_value(
            domain as *const DomainBaseFlag,
            *get_2::<__traits_2<Flag, Flag>, UnionFlag, Flag, N>((*this).v),
        )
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
                optional_2<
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
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits_4<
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
    pub unsafe fn call_usize(ret: *mut vector<T, allocator<T>>, this: *const Self, i: integral_constant<usize>)
    where
        ElementOfImpl<vector<T, allocator<T>>>: GetValueElementOfImplCorpusType_2<vector<T, allocator<T>>>,
    {
        let domain = get_copy_0_4::<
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
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
        >(&raw const (*(*this).this_).domains);
        <ElementOfImpl<vector<T, allocator<T>>> as GetValueElementOfImplCorpusType_2<vector<T, allocator<T>>>>::get_value(ret, domain, *get::<variant<__traits_4<ElementOfImplCorpusType, list<TupleI8Variant, allocator<TupleI8Variant>>, list<TupleI8, allocator<TupleI8>>, vector<T, allocator<T>>>, __copy_constructor<__traits_4<ElementOfImplCorpusType, list<TupleI8Variant, allocator<TupleI8Variant>>, list<TupleI8, allocator<TupleI8>>, vector<T, allocator<T>>>, UnionAvailable<__union_1<list<TupleI8Variant, allocator<TupleI8Variant>>, list<TupleI8, allocator<TupleI8>>, vector<T, allocator<T>>>, 0>>>, ElementOfImplCorpusType, 0>((*this).v));
    }

    #[inline]
    pub unsafe fn call<U: Copy, V: Copy, W: Copy, X: Copy, const N: usize, const M: usize>(
        ret: *mut vector<T, allocator<T>>,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        *const tuple_4<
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
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
        >: template_utils::Get<
                *const SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
                N,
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
                    optional_2<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                M,
            >,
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
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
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
                *const __impl<
                    __copy_assignment<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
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
    {
        let domain = <*const tuple_4<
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
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
        > as template_utils::Get<
            *const SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
            N,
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
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            M,
        >>::get(&raw const (*(*this).this_).domains);
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
            vector<T, allocator<T>>,
            U,
            V,
            W,
            X,
        > as GetValue<vector<T, allocator<T>>, V>>::get_value(
            ret,
            domain
                as *const ContainerOfImplBase<
                    SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
                    vector<T, allocator<T>>,
                    U,
                    V,
                    W,
                    X,
                >,
            get::<
                variant<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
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
                V,
                N,
            >((*this).v),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplFromValueClosure<T, U, V> {
    pub this_: *const T,
    pub v: *const U,
    pub res: *mut V,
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
                optional_2<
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
        optional_2<
            variant<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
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
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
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
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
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
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool
    where
        VisitationBase: VisitAlt<
                __traits_4<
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
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                >,
                *mut __dtor<
                    __traits_4<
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
    {
        let mut corpus_value = <ElementOfImpl<vector<T, allocator<T>>>>::from_value_2(
            get_copy_0_4::<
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
                    optional_2<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
            >(&raw const (*(*this).this_).domains),
            (*this).v,
        );
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        <ElementOfImpl<vector<T, allocator<T>>>>::validate_corpus_value(
            &raw mut valid,
            get_copy_0_4::<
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
                    optional_2<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
            >(&raw const (*(*this).this_).domains),
            *optional::<usize>::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<
            variant<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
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
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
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
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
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
        >::emplace_0_move::<in_place_index_t<0>, ElementOfImplCorpusType>(
            (*this).res,
            IN_PLACE_INDEX_0_STATIC.p(),
            optional::<usize>::deref_move(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self, i: integral_constant<usize>) -> bool
    where
        MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >: ValidateCorpusValue<TupleI8Variant, (), (), (), (), ()>,
        VisitationBase: VisitAlt<
                __traits_4<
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
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                >,
                *mut __dtor<
                    __traits_4<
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
    {
        let mut corpus_value = rt::room!(OptionalI8TupleList);
        <ContainerOfImplBase<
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
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                TupleI8Variant,
                TupleOneOfImpl<OneOfImplI8>,
                vector<T, allocator<T>>,
            >,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
        >>::from_value(
            &raw mut corpus_value,
            get_copy_1_4::<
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
                    optional_2<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
            >(&raw const (*(*this).this_).domains)
                as *const ContainerOfImplBase<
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
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !OptionalStorageBaseI8VariantTuple::has_value(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        <ContainerOfImplBase<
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
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                TupleI8Variant,
                TupleOneOfImpl<OneOfImplI8>,
                vector<T, allocator<T>>,
            >,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
        >>::validate_corpus_value(
            &raw mut valid,
            get_copy_1_4::<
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
                    optional_2<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
            >(&raw const (*(*this).this_).domains)
                as *const ContainerOfImplBase<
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
            OptionalI8TupleList::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<
            variant<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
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
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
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
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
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
        >::emplace_in_place_index_t::<1, list<TupleI8Variant, allocator<TupleI8Variant>>>(
            (*this).res,
            IN_PLACE_INDEX_1_STATIC.p(),
            OptionalI8TupleList::deref_move(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_3(this: *const Self, i: integral_constant<usize>) -> bool
    where
        MapImpl<
            ArbitraryBytesClosure<T>,
            InRangeImpl<i8>,
            T,
            TupleI8,
            TupleInRangeImpl<InRangeImpl<i8>>,
            vector<T, allocator<T>>,
        >: ValidateCorpusValue<TupleI8, (), (), (), (), ()>,
        VisitationBase: VisitAlt<
                __traits_4<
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
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                >,
                *mut __dtor<
                    __traits_4<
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
    {
        let mut corpus_value = rt::room!(OptionalI8List);
        <ContainerOfImplBase<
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
            MapImpl<
                ArbitraryBytesClosure<T>,
                InRangeImpl<i8>,
                T,
                TupleI8,
                TupleInRangeImpl<InRangeImpl<i8>>,
                vector<T, allocator<T>>,
            >,
            list<TupleI8, allocator<TupleI8>>,
        >>::from_value_vector_3(
            &raw mut corpus_value,
            get_copy_2::<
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
                    optional_2<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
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
                2,
                568,
            >(&raw const (*(*this).this_).domains)
                as *const ContainerOfImplBase<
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
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !OptionalStorageBaseI8Tuple::has_value(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        <ContainerOfImplBase<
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
            MapImpl<
                ArbitraryBytesClosure<T>,
                InRangeImpl<i8>,
                T,
                TupleI8,
                TupleInRangeImpl<InRangeImpl<i8>>,
                vector<T, allocator<T>>,
            >,
            list<TupleI8, allocator<TupleI8>>,
        >>::validate_corpus_value(
            &raw mut valid,
            get_copy_2::<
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
                    optional_2<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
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
                2,
                568,
            >(&raw const (*(*this).this_).domains)
                as *const ContainerOfImplBase<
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
            OptionalI8List::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<
            variant<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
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
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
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
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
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
        >::emplace_in_place_index_t::<2, list<TupleI8, allocator<TupleI8>>>(
            (*this).res,
            IN_PLACE_INDEX_2_STATIC.p(),
            OptionalI8List::deref_move(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_4(this: *const Self, i: integral_constant<usize>) -> bool
    where
        optional_2<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >: rt::Destroy,
        ContainerOfImplBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            vector<T, allocator<T>>,
            ArbitraryImpl<T>,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional_2<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >: FromValueWithValue<vector<T, allocator<T>>>,
        VisitationBase: VisitAlt<
                __traits_4<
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
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                >,
                *mut __dtor<
                    __traits_4<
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
    {
        let mut corpus_value = rt::room::<
            optional_2<
                vector<T, allocator<T>>,
                __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
            >,
        >();
        <ContainerOfImplBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            vector<T, allocator<T>>,
            ArbitraryImpl<T>,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional_2<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        > as FromValueWithValue<vector<T, allocator<T>>>>::from_value(
            &raw mut corpus_value,
            get_copy_2::<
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
                    optional_2<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional_2<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                3,
                920,
            >(&raw const (*(*this).this_).domains)
                as *const ContainerOfImplBase<
                    SequenceContainerOfImpl<
                        vector<T, allocator<T>>,
                        ArbitraryImpl<T>,
                        vector<T, allocator<T>>,
                        ContainerDictionary<vector<T, allocator<T>>>,
                        optional_2<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_move_base<
                                DictionaryEntry<vector<T, allocator<T>>>,
                                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                            >,
                        >,
                    >,
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional_2<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !__optional_storage_base::<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>::has_value(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                ArbitraryImpl<T>,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            vector<T, allocator<T>>,
            ArbitraryImpl<T>,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional_2<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >::validate_corpus_value::<T>(
            &raw mut valid,
            get_copy_2::<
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
                    optional_2<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional_2<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                3,
                920,
            >(&raw const (*(*this).this_).domains)
                as *const ContainerOfImplBase<
                    SequenceContainerOfImpl<
                        vector<T, allocator<T>>,
                        ArbitraryImpl<T>,
                        vector<T, allocator<T>>,
                        ContainerDictionary<vector<T, allocator<T>>>,
                        optional_2<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_move_base<
                                DictionaryEntry<vector<T, allocator<T>>>,
                                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                            >,
                        >,
                    >,
                    vector<T, allocator<T>>,
                    ArbitraryImpl<T>,
                    vector<T, allocator<T>>,
                    ContainerDictionary<vector<T, allocator<T>>>,
                    optional_2<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
            optional_2::<
                vector<T, allocator<T>>,
                __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
            >::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<
            variant<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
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
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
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
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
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
        >::emplace_in_place_index_t::<3, vector<T, allocator<T>>>(
            (*this).res,
            IN_PLACE_INDEX_3_STATIC.p(),
            optional_2::<
                vector<T, allocator<T>>,
                __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
            >::deref_move(&raw mut corpus_value),
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplFromValueClosure_2<T, U, V> {
    pub try_one_corpus: *const OneOfImplFromValueClosure<T, U, V>,
}

#[cfg(feature = "unittests")]
impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    OneOfImplFromValueClosure_2<
        OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
        T,
        optional_2<
            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
            __optional_move_base<
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                __optional_destruct_base<
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) where
        OneOfImplFromValueClosure<
            OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
            T,
            optional_2<
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                __optional_move_base<
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                    __optional_destruct_base<
                        variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                    >,
                >,
            >,
        >: Call + Call_2 + Call_3 + Call_4,
    {
        if !<OneOfImplFromValueClosure<
            OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
            T,
            optional_2<
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                __optional_move_base<
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                    __optional_destruct_base<
                        variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                    >,
                >,
            >,
        > as Call>::call((*this).try_one_corpus, i)
        {
            if !<OneOfImplFromValueClosure<
                OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
                T,
                optional_2<
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                    __optional_move_base<
                        variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                        __optional_destruct_base<
                            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                        >,
                    >,
                >,
            > as Call_2>::call((*this).try_one_corpus, i_2)
            {
                if !<OneOfImplFromValueClosure<
                    OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
                    T,
                    optional_2<
                        variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                        __optional_move_base<
                            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                            __optional_destruct_base<
                                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                            >,
                        >,
                    >,
                > as Call_3>::call((*this).try_one_corpus, i_3)
                {
                    <OneOfImplFromValueClosure<
                        OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
                        T,
                        optional_2<
                            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                            __optional_move_base<
                                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                                __optional_destruct_base<
                                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                                >,
                            >,
                        >,
                    > as Call_4>::call((*this).try_one_corpus, i_4);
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
        optional_2<variant<__traits<U, V, W>, X>, Y>,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) where
        OneOfImplFromValueClosure<
            OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
            T,
            optional_2<variant<__traits<U, V, W>, X>, Y>,
        >: Call_7 + Call_8 + Call_9,
    {
        if !<OneOfImplFromValueClosure<
            OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
            T,
            optional_2<variant<__traits<U, V, W>, X>, Y>,
        > as Call_7>::call((*this).try_one_corpus, i)
        {
            if !<OneOfImplFromValueClosure<
                OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
                T,
                optional_2<variant<__traits<U, V, W>, X>, Y>,
            > as Call_8>::call((*this).try_one_corpus, i_2)
            {
                <OneOfImplFromValueClosure<
                    OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
                    T,
                    optional_2<variant<__traits<U, V, W>, X>, Y>,
                > as Call_9>::call((*this).try_one_corpus, i_3);
            }
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy, V: Copy> OneOfImplFromValueClosure_2<T, U, V> {
    #[inline]
    pub unsafe fn call_2(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>)
    where
        OneOfImplFromValueClosure<T, U, V>: Call_5 + Call_6,
    {
        if !<OneOfImplFromValueClosure<T, U, V> as Call_5>::call((*this).try_one_corpus, i) {
            <OneOfImplFromValueClosure<T, U, V> as Call_6>::call((*this).try_one_corpus, i_2);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplValidateCorpusValueClosure<T, U> {
    pub this_: *const T,
    pub corpus_value: *const U,
}

#[cfg(feature = "unittests")]
impl OneOfImplValidateCorpusValueClosure<OneOfImplValue, VariantCopyableAny> {
    #[inline]
    pub unsafe fn call<const N: usize>(ret: *mut Status, this: *const Self, i: integral_constant<usize>)
    where
        *const TupleValueDomainDomain:
            template_utils::Get<*const Domain<Value>, N, Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>, 0>,
        AccessBase: GetAlt<CopyAssignmentCopyableAny, N, CopyableAny, *const __impl<CopyAssignmentCopyableAny>>,
    {
        let mut s = rt::room!(Status);
        Domain::<Value>::validate_corpus_value(
            &raw mut s,
            <*const TupleValueDomainDomain as template_utils::Get<
                *const Domain<Value>,
                N,
                Domain<Value>,
                Domain<Value>,
                Domain<Value>,
                Domain<Value>,
                0,
            >>::get(&raw const (*(*this).this_).domains),
            get::<VariantCopyableAny, CopyableAny, N>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(ret, &raw const s, string_view::of(c"Invalid value for OneOf() domain"));
    }
}

#[cfg(feature = "unittests")]
impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    OneOfImplValidateCorpusValueClosure<
        OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
        variant<__traits<U, V, W>, X>,
    >
{
    #[inline]
    pub unsafe fn call<Y: Copy, const N: usize>(ret: *mut Status, this: *const Self, i: integral_constant<usize>)
    where
        Inner2: ValidateCorpusValue<W, Y, (), (), (), ()>,
        variant<__traits<U, V, W>, X>: Index + ValuelessByException,
        __variant: GetAltVariant<variant<__traits<U, V, W>, X>, 2, W, *const variant<__traits<U, V, W>, X>>,
    {
        let mut s = rt::room!(Status);
        <Inner2 as ValidateCorpusValue<W, Y, (), (), (), ()>>::validate_corpus_value(
            &raw mut s,
            get_copy_2_3::<Inner0, Inner1, Inner2, N>(&raw const (*(*this).this_).domains),
            get::<variant<__traits<U, V, W>, X>, W, 2>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(ret, &raw const s, string_view::of(c"Invalid value for OneOf() domain"));
    }
}

#[cfg(feature = "unittests")]
impl OneOfImplValidateCorpusValueClosure<OneOfImplRecursionGroup, VariantVariant> {
    #[inline]
    pub unsafe fn call<const N: usize>(ret: *mut Status, this: *const Self, i: integral_constant<usize>)
    where
        *const TupleRecursionGroup: Get<AggregateOfImplSubType, N, AggregateOfImplSubType, AggregateOfImplSubType>,
        AccessBase: GetAlt<
                CopyAssignmentVariant,
                N,
                crate::test_::unittests::copies::lib::tuple::TupleVariant,
                *const __impl<CopyAssignmentVariant>,
            >,
    {
        let mut s = rt::room!(Status);
        AggregateOfImplSubType::validate_corpus_value_recursion_group(
            &raw mut s,
            <*const TupleRecursionGroup as Get<
                AggregateOfImplSubType,
                N,
                AggregateOfImplSubType,
                AggregateOfImplSubType,
            >>::get(&raw const (*(*this).this_).domains),
            get::<VariantVariant, crate::test_::unittests::copies::lib::tuple::TupleVariant, N>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(ret, &raw const s, string_view::of(c"Invalid value for OneOf() domain"));
    }
}

#[cfg(feature = "unittests")]
impl OneOfImplValidateCorpusValueClosureFlag {
    #[inline]
    pub unsafe fn call<const N: usize>(ret: *mut Status, this: *const Self, i: integral_constant<usize>)
    where
        *const TupleFlagBitFlagCombinationOfImpl:
            GetI32<BitFlagCombinationOfImpl, N, BitFlagCombinationOfImpl, BitFlagCombinationOfImpl>,
        AccessBase: GetAlt<__copy_assignment_2<__traits_2<Flag, Flag>, UnionFlag>, N, Flag, *const ImplFlag>,
    {
        let mut s = rt::room!(Status);
        BitFlagCombinationOfImpl::validate_corpus_value(
            &raw mut s,
            <*const TupleFlagBitFlagCombinationOfImpl as GetI32<
                BitFlagCombinationOfImpl,
                N,
                BitFlagCombinationOfImpl,
                BitFlagCombinationOfImpl,
            >>::get(&raw const (*(*this).this_).domains),
            *get_2::<__traits_2<Flag, Flag>, UnionFlag, Flag, N>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(ret, &raw const s, string_view::of(c"Invalid value for OneOf() domain"));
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
                optional_2<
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
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits_4<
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
    pub unsafe fn call_usize(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        let mut s = rt::room!(Status);
        <ElementOfImpl<vector<T, allocator<T>>>>::validate_corpus_value(
            &raw mut s,
            get_copy_0_4::<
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
                    optional_2<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
            >(&raw const (*(*this).this_).domains),
            *get::<
                variant<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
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
                ElementOfImplCorpusType,
                0,
            >((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(ret, &raw const s, string_view::of(c"Invalid value for OneOf() domain"));
    }

    #[inline]
    pub unsafe fn call<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, const N: usize, const M: usize>(
        ret: *mut Status,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
            vector<T, allocator<T>>,
            U,
            V,
            W,
            X,
        >: ValidateCorpusValueString<V, Y>,
        *const tuple_4<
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
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
        >: template_utils::Get<
                *const SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
                N,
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
                    optional_2<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                M,
            >,
        AccessBase: GetAlt<
                __copy_assignment<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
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
                *const __impl<
                    __copy_assignment<
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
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
    {
        let mut s = rt::room!(Status);
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
            vector<T, allocator<T>>,
            U,
            V,
            W,
            X,
        > as ValidateCorpusValueString<V, Y>>::validate_corpus_value(
            &raw mut s,
            <*const tuple_4<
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
                    optional_2<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
            > as template_utils::Get<
                *const SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
                N,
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
                    optional_2<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                M,
            >>::get(&raw const (*(*this).this_).domains)
                as *const ContainerOfImplBase<
                    SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
                    vector<T, allocator<T>>,
                    U,
                    V,
                    W,
                    X,
                >,
            get::<
                variant<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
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
                V,
                N,
            >((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(ret, &raw const s, string_view::of(c"Invalid value for OneOf() domain"));
    }
}

#[cfg(feature = "unittests")]
impl
    OneOfImplValidateCorpusValueClosure<
        OneOfImplConstructorOfClosure,
        variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
    >
{
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy, const N: usize>(
        ret: *mut Status,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V>: ValidateCorpusValue<U, (), (), (), (), ()>,
        *const TupleConstructorOfClosure:
            Get<MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V>, N, MapImplNumTypeVariant, MapImplNumType>,
        AccessBase: GetAlt<
                CopyAssignmentElementOfImplCorpusTypeTuple,
                N,
                U,
                *const __impl<CopyAssignmentElementOfImplCorpusTypeTuple>,
            >,
    {
        let mut s = rt::room!(Status);
        <MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V> as ValidateCorpusValue<U, (), (), (), (), ()>>::validate_corpus_value(&raw mut s, <*const TupleConstructorOfClosure as Get<MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V>, N, MapImplNumTypeVariant, MapImplNumType>>::get(&raw const (*(*this).this_).domains), get::<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, U, N>((*this).corpus_value));
        let _s = rt::guard(&raw mut s);
        prefix(ret, &raw const s, string_view::of(c"Invalid value for OneOf() domain"));
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplRecursionGroup as ConstructWithDomains<AggregateOfImplSubType, AggregateOfImplSubType>: construct(this: *mut Self, domains: *mut AggregateOfImplSubType, domains_2: *mut AggregateOfImplSubType) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFlag as ConstructWithDomainsFlag<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl>: construct(this: *mut Self, domains: *mut BitFlagCombinationOfImpl, domains_2: *mut BitFlagCombinationOfImpl) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplI32 as ConstructWithDomainsFlag<ElementOfImpl<i32>, ArbitraryImpl<i32>>: construct(this: *mut Self, domains: *mut ElementOfImpl<i32>, domains_2: *mut ArbitraryImpl<i32>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplConstructorOfClosure as ConstructWithDomains<MapImplNumTypeVariant, MapImplNumType>: construct(this: *mut Self, domains: *mut MapImplNumTypeVariant, domains_2: *mut MapImplNumType) = Self::construct);

#[cfg(feature = "unittests")]
impl<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, T: Copy>
    container_of_impl::Init<variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>, (), ()>
    for OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>
where
    __split_buffer<variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>>: rt::Destroy,
    optional_2<
        variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
        __optional_move_base<
            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
            __optional_destruct_base<variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>>,
        >,
    >: rt::Destroy,
    vector<T, allocator<T>>: rt::Destroy,
    VisitationBase: VisitAlt<
            __traits_4<U, V, W, X>,
            Y,
            DestroyClosure<__traits_4<U, V, W, X>>,
            *mut __dtor<__traits_4<U, V, W, X>, Y>,
        > + VisitAltAtCopyConstructor<
            __traits_4<U, V, W, X>,
            Y,
            GenericConstructClosure<__traits_4<U, V, W, X>, *const __copy_constructor<__traits_4<U, V, W, X>, Y>, Y>,
        > + VisitAltAt<
            __traits_4<U, V, W, X>,
            Y,
            GenericConstructClosure<__traits_4<U, V, W, X>, __move_constructor<__traits_4<U, V, W, X>, Y>, Y>,
        >,
    Y: Destroy + New,
    DomainBase<Self, T, variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>>:
        ReportBadSeedAndExit<T>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
    SwitchClosure<4, OneOfImplInitClosure<Self>>: CallWith3I<
        *const Option<
            unsafe fn(
                *mut variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                *mut OneOfImplInitClosure<Self>,
            ),
        >,
    >,
    OneOfImplFromValueClosure<
        Self,
        T,
        optional_2<
            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
            __optional_move_base<
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                __optional_destruct_base<
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                >,
            >,
        >,
    >: Call + Call_2 + Call_3 + Call_4,
    SwitchClosure<
        4,
        OneOfImplValidateCorpusValueClosure<
            Self,
            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
        >,
    >: CallWith3I<
        *const Option<
            unsafe fn(
                *mut Status,
                *mut OneOfImplValidateCorpusValueClosure<
                    Self,
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                >,
            ),
        >,
    >,
{
    #[inline(always)]
    unsafe fn init(
        ret: *mut variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
        this: *mut Self,
        prng: BitGenRef,
    ) {
        OneOfImpl::<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>::init(ret, this, prng)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap> as container_of_impl::Init<variant<TraitsString, CopyConstructorStringTuple>, (), ()>: init(ret: *mut variant<TraitsString, CopyConstructorStringTuple>, this: *mut Self, prng: BitGenRef) = <OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>>::init);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplRecursionGroup as container_of_impl::Init<VariantVariant, (), ()>: init(ret: *mut VariantVariant, this: *mut Self, prng: BitGenRef) = Self::init);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFlag as aggregate_of_impl::Init<variant_2<__traits_2<Flag, Flag>, UnionFlag>>: init(this: *mut Self, prng: BitGenRef) -> variant_2<__traits_2<Flag, Flag>, UnionFlag> = Self::init);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplI32 as aggregate_of_impl::Init<variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>>: init(this: *mut Self, prng: BitGenRef) -> variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32> = Self::init);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplU32 as aggregate_of_impl::Init<variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>>: init(this: *mut Self, prng: BitGenRef) -> variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32> = Self::init);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplExtMulPairwiseTreeClosure as aggregate_of_impl::Init<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>: init(this: *mut Self, prng: BitGenRef) -> variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType> = Self::init);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplI8 as aggregate_of_impl::Init<variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>: init(this: *mut Self, prng: BitGenRef) -> variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8> = Self::init);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplConstructorOfClosure as aggregate_of_impl::Init<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>>: init(this: *mut Self, prng: BitGenRef) -> variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple> = Self::init);

#[cfg(feature = "unittests")]
pub type OneOfImplInitClosureValue =
    OneOfImplInitClosure<OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>>;

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplInitClosure<OneOfImplValue> as meta::Call_9<VariantCopyableAny, (), (), (), (), 0, 0, ()>: call(ret: *mut VariantCopyableAny, this: *const Self, i: integral_constant<usize>) = OneOfImplInitClosure::<OneOfImplValue>::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplInitClosureValue as meta::Call_8<variant<TraitsString, CopyConstructorStringTuple>, (), 0, ()>: call(ret: *mut variant<TraitsString, CopyConstructorStringTuple>, this: *const Self, i: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplInitClosure<OneOfImplRecursionGroup> as meta::Call_5<VariantVariant, 0, (), (), ()>: call(ret: *mut VariantVariant, this: *const Self, i: integral_constant<usize>) = OneOfImplInitClosure::<OneOfImplRecursionGroup>::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplInitClosure<OneOfImplFlag> as meta::Call_3<variant_2<__traits_2<Flag, Flag>, UnionFlag>, (), (), 0>: call(this: *const Self, i: integral_constant<usize>) -> variant_2<__traits_2<Flag, Flag>, UnionFlag> = OneOfImplInitClosure::<OneOfImplFlag>::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplInitClosure<OneOfImplI32> as meta::Call_3<variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>, (), (), 0>: call(this: *const Self, i: integral_constant<usize>) -> variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32> = OneOfImplInitClosure::<OneOfImplI32>::call);

#[cfg(feature = "unittests")]
impl<T: Copy>
    meta::Call_9<
        variant<
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits_4<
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
        (),
        (),
        (),
        (),
        0,
        0,
        (),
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
                optional_2<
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
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut variant<
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits_4<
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
        this: *const Self,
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
                    optional_2<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_move_base<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                        >,
                    >,
                >,
                vector<T, allocator<T>>,
            >,
        >::call(ret, this, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplInitClosure<OneOfImplU32> as meta::Call_3<variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>, (), (), 0>: call(this: *const Self, i: integral_constant<usize>) -> variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32> = OneOfImplInitClosure::<OneOfImplU32>::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplInitClosure<OneOfImplExtMulPairwiseTreeClosure> as Call_10<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>, false>: call(this: *const Self, i: integral_constant<usize>) -> variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType> = OneOfImplInitClosure::<OneOfImplExtMulPairwiseTreeClosure>::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplInitClosure<OneOfImplI8> as meta::Call_3<variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>, (), (), 0>: call(this: *const Self, i: integral_constant<usize>) -> variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8> = OneOfImplInitClosure::<OneOfImplI8>::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplInitClosure<OneOfImplConstructorOfClosure> as meta::Call_3<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, (), (), 0>: call(this: *const Self, i: integral_constant<usize>) -> variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple> = OneOfImplInitClosure::<OneOfImplConstructorOfClosure>::call);

pub trait Index: Sized {
    unsafe fn index(this: *const Self) -> usize;
}

#[cfg(feature = "unittests")]
impl<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, T: Copy>
    Mutate<variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>, (), (), (), (), false>
    for OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>
where
    SwitchClosure<
        4,
        OneOfImplMutateClosure_2<Self, variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>>,
    >: CallWith3I<
        *const Option<
            unsafe fn(
                *mut OneOfImplMutateClosure_2<
                    Self,
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                >,
            ),
        >,
    >,
    SwitchClosure<
        4,
        OneOfImplMutateClosure<Self, variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>>,
    >: CallWith3I<
        *const Option<
            unsafe fn(
                *mut OneOfImplMutateClosure<
                    Self,
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                >,
            ),
        >,
    >,
{
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        OneOfImpl::<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>::mutate(this, val, prng, metadata, only_shrink)
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, V: Copy, W: Copy, X: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy>
    Mutate<variant<__traits<U, V, W>, X>, (), (), (), (), false>
    for OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>
where
    variant<__traits<U, V, W>, X>: Index,
    SwitchClosure<3, OneOfImplMutateClosure_2<Self, variant<__traits<U, V, W>, X>>>:
        CallWith2I<*const Option<unsafe fn(*mut OneOfImplMutateClosure_2<Self, variant<__traits<U, V, W>, X>>)>>,
    SwitchClosure<3, OneOfImplMutateClosure<Self, variant<__traits<U, V, W>, X>>>:
        CallWith2I<*const Option<unsafe fn(*mut OneOfImplMutateClosure<Self, variant<__traits<U, V, W>, X>>)>>,
{
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut variant<__traits<U, V, W>, X>,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        OneOfImplMapImpl::<Inner0, Inner1, Inner2, T, U, V, W, X>::mutate(this, val, prng, metadata, only_shrink)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplRecursionGroup as Mutate<VariantVariant, (), (), (), (), false>: mutate(this: *mut Self, val: *mut VariantVariant, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFlag as Mutate<variant_2<__traits_2<Flag, Flag>, UnionFlag>, (), (), (), (), false>: mutate(this: *mut Self, val: *mut variant_2<__traits_2<Flag, Flag>, UnionFlag>, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplI32 as Mutate<variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>, (), (), (), (), false>: mutate(this: *mut Self, val: *mut variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplU32 as Mutate<variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>, (), (), (), (), false>: mutate(this: *mut Self, val: *mut variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplI8 as Mutate<variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>, (), (), (), (), false>: mutate(this: *mut Self, val: *mut variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplConstructorOfClosure as Mutate<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, (), (), (), (), false>: mutate(this: *mut Self, val: *mut variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);

#[cfg(feature = "unittests")]
pub type OneOfImplMutateClosureI32 = OneOfImplMutateClosure_2<
    OneOfImplI32,
    variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
>;

#[cfg(feature = "unittests")]
pub type OneOfImplMutateClosureFlag =
    OneOfImplMutateClosure_2<OneOfImplFlag, variant_2<__traits_2<Flag, Flag>, UnionFlag>>;

#[cfg(feature = "unittests")]
pub type OneOfImplMutateClosureValue = OneOfImplMutateClosure_2<
    OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>,
    variant<TraitsString, CopyConstructorStringTuple>,
>;

#[cfg(feature = "unittests")]
pub type OneOfImplMutateClosureI8 =
    OneOfImplMutateClosure_2<OneOfImplI8, variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type OneOfImplMutateClosureU32 = OneOfImplMutateClosure_2<
    OneOfImplU32,
    variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

#[cfg(feature = "unittests")]
pub trait GetRecursionGroup<const IP: usize>: Sized {
    unsafe fn get(__t: *mut TupleRecursionGroup) -> *mut AggregateOfImplSubType;
}

#[cfg(feature = "unittests")]
pub trait GetFlag<const IP: usize>: Sized {
    unsafe fn get(__t: *mut TupleFlagBitFlagCombinationOfImpl) -> *mut BitFlagCombinationOfImpl;
}

#[cfg(not(feature = "libv8.so"))]
pub trait GetU32<T, const IP: usize>: Sized {
    unsafe fn get(__t: Self) -> *mut T;
}

#[cfg(feature = "unittests")]
pub trait GetI8<T, const IP: usize>: Sized {
    unsafe fn get(__t: *mut TupleI8InRangeImpl) -> *mut T;
}

#[cfg(feature = "unittests")]
pub trait GetConstructorOfClosure<T, U, V, const IP: usize>: Sized {
    unsafe fn get(
        __t: *mut TupleConstructorOfClosure,
    ) -> *mut MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V>;
}

pub trait Emplace<T, const IP: usize>: Sized {
    unsafe fn emplace(this: *mut Self, __args: *mut T) -> *mut T;
}

#[cfg(feature = "unittests")]
pub trait EmplaceElementOfImplCorpusType<_Args0, const IP: usize>: Sized {
    unsafe fn emplace(
        this: *mut variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
        __args: *mut _Args0,
    ) -> *mut _Args0;
}

#[cfg(feature = "unittests")]
impl<const N: usize> meta::Call_7<(), (), (), N, 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), ()>
    for OneOfImplMutateClosure_2<OneOfImplValue, VariantCopyableAny>
where
    *mut TupleValueDomainDomain:
        template_utils::Get<*mut Domain<Value>, N, Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>, 0>,
    AssignmentCopyableAny: crate::lib::variant::Emplace<CopyableAny, N, ()>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        OneOfImplMutateClosure_2::<OneOfImplValue, VariantCopyableAny>::call::<N>(this, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplMutateClosureValue as meta::Call_6<(), (), (), (), 0, (), (), (), 0>: call(this: *const Self, i: integral_constant<usize>) = Self::call);

#[cfg(feature = "unittests")]
impl<const N: usize>
    meta::Call_4<(), (), (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), N>
    for OneOfImplMutateClosure_2<OneOfImplRecursionGroup, VariantVariant>
where
    *mut TupleRecursionGroup: GetRecursionGroup<N>,
    VariantVariant: Emplace<crate::test_::unittests::copies::lib::tuple::TupleVariant, N>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        OneOfImplMutateClosure_2::<OneOfImplRecursionGroup, VariantVariant>::call::<N>(this, i)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize>
    meta::Call_4<(), (), (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), N>
    for OneOfImplMutateClosureFlag
where
    *mut TupleFlagBitFlagCombinationOfImpl: GetFlag<N>,
    AssignmentFlag: EmplaceI8<Flag, N, Flag, ()>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) { OneOfImplMutateClosureFlag::call::<N>(this, i) }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: usize, U: Copy>
    meta::Call_4<T, U, (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), N>
    for OneOfImplMutateClosureI32
where
    *mut TupleElementOfImplArbitraryImpl<ElementOfImpl<i32>, ArbitraryImpl<i32>>:
        aggregate_of_impl::Get<*mut T, N, ElementOfImpl<i32>, ArbitraryImpl<i32>>,
    AssignmentI32: EmplaceI8<U, N, U, ()>,
    T: aggregate_of_impl::Init<U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        OneOfImplMutateClosureI32::call::<T, N, U>(this, i)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const N: usize, const M: usize>
    meta::Call_7<U, V, W, N, M, X, (), (), (), (), (), (), (), (), (), (), (), (), (), (), ()>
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
                optional_2<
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
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits_4<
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
    *mut tuple_4<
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
            optional_2<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >,
    >: template_utils::Get<
            *mut SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
            N,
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
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            M,
        >,
    variant<
        __traits_4<
            ElementOfImplCorpusType,
            list<TupleI8Variant, allocator<TupleI8Variant>>,
            list<TupleI8, allocator<TupleI8>>,
            vector<T, allocator<T>>,
        >,
        __copy_constructor<
            __traits_4<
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
    SequenceContainerOfImplBase<vector<T, allocator<T>>, U, V, W, X>: Init<V>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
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
                    optional_2<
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
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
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
        >::call::<U, V, W, X, N, M>(this, i)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: usize, U: Copy>
    meta::Call_4<T, U, (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), N>
    for OneOfImplMutateClosureU32
where
    *mut TupleElementOfImplU32<ElementOfImpl<u32>>: GetU32<T, N>,
    AssignmentU32ElementOfImplCorpusType: EmplaceI8<U, N, U, ()>,
    T: aggregate_of_impl::Init<U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        OneOfImplMutateClosureU32::call::<T, N, U>(this, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplMutateClosure_2<OneOfImplExtMulPairwiseTreeClosure, variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>> as meta::Call_6<(), (), (), (), 0, (), (), (), 0>: call(this: *const Self, i: integral_constant<usize>) = OneOfImplMutateClosure_2::<OneOfImplExtMulPairwiseTreeClosure, variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>::call);

#[cfg(feature = "unittests")]
impl<T: Copy, const N: usize, U: Copy, V: Copy>
    meta::Call_4<T, U, V, (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), N>
    for OneOfImplMutateClosureI8
where
    *mut TupleI8InRangeImpl: GetI8<T, N>,
    AssignmentElementOfImplCorpusType: EmplaceI8<U, N, U, V>,
    T: aggregate_of_impl::Init<U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        OneOfImplMutateClosureI8::call::<T, N, U, V>(this, i)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, const N: usize>
    meta::Call_4<T, U, V, (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), N>
    for OneOfImplMutateClosure_2<
        OneOfImplConstructorOfClosure,
        variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
    >
where
    *mut TupleConstructorOfClosure: GetConstructorOfClosure<T, U, V, N>,
    variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>: EmplaceElementOfImplCorpusType<U, N>,
    MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V>: aggregate_of_impl::Init<U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        OneOfImplMutateClosure_2::<
            OneOfImplConstructorOfClosure,
            variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
        >::call::<T, U, V, N>(this, i)
    }
}

#[cfg(feature = "unittests")]
pub type OneOfImplMutateClosureI32_2 = OneOfImplMutateClosure<
    OneOfImplI32,
    variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
>;

#[cfg(feature = "unittests")]
pub type OneOfImplMutateClosureFlag_2 =
    OneOfImplMutateClosure<OneOfImplFlag, variant_2<__traits_2<Flag, Flag>, UnionFlag>>;

#[cfg(feature = "unittests")]
pub type OneOfImplMutateClosureValue_2 = OneOfImplMutateClosure<
    OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>,
    variant<TraitsString, CopyConstructorStringTuple>,
>;

#[cfg(feature = "unittests")]
pub type OneOfImplMutateClosureI8_2 =
    OneOfImplMutateClosure<OneOfImplI8, variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type OneOfImplMutateClosureU32_2 = OneOfImplMutateClosure<
    OneOfImplU32,
    variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

#[cfg(feature = "unittests")]
impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    meta::Call_7<(), (), (), 0, 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), ()>
    for OneOfImplMutateClosure<
        OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
        variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
    >
where
    *mut tuple_4<Inner0, Inner1, Inner2, Inner3>:
        template_utils::Get<*mut Inner0, 0, Inner0, Inner1, Inner2, Inner3, 0>,
    Inner0: Mutate<U, (), (), (), (), false>,
    AccessUnion: GetAltUnionMut<Y, 0, U, *mut Y>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        OneOfImplMutateClosure::<
            OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
        >::call(this, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplMutateClosureValue_2 as meta::Call_6<(), (), (), (), 0, (), (), (), 0>: call(this: *const Self, i: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplMutateClosure<OneOfImplRecursionGroup, VariantVariant> as meta::Call_4<(), (), (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0>: call(this: *const Self, i: integral_constant<usize>) = OneOfImplMutateClosure::<OneOfImplRecursionGroup, VariantVariant>::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplMutateClosureFlag_2 as meta::Call_4<(), (), (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0>: call(this: *const Self, i: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplMutateClosureI32_2 as meta::Call_4<(), (), (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0>: call(this: *const Self, i: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplMutateClosureU32_2 as meta::Call_4<(), (), (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0>: call(this: *const Self, i: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplMutateClosure<OneOfImplExtMulPairwiseTreeClosure, variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>> as meta::Call_6<(), (), (), (), 0, (), (), (), 0>: call(this: *const Self, i: integral_constant<usize>) = OneOfImplMutateClosure::<OneOfImplExtMulPairwiseTreeClosure, variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplMutateClosureI8_2 as meta::Call_4<(), (), (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0>: call(this: *const Self, i: integral_constant<usize>) = Self::call);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, const N: usize>
    meta::Call_4<T, U, V, (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), N>
    for OneOfImplMutateClosure<OneOfImplConstructorOfClosure, variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>>
where
    *mut TupleConstructorOfClosure: GetConstructorOfClosure<T, U, V, N>,
    MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V>: Mutate<U, (), (), (), (), false>,
    __variant: GetAltDuration<
            variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
            N,
            U,
            *mut variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
            (),
            (),
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        OneOfImplMutateClosure::<OneOfImplConstructorOfClosure, variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>>::call::<T, U, V, N>(this, i)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy>
    aggregate_of_impl::GetValue<T, variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>, ()>
    for OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>
where
    SwitchClosure<
        4,
        OneOfImplGetValueClosure<Self, variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>>,
    >: CallWith3I<
        *const Option<
            unsafe fn(
                *mut T,
                *mut OneOfImplGetValueClosure<
                    Self,
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                >,
            ),
        >,
    >,
{
    #[inline(always)]
    unsafe fn get_value(
        ret: *mut T,
        this: *const Self,
        v: *const variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
    ) {
        OneOfImpl::<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>::get_value(ret, this, v)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap> as aggregate_of_impl::GetValue<Value, variant<TraitsString, CopyConstructorStringTuple>, ()>: get_value(ret: *mut Value, this: *const Self, v: *const variant<TraitsString, CopyConstructorStringTuple>) = <OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>>::get_value);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplRecursionGroup as aggregate_of_impl::GetValue<RecursionGroup, VariantVariant, ()>: get_value(ret: *mut RecursionGroup, this: *const Self, v: *const VariantVariant) = Self::get_value);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFlag as container_of_impl::GetValue<variant_2<__traits_2<Flag, Flag>, UnionFlag>, Flag, ()>: get_value(this: *const Self, v: *const variant_2<__traits_2<Flag, Flag>, UnionFlag>) -> Flag = Self::get_value);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplI32 as container_of_impl::GetValue<variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>, i32, ()>: get_value(this: *const Self, v: *const variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>) -> i32 = Self::get_value);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplU32 as container_of_impl::GetValue<variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>, u32, ()>: get_value(this: *const Self, v: *const variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>) -> u32 = Self::get_value);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplExtMulPairwiseTreeClosure as container_of_impl::GetValue<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>, FuzzExtMulPairwiseTree, ()>: get_value(this: *const Self, v: *const variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>) -> FuzzExtMulPairwiseTree = Self::get_value);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplI8 as container_of_impl::GetValue<variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>, i8, ()>: get_value(this: *const Self, v: *const variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>) -> i8 = Self::get_value);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplConstructorOfClosure as container_of_impl::GetValue<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, ValType, ()>: get_value(this: *const Self, v: *const variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>) -> ValType = Self::get_value);

#[cfg(feature = "unittests")]
pub type OneOfImplGetValueClosureI32 = OneOfImplGetValueClosure<
    OneOfImplI32,
    variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
>;

#[cfg(feature = "unittests")]
pub type OneOfImplGetValueClosureFlag =
    OneOfImplGetValueClosure<OneOfImplFlag, variant_2<__traits_2<Flag, Flag>, UnionFlag>>;

#[cfg(feature = "unittests")]
pub type OneOfImplGetValueClosureValue = OneOfImplGetValueClosure<
    OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>,
    variant<TraitsString, CopyConstructorStringTuple>,
>;

#[cfg(feature = "unittests")]
pub type OneOfImplGetValueClosureI8 =
    OneOfImplGetValueClosure<OneOfImplI8, variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type OneOfImplGetValueClosureU32 = OneOfImplGetValueClosure<
    OneOfImplU32,
    variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

#[cfg(not(feature = "libv8.so"))]
pub trait Get<T, const IP: usize, _Tp0, _Tp1>: Sized {
    unsafe fn get(__t: Self) -> *const T;
}

#[cfg(feature = "unittests")]
impl<const N: usize> meta::Call_9<Value, (), (), (), (), N, 0, ()>
    for OneOfImplGetValueClosure<OneOfImplValue, VariantCopyableAny>
where
    *const TupleValueDomainDomain:
        template_utils::Get<*const Domain<Value>, N, Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>, 0>,
    AccessBase: GetAlt<CopyAssignmentCopyableAny, N, CopyableAny, *const __impl<CopyAssignmentCopyableAny>>,
{
    #[inline(always)]
    unsafe fn call(ret: *mut Value, this: *const Self, i: integral_constant<usize>) {
        OneOfImplGetValueClosure::<OneOfImplValue, VariantCopyableAny>::call::<N>(ret, this, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplGetValueClosureValue as meta::Call_8<Value, (), 0, ()>: call(ret: *mut Value, this: *const Self, i: integral_constant<usize>) = Self::call);

#[cfg(feature = "unittests")]
impl<const N: usize> meta::Call_5<RecursionGroup, N, (), (), ()>
    for OneOfImplGetValueClosure<OneOfImplRecursionGroup, VariantVariant>
where
    *const TupleRecursionGroup: Get<AggregateOfImplSubType, N, AggregateOfImplSubType, AggregateOfImplSubType>,
    AccessBase: GetAlt<
            CopyAssignmentVariant,
            N,
            crate::test_::unittests::copies::lib::tuple::TupleVariant,
            *const __impl<CopyAssignmentVariant>,
        >,
{
    #[inline(always)]
    unsafe fn call(ret: *mut RecursionGroup, this: *const Self, i: integral_constant<usize>) {
        OneOfImplGetValueClosure::<OneOfImplRecursionGroup, VariantVariant>::call::<N>(ret, this, i)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> meta::Call_3<Flag, (), (), N> for OneOfImplGetValueClosureFlag
where
    *const TupleFlagBitFlagCombinationOfImpl:
        GetI32<BitFlagCombinationOfImpl, N, BitFlagCombinationOfImpl, BitFlagCombinationOfImpl>,
    AccessBase: GetAlt<__copy_assignment_2<__traits_2<Flag, Flag>, UnionFlag>, N, Flag, *const ImplFlag>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> Flag {
        OneOfImplGetValueClosureFlag::call::<N>(this, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplGetValueClosureI32 as meta::Call_3<i32, (), (), 0>: call(this: *const Self, i: integral_constant<usize>) -> i32 = Self::call);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const N: usize, const M: usize>
    meta::Call_9<vector<T, allocator<T>>, U, V, W, X, N, M, ()>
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
                optional_2<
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
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits_4<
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
    *const tuple_4<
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
            optional_2<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >,
    >: template_utils::Get<
            *const SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
            N,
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
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            M,
        >,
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
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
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
            *const __impl<
                __copy_assignment<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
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
{
    #[inline(always)]
    unsafe fn call(ret: *mut vector<T, allocator<T>>, this: *const Self, i: integral_constant<usize>) {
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
                    optional_2<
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
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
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
        >::call::<U, V, W, X, N, M>(ret, this, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplGetValueClosureU32 as meta::Call_3<u32, (), (), 0>: call(this: *const Self, i: integral_constant<usize>) -> u32 = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplGetValueClosure<OneOfImplExtMulPairwiseTreeClosure, variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>> as Call_10<FuzzExtMulPairwiseTree, false>: call(this: *const Self, i: integral_constant<usize>) -> FuzzExtMulPairwiseTree = OneOfImplGetValueClosure::<OneOfImplExtMulPairwiseTreeClosure, variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplGetValueClosureI8 as meta::Call_3<i8, (), (), 0>: call(this: *const Self, i: integral_constant<usize>) -> i8 = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplGetValueClosure<OneOfImplConstructorOfClosure, variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>> as meta::Call_3<ValType, (), (), 0>: call(this: *const Self, i: integral_constant<usize>) -> ValType = OneOfImplGetValueClosure::<OneOfImplConstructorOfClosure, variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>>::call);

#[cfg(feature = "unittests")]
impl<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, T: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy>
    FromValue<variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>, T, (), (), (), (), ()>
    for OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>
where
    optional_2<
        variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
        __optional_move_base<
            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
            __optional_destruct_base<variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>>,
        >,
    >: rt::Destroy,
    OneOfImplFromValueClosure<
        Self,
        T,
        optional_2<
            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
            __optional_move_base<
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                __optional_destruct_base<
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                >,
            >,
        >,
    >: Call + Call_2 + Call_3 + Call_4,
{
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<
            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
            __optional_move_base<
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                __optional_destruct_base<
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                >,
            >,
        >,
        this: *const Self,
        v: *const T,
    ) {
        OneOfImpl::<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>::from_value(ret, this, v)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap> as FromValue<variant<TraitsString, CopyConstructorStringTuple>, Value, (), (), (), (), ()>: from_value(ret: *mut optional_2<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>, this: *const Self, v: *const Value) = <OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>>::from_value);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplRecursionGroup as FromValue<VariantVariant, RecursionGroup, (), (), (), (), ()>: from_value(ret: *mut OptionalList, this: *const Self, v: *const RecursionGroup) = Self::from_value);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplI32 as FromValueI32<i32, ElementOfImplCorpusType, i32, UnionElementOfImplCorpusTypeI32>: from_value(this: *const Self, v: *const i32) -> OptionalElementOfImplCorpusTypeVariantI32 = Self::from_value);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplU32 as FromValueI32<u32, ElementOfImplCorpusType, u32, UnionElementOfImplCorpusTypeU32>: from_value(this: *const Self, v: *const u32) -> OptionalElementOfImplCorpusTypeVariantU32 = Self::from_value);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplExtMulPairwiseTreeClosure as FromValueValue<FuzzExtMulPairwiseTree, optional_2<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType>, (), ()>: from_value(this: *const Self, v: *const FuzzExtMulPairwiseTree) -> optional_2<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>, OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType> = Self::from_value);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplI8 as FromValueI32<i8, i8, ElementOfImplCorpusType, UnionI8>: from_value(this: *const Self, v: *const i8) -> OptionalI8Variant = Self::from_value);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplConstructorOfClosure as FromValueValue<ValType, optional_2<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, OptionalMoveBaseElementOfImplCorpusTypeVariantVariant>, (), ()>: from_value(this: *const Self, v: *const ValType) -> optional_2<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, OptionalMoveBaseElementOfImplCorpusTypeVariantVariant> = Self::from_value);

#[cfg(feature = "unittests")]
pub type OneOfImplFromValueClosureU16 =
    OneOfImplFromValueClosure<OneOfImplU16, vector<u16, allocator<u16>>, OptionalElementOfImplCorpusTypeVariantI8U16>;

#[cfg(feature = "unittests")]
pub type OneOfImplFromValueClosureFuzzExtMulPairwiseTree = OneOfImplFromValueClosure<
    OneOfImplExtMulPairwiseTreeClosure,
    FuzzExtMulPairwiseTree,
    optional_2<
        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
        OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    >,
>;

#[cfg(feature = "unittests")]
pub type OneOfImplFromValueClosureValue = OneOfImplFromValueClosure<
    OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>,
    Value,
    optional_2<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>,
>;

#[cfg(feature = "unittests")]
pub type OneOfImplFromValueClosureU8 =
    OneOfImplFromValueClosure<OneOfImplU8, vector<u8, allocator<u8>>, OptionalElementOfImplCorpusTypeVariantI8U8>;

#[cfg(feature = "unittests")]
pub type OneOfImplFromValueClosureConstructorOfClosure = OneOfImplFromValueClosure<
    OneOfImplConstructorOfClosure,
    ValType,
    optional_2<
        variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
        OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
    >,
>;

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosure<OneOfImplValue, Value, OptionalCopyableAnyVariant> as Call: call(this: *const Self, i: integral_constant<usize>) -> bool = OneOfImplFromValueClosure::<OneOfImplValue, Value, OptionalCopyableAnyVariant>::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosure<OneOfImplValue, Value, OptionalCopyableAnyVariant> as Call_2: call(this: *const Self, i: integral_constant<usize>) -> bool = OneOfImplFromValueClosure::<OneOfImplValue, Value, OptionalCopyableAnyVariant>::call_value);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosure<OneOfImplValue, Value, OptionalCopyableAnyVariant> as Call_3: call(this: *const Self, i: integral_constant<usize>) -> bool = OneOfImplFromValueClosure::<OneOfImplValue, Value, OptionalCopyableAnyVariant>::call_value_2);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosure<OneOfImplValue, Value, OptionalCopyableAnyVariant> as Call_4: call(this: *const Self, i: integral_constant<usize>) -> bool = OneOfImplFromValueClosure::<OneOfImplValue, Value, OptionalCopyableAnyVariant>::call_value_3);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosureValue as Call_7: call(this: *const Self, i: integral_constant<usize>) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosureValue as Call_8: call(this: *const Self, i: integral_constant<usize>) -> bool = Self::call_fn);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosureValue as Call_9: call(this: *const Self, i: integral_constant<usize>) -> bool = Self::call_fn_2);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosure<OneOfImplRecursionGroup, RecursionGroup, OptionalList> as Call_5: call(this: *const Self, i: integral_constant<usize>) -> bool = OneOfImplFromValueClosure::<OneOfImplRecursionGroup, RecursionGroup, OptionalList>::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosure<OneOfImplRecursionGroup, RecursionGroup, OptionalList> as Call_6: call(this: *const Self, i: integral_constant<usize>) -> bool = OneOfImplFromValueClosure::<OneOfImplRecursionGroup, RecursionGroup, OptionalList>::call_recursion_group);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosure<OneOfImplFlag, Flag, OptionalFlag> as Call_5: call(this: *const Self, i: integral_constant<usize>) -> bool = OneOfImplFromValueClosure::<OneOfImplFlag, Flag, OptionalFlag>::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosure<OneOfImplFlag, Flag, OptionalFlag> as Call_6: call(this: *const Self, i: integral_constant<usize>) -> bool = OneOfImplFromValueClosure::<OneOfImplFlag, Flag, OptionalFlag>::call_flag);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosure<OneOfImplI32, i32, OptionalElementOfImplCorpusTypeVariantI32> as Call_5: call(this: *const Self, i: integral_constant<usize>) -> bool = OneOfImplFromValueClosure::<OneOfImplI32, i32, OptionalElementOfImplCorpusTypeVariantI32>::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosure<OneOfImplI32, i32, OptionalElementOfImplCorpusTypeVariantI32> as Call_6: call(this: *const Self, i: integral_constant<usize>) -> bool = OneOfImplFromValueClosure::<OneOfImplI32, i32, OptionalElementOfImplCorpusTypeVariantI32>::call_i32);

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
                optional_2<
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
        optional_2<
            variant<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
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
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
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
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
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
            __traits_4<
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
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
            >,
            *mut __dtor<
                __traits_4<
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
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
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
                    optional_2<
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
            optional_2<
                variant<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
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
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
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
                            __traits_4<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits_4<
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
        >::call(this, i)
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
                optional_2<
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
        optional_2<
            variant<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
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
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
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
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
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
    >: ValidateCorpusValue<TupleI8Variant, (), (), (), (), ()>,
    VisitationBase: VisitAlt<
            __traits_4<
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
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
            >,
            *mut __dtor<
                __traits_4<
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
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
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
                    optional_2<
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
            optional_2<
                variant<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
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
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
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
                            __traits_4<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits_4<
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
        >::call_2(this, i)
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
                optional_2<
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
        optional_2<
            variant<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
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
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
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
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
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
    >: ValidateCorpusValue<TupleI8, (), (), (), (), ()>,
    VisitationBase: VisitAlt<
            __traits_4<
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
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
            >,
            *mut __dtor<
                __traits_4<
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
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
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
                    optional_2<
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
            optional_2<
                variant<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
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
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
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
                            __traits_4<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits_4<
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
        >::call_3(this, i)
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
                optional_2<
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
        optional_2<
            variant<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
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
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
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
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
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
    optional_2<
        vector<T, allocator<T>>,
        __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
    >: rt::Destroy,
    ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            ArbitraryImpl<T>,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional_2<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >,
        vector<T, allocator<T>>,
        ArbitraryImpl<T>,
        vector<T, allocator<T>>,
        ContainerDictionary<vector<T, allocator<T>>>,
        optional_2<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >,
    >: FromValueWithValue<vector<T, allocator<T>>>,
    VisitationBase: VisitAlt<
            __traits_4<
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
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
            >,
            *mut __dtor<
                __traits_4<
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
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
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
                    optional_2<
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
            optional_2<
                variant<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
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
                        __traits_4<
                            ElementOfImplCorpusType,
                            list<TupleI8Variant, allocator<TupleI8Variant>>,
                            list<TupleI8, allocator<TupleI8>>,
                            vector<T, allocator<T>>,
                        >,
                        __copy_constructor<
                            __traits_4<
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
                            __traits_4<
                                ElementOfImplCorpusType,
                                list<TupleI8Variant, allocator<TupleI8Variant>>,
                                list<TupleI8, allocator<TupleI8>>,
                                vector<T, allocator<T>>,
                            >,
                            __copy_constructor<
                                __traits_4<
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
        >::call_4(this, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosure<OneOfImplU32, u32, OptionalElementOfImplCorpusTypeVariantU32> as Call_5: call(this: *const Self, i: integral_constant<usize>) -> bool = OneOfImplFromValueClosure::<OneOfImplU32, u32, OptionalElementOfImplCorpusTypeVariantU32>::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosure<OneOfImplU32, u32, OptionalElementOfImplCorpusTypeVariantU32> as Call_6: call(this: *const Self, i: integral_constant<usize>) -> bool = OneOfImplFromValueClosure::<OneOfImplU32, u32, OptionalElementOfImplCorpusTypeVariantU32>::call_u32);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosureFuzzExtMulPairwiseTree as Call_7: call(this: *const Self, i: integral_constant<usize>) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosureFuzzExtMulPairwiseTree as Call_8: call(this: *const Self, i: integral_constant<usize>) -> bool = Self::call_fuzz_ext_mul_pairwise_tree);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosureFuzzExtMulPairwiseTree as Call_9: call(this: *const Self, i: integral_constant<usize>) -> bool = Self::call_fuzz_ext_mul_pairwise_tree_2);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosure<OneOfImplI8, i8, OptionalI8Variant> as Call_5: call(this: *const Self, i: integral_constant<usize>) -> bool = OneOfImplFromValueClosure::<OneOfImplI8, i8, OptionalI8Variant>::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosure<OneOfImplI8, i8, OptionalI8Variant> as Call_6: call(this: *const Self, i: integral_constant<usize>) -> bool = OneOfImplFromValueClosure::<OneOfImplI8, i8, OptionalI8Variant>::call_i8);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosureConstructorOfClosure as Call_5: call(this: *const Self, i: integral_constant<usize>) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFromValueClosureConstructorOfClosure as Call_6: call(this: *const Self, i: integral_constant<usize>) -> bool = Self::call_constructor_of_closure);

pub trait Call: Sized {
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool;
}

pub trait Call_2: Sized {
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool;
}

pub trait Call_3: Sized {
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool;
}

pub trait Call_4: Sized {
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool;
}

pub trait Call_7: Sized {
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool;
}

pub trait Call_8: Sized {
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool;
}

pub trait Call_9: Sized {
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool;
}

pub trait Call_5: Sized {
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool;
}

pub trait Call_6: Sized {
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool;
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
    optional_2<
        variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
        OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    >,
>;

#[cfg(feature = "unittests")]
pub type OneOfImplFromValueClosureConstructorOfClosure_2 = OneOfImplFromValueClosure_2<
    OneOfImplConstructorOfClosure,
    ValType,
    optional_2<
        variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
        OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
    >,
>;

#[cfg(feature = "unittests")]
pub type OneOfImplFromValueClosureValue_2 = OneOfImplFromValueClosure_2<
    OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>,
    Value,
    optional_2<variant<TraitsString, CopyConstructorStringTuple>, OptionalMoveBaseCopyableAnyVariant>,
>;

#[cfg(feature = "unittests")]
impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    CallWith3I_2<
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
        0,
    >
    for OneOfImplFromValueClosure_2<
        OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
        T,
        optional_2<
            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
            __optional_move_base<
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                __optional_destruct_base<
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                >,
            >,
        >,
    >
where
    OneOfImplFromValueClosure<
        OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
        T,
        optional_2<
            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
            __optional_move_base<
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                __optional_destruct_base<
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                >,
            >,
        >,
    >: Call + Call_2 + Call_3 + Call_4,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        OneOfImplFromValueClosure_2::<
            OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>,
            T,
            optional_2<
                variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                __optional_move_base<
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                    __optional_destruct_base<
                        variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                    >,
                >,
            >,
        >::call(this, i, i_2, i_3, i_4)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy>
    CallWithI_2<
        (),
        (),
        (),
        (),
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
        (),
        (),
        (),
        (),
        (),
        0,
    > for OneOfImplFromValueClosure_2<T, U, V>
where
    OneOfImplFromValueClosure<T, U, V>: Call_5 + Call_6,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        OneOfImplFromValueClosure_2::<T, U, V>::call_2(this, i, i_2)
    }
}

#[cfg(feature = "unittests")]
impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    GetPrinter_2<VariantPrinter<tuple_4<Inner0, Inner1, Inner2, Inner3>>>
    for OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>
{
    #[inline(always)]
    unsafe fn get_printer(this: *const Self) -> VariantPrinter<tuple_4<Inner0, Inner1, Inner2, Inner3>> {
        OneOfImpl::<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>::get_printer(this)
    }
}

#[cfg(feature = "unittests")]
impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    GetPrinter_2<VariantPrinter<tuple::tuple<Inner0, Inner1, Inner2>>>
    for OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>
{
    #[inline(always)]
    unsafe fn get_printer(this: *const Self) -> VariantPrinter<tuple::tuple<Inner0, Inner1, Inner2>> {
        OneOfImplMapImpl::<Inner0, Inner1, Inner2, T, U, V, W, X>::get_printer(this)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplRecursionGroup as GetPrinter_2<VariantPrinter<TupleRecursionGroup>>: get_printer(this: *const Self) -> VariantPrinter<TupleRecursionGroup> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFlag as GetPrinter_3<TupleFlagBitFlagCombinationOfImpl>: get_printer(this: *const Self) -> VariantPrinter<TupleFlagBitFlagCombinationOfImpl> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplI32 as GetPrinter_3<TupleElementOfImplArbitraryImpl<ElementOfImpl<i32>, ArbitraryImpl<i32>>>: get_printer(this: *const Self) -> VariantPrinterI32 = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplU32 as GetPrinter_3<TupleElementOfImplU32<ElementOfImpl<u32>>>: get_printer(this: *const Self) -> VariantPrinter<TupleElementOfImplU32<ElementOfImpl<u32>>> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplI8 as GetPrinter_3<TupleI8InRangeImpl>: get_printer(this: *const Self) -> VariantPrinter<TupleI8InRangeImpl> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplConstructorOfClosure as GetPrinter_2<VariantPrinter<TupleConstructorOfClosure>>: get_printer(this: *const Self) -> VariantPrinter<TupleConstructorOfClosure> = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplRecursionGroup as ParseCorpus_2<VariantVariant, (), (), ()>: parse_corpus(ret: *mut OptionalList, this: *const Self, obj: *const IRObject) = Self::parse_corpus);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFlag as ParseCorpus<OptionalFlag>: parse_corpus(this: *const Self, obj: *const IRObject) -> OptionalFlag = Self::parse_corpus);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplU32 as ParseCorpus_5: parse_corpus(this: *const Self, obj: *const IRObject) -> OptionalElementOfImplCorpusTypeVariantU32 = Self::parse_corpus);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplI8 as serialization_helpers::ParseCorpus_2<variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>: parse_corpus(this: *const Self, obj: *const IRObject) -> OptionalI8Variant = Self::parse_corpus);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplConstructorOfClosure as ParseCorpus<optional_2<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, OptionalMoveBaseElementOfImplCorpusTypeVariantVariant>>: parse_corpus(this: *const Self, obj: *const IRObject) -> optional_2<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, OptionalMoveBaseElementOfImplCorpusTypeVariantVariant> = Self::parse_corpus);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplRecursionGroup as SerializeCorpus<VariantVariant>: serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const VariantVariant) = Self::serialize_corpus);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFlag as SerializeCorpus<variant_2<__traits_2<Flag, Flag>, UnionFlag>>: serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const variant_2<__traits_2<Flag, Flag>, UnionFlag>) = Self::serialize_corpus);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplI8 as SerializeCorpus<variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>: serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>) = Self::serialize_corpus);

#[cfg(feature = "unittests")]
impl<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, Inner3: Copy, T: Copy>
    ValidateCorpusValue<
        variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
        (),
        (),
        (),
        (),
        (),
    > for OneOfImpl<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>
where
    SwitchClosure<
        4,
        OneOfImplValidateCorpusValueClosure<
            Self,
            variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
        >,
    >: CallWith3I<
        *const Option<
            unsafe fn(
                *mut Status,
                *mut OneOfImplValidateCorpusValueClosure<
                    Self,
                    variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
                >,
            ),
        >,
    >,
{
    #[inline(always)]
    unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const variant<__traits_4<U, V, W, X>, __copy_constructor<__traits_4<U, V, W, X>, Y>>,
    ) {
        OneOfImpl::<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y>::validate_corpus_value(ret, this, corpus_value)
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, V: Copy, W: Copy, X: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy>
    ValidateCorpusValue<variant<__traits<U, V, W>, X>, (), (), (), (), ()>
    for OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>
where
    SwitchClosure<3, OneOfImplValidateCorpusValueClosure<Self, variant<__traits<U, V, W>, X>>>: CallWith2I<
        *const Option<
            unsafe fn(*mut Status, *mut OneOfImplValidateCorpusValueClosure<Self, variant<__traits<U, V, W>, X>>),
        >,
    >,
    variant<__traits<U, V, W>, X>: Index,
{
    #[inline(always)]
    unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const variant<__traits<U, V, W>, X>,
    ) {
        OneOfImplMapImpl::<Inner0, Inner1, Inner2, T, U, V, W, X>::validate_corpus_value(ret, this, corpus_value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplRecursionGroup as ValidateCorpusValue<VariantVariant, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const VariantVariant) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplFlag as ValidateCorpusValue<variant_2<__traits_2<Flag, Flag>, UnionFlag>, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const variant_2<__traits_2<Flag, Flag>, UnionFlag>) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplI32 as ValidateCorpusValue<variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplU32 as ValidateCorpusValue<variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplI8 as ValidateCorpusValue<variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>) = Self::validate_corpus_value);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplConstructorOfClosure as ValidateCorpusValue<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>, (), (), (), (), ()>: validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>) = Self::validate_corpus_value);

#[cfg(feature = "unittests")]
pub type OneOfImplValidateCorpusValueClosureI32 = OneOfImplValidateCorpusValueClosure<
    OneOfImplI32,
    variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
>;

#[cfg(feature = "unittests")]
pub type OneOfImplValidateCorpusValueClosureFlag =
    OneOfImplValidateCorpusValueClosure<OneOfImplFlag, variant_2<__traits_2<Flag, Flag>, UnionFlag>>;

#[cfg(feature = "unittests")]
pub type OneOfImplValidateCorpusValueClosureValue = OneOfImplValidateCorpusValueClosure<
    OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>,
    variant<TraitsString, CopyConstructorStringTuple>,
>;

#[cfg(feature = "unittests")]
pub type OneOfImplValidateCorpusValueClosureI8 =
    OneOfImplValidateCorpusValueClosure<OneOfImplI8, variant_2<__traits_2<i8, ElementOfImplCorpusType>, UnionI8>>;

#[cfg(feature = "unittests")]
pub type OneOfImplValidateCorpusValueClosureU32 = OneOfImplValidateCorpusValueClosure<
    OneOfImplU32,
    variant_2<__traits_2<ElementOfImplCorpusType, u32>, UnionElementOfImplCorpusTypeU32>,
>;

#[cfg(feature = "unittests")]
impl<const N: usize> meta::Call_9<Status, (), (), (), (), N, 0, ()>
    for OneOfImplValidateCorpusValueClosure<OneOfImplValue, VariantCopyableAny>
where
    *const TupleValueDomainDomain:
        template_utils::Get<*const Domain<Value>, N, Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>, 0>,
    AccessBase: GetAlt<CopyAssignmentCopyableAny, N, CopyableAny, *const __impl<CopyAssignmentCopyableAny>>,
{
    #[inline(always)]
    unsafe fn call(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        OneOfImplValidateCorpusValueClosure::<OneOfImplValue, VariantCopyableAny>::call::<N>(ret, this, i)
    }
}

#[cfg(feature = "unittests")]
impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, const N: usize>
    meta::Call_8<Status, Y, N, ()>
    for OneOfImplValidateCorpusValueClosure<
        OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
        variant<__traits<U, V, W>, X>,
    >
where
    Inner2: ValidateCorpusValue<W, Y, (), (), (), ()>,
    variant<__traits<U, V, W>, X>: Index + ValuelessByException,
    __variant: GetAltVariant<variant<__traits<U, V, W>, X>, 2, W, *const variant<__traits<U, V, W>, X>>,
{
    #[inline(always)]
    unsafe fn call(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        OneOfImplValidateCorpusValueClosure::<
            OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
            variant<__traits<U, V, W>, X>,
        >::call::<Y, N>(ret, this, i)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> meta::Call_5<Status, N, (), (), ()>
    for OneOfImplValidateCorpusValueClosure<OneOfImplRecursionGroup, VariantVariant>
where
    *const TupleRecursionGroup: Get<AggregateOfImplSubType, N, AggregateOfImplSubType, AggregateOfImplSubType>,
    AccessBase: GetAlt<
            CopyAssignmentVariant,
            N,
            crate::test_::unittests::copies::lib::tuple::TupleVariant,
            *const __impl<CopyAssignmentVariant>,
        >,
{
    #[inline(always)]
    unsafe fn call(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        OneOfImplValidateCorpusValueClosure::<OneOfImplRecursionGroup, VariantVariant>::call::<N>(ret, this, i)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> meta::Call_5<Status, N, (), (), ()> for OneOfImplValidateCorpusValueClosureFlag
where
    *const TupleFlagBitFlagCombinationOfImpl:
        GetI32<BitFlagCombinationOfImpl, N, BitFlagCombinationOfImpl, BitFlagCombinationOfImpl>,
    AccessBase: GetAlt<__copy_assignment_2<__traits_2<Flag, Flag>, UnionFlag>, N, Flag, *const ImplFlag>,
{
    #[inline(always)]
    unsafe fn call(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        OneOfImplValidateCorpusValueClosureFlag::call::<N>(ret, this, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplValidateCorpusValueClosureI32 as meta::Call_5<Status, 0, (), (), ()>: call(ret: *mut Status, this: *const Self, i: integral_constant<usize>) = Self::call);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, const N: usize, const M: usize>
    meta::Call_9<Status, U, V, W, X, N, M, Y>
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
                optional_2<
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
            __traits_4<
                ElementOfImplCorpusType,
                list<TupleI8Variant, allocator<TupleI8Variant>>,
                list<TupleI8, allocator<TupleI8>>,
                vector<T, allocator<T>>,
            >,
            __copy_constructor<
                __traits_4<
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
    >: ValidateCorpusValueString<V, Y>,
    *const tuple_4<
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
            optional_2<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >,
    >: template_utils::Get<
            *const SequenceContainerOfImpl<vector<T, allocator<T>>, U, V, W, X>,
            N,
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
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >,
            M,
        >,
    AccessBase: GetAlt<
            __copy_assignment<
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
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
            *const __impl<
                __copy_assignment<
                    __traits_4<
                        ElementOfImplCorpusType,
                        list<TupleI8Variant, allocator<TupleI8Variant>>,
                        list<TupleI8, allocator<TupleI8>>,
                        vector<T, allocator<T>>,
                    >,
                    __copy_constructor<
                        __traits_4<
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
{
    #[inline(always)]
    unsafe fn call(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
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
                    optional_2<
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
                __traits_4<
                    ElementOfImplCorpusType,
                    list<TupleI8Variant, allocator<TupleI8Variant>>,
                    list<TupleI8, allocator<TupleI8>>,
                    vector<T, allocator<T>>,
                >,
                __copy_constructor<
                    __traits_4<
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
        >::call::<U, V, W, X, Y, N, M>(ret, this, i)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OneOfImplValidateCorpusValueClosureU32 as meta::Call_5<Status, 0, (), (), ()>: call(ret: *mut Status, this: *const Self, i: integral_constant<usize>) = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(OneOfImplValidateCorpusValueClosureI8 as meta::Call_5<Status, 0, (), (), ()>: call(ret: *mut Status, this: *const Self, i: integral_constant<usize>) = Self::call);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, const N: usize> meta::Call_5<Status, N, T, U, V>
    for OneOfImplValidateCorpusValueClosure<
        OneOfImplConstructorOfClosure,
        variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
    >
where
    MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V>: ValidateCorpusValue<U, (), (), (), (), ()>,
    *const TupleConstructorOfClosure:
        Get<MapImpl<ConstructorOfClosureValType<T>, T, ValType, U, V>, N, MapImplNumTypeVariant, MapImplNumType>,
    AccessBase: GetAlt<
            CopyAssignmentElementOfImplCorpusTypeTuple,
            N,
            U,
            *const __impl<CopyAssignmentElementOfImplCorpusTypeTuple>,
        >,
{
    #[inline(always)]
    unsafe fn call(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        OneOfImplValidateCorpusValueClosure::<
            OneOfImplConstructorOfClosure,
            variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
        >::call::<T, U, V, N>(ret, this, i)
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../../../../embed/third_party/fuzztest/src/fuzztest/internal/domains/one_of_impl.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
