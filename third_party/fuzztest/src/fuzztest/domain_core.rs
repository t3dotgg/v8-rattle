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
// From third_party/fuzztest/src/fuzztest/domain_core.h

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
#[cfg(feature = "unittests")]
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
#[cfg(feature = "unittests")]
use crate::lib::json::value::Value;
#[cfg(feature = "unittests")]
use crate::lib::optional::OptionalCopyableAny;
#[cfg(feature = "unittests")]
use crate::lib::tuple::TupleI8Variant;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::TupleI8;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::domain_core::{
    IndirectDomain, OwningDomain, arbitrary_bool, arbitrary_f64, string_of,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::AggregateOfImplU8InRangeImplU8;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::OneOfImplI8;
#[cfg(feature = "unittests")]
use crate::test_::unittests::json::json_unittest::{Arbitrary, ArbitraryJsonPrimitiveClosure};
#[cfg(feature = "unittests")]
use crate::test_::unittests::regexp::regexp_fuzzer::ArbitraryBytesClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzBinopOp;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{NumType, RefType, ValType};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapMoveOnlyAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl3, AggregateOfImplI32ArbitraryImpl, AggregateOfImplSimd128, AggregateOfImplSimd128DomainSimd128,
    AggregateOfImplSimd128DomainSimd128Domain, AggregateOfImpl_2, InitWithTraversalCtxValue, Mutate,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplF64,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    Init, SequenceContainerOfImplI8InRangeImpl,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{Domain, GenericPrinter, TypedClone};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    DomainModel, GetPrinter, ParseCorpus_2, TypedDomainConcept,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{CallWithBits, MapImpl, MapImplI32};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::OneOfImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::InitTraversalContext;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::variant_of_impl::VariantOfImplGenericKind;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    CallWith15I_3, CallWith3I_3, CallWithIs, CallWithIsAndIs,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::NewWithZone;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::array::array;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::{
    ConstructAvailableNumberingSystemsClosure, NewMove, NewMove_2, __policy_func, __policy_storage, function_3,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::iterator::__wrap_iter;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::list::list;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{ConstructWithDomain, default_delete, make_unique, unique_ptr};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::{__optional_destruct_base, __optional_move_base, optional_2};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::{TupleInRangeImpl, TupleList, TupleOneOfImpl, tuple};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::type_traits::integral_constant;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::IN_PLACE;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::VectorConstructTransaction;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::strong_alias::SharedFlag;
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::simd128::Simd128;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::memory_pool::ConstructMove;
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::value_type::Nullability;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{aggregate_of_impl, container_of_impl, domain_base};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl, AggregateOfImpl1, ConstructBool, ConstructI32, FromValue, GetValue, RequireCustomCorpusType,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    ConstructU8, ContainerOfImplBase, SequenceContainerOfImpl,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::DomainBase;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry,
};

// IWYU pragma: private, include "fuzztest/fuzztest.h"
// IWYU pragma: friend fuzztest/.*

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainBuilder {
    pub domain_lookup_table: unique_ptr<FlatHashMapMoveOnlyAny, default_delete<FlatHashMapMoveOnlyAny>>,
}

#[cfg(feature = "unittests")]
impl DomainBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<FlatHashMapMoveOnlyAny, default_delete<FlatHashMapMoveOnlyAny>>::destroy_2::<()>(
            &raw mut (*this).domain_lookup_table,
        );
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            domain_lookup_table: make_unique::<
                FlatHashMapMoveOnlyAny,
                unique_ptr<FlatHashMapMoveOnlyAny, default_delete<FlatHashMapMoveOnlyAny>>,
            >(FlatHashMapMoveOnlyAny::new()),
        }
    }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for DomainBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut DomainBuilder) { DomainBuilder::destroy(this) }
}

#[cfg(feature = "unittests")]
rt::forward!(IndirectDomain as Init<CopyableAny, (), ()>: init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) = Self::init);
#[cfg(feature = "unittests")]
rt::forward!(IndirectDomain as InitWithTraversalCtxValue<CopyableAny, (), ()>: init_with_traversal_ctx(ret: *mut StatusOr<CopyableAny>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<IndirectDomain>) = Self::init_with_traversal_ctx);
#[cfg(feature = "unittests")]
rt::forward!(IndirectDomain as Mutate<CopyableAny, (), (), (), (), false>: mutate(this: *mut Self, val: *mut CopyableAny, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);
#[cfg(feature = "unittests")]
rt::forward!(IndirectDomain as GetPrinter<GenericPrinter>: get_printer(this: *const Self) -> GenericPrinter = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(IndirectDomain as GetValue<Value, CopyableAny, ()>: get_value(ret: *mut Value, this: *const Self, v: *const CopyableAny) = Self::get_value);
#[cfg(feature = "unittests")]
rt::forward!(IndirectDomain as FromValue<CopyableAny, Value, (), (), (), (), ()>: from_value(ret: *mut OptionalCopyableAny, this: *const Self, v: *const Value) = Self::from_value);
#[cfg(feature = "unittests")]
rt::forward!(IndirectDomain as ParseCorpus_2: parse_corpus(ret: *mut OptionalCopyableAny, this: *const Self, obj: *const IRObject) = Self::parse_corpus);
#[cfg(feature = "unittests")]
rt::forward!(OwningDomain as Init<CopyableAny, (), ()>: init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) = Self::init);
#[cfg(feature = "unittests")]
rt::forward!(OwningDomain as InitWithTraversalCtxValue<CopyableAny, (), ()>: init_with_traversal_ctx(ret: *mut StatusOr<CopyableAny>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<OwningDomain>) = Self::init_with_traversal_ctx);
#[cfg(feature = "unittests")]
rt::forward!(OwningDomain as Mutate<CopyableAny, (), (), (), (), false>: mutate(this: *mut Self, val: *mut CopyableAny, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool) = Self::mutate);
#[cfg(feature = "unittests")]
rt::forward!(OwningDomain as GetPrinter<GenericPrinter>: get_printer(this: *const Self) -> GenericPrinter = Self::get_printer);
#[cfg(feature = "unittests")]
rt::forward!(OwningDomain as GetValue<Value, CopyableAny, ()>: get_value(ret: *mut Value, this: *const Self, v: *const CopyableAny) = Self::get_value);
#[cfg(feature = "unittests")]
rt::forward!(OwningDomain as FromValue<CopyableAny, Value, (), (), (), (), ()>: from_value(ret: *mut OptionalCopyableAny, this: *const Self, v: *const Value) = Self::from_value);
#[cfg(feature = "unittests")]
rt::forward!(OwningDomain as ParseCorpus_2: parse_corpus(ret: *mut OptionalCopyableAny, this: *const Self, obj: *const IRObject) = Self::parse_corpus);

// This namespace is here only as a way to disable ADL (argument-dependent
// lookup). Names should be used from the fuzztest:: namespace.

/// Arbitrary<T>() represents any value of type T.
///
/// Example usage:
///
///   Arbitrary<int>()  // Any `int` value.
///
/// The Arbitrary<T>() domain is implemented for all native C++ types and for
/// protocol buffers. E.g.,:
///
///   Arbitrary<absl::flat_hash_map<uint32_t, MyProtoMessage>>()
#[cfg(feature = "unittests")]
pub unsafe fn arbitrary<T: Copy>(ret: *mut ArbitraryImpl<T>)
where
    ArbitraryImpl<T>: New,
{
    *ret = <ArbitraryImpl<T> as New>::new();
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

#[cfg(feature = "unittests")]
rt::forward!(*mut ArbitraryImplBool as Arbitrary<bool>: arbitrary(ret: Self) = arbitrary_bool);
#[cfg(feature = "unittests")]
rt::forward!(*mut ArbitraryImplF64 as Arbitrary<f64>: arbitrary(ret: Self) = arbitrary_f64);

/// element_of(values) represents the input domain composed of the explicitly
/// listed `values`.
///
/// Example usage:
///
///   element_of({0xDEADBEEF, 0xBADDCAFE, 0xFEEDFACE})
#[cfg(feature = "unittests")]
pub unsafe fn element_of_2<T: Copy>(ret: *mut ElementOfImpl<T>, values: initializer_list<T>)
where
    DomainModel<ElementOfImpl<T>, T>: rt::Destroy + domain_base::New<ElementOfImpl<T>>,
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    vector<T, allocator<T>>: rt::Destroy,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
{
    <ElementOfImpl<T>>::construct(ret, &mut rt::scoped(vector::<T, allocator<T>>::from_initializer_list(values)).0);
}

#[cfg(feature = "unittests")]
pub unsafe fn element_of<T: Copy>(ret: *mut ElementOfImpl<T>, values: initializer_list<T>)
where
    DomainModel<ElementOfImpl<T>, T>: rt::Destroy + domain_base::New<ElementOfImpl<T>>,
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    vector<T, allocator<T>>: rt::Destroy,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
{
    <ElementOfImpl<T>>::construct(
        ret,
        &mut rt::scoped(vector::<T, allocator<T>>::from_initializer_list_initializer_list(values)).0,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn element_of_array<T: Copy, const N: usize>(ret: *mut T, mut values: array<u32, N>)
where
    T: Construct,
{
    <T as Construct>::construct(
        ret,
        &mut rt::scoped(vector::<u32, allocator<u32>>::with_first_first::<__wrap_iter<*mut u32>, *mut u32>(
            array::<u32, N>::begin_mut(&raw mut values),
            array::<u32, N>::end_mut(&raw mut values),
        ))
        .0,
    );
}

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self, values: *mut vector<u32, allocator<u32>>);
}

#[cfg(feature = "unittests")]
pub unsafe fn just<T: Copy>(ret: *mut ElementOfImpl<T>, val: T)
where
    DomainModel<ElementOfImpl<T>, T>: rt::Destroy + domain_base::New<ElementOfImpl<T>>,
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    vector<T, allocator<T>>: rt::Destroy,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
{
    <ElementOfImpl<T>>::construct(
        ret,
        &mut rt::scoped(vector::<T, allocator<T>>::from_initializer_list_initializer_list(initializer_list::of(&[
            val,
        ])))
        .0,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn just_vector<T: Copy>(ret: *mut ElementOfImpl<vector<T, allocator<T>>>, val: *mut vector<T, allocator<T>>)
where
    DomainModel<ElementOfImpl<vector<T, allocator<T>>>, vector<T, allocator<T>>>:
        rt::Destroy + domain_base::New<ElementOfImpl<vector<T, allocator<T>>>>,
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy + NewWithIl<T>,
    vector<T, allocator<T>>: rt::Destroy,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: functional::New,
{
    <ElementOfImpl<vector<T, allocator<T>>>>::construct(
        ret,
        &mut rt::scoped(<vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>> as NewWithIl<T>>::new(
            initializer_list::<vector<T, allocator<T>>>::of(&rt::scoped([vector::<T, allocator<T>>::new_move(val)]).0),
        ))
        .0,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn just_2<T: Copy>(ret: *mut ElementOfImpl<T>, val: T)
where
    DomainModel<ElementOfImpl<T>, T>: rt::Destroy + domain_base::New<ElementOfImpl<T>>,
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    vector<T, allocator<T>>: rt::Destroy,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
{
    <ElementOfImpl<T>>::construct(
        ret,
        &mut rt::scoped(vector::<T, allocator<T>>::from_initializer_list(initializer_list::of(&[val]))).0,
    );
}

pub trait NewWithIl<T>: Sized {
    unsafe fn new(__il: initializer_list<vector<T, allocator<T>>>) -> Self;
}

#[cfg(feature = "unittests")]
pub unsafe fn one_of<T: Copy, Inner0: Copy, Inner1: Copy>(ret: *mut T, domains: *mut Inner0, domains_2: *mut Inner1)
where
    Inner0: rt::Destroy + ConstructMove<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), ()>,
    Inner1: rt::Destroy + ConstructMove<*mut Inner1, 0, (), (), (), (), (), (), (), (), (), ()>,
    T: ConstructWithDomains<Inner0, Inner1>,
{
    {
        rt::temp!(t, Inner0);
        rt::temp!(t_2, Inner1);
        <Inner0 as ConstructMove<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(
            t.p(),
            domains,
        );
        <T as ConstructWithDomains<Inner0, Inner1>>::construct(ret, t.live(), {
            <Inner1 as ConstructMove<*mut Inner1, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(
                t_2.p(),
                domains_2,
            );
            t_2.live()
        });
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn one_of_2<T: Copy, Inner0: Copy, Inner1: Copy>(ret: *mut T, domains: *mut Inner0, domains_2: *mut Inner1)
where
    Inner0: rt::Destroy + NewWithZone<*mut Inner0, (), false, (), (), false>,
    Inner1: rt::Destroy + NewWithZone<*mut Inner1, (), false, (), (), false>,
    T: ConstructWithDomainsFlag<Inner0, Inner1>,
{
    <T as ConstructWithDomainsFlag<Inner0, Inner1>>::construct(
        ret,
        &mut rt::scoped(<Inner0 as NewWithZone<*mut Inner0, (), false, (), (), false>>::new(domains)).0,
        &mut rt::scoped(<Inner1 as NewWithZone<*mut Inner1, (), false, (), (), false>>::new(domains_2)).0,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn one_of_vector_element_of_impl<T: Copy>(
    ret: *mut OneOfImpl<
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
    domains: *mut ElementOfImpl<vector<T, allocator<T>>>,
    domains_2: *mut SequenceContainerOfImpl<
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
    domains_3: *mut SequenceContainerOfImpl<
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
    domains_4: *mut SequenceContainerOfImpl<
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
) where
    DomainModel<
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
    >: rt::Destroy
        + domain_base::Construct<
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
        >,
    ElementOfImpl<vector<T, allocator<T>>>: rt::Destroy,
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
    >: rt::Destroy
        + ConstructMove<
            *mut SequenceContainerOfImpl<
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
    >: rt::Destroy
        + ConstructMove<
            *mut SequenceContainerOfImpl<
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
    >: rt::Destroy
        + ConstructMove<
            *mut SequenceContainerOfImpl<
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
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: NewMove + functional::New,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
{
    {
        rt::temp!(t, ElementOfImpl<vector<T, allocator<T>>>);
        rt::temp!(
            t_4,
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
            >
        );
        rt::temp!(
            t_2,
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
            >
        );
        rt::temp!(
            t_3,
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
            >
        );
        *t.p() = <ElementOfImpl<vector<T, allocator<T>>>>::new_move(domains);
        <OneOfImpl<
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
        >>::construct(
            ret,
            t.live(),
            {
                <SequenceContainerOfImpl<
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
                >>::construct_move(t_4.p(), domains_2);
                t_4.live()
            },
            {
                <SequenceContainerOfImpl<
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
                >>::construct_move(t_2.p(), domains_3);
                t_2.live()
            },
            {
                SequenceContainerOfImpl::<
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
                >::construct_move(t_3.p(), domains_4);
                t_3.live()
            },
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
pub trait ConstructWithDomains<Inner0, Inner1>: Sized {
    unsafe fn construct(this: *mut Self, domains: *mut Inner0, domains_2: *mut Inner1);
}

#[cfg(not(feature = "libv8.so"))]
pub trait ConstructWithDomainsFlag<Inner0, Inner1>: Sized {
    unsafe fn construct(this: *mut Self, domains: *mut Inner0, domains_2: *mut Inner1);
}

/// filter(predicate, inner) combinator creates a domain that filters out values
/// with `predicate` from an `inner` domain.
///
/// IMPORTANT: Use this only to filter out a small subset of the original domain,
/// otherwise fuzzing won't be effective.
///
/// Example usage:
///
///   filter([](int x) { return x != kSentinel; }, Arbitrary<int>())
#[cfg(feature = "unittests")]
pub unsafe fn filter<T: Copy, Pred: Copy, Inner: Copy, U: Copy>(
    ret: *mut FilterImpl<T>,
    predicate: Pred,
    inner: *mut Inner,
) where
    DomainModel<FilterImpl<T>, T>: rt::Destroy + domain_base::Construct<FilterImpl<T>>,
    unique_ptr<DomainModel<Inner, T>, default_delete<DomainModel<Inner, T>>>: rt::Destroy,
    function_3<*const T>: rt::Destroy,
    Domain<T>: rt::Destroy + ConstructMove<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), ()>,
    __policy_func<unsafe fn(*const __policy_storage, *const T) -> bool>:
        ConstructAvailableNumberingSystemsClosure<Pred> + NewMove_2,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
    DomainModel<Inner, T>: ConstructWithDomain<Inner>,
{
    {
        rt::temp!(t, function_3<*const T>);
        rt::temp!(t_2, Domain<T>);
        <function_3<*const T>>::construct_2::<Pred>(t.p(), predicate);
        FilterImpl::<T>::construct(ret, t.live(), {
            *t_2.p() = Domain::<T>::new::<Inner, U>(inner as *mut DomainBase<Inner, T, U>);
            t_2.live()
        });
    }
}

/// in_range(min, max) represents any value between [min, max], closed interval.
/// Supports integral and floating point types.
///
/// Example usage:
///
///   in_range(0.0, 1.0)  // Any probability value.
#[cfg(feature = "unittests")]
pub unsafe fn in_range<T: Copy>(ret: *mut InRangeImpl<T>, min: T, max: T)
where
    InRangeImpl<T>: ConstructWithMin<T>,
{
    <InRangeImpl<T> as ConstructWithMin<T>>::construct(ret, min, max);
}

pub trait ConstructWithMin<T>: Sized {
    unsafe fn construct(this: *mut Self, min: T, max: T);
}

/// container_of<T>(inner) combinator creates a domain for a container T (eg, a
/// std::vector, std::set, etc) where elements are created from `inner`.
///
/// Example usage:
///
///   container_of<std::vector<int>>(in_range(1, 2021))
///
/// The domain also supports customizing the minimum and maximum size via the
/// `with_size`, `with_min_size` and `with_max_size` functions. Eg:
///
///   container_of<std::vector<int>>(Arbitrary<int>()).with_max_size(5)
#[cfg(feature = "unittests")]
pub unsafe fn container_of<T: Copy, Inner: Copy>(ret: *mut T, inner: *mut Inner)
where
    Inner: rt::Destroy + ConstructMove<*mut Inner, 0, (), (), (), (), (), (), (), (), (), ()>,
    T: ConstructI8<Inner>,
{
    {
        rt::temp!(t, Inner);
        <Inner as ConstructMove<*mut Inner, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(t.p(), inner);
        <T as ConstructI8<Inner>>::construct(ret, t.live());
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn container_of_vector_domain<T: Copy>(
    ret: *mut SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
    inner: *mut Domain<T>,
) where
    DomainModel<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        vector<T, allocator<T>>,
    >: rt::Destroy
        + domain_base::Construct<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        >,
    Domain<T>: rt::Destroy + ConstructMove<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), ()>,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: functional::New,
{
    {
        rt::temp!(t, Domain<T>);
        <Domain<T> as ConstructMove<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(
            t.p(),
            inner,
        );
        <SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>>::construct_with_domain(ret, t.live());
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn container_of_vector<T: Copy, Inner: Copy, U: Copy, V: Copy, W: Copy>(
    ret: *mut SequenceContainerOfImpl<vector<T, allocator<T>>, Inner, U, V, W>,
    inner: *mut Inner,
) where
    Inner: rt::Destroy + NewWithZone<*mut Inner, (), false, (), (), false>,
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Inner, U, V, W>,
        vector<T, allocator<T>>,
        Inner,
        U,
        V,
        W,
    >: ConstructU8<Inner>,
{
    SequenceContainerOfImpl::<vector<T, allocator<T>>, Inner, U, V, W>::construct_with__2(
        ret,
        &mut rt::scoped(<Inner as NewWithZone<*mut Inner, (), false, (), (), false>>::new(inner)).0,
    );
}

pub trait ConstructI8<InnerDomain>: Sized {
    unsafe fn construct(this: *mut Self, p1: *mut InnerDomain);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn ascii_char(ret: *mut InRangeImpl<i8>) { in_range::<i8>(ret, 0, 127); }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn printable_ascii_char(ret: *mut InRangeImpl<i8>) { in_range::<i8>(ret, 32, 126); }

/// ascii_string() represents `std::string`-s composed of ASCII characters.
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn ascii_string(ret: *mut SequenceContainerOfImplI8InRangeImpl) {
    {
        rt::temp!(t, InRangeImpl<i8>);
        ascii_char(t.p());
        string_of(ret, t.live());
    }
}

/// struct_of<T>(inner...) combinator creates a user-defined type `T` domain with
/// fields of the `inner...` domains.
///
/// Example usage:
///
///   struct Thing {
///     int id;
///     std::string name;
///   };
///
///   struct_of<MyType>(in_range(0, 10), Arbitrary<std::string>())
#[cfg(feature = "unittests")]
pub unsafe fn struct_of_3<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>(
    ret: *mut AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
    inner: *mut Inner0,
    inner_2: *mut Inner1,
) where
    DomainModel<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>, T>:
        rt::Destroy
            + domain_base::Construct<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>>,
    Inner0: rt::Destroy + NewWithZone<*mut Inner0, (), false, (), (), false>,
    Inner1: rt::Destroy + NewWithZone<*mut Inner1, (), false, (), (), false>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
    V: ConstructI32<Inner0, Inner1>,
{
    AggregateOfImpl::<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>::construct(
        ret,
        IN_PLACE,
        &mut rt::scoped(<Inner0 as NewWithZone<*mut Inner0, (), false, (), (), false>>::new(inner)).0,
        &mut rt::scoped(<Inner1 as NewWithZone<*mut Inner1, (), false, (), (), false>>::new(inner_2)).0,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn struct_of<T: Copy, Inner0: Copy, U: Copy, V: Copy>(
    ret: *mut AggregateOfImpl1<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U, V>,
    inner: *mut Inner0,
) where
    DomainModel<AggregateOfImpl1<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U, V>, T>: rt::Destroy
        + domain_base::Construct<AggregateOfImpl1<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U, V>>,
    Inner0: rt::Destroy + ConstructMove<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), ()>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
    V: aggregate_of_impl::Construct<Inner0>,
{
    {
        rt::temp!(t, Inner0);
        <Inner0 as ConstructMove<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(t.p(), inner);
        AggregateOfImpl1::<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, U, V>::construct(
            ret,
            IN_PLACE,
            t.live(),
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn struct_of_2<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>(
    ret: *mut AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>,
    inner: *mut Inner0,
    inner_2: *mut Inner1,
) where
    DomainModel<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>, T>:
        rt::Destroy
            + domain_base::Construct<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>>,
    Inner0: rt::Destroy + ConstructMove<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), ()>,
    Inner1: rt::Destroy + NewWithZone<*mut Inner1, (), false, (), (), false>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
    V: ConstructI32<Inner0, Inner1>,
{
    {
        rt::temp!(t, Inner0);
        rt::temp!(t_2, Inner1);
        <Inner0 as ConstructMove<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(t.p(), inner);
        AggregateOfImpl::<T, { RequireCustomCorpusType::Yes as i32 }, Inner0, Inner1, U, V>::construct(
            ret,
            IN_PLACE,
            t.live(),
            {
                *t_2.p() = <Inner1 as NewWithZone<*mut Inner1, (), false, (), (), false>>::new(inner_2);
                t_2.live()
            },
        );
    }
}

/// tuple_of(inner...) combinator creates a `std::tuple` domain with elements of
/// `inner...` domains.
///
/// Example usage:
///
///   tuple_of(in_range(0, 10), Arbitrary<std::string>())
#[cfg(feature = "unittests")]
pub unsafe fn tuple_of<T: Copy, Inner0: Copy, U: Copy, V: Copy>(
    ret: *mut AggregateOfImpl1<T, { RequireCustomCorpusType::No as i32 }, Inner0, U, V>,
    inner: *mut Inner0,
) where
    DomainModel<AggregateOfImpl1<T, { RequireCustomCorpusType::No as i32 }, Inner0, U, V>, T>:
        rt::Destroy + domain_base::Construct<AggregateOfImpl1<T, { RequireCustomCorpusType::No as i32 }, Inner0, U, V>>,
    Inner0: rt::Destroy + ConstructMove<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), ()>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
    V: aggregate_of_impl::Construct<Inner0>,
{
    {
        rt::temp!(t, Inner0);
        <Inner0 as ConstructMove<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(t.p(), inner);
        AggregateOfImpl1::<T, { RequireCustomCorpusType::No as i32 }, Inner0, U, V>::construct(ret, IN_PLACE, t.live());
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn tuple_of_2<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy>(
    ret: *mut AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, U, V>,
    inner: *mut Inner0,
    inner_2: *mut Inner1,
) where
    DomainModel<AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, U, V>, T>:
        rt::Destroy
            + domain_base::Construct<AggregateOfImpl<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, U, V>>,
    Inner0: rt::Destroy + ConstructMove<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), ()>,
    Inner1: rt::Destroy + ConstructMove<*mut Inner1, 0, (), (), (), (), (), (), (), (), (), ()>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::New,
    V: ConstructI32<Inner0, Inner1>,
{
    {
        rt::temp!(t, Inner0);
        rt::temp!(t_2, Inner1);
        <Inner0 as ConstructMove<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(t.p(), inner);
        AggregateOfImpl::<T, { RequireCustomCorpusType::No as i32 }, Inner0, Inner1, U, V>::construct(
            ret,
            IN_PLACE,
            t.live(),
            {
                <Inner1 as ConstructMove<*mut Inner1, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(
                    t_2.p(),
                    inner_2,
                );
                t_2.live()
            },
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn tuple_of_domain<T: Copy, U: Copy, V: Copy, Inner0: Copy, W: Copy>(
    ret: *mut AggregateOfImpl3<tuple<T, U, V>, { RequireCustomCorpusType::No as i32 }, Inner0, Domain<U>, Domain<V>, W>,
    inner: *mut Inner0,
    inner_2: *mut Domain<U>,
    inner_3: *mut Domain<V>,
) where
    DomainModel<
        AggregateOfImpl3<tuple<T, U, V>, { RequireCustomCorpusType::No as i32 }, Inner0, Domain<U>, Domain<V>, W>,
        tuple<T, U, V>,
    >: rt::Destroy
        + domain_base::Construct<
            AggregateOfImpl3<tuple<T, U, V>, { RequireCustomCorpusType::No as i32 }, Inner0, Domain<U>, Domain<V>, W>,
        >,
    Inner0: rt::Destroy + NewWithZone<*mut Inner0, (), false, (), (), false>,
    Domain<U>: rt::Destroy + ConstructMove<*const Domain<U>, 0, (), (), (), (), (), (), (), (), (), ()>,
    Domain<V>: rt::Destroy + ConstructMove<*const Domain<V>, 0, (), (), (), (), (), (), (), (), (), ()>,
    __policy_func<unsafe fn(*mut vector<tuple<T, U, V>, allocator<tuple<T, U, V>>>, *const __policy_storage)>:
        functional::New,
    tuple<Inner0, Domain<U>, Domain<V>>: ConstructBool<*mut Inner0, *mut Domain<U>, Domain<V>, Inner0>,
{
    {
        rt::temp!(t, Inner0);
        rt::temp!(t_3, Domain<U>);
        rt::temp!(t_2, Domain<V>);
        *t.p() = <Inner0 as NewWithZone<*mut Inner0, (), false, (), (), false>>::new(inner);
        <AggregateOfImpl3<tuple<T, U, V>, { RequireCustomCorpusType::No as i32 }, Inner0, Domain<U>, Domain<V>, W>>::construct(ret, IN_PLACE, t.live(), {
            <Domain<U> as ConstructMove<*const Domain<U>, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(t_3.p(), inner_2);
            t_3.live()
        }, {
            <Domain<V> as ConstructMove<*const Domain<V>, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(t_2.p(), inner_3);
            t_2.live()
        });
    }
}

/// Map(mapper, inner...) combinator creates a domain that uses the `mapper`
/// function to map the values created by the `inner...` domains.
/// Example usage:
///
///   Map([](int i) { return 2 * i; }, Arbitrary<int>())
///
/// Note: `Map` doesn't support seeds. See `reversible_map` if you needs seeds.
#[cfg(feature = "unittests")]
pub unsafe fn map_arbitrary_json_primitive_closure<T: Copy, Inner0: Copy, U: Copy, V: Copy>(
    ret: *mut MapImpl<ArbitraryJsonPrimitiveClosure<T>, Inner0, Value, U, V>,
    mapper: ArbitraryJsonPrimitiveClosure<T>,
    inner: *mut Inner0,
) where
    DomainModel<MapImpl<ArbitraryJsonPrimitiveClosure<T>, Inner0, Value, U, V>, Value>:
        rt::Destroy + domain_base::Construct<MapImpl<ArbitraryJsonPrimitiveClosure<T>, Inner0, Value, U, V>>,
    Inner0: rt::Destroy + NewWithZone<*mut Inner0, (), false, (), (), false>,
    V: map_impl::New<Inner0>,
{
    <MapImpl<ArbitraryJsonPrimitiveClosure<T>, Inner0, Value, U, V>>::construct(
        ret,
        mapper,
        &mut rt::scoped(<Inner0 as NewWithZone<*mut Inner0, (), false, (), (), false>>::new(inner)).0,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn map<Mapper: Copy, Inner0: Copy, T: Copy, U: Copy, V: Copy, W: Copy>(
    ret: *mut MapImpl<Mapper, Inner0, T, U, V, W>,
    mapper: Mapper,
    inner: *mut Inner0,
) where
    DomainModel<MapImpl<Mapper, Inner0, T, U, V, W>, T>:
        rt::Destroy + domain_base::Construct<MapImpl<Mapper, Inner0, T, U, V, W>>,
    Inner0: rt::Destroy + ConstructMove<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), ()>,
    __policy_func<unsafe fn(*mut W, *const __policy_storage)>: functional::New,
    V: aggregate_of_impl::Construct<Inner0>,
{
    {
        rt::temp!(t, Inner0);
        MapImpl::<Mapper, Inner0, T, U, V, W>::construct_2(ret, mapper, {
            <Inner0 as ConstructMove<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(
                t.p(),
                inner,
            );
            t.live()
        });
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn map_fn<T: Copy, Inner0: Copy, U: Copy, V: Copy>(
    ret: *mut MapImpl<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, TupleList<list<U, allocator<U>>>, V>,
    mapper: Option<unsafe fn(*mut Value, *const T)>,
    inner: *mut Inner0,
) where
    DomainModel<
        MapImpl<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, TupleList<list<U, allocator<U>>>, V>,
        Value,
    >: rt::Destroy
        + domain_base::Construct<
            MapImpl<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, TupleList<list<U, allocator<U>>>, V>,
        >,
    Inner0: rt::Destroy + ConstructMove<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), ()>,
    V: aggregate_of_impl::Construct<Inner0>,
{
    {
        rt::temp!(t, Inner0);
        <MapImpl<Option<unsafe fn(*mut Value, *const T)>, Inner0, Value, TupleList<list<U, allocator<U>>>, V>>::construct(ret, mapper, {
            <Inner0 as ConstructMove<*mut Inner0, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(t.p(), inner);
            t.live()
        });
    }
}

/// vector_of(inner) combinator creates a `std::vector` domain with elements of
/// the `inner` domain.
///
/// Example usage:
///
///   vector_of(in_range(1, 2021))  // std::vector of years.
#[cfg(feature = "unittests")]
pub unsafe fn vector_of_domain<T: Copy, U: Copy, V: Copy, W: Copy>(
    ret: *mut SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
    inner: *mut Domain<T>,
) where
    unique_ptr<TypedDomainConcept<T>, default_delete<TypedDomainConcept<T>>>: rt::Destroy,
    DomainModel<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        vector<T, allocator<T>>,
    >: rt::Destroy
        + domain_base::Construct<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        >,
    Domain<T>: rt::Destroy + ConstructMove<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), ()>,
    DomainModel<W, T>: TypedClone<T>,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: functional::New,
{
    {
        rt::temp!(t, Domain<T>);
        Domain::<T>::construct_copy::<U, V, W>(t.p(), inner);
        container_of_vector_domain::<T>(ret, t.live());
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn vector_of<T: Copy, Inner: Copy, U: Copy, V: Copy, W: Copy>(
    ret: *mut SequenceContainerOfImpl<vector<T, allocator<T>>, Inner, U, V, W>,
    inner: *mut Inner,
) where
    Inner: rt::Destroy + ConstructMove<*mut Inner, 0, (), (), (), (), (), (), (), (), (), ()>,
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Inner, U, V, W>,
        vector<T, allocator<T>>,
        Inner,
        U,
        V,
        W,
    >: container_of_impl::Construct<Inner>,
{
    {
        rt::temp!(t, Inner);
        <Inner as ConstructMove<*mut Inner, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(t.p(), inner);
        container_of::<SequenceContainerOfImpl<vector<T, allocator<T>>, Inner, U, V, W>, Inner>(ret, t.live());
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn vector_of_2<T: Copy, Inner: Copy, U: Copy, V: Copy, W: Copy>(
    ret: *mut SequenceContainerOfImpl<vector<T, allocator<T>>, Inner, U, V, W>,
    inner: *mut Inner,
) where
    Inner: rt::Destroy + NewWithZone<*mut Inner, (), false, (), (), false>,
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Inner, U, V, W>,
        vector<T, allocator<T>>,
        Inner,
        U,
        V,
        W,
    >: ConstructU8<Inner>,
{
    container_of_vector::<T, Inner, U, V, W>(
        ret,
        &mut rt::scoped(<Inner as NewWithZone<*mut Inner, (), false, (), (), false>>::new(inner)).0,
    );
}

pub unsafe fn array_of<T: Copy, Inner: Copy, const N: i32, const M: usize>(ret: *mut T, inner: *const Inner)
where
    *mut T: ApplyIndex<ArrayOfClosure<N, Inner>, M, (), (), (), (), (), (), ()>,
{
    // Use the above specialization, passing (copying) `inner` N times.
    <*mut T as ApplyIndex<ArrayOfClosure<N, Inner>, M, (), (), (), (), (), (), ()>>::apply_index(
        ret,
        ArrayOfClosure::<N, Inner> { inner },
    );
}

pub trait ApplyIndex<F, const N: usize, T, U, V, W, X, Y, Z>: Sized {
    unsafe fn apply_index(ret: Self, f: F);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayOfClosure<const N: i32, Inner> {
    pub inner: *const Inner,
}

#[cfg(feature = "unittests")]
rt::forward!(ArrayOfClosure<4, Domain<Simd128>> as CallWith3I_3<AggregateOfImplSimd128DomainSimd128Domain>: call(ret: *mut AggregateOfImplSimd128DomainSimd128Domain, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = ArrayOfClosure::<4, Domain<Simd128>>::call);
#[cfg(feature = "unittests")]
rt::forward!(ArrayOfClosure<3, Domain<Simd128>> as CallWithIsAndIs<AggregateOfImplSimd128DomainSimd128>: call(ret: *mut AggregateOfImplSimd128DomainSimd128, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = ArrayOfClosure::<3, Domain<Simd128>>::call);
#[cfg(feature = "unittests")]
rt::forward!(ArrayOfClosure<2, Domain<Simd128>> as CallWithIs<AggregateOfImplSimd128, (), (), (), (), (), ()>: call(ret: *mut AggregateOfImplSimd128, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) = ArrayOfClosure::<2, Domain<Simd128>>::call);
#[cfg(feature = "unittests")]
rt::forward!(ArrayOfClosure<4, ArbitraryImpl<i32>> as CallWith3I_3<AggregateOfImplI32ArbitraryImpl>: call(ret: *mut AggregateOfImplI32ArbitraryImpl, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = ArrayOfClosure::<4, ArbitraryImpl<i32>>::call);
#[cfg(feature = "unittests")]
rt::forward!(ArrayOfClosure<16, InRangeImpl<u8>> as CallWith15I_3<AggregateOfImplU8InRangeImplU8>: call(ret: *mut AggregateOfImplU8InRangeImplU8, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>, i_6: integral_constant<usize>, i_7: integral_constant<usize>, i_8: integral_constant<usize>, i_9: integral_constant<usize>, i_10: integral_constant<usize>, i_11: integral_constant<usize>, i_12: integral_constant<usize>, i_13: integral_constant<usize>, i_14: integral_constant<usize>, i_15: integral_constant<usize>, i_16: integral_constant<usize>) = ArrayOfClosure::<16, InRangeImpl<u8>>::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructorOfClosure<T, Inner0, Inner1, Inner2> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, Inner0, Inner1, Inner2)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructorOfClosureValType<Inner0> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Inner0>,
}

#[cfg(feature = "unittests")]
pub type ConstructorOfClosureFuzzBinopOp =
    ConstructorOfClosure<FuzzBinopOp, InRangeImpl<i32>, InRangeImpl<i32>, MapImplI32>;

#[cfg(feature = "unittests")]
pub type ConstructorOfClosureRefType =
    ConstructorOfClosure<RefType, VariantOfImplGenericKind, ElementOfImpl<SharedFlag>, ElementOfImpl<Nullability>>;

#[cfg(feature = "unittests")]
rt::forward!(ConstructorOfClosureValType<AggregateOfImpl_2> as CallWithBits<NumType, ValType>: call(this: *const Self, args: NumType) -> ValType = ConstructorOfClosureValType::<AggregateOfImpl_2>::call);

#[cfg(feature = "libv8.so")]
#[path = "../../../../embed/third_party/fuzztest/src/fuzztest/domain_core.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
