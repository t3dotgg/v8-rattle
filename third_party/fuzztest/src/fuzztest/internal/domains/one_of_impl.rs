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

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::include::v8_persistent_handle;
use crate::lib::functional;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::{bernoulli, uniform_bit_gen_ref};
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::cwchar::ConstexprWmemchr;
use crate::lib::functional::{Assign, New, NewCopy, NewMove, __policy_func, __policy_storage};
use crate::lib::json::value::Value;
use crate::lib::list::{ListCopyableAny, ListI8TupleAllocator, ListI8VariantTupleAllocator, ListString, ListVariant, list};
use crate::lib::map::MapValueString;
use crate::lib::memory::allocator;
use crate::lib::optional::{
    OptionalCopyableAnyListTuple, OptionalElementOfImplCorpusTypeTupleTuple,
    OptionalElementOfImplCorpusTypeTupleVariantTuple, OptionalMoveBaseCopyableAny,
    OptionalMoveBaseCopyableAnyVariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAnyListTuple,
    OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8, OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariant,
    OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    OptionalMoveBaseElementOfImplCorpusTypeVariantI8U16, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U8,
    OptionalMoveBaseI8TupleList, OptionalMoveBaseI8VariantTupleList, OptionalMoveBaseTrue, OptionalMoveBaseU16Vector,
    OptionalMoveBaseU8Vector, OptionalStorageBaseCopyableAny, OptionalStorageBaseCopyableAnyListTuple,
    OptionalStorageBaseElementOfImplCorpusTypeTupleU8U8, OptionalStorageBaseElementOfImplCorpusTypeTupleVariantTuple,
    OptionalStorageBaseI8TupleList, OptionalStorageBaseI8VariantTupleList, OptionalStorageBaseStringTupleListTuple,
    OptionalStorageBaseTupleListTupleVariantTupleListTuple, OptionalStorageBaseU16Vector, OptionalStorageBaseU8Vector,
    OptionalStringTupleListTuple, OptionalTupleListTupleVariantTupleListTuple, __optional_copy_base,
    __optional_destruct_base, __optional_move_base, nullopt_t, optional, optional_2,
};
use crate::lib::split_buffer::__split_buffer;
use crate::lib::string::{BasicStringShortI8, CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{
    Get, Get_2, Get_3, TupleElementOfImplCorpusTypeU8U8, TupleFnMapImpl, TupleFuzzExtMulPairwiseTreeElementOfImpl,
    TupleI32ArbitraryImplI32, TupleI8ElementOfImpl, TupleU16VectorSequenceContainerOfImpl, TupleU32InRangeImplU32,
    TupleU8VectorSequenceContainerOfImpl, TupleValueDomainValue, get_0_3, get_0_tuple_ref, get_0_tuple_ref_5, get_1_2,
    get_1_tuple_ref, get_1_tuple_ref_6, get_2_2, get_2_tuple_ref_4, get_3_tuple_ref_4, get_t_0_2, get_t_0_tuple,
    get_t_0_tuple_2, get_t_1, get_t_1_tuple, get_t_1_tuple_2, get_t_2_2, get_t_2_tuple, get_t_3, tuple, tuple_2,
    tuple_3,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::in_place_index_t;
use crate::lib::variant::{
    AccessBase, AssignmentCopyableAnyCopyableAny, AssignmentElementOfImplCorpusTypeTraitsElementOfImplCorpusType,
    AssignmentElementOfImplCorpusTypeTraitsI8U16, AssignmentElementOfImplCorpusTypeTraitsI8U8, AssignmentList,
    BaseCopyableAnyCopyableAnyListTuple, BaseElementOfImplCorpusTypeElementOfImplCorpusType, CopyAssignmentCopyableAny,
    CopyAssignmentCopyableAnyListTuple, CopyAssignmentElementOfImplCorpusTypeTupleTuple, CopyAssignmentI8U16,
    CopyAssignmentI8U8, CopyAssignmentTriviallyAvailable, CopyAssignmentTupleListTupleVariantTupleListTuple,
    CopyConstructorTriviallyAvailable, Emplace, Emplace_2, Emplace_5, Emplace_6, Emplace_7, GetAlt, GetAlt_15,
    GetAlt_16, GetAlt_17, GetAlt_18, GetAlt_2, GetAlt_3, GetAlt_6, GetAlt_7, GetAlt_8, ImplCopyableAnyCopyableAny,
    ImplCopyableAnyCopyableAnyListTuple, ImplElementOfImplCorpusTypeI8U16, ImplElementOfImplCorpusTypeI8U8,
    ImplElementOfImplCorpusTypeTupleVariantTuple, ImplTuple, Index, New_3, TraitsCopyableAnyCopyableAnyListTuple,
    TraitsElementOfImplCorpusType, UnionAvailable, UnionAvailable_2, UnionAvailable_3, UnionAvailable_5,
    UnionElementOfImplCorpusTypeI32, UnionElementOfImplCorpusTypeI8U16, UnionElementOfImplCorpusTypeI8U8,
    UnionElementOfImplCorpusTypeTupleVariantTuple, UnionElementOfImplCorpusTypeU32, UnionI8, UnionTriviallyAvailable,
    UnionTriviallyAvailable_2, UnionTupleListTupleVariantTupleListTuple0, ValuelessByException, VariantCopyableAny,
    VariantCopyableAnyListTuple, VariantElementOfImplCorpusTypeElementOfImplCorpusType,
    VariantElementOfImplCorpusTypeI8, VariantFlag, VariantI32, VariantI8U16, VariantI8U8,
    VariantTupleListTupleVariantTupleListTuple, VariantU32ElementOfImplCorpusType, __base, __base_2, __base_3,
    __copy_assignment, __copy_constructor, __impl, __traits, __traits_2, __traits_3, __union, __variant, get, get_v,
    get_v_2, get_variant_ref, variant, variant_2, variant_3,
};
use crate::lib::vector::{VectorConstructTransaction, VectorU16Allocator, VectorValueAllocator, VectorWasmType, vector};
use crate::src::copies::lib::utility::{IN_PLACE_INDEX_0, IN_PLACE_INDEX_1, IN_PLACE_INDEX_2, IN_PLACE_INDEX_3};
use crate::src::regexp::regexp_flags::Flag;
use crate::test_::unittests::copies::lib::optional::OptionalMoveBaseList;
use crate::test_::unittests::copies::lib::utility::{
    IN_PLACE_INDEX_0_STATIC, IN_PLACE_INDEX_1_STATIC, IN_PLACE_INDEX_2_STATIC, IN_PLACE_INDEX_3_STATIC,
};
use crate::test_::unittests::copies::lib::variant::{
    UnionCopyableAny0CopyableAny, VariantElementOfImplCorpusTypeTupleTuple, VariantElementOfImplCorpusTypeVariantTuple,
};
use crate::test_::unittests::regexp::regexp_fuzzer::ArbitraryBytesClosure;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzExtMulPairwiseTree;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{NumType, RecursionGroup, ValType};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::domain_core;
use crate::third_party::fuzztest::src::fuzztest::domain_core::{ConstructorOfClosureValType, GetValue, Mutate};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{
    aggregate_of_impl, bit_flag_combination_of_impl, container_of_impl, domain_type_erasure, in_grammar_impl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplStringArbitraryImplStringPair, AggregateOfImplSubType, FromValue_2, Init, ParseCorpus,
    ParseCorpus_2, SerializeCorpus, ValidateCorpusValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, ContainerOfImplBase, ContainerOfImplBaseArbitraryBytesClosureI8U16,
    ContainerOfImplBaseArbitraryBytesClosureI8U8, ContainerOfImplBaseArbitraryBytesClosureU16,
    ContainerOfImplBaseArbitraryBytesClosureU8, ContainerOfImplBaseU16, ContainerOfImplBaseU8, SequenceContainerOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl, SequenceContainerOfImplBase,
    SequenceContainerOfImplBaseArbitraryBytesClosureI8U16, SequenceContainerOfImplBaseArbitraryBytesClosureI8U8,
    SequenceContainerOfImplBaseArbitraryBytesClosureU16, SequenceContainerOfImplBaseArbitraryBytesClosureU8,
    SequenceContainerOfImplBaseU16, SequenceContainerOfImplBaseU8, SequenceContainerOfImplU16,
    SequenceContainerOfImplU8, SequenceContainerOfImplValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseConstructorOfClosureMapImplOneOfImpl, DomainBaseFlagBitFlagCombinationOfImpl,
    DomainBaseFlagBitFlagCombinationOfImplOneOfImpl, DomainBaseFuzzExtMulPairwiseTreeElementOfImplOneOfImpl,
    DomainBaseI32ElementOfImplOneOfImpl, DomainBaseI8InRangeImpl, DomainBaseI8InRangeImplOneOfImpl,
    DomainBaseRecursionGroupAggregateOfImplOneOfImpl, DomainBaseU16VectorElementOfImplOneOfImpl,
    DomainBaseU32ElementOfImplOneOfImpl, DomainBaseU8VectorElementOfImplOneOfImpl, DomainBaseValueDomainOneOfImplFn,
    DomainBaseValueDomainOneOfImplValue, ReportBadSeedAndExit,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    DomainModel, TypedDomainConceptVtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    GetPrinter, MapImpl, MapImplMutateClosure, MapImplNumType, MapImplNumTypeVariant, MapImplStringMap, MapImplU8,
    MapImplValidateCorpusValueClosure, MapImplValueVector,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers::{
    ParseWithDomainVariantClosure, SerializeWithDomainVariant, SerializeWithDomainVariantClosure_3,
    parse_with_domain_variant, parse_with_domain_variant_element_of_impl_corpus_type,
    parse_with_domain_variant_recursion_group, parse_with_domain_variant_tuple, parse_with_domain_variant_variant,
    serialize_with_domain_variant, serialize_with_domain_variant_tuple, serialize_with_domain_variant_tuple_2,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    ApplyIndex_3, ApplyIndex_4, SwitchClosure, apply_index, apply_index_from_value_closure_2,
    apply_index_from_value_closure_2_2, apply_index_from_value_closure_2_3, apply_index_from_value_closure_2_4,
    apply_index_from_value_closure_2_5, apply_index_from_value_closure_2_6, apply_index_from_value_closure_3_2,
    apply_index_from_value_closure_3_3, switch, switch_2, switch_3,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::status::prefix;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    VariantPrinter, VariantPrinterU16, VariantPrinterU8, VariantPrinterValueValue, VariantPrinter_3,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplValue {
    pub base: DomainBaseValueDomainOneOfImplValue,
    pub domains: TupleValueDomainValue,
}

impl OneOfImplValue {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        DomainBaseValueDomainOneOfImplValue::construct_copy(
            this as *mut DomainBaseValueDomainOneOfImplValue,
            p1 as *const DomainBaseValueDomainOneOfImplValue,
        );
        TupleValueDomainValue::construct_copy(&raw mut (*this).domains, &raw const (*p1).domains);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBaseValueDomainOneOfImplValue) =
            DomainBaseValueDomainOneOfImplValue::new_move(p1 as *mut DomainBaseValueDomainOneOfImplValue);
        TupleValueDomainValue::construct_move(&raw mut (*this).domains, &raw mut (*p1).domains);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleValueDomainValue::destroy(&raw mut (*this).domains);
        DomainBaseValueDomainOneOfImplValue::destroy_2(this as *mut DomainBaseValueDomainOneOfImplValue);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domains: *mut Domain<Value>,
        domains_2: *mut Domain<Value>,
        domains_3: *mut Domain<Value>,
        domains_4: *mut Domain<Value>,
    ) {
        *(this as *mut DomainBaseValueDomainOneOfImplValue) = DomainBaseValueDomainOneOfImplValue::new();
        TupleValueDomainValue::construct_with_u(&raw mut (*this).domains, domains, domains_2, domains_3, domains_4);
    }

    #[inline]
    pub unsafe fn init(ret: *mut VariantCopyableAny, this: *mut Self, mut prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_2<VariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAny>);
            DomainBaseValueDomainOneOfImplValue::maybe_get_random_seed::<(), (), ()>(
                &raw mut seed,
                this as *mut DomainBaseValueDomainOneOfImplValue,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<VariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAny>::to_bool(&raw const seed)
            {
                VariantCopyableAny::construct_copy(
                    ret,
                    optional_2::<VariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAny>::deref_mut(
                        &raw mut seed,
                    ),
                );
                return;
            }
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        switch_2::<VariantCopyableAny, OneOfImplInitClosureValue, 4>(
            ret,
            uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(&raw mut prng, 0, NUM_DOMAINS_2),
            OneOfImplInitClosureValue { this_: this, prng: &raw mut prng, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut VariantCopyableAny,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if NUM_DOMAINS_2 > 1 && !only_shrink && bernoulli(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(&raw mut prng, 1, NUM_DOMAINS_2);
            let mut index = VariantCopyableAny::index(val);
            index = index.wrapping_add(offset);
            if index >= NUM_DOMAINS_2 {
                index -= NUM_DOMAINS_2;
            }
            switch::<OneOfImplMutateClosureValue, 4>(
                index,
                OneOfImplMutateClosureValue { this_: this, val, prng: &raw mut prng, _of: std::marker::PhantomData },
            );
        } else {
            switch::<OneOfImplMutateClosureValue_2, 4>(
                VariantCopyableAny::index(val),
                OneOfImplMutateClosureValue_2 {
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
    pub unsafe fn get_value(ret: *mut Value, this: *const Self, v: *const VariantCopyableAny) {
        switch_2::<Value, OneOfImplGetValueClosureValue, 4>(
            ret,
            VariantCopyableAny::index(v),
            OneOfImplGetValueClosureValue { this_: this, v, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn from_value(
        ret: *mut optional_2<VariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAny>,
        this: *const Self,
        v: *const Value,
    ) {
        *ret = optional_2::<VariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAny>::new();
        let _res = rt::guard(ret);
        let try_one_corpus = OneOfImplFromValueClosureValue { this_: this, v, res: ret, _of: std::marker::PhantomData };
        apply_index::<
            OneOfImplFromValueClosureValue_2,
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
        >(OneOfImplFromValueClosureValue_2 {
            try_one_corpus: &raw const try_one_corpus,
            _of: std::marker::PhantomData,
        });
        core::mem::forget(_res);
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> VariantPrinterValueValue {
        VariantPrinterValueValue { inner: &raw const (*this).domains }
    }

    #[inline]
    pub unsafe fn parse_corpus(
        ret: *mut optional_2<VariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAny>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        parse_with_domain_variant::<
            CopyableAny,
            CopyableAny,
            CopyableAny,
            CopyableAny,
            UnionCopyableAny0CopyableAny,
            Domain<Value>,
            Domain<Value>,
            Domain<Value>,
            Domain<Value>,
        >(ret, &raw const (*this).domains, obj);
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const VariantCopyableAny) {
        serialize_with_domain_variant::<
            Domain<Value>,
            Domain<Value>,
            Domain<Value>,
            Domain<Value>,
            CopyableAny,
            CopyableAny,
            CopyableAny,
            CopyableAny,
            UnionCopyableAny0CopyableAny,
        >(ret, &raw const (*this).domains, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const VariantCopyableAny) {
        switch_2::<Status, OneOfImplValidateCorpusValueClosureValue, 4>(
            ret,
            VariantCopyableAny::index(corpus_value),
            OneOfImplValidateCorpusValueClosureValue { this_: this, corpus_value, _of: std::marker::PhantomData },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplMapImpl<
    Inner0,
    Inner1,
    Inner2,
    T = Value,
    U = CopyableAny,
    V = tuple<list<U, allocator<U>>>,
    W = tuple<
        list<
            tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, U>,
            allocator<tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, U>>,
        >,
    >,
    X = __copy_constructor<__traits_2<U, V, W>, __base<1, U, V, W, UnionAvailable<0, U, V, W, 1, 2, 3>>>,
> {
    pub base: DomainBase<
        OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
        T,
        variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>,
    >,
    pub domains: tuple_3<Inner0, Inner1, Inner2>,
    pub _of: std::marker::PhantomData<(T, U, V, W, X)>,
}

pub type OneOfImplFn = OneOfImplMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>;

impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>
{
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        vector<
            variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>,
            allocator<variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>>,
        >: ConstructCopy<
                *const vector<
                    variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>,
                    allocator<variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>>,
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
                0,
            >,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
        Inner0: ConstructCopy<*const Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        Inner1: ConstructCopy<*const Inner1, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        Inner2: ConstructCopy<*const Inner2, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <DomainBase<
            OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
            T,
            variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>,
        >>::construct_copy(
            this as *mut DomainBase<Self, T, variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>>,
            p1 as *const DomainBase<Self, T, variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>>,
        );
        tuple_3::<Inner0, Inner1, Inner2>::construct_copy(&raw mut (*this).domains, &raw const (*p1).domains);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        tuple_3<Inner0, Inner1, Inner2>:
            ConstructCopy<*mut tuple_3<Inner0, Inner1, Inner2>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        *(this as *mut DomainBase<Self, T, variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>>) = <DomainBase<
            OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
            T,
            variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>,
        >>::new_move(
            p1 as *mut DomainBase<Self, T, variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>>,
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
        >>::construct_copy(&raw mut (*this).domains, &raw mut (*p1).domains);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, domains: *mut Inner0, domains_2: *mut Inner1, domains_3: *mut Inner2)
    where
        DomainModel<Self, T>: rt::Destroy + domain_type_erasure::Construct<Self>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: New,
        tuple_3<Inner0, Inner1, Inner2>: crate::lib::tuple::Construct<*mut Inner0, *mut Inner1, Inner2>,
    {
        *(this as *mut DomainBase<Self, T, variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>>) = <DomainBase<
            OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
            T,
            variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>,
        >>::new(
        );
        <tuple_3<Inner0, Inner1, Inner2> as crate::lib::tuple::Construct<*mut Inner0, *mut Inner1, Inner2>>::construct(
            &raw mut (*this).domains,
            domains,
            domains_2,
            domains_3,
        );
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) where
        variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>: Index,
        SwitchClosure<3, OneOfImplMutateClosureMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>>:
            aggregate_of_impl::Call_2<
                    *const Option<unsafe fn(*mut OneOfImplMutateClosureMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>)>,
                >,
        SwitchClosure<3, OneOfImplMutateClosureMapImpl_2<Inner0, Inner1, Inner2, T, U, V, W, X>>:
            aggregate_of_impl::Call_2<
                    *const Option<
                        unsafe fn(*mut OneOfImplMutateClosureMapImpl_2<Inner0, Inner1, Inner2, T, U, V, W, X>),
                    >,
                >,
    {
        // Switch to another domain 1% of the time when not reducing.
        if NUM_DOMAINS_MAP_IMPL > 1 && !only_shrink && bernoulli(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset =
                uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(&raw mut prng, 1, NUM_DOMAINS_MAP_IMPL);
            let mut index = <variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>> as Index>::index(val);
            index = index.wrapping_add(offset);
            if index >= NUM_DOMAINS_MAP_IMPL {
                index -= NUM_DOMAINS_MAP_IMPL;
            }
            switch::<OneOfImplMutateClosureMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>, 3>(
                index,
                OneOfImplMutateClosureMapImpl::<Inner0, Inner1, Inner2, T, U, V, W, X> {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    _of: std::marker::PhantomData,
                },
            );
        } else {
            switch::<OneOfImplMutateClosureMapImpl_2<Inner0, Inner1, Inner2, T, U, V, W, X>, 3>(
                <variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>> as Index>::index(val),
                OneOfImplMutateClosureMapImpl_2::<Inner0, Inner1, Inner2, T, U, V, W, X> {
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
    pub unsafe fn get_printer(this: *const Self) -> VariantPrinter_3<Inner0, Inner1, Inner2> {
        VariantPrinter_3::<Inner0, Inner1, Inner2> { inner: &raw const (*this).domains }
    }

    #[inline]
    pub unsafe fn serialize_corpus(
        ret: *mut IRObject,
        this: *const Self,
        v: *const variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>,
    ) where
        variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>: Index,
        SwitchClosure<
            3,
            SerializeWithDomainVariantClosure_3<
                Inner0,
                Inner1,
                Inner2,
                variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>,
            >,
        >: aggregate_of_impl::Call_2<
                *const Option<
                    unsafe fn(
                        *mut SerializeWithDomainVariantClosure_3<
                            Inner0,
                            Inner1,
                            Inner2,
                            variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>,
                        >,
                    ),
                >,
            >,
    {
        serialize_with_domain_variant_tuple::<
            Inner0,
            Inner1,
            Inner2,
            variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>,
        >(ret, &raw const (*this).domains, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>,
    ) where
        variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>: Index,
        SwitchClosure<3, OneOfImplValidateCorpusValueClosureMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>>:
            aggregate_of_impl::Call_2<
                    *const Option<
                        unsafe fn(
                            *mut Status,
                            *mut OneOfImplValidateCorpusValueClosureMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
                        ),
                    >,
                >,
    {
        switch_2::<Status, OneOfImplValidateCorpusValueClosureMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>, 3>(
            ret,
            <variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>> as Index>::index(corpus_value),
            OneOfImplValidateCorpusValueClosureMapImpl::<Inner0, Inner1, Inner2, T, U, V, W, X> {
                this_: this,
                corpus_value,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl OneOfImplFn {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleFnMapImpl::destroy_value(&raw mut (*this).domains);
        DomainBaseValueDomainOneOfImplFn::destroy_2(this as *mut DomainBaseValueDomainOneOfImplFn);
    }

    #[inline]
    pub unsafe fn init(ret: *mut VariantCopyableAnyListTuple, this: *mut Self, mut prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_2<VariantCopyableAnyListTuple, OptionalMoveBaseCopyableAnyVariantCopyableAnyListTuple>);
            DomainBaseValueDomainOneOfImplFn::maybe_get_random_seed::<(), (), ()>(
                &raw mut seed,
                this as *mut DomainBaseValueDomainOneOfImplFn,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<VariantCopyableAnyListTuple, OptionalMoveBaseCopyableAnyVariantCopyableAnyListTuple>::to_bool(&raw const seed) {
                VariantCopyableAnyListTuple::construct_copy(ret, optional_2::<VariantCopyableAnyListTuple, OptionalMoveBaseCopyableAnyVariantCopyableAnyListTuple>::deref_mut(&raw mut seed));
                return;
            }
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        switch_2::<VariantCopyableAnyListTuple, OneOfImplInitClosureFn, 3>(
            ret,
            uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(&raw mut prng, 0, NUM_DOMAINS_MAP_IMPL),
            OneOfImplInitClosureFn { this_: this, prng: &raw mut prng, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn get_value(ret: *mut Value, this: *const Self, v: *const VariantCopyableAnyListTuple) {
        switch_2::<Value, OneOfImplGetValueClosureFn, 3>(
            ret,
            VariantCopyableAnyListTuple::index_2(v),
            OneOfImplGetValueClosureFn { this_: this, v, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn from_value(
        ret: *mut optional_2<VariantCopyableAnyListTuple, OptionalMoveBaseCopyableAnyVariantCopyableAnyListTuple>,
        this: *const Self,
        v: *const Value,
    ) {
        *ret = optional_2::<VariantCopyableAnyListTuple, OptionalMoveBaseCopyableAnyVariantCopyableAnyListTuple>::new();
        let _res = rt::guard(ret);
        let try_one_corpus = OneOfImplFromValueClosureFn { this_: this, v, res: ret, _of: std::marker::PhantomData };
        apply_index_from_value_closure_3_3(OneOfImplFromValueClosureFn_2 {
            try_one_corpus: &raw const try_one_corpus,
            _of: std::marker::PhantomData,
        });
        core::mem::forget(_res);
    }

    #[inline]
    pub unsafe fn parse_corpus(
        ret: *mut optional_2<VariantCopyableAnyListTuple, OptionalMoveBaseCopyableAnyVariantCopyableAnyListTuple>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        parse_with_domain_variant_variant::<
            VariantCopyableAnyListTuple,
            Domain<Value>,
            MapImplValueVector,
            MapImplStringMap,
        >(ret, &raw const (*this).domains, obj);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplRecursionGroup {
    pub base: DomainBaseRecursionGroupAggregateOfImplOneOfImpl,
    pub domains: tuple_2<AggregateOfImplSubType, AggregateOfImplSubType>,
}

impl OneOfImplRecursionGroup {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        DomainBaseRecursionGroupAggregateOfImplOneOfImpl::construct_copy(
            this as *mut DomainBaseRecursionGroupAggregateOfImplOneOfImpl,
            p1 as *const DomainBaseRecursionGroupAggregateOfImplOneOfImpl,
        );
        tuple_2::<AggregateOfImplSubType, AggregateOfImplSubType>::construct_copy(
            &raw mut (*this).domains,
            &raw const (*p1).domains,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBaseRecursionGroupAggregateOfImplOneOfImpl) =
            DomainBaseRecursionGroupAggregateOfImplOneOfImpl::new_move(
                p1 as *mut DomainBaseRecursionGroupAggregateOfImplOneOfImpl,
            );
        tuple_2::<AggregateOfImplSubType, AggregateOfImplSubType>::construct_move(
            &raw mut (*this).domains,
            &raw mut (*p1).domains,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        tuple_2::<AggregateOfImplSubType, AggregateOfImplSubType>::destroy_recursion_group(&raw mut (*this).domains);
        DomainBaseRecursionGroupAggregateOfImplOneOfImpl::destroy(
            this as *mut DomainBaseRecursionGroupAggregateOfImplOneOfImpl,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domains: *mut AggregateOfImplSubType,
        domains_2: *mut AggregateOfImplSubType,
    ) {
        *(this as *mut DomainBaseRecursionGroupAggregateOfImplOneOfImpl) =
            DomainBaseRecursionGroupAggregateOfImplOneOfImpl::new();
        tuple_2::<AggregateOfImplSubType, AggregateOfImplSubType>::construct_with_u(
            &raw mut (*this).domains,
            domains,
            domains_2,
        );
    }

    #[inline]
    pub unsafe fn init(ret: *mut VariantTupleListTupleVariantTupleListTuple, this: *mut Self, mut prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_2<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>);
            DomainBaseRecursionGroupAggregateOfImplOneOfImpl::maybe_get_random_seed_recursion_group(
                &raw mut seed,
                this as *mut DomainBaseRecursionGroupAggregateOfImplOneOfImpl,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>::to_bool_list(
                &raw const seed,
            ) {
                VariantTupleListTupleVariantTupleListTuple::construct_copy(
                    ret,
                    optional_2::<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>::deref_mut_list(
                        &raw mut seed,
                    ),
                );
                return;
            }
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        switch_2::<VariantTupleListTupleVariantTupleListTuple, OneOfImplInitClosureRecursionGroup, 2>(
            ret,
            uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(&raw mut prng, 0, NUM_DOMAINS),
            OneOfImplInitClosureRecursionGroup { this_: this, prng: &raw mut prng },
        );
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut VariantTupleListTupleVariantTupleListTuple,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if NUM_DOMAINS > 1 && !only_shrink && bernoulli(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(&raw mut prng, 1, NUM_DOMAINS);
            let mut index = VariantTupleListTupleVariantTupleListTuple::index(val);
            index = index.wrapping_add(offset);
            if index >= NUM_DOMAINS {
                index -= NUM_DOMAINS;
            }
            switch::<OneOfImplMutateClosureRecursionGroup, 2>(
                index,
                OneOfImplMutateClosureRecursionGroup { this_: this, val, prng: &raw mut prng },
            );
        } else {
            switch::<OneOfImplMutateClosureRecursionGroup_2, 2>(
                VariantTupleListTupleVariantTupleListTuple::index(val),
                OneOfImplMutateClosureRecursionGroup_2 {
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
        ret: *mut RecursionGroup,
        this: *const Self,
        v: *const VariantTupleListTupleVariantTupleListTuple,
    ) {
        switch_2::<RecursionGroup, OneOfImplGetValueClosureRecursionGroup, 2>(
            ret,
            VariantTupleListTupleVariantTupleListTuple::index(v),
            OneOfImplGetValueClosureRecursionGroup { this_: this, v },
        );
    }

    #[inline]
    pub unsafe fn from_value(
        ret: *mut optional_2<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>,
        this: *const Self,
        v: *const RecursionGroup,
    ) {
        *ret = optional_2::<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>::new();
        let _res = rt::guard(ret);
        let try_one_corpus = OneOfImplFromValueClosureRecursionGroup_2 { this_: this, v, res: ret };
        apply_index_from_value_closure_2_6(OneOfImplFromValueClosureRecursionGroup {
            try_one_corpus: &raw const try_one_corpus,
        });
        core::mem::forget(_res);
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> VariantPrinter<AggregateOfImplSubType, AggregateOfImplSubType> {
        VariantPrinter::<AggregateOfImplSubType, AggregateOfImplSubType> { inner: &raw const (*this).domains }
    }

    #[inline]
    pub unsafe fn parse_corpus(
        ret: *mut optional_2<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        parse_with_domain_variant_recursion_group(ret, &raw const (*this).domains, obj);
    }

    #[inline]
    pub unsafe fn serialize_corpus(
        ret: *mut IRObject,
        this: *const Self,
        v: *const VariantTupleListTupleVariantTupleListTuple,
    ) {
        serialize_with_domain_variant_tuple_2(ret, &raw const (*this).domains, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const VariantTupleListTupleVariantTupleListTuple,
    ) {
        switch_2::<Status, OneOfImplValidateCorpusValueClosureRecursionGroup, 2>(
            ret,
            VariantTupleListTupleVariantTupleListTuple::index(corpus_value),
            OneOfImplValidateCorpusValueClosureRecursionGroup { this_: this, corpus_value },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImpl<
    Inner0,
    Inner1,
    T,
    U = variant_2<ElementOfImplCorpusType, T, UnionTriviallyAvailable<0, ElementOfImplCorpusType, T, 1, 2>>,
> {
    pub base: DomainBase<OneOfImpl<Inner0, Inner1, T, U>, T, U>,
    pub domains: tuple_2<Inner0, Inner1>,
    pub _of: std::marker::PhantomData<(T, U)>,
}

pub type OneOfImplFlag = OneOfImpl<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl, Flag, VariantFlag>;

impl OneOfImplFlag {
    #[inline]
    pub unsafe fn construct_copy_flag(this: *mut Self, p1: *const Self) {
        DomainBaseFlagBitFlagCombinationOfImplOneOfImpl::construct_copy_domain_base(
            this as *mut DomainBaseFlagBitFlagCombinationOfImplOneOfImpl,
            p1 as *const DomainBaseFlagBitFlagCombinationOfImplOneOfImpl,
        );
        tuple_2::<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl>::construct_copy(
            &raw mut (*this).domains,
            &raw const (*p1).domains,
        );
    }

    #[inline]
    pub unsafe fn construct_move_flag(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBaseFlagBitFlagCombinationOfImplOneOfImpl) =
            DomainBaseFlagBitFlagCombinationOfImplOneOfImpl::new_move_domain_base_move(
                p1 as *mut DomainBaseFlagBitFlagCombinationOfImplOneOfImpl,
            );
        tuple_2::<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl>::construct_move_tuple_move(
            &raw mut (*this).domains,
            &raw mut (*p1).domains,
        );
    }

    #[inline]
    pub unsafe fn destroy_flag(this: *mut Self) {
        tuple_2::<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl>::destroy(&raw mut (*this).domains);
        DomainBaseFlagBitFlagCombinationOfImplOneOfImpl::destroy_6(
            this as *mut DomainBaseFlagBitFlagCombinationOfImplOneOfImpl,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domains: *mut BitFlagCombinationOfImpl,
        domains_2: *mut BitFlagCombinationOfImpl,
    ) {
        *(this as *mut DomainBaseFlagBitFlagCombinationOfImplOneOfImpl) =
            DomainBaseFlagBitFlagCombinationOfImplOneOfImpl::new_2();
        tuple_2::<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl>::construct_with_u_move(
            &raw mut (*this).domains,
            domains,
            domains_2,
        );
    }

    #[inline]
    pub unsafe fn init_flag(this: *mut Self, mut prng: BitGenRef) -> VariantFlag {
        let mut seed = DomainBaseFlagBitFlagCombinationOfImplOneOfImpl::maybe_get_random_seed_flag_bit_flag_combination_of_impl_one_of_impl(this as *mut DomainBaseFlagBitFlagCombinationOfImplOneOfImpl, prng);
        if seed.to_bool() {
            return *optional::<VariantFlag>::deref_mut(&raw mut seed);
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        switch_3::<OneOfImplInitClosureFlag, VariantFlag, 2>(
            uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(&raw mut prng, 0, NUM_DOMAINS),
            OneOfImplInitClosureFlag { this_: this, prng: &raw mut prng, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn from_value(this: *const Self, v: *const Flag) -> optional<VariantFlag> {
        let mut res = optional::<VariantFlag>::new();
        let try_one_corpus =
            OneOfImplFromValueClosureFlag { this_: this, v, res: &raw mut res, _of: std::marker::PhantomData };
        apply_index_from_value_closure_2_4(OneOfImplFromValueClosureFlag_2 {
            try_one_corpus: &raw const try_one_corpus,
            _of: std::marker::PhantomData,
        });
        res
    }
}

pub type OneOfImplI32 = OneOfImpl<ElementOfImpl<i32>, ArbitraryImpl<i32>, i32>;

impl<Inner0: Copy, Inner1: Copy, T: Copy, U: Copy> OneOfImpl<Inner0, Inner1, T, U> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        vector<U, allocator<U>>:
            ConstructCopy<*const vector<U, allocator<U>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
        Inner0: ConstructCopy<*const Inner0, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        Inner1: ConstructCopy<*const Inner1, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <DomainBase<OneOfImpl<Inner0, Inner1, T, U>, T, U>>::construct_copy(
            this as *mut DomainBase<Self, T, U>,
            p1 as *const DomainBase<Self, T, U>,
        );
        tuple_2::<Inner0, Inner1>::construct_copy(&raw mut (*this).domains, &raw const (*p1).domains);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        tuple_2<Inner0, Inner1>:
            ConstructCopy<*mut tuple_2<Inner0, Inner1>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        *(this as *mut DomainBase<Self, T, U>) =
            <DomainBase<OneOfImpl<Inner0, Inner1, T, U>, T, U>>::new_move(p1 as *mut DomainBase<Self, T, U>);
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
        >>::construct_copy(&raw mut (*this).domains, &raw mut (*p1).domains);
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> VariantPrinter<Inner0, Inner1> {
        VariantPrinter::<Inner0, Inner1> { inner: &raw const (*this).domains }
    }

    #[inline]
    pub unsafe fn parse_corpus<V: Copy>(this: *const Self, obj: *const IRObject) -> V
    where
        V: modules_fuzztest::New<nullopt_t, false, (), (), (), false>,
        SwitchClosure<2, ParseWithDomainVariantClosure<Inner0, Inner1, U>>: aggregate_of_impl::Call<
                *const Option<unsafe fn(*mut ParseWithDomainVariantClosure<Inner0, Inner1, U>) -> V>,
                (),
                (),
            >,
    {
        parse_with_domain_variant_tuple::<Inner0, Inner1, V, U>(&raw const (*this).domains, obj)
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const U)
    where
        *mut IRObject: SerializeWithDomainVariant<Inner0, Inner1, U>,
    {
        <*mut IRObject as SerializeWithDomainVariant<Inner0, Inner1, U>>::serialize_with_domain_variant(
            ret,
            &raw const (*this).domains,
            v,
        );
    }
}

impl<Inner0: Copy, Inner1: Copy, T: Copy, U: Copy, V: Copy, W: Copy> OneOfImpl<Inner0, Inner1, T, variant_2<U, V, W>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Inner1: Destroy<(), (), (), 0, 0, 0>,
        Inner0: Destroy<(), (), (), 0, 0, 0>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    {
        tuple_2::<Inner0, Inner1>::destroy(&raw mut (*this).domains);
        <DomainBase<OneOfImpl<Inner0, Inner1, T, variant_2<U, V, W>>, T, variant_2<U, V, W>>>::destroy(
            this as *mut DomainBase<Self, T, variant_2<U, V, W>>,
        );
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> variant_2<U, V, W>
    where
        vector<T, allocator<T>>: rt::Destroy,
        __split_buffer<variant_2<U, V, W>>: rt::Destroy,
        Self: FromValue<T, U, V, W>,
        DomainBase<Self, T, variant_2<U, V, W>>: ReportBadSeedAndExit<T>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
        SwitchClosure<2, OneOfImplInitClosure<Inner0, Inner1, T, variant_2<U, V, W>>>: aggregate_of_impl::Call<
                *const Option<
                    unsafe fn(*mut OneOfImplInitClosure<Inner0, Inner1, T, variant_2<U, V, W>>) -> variant_2<U, V, W>,
                >,
                (),
                (),
            >,
        SwitchClosure<2, OneOfImplValidateCorpusValueClosure<Inner0, Inner1, T, variant_2<U, V, W>>>:
            aggregate_of_impl::Call<
                    *const Option<
                        unsafe fn(
                            *mut Status,
                            *mut OneOfImplValidateCorpusValueClosure<Inner0, Inner1, T, variant_2<U, V, W>>,
                        ),
                    >,
                    (),
                    (),
                >,
    {
        let mut seed = <DomainBase<OneOfImpl<Inner0, Inner1, T, variant_2<U, V, W>>, T, variant_2<U, V, W>>>::maybe_get_random_seed_bit_gen_ref::<optional<variant_2<U, V, W>>>(this as *mut DomainBase<Self, T, variant_2<U, V, W>>, prng);
        if optional::<variant_2<U, V, W>>::to_bool_2(&raw const seed) {
            return *optional::<variant_2<U, V, W>>::deref_mut_2(&raw mut seed);
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        switch_3::<OneOfImplInitClosure<Inner0, Inner1, T, variant_2<U, V, W>>, variant_2<U, V, W>, 2>(
            uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(&raw mut prng, 0, NUM_DOMAINS),
            OneOfImplInitClosure::<Inner0, Inner1, T, variant_2<U, V, W>> {
                this_: this,
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
        )
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut variant_2<U, V, W>,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) where
        SwitchClosure<2, OneOfImplMutateClosure_2<Inner0, Inner1, T, variant_2<U, V, W>>>: aggregate_of_impl::Call<
                *const Option<unsafe fn(*mut OneOfImplMutateClosure_2<Inner0, Inner1, T, variant_2<U, V, W>>)>,
                (),
                (),
            >,
        SwitchClosure<2, OneOfImplMutateClosure<Inner0, Inner1, T, variant_2<U, V, W>>>: aggregate_of_impl::Call<
                *const Option<unsafe fn(*mut OneOfImplMutateClosure<Inner0, Inner1, T, variant_2<U, V, W>>)>,
                (),
                (),
            >,
    {
        // Switch to another domain 1% of the time when not reducing.
        if NUM_DOMAINS > 1 && !only_shrink && bernoulli(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(&raw mut prng, 1, NUM_DOMAINS);
            let mut index = (*val).index();
            index = index.wrapping_add(offset);
            if index >= NUM_DOMAINS {
                index -= NUM_DOMAINS;
            }
            switch::<OneOfImplMutateClosure_2<Inner0, Inner1, T, variant_2<U, V, W>>, 2>(
                index,
                OneOfImplMutateClosure_2::<Inner0, Inner1, T, variant_2<U, V, W>> {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    _of: std::marker::PhantomData,
                },
            );
        } else {
            switch::<OneOfImplMutateClosure<Inner0, Inner1, T, variant_2<U, V, W>>, 2>(
                (*val).index(),
                OneOfImplMutateClosure::<Inner0, Inner1, T, variant_2<U, V, W>> {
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
    pub unsafe fn get_value(this: *const Self, v: *const variant_2<U, V, W>) -> T
    where
        SwitchClosure<2, OneOfImplGetValueClosure<Inner0, Inner1, T, variant_2<U, V, W>>>: aggregate_of_impl::Call<
                *const Option<unsafe fn(*mut OneOfImplGetValueClosure<Inner0, Inner1, T, variant_2<U, V, W>>) -> T>,
                (),
                (),
            >,
    {
        switch_3::<OneOfImplGetValueClosure<Inner0, Inner1, T, variant_2<U, V, W>>, T, 2>(
            (*v).index(),
            OneOfImplGetValueClosure::<Inner0, Inner1, T, variant_2<U, V, W>> {
                this_: this,
                v,
                _of: std::marker::PhantomData,
            },
        )
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const variant_2<U, V, W>)
    where
        SwitchClosure<2, OneOfImplValidateCorpusValueClosure<Inner0, Inner1, T, variant_2<U, V, W>>>:
            aggregate_of_impl::Call<
                    *const Option<
                        unsafe fn(
                            *mut Status,
                            *mut OneOfImplValidateCorpusValueClosure<Inner0, Inner1, T, variant_2<U, V, W>>,
                        ),
                    >,
                    (),
                    (),
                >,
    {
        switch_2::<Status, OneOfImplValidateCorpusValueClosure<Inner0, Inner1, T, variant_2<U, V, W>>, 2>(
            ret,
            (*corpus_value).index(),
            OneOfImplValidateCorpusValueClosure::<Inner0, Inner1, T, variant_2<U, V, W>> {
                this_: this,
                corpus_value,
                _of: std::marker::PhantomData,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplU8 {
    pub base: DomainBaseU8VectorElementOfImplOneOfImpl,
    pub domains: TupleU8VectorSequenceContainerOfImpl,
}

impl OneOfImplU8 {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        DomainBaseU8VectorElementOfImplOneOfImpl::construct_copy(
            this as *mut DomainBaseU8VectorElementOfImplOneOfImpl,
            p1 as *const DomainBaseU8VectorElementOfImplOneOfImpl,
        );
        TupleU8VectorSequenceContainerOfImpl::construct_copy(&raw mut (*this).domains, &raw const (*p1).domains);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBaseU8VectorElementOfImplOneOfImpl) =
            DomainBaseU8VectorElementOfImplOneOfImpl::new_move(p1 as *mut DomainBaseU8VectorElementOfImplOneOfImpl);
        TupleU8VectorSequenceContainerOfImpl::construct_move(&raw mut (*this).domains, &raw mut (*p1).domains);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleU8VectorSequenceContainerOfImpl::destroy_2(&raw mut (*this).domains);
        DomainBaseU8VectorElementOfImplOneOfImpl::destroy(this as *mut DomainBaseU8VectorElementOfImplOneOfImpl);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domains: *mut ElementOfImpl<VectorWasmType>,
        domains_2: *mut SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
        domains_3: *mut SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
        domains_4: *mut SequenceContainerOfImplU8,
    ) {
        *(this as *mut DomainBaseU8VectorElementOfImplOneOfImpl) = DomainBaseU8VectorElementOfImplOneOfImpl::new();
        TupleU8VectorSequenceContainerOfImpl::construct_with_u(
            &raw mut (*this).domains,
            domains,
            domains_2,
            domains_3,
            domains_4,
        );
    }

    #[inline]
    pub unsafe fn init(ret: *mut VariantI8U8, this: *mut Self, mut prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_2<VariantI8U8, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U8>);
            DomainBaseU8VectorElementOfImplOneOfImpl::maybe_get_random_seed(
                &raw mut seed,
                this as *mut DomainBaseU8VectorElementOfImplOneOfImpl,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<VariantI8U8, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U8>::to_bool(&raw const seed) {
                VariantI8U8::construct_copy(
                    ret,
                    optional_2::<VariantI8U8, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U8>::deref_mut(
                        &raw mut seed,
                    ),
                );
                return;
            }
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        switch_2::<VariantI8U8, OneOfImplInitClosureU8, 4>(
            ret,
            uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(&raw mut prng, 0, NUM_DOMAINS_2),
            OneOfImplInitClosureU8 { this_: this, prng: &raw mut prng, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut VariantI8U8,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if NUM_DOMAINS_2 > 1 && !only_shrink && bernoulli(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(&raw mut prng, 1, NUM_DOMAINS_2);
            let mut index = VariantI8U8::index(val);
            index = index.wrapping_add(offset);
            if index >= NUM_DOMAINS_2 {
                index -= NUM_DOMAINS_2;
            }
            switch::<OneOfImplMutateClosureU8, 4>(
                index,
                OneOfImplMutateClosureU8 { this_: this, val, prng: &raw mut prng, _of: std::marker::PhantomData },
            );
        } else {
            switch::<OneOfImplMutateClosureU8_2, 4>(
                VariantI8U8::index(val),
                OneOfImplMutateClosureU8_2 {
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
    pub unsafe fn get_value(ret: *mut VectorWasmType, this: *const Self, v: *const VariantI8U8) {
        switch_2::<VectorWasmType, OneOfImplGetValueClosureU8, 4>(
            ret,
            VariantI8U8::index(v),
            OneOfImplGetValueClosureU8 { this_: this, v, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn from_value(
        ret: *mut optional_2<VariantI8U8, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U8>,
        this: *const Self,
        v: *const VectorWasmType,
    ) {
        *ret = optional_2::<VariantI8U8, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U8>::new();
        let _res = rt::guard(ret);
        let try_one_corpus = OneOfImplFromValueClosureU8 { this_: this, v, res: ret, _of: std::marker::PhantomData };
        apply_index::<
            OneOfImplFromValueClosureU8_2,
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
        >(OneOfImplFromValueClosureU8_2 {
            try_one_corpus: &raw const try_one_corpus,
            _of: std::marker::PhantomData,
        });
        core::mem::forget(_res);
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> VariantPrinterU8 {
        VariantPrinterU8 { inner: &raw const (*this).domains }
    }

    #[inline]
    pub unsafe fn parse_corpus(
        ret: *mut optional_2<VariantI8U8, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U8>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        parse_with_domain_variant::<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            VectorWasmType,
            UnionElementOfImplCorpusTypeI8U8,
            ElementOfImpl<VectorWasmType>,
            SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
            SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
            SequenceContainerOfImplU8,
        >(ret, &raw const (*this).domains, obj);
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const VariantI8U8) {
        serialize_with_domain_variant::<
            ElementOfImpl<VectorWasmType>,
            SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
            SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
            SequenceContainerOfImplU8,
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            VectorWasmType,
            UnionElementOfImplCorpusTypeI8U8,
        >(ret, &raw const (*this).domains, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const VariantI8U8) {
        switch_2::<Status, OneOfImplValidateCorpusValueClosureU8, 4>(
            ret,
            VariantI8U8::index(corpus_value),
            OneOfImplValidateCorpusValueClosureU8 { this_: this, corpus_value, _of: std::marker::PhantomData },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplU16 {
    pub base: DomainBaseU16VectorElementOfImplOneOfImpl,
    pub domains: TupleU16VectorSequenceContainerOfImpl,
}

impl OneOfImplU16 {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        DomainBaseU16VectorElementOfImplOneOfImpl::construct_copy(
            this as *mut DomainBaseU16VectorElementOfImplOneOfImpl,
            p1 as *const DomainBaseU16VectorElementOfImplOneOfImpl,
        );
        TupleU16VectorSequenceContainerOfImpl::construct_copy(&raw mut (*this).domains, &raw const (*p1).domains);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBaseU16VectorElementOfImplOneOfImpl) =
            DomainBaseU16VectorElementOfImplOneOfImpl::new_move(p1 as *mut DomainBaseU16VectorElementOfImplOneOfImpl);
        TupleU16VectorSequenceContainerOfImpl::construct_move(&raw mut (*this).domains, &raw mut (*p1).domains);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleU16VectorSequenceContainerOfImpl::destroy_2(&raw mut (*this).domains);
        DomainBaseU16VectorElementOfImplOneOfImpl::destroy(this as *mut DomainBaseU16VectorElementOfImplOneOfImpl);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        domains: *mut ElementOfImpl<VectorU16Allocator>,
        domains_2: *mut SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
        domains_3: *mut SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
        domains_4: *mut SequenceContainerOfImplU16,
    ) {
        *(this as *mut DomainBaseU16VectorElementOfImplOneOfImpl) = DomainBaseU16VectorElementOfImplOneOfImpl::new();
        TupleU16VectorSequenceContainerOfImpl::construct_with_u(
            &raw mut (*this).domains,
            domains,
            domains_2,
            domains_3,
            domains_4,
        );
    }

    #[inline]
    pub unsafe fn init(ret: *mut VariantI8U16, this: *mut Self, mut prng: BitGenRef) {
        {
            let mut seed = rt::room!(optional_2<VariantI8U16, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U16>);
            DomainBaseU16VectorElementOfImplOneOfImpl::maybe_get_random_seed(
                &raw mut seed,
                this as *mut DomainBaseU16VectorElementOfImplOneOfImpl,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<VariantI8U16, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U16>::to_bool(&raw const seed)
            {
                VariantI8U16::construct_copy(
                    ret,
                    optional_2::<VariantI8U16, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U16>::deref_mut(
                        &raw mut seed,
                    ),
                );
                return;
            }
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        switch_2::<VariantI8U16, OneOfImplInitClosureU16, 4>(
            ret,
            uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(&raw mut prng, 0, NUM_DOMAINS_2),
            OneOfImplInitClosureU16 { this_: this, prng: &raw mut prng, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut VariantI8U16,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if NUM_DOMAINS_2 > 1 && !only_shrink && bernoulli(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(&raw mut prng, 1, NUM_DOMAINS_2);
            let mut index = VariantI8U16::index(val);
            index = index.wrapping_add(offset);
            if index >= NUM_DOMAINS_2 {
                index -= NUM_DOMAINS_2;
            }
            switch::<OneOfImplMutateClosureU16, 4>(
                index,
                OneOfImplMutateClosureU16 { this_: this, val, prng: &raw mut prng, _of: std::marker::PhantomData },
            );
        } else {
            switch::<OneOfImplMutateClosureU16_2, 4>(
                VariantI8U16::index(val),
                OneOfImplMutateClosureU16_2 {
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
    pub unsafe fn get_value(ret: *mut VectorU16Allocator, this: *const Self, v: *const VariantI8U16) {
        switch_2::<VectorU16Allocator, OneOfImplGetValueClosureU16, 4>(
            ret,
            VariantI8U16::index(v),
            OneOfImplGetValueClosureU16 { this_: this, v, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn from_value(
        ret: *mut optional_2<VariantI8U16, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U16>,
        this: *const Self,
        v: *const VectorU16Allocator,
    ) {
        *ret = optional_2::<VariantI8U16, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U16>::new();
        let _res = rt::guard(ret);
        let try_one_corpus = OneOfImplFromValueClosureU16 { this_: this, v, res: ret, _of: std::marker::PhantomData };
        apply_index::<
            OneOfImplFromValueClosureU16_2,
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
        >(OneOfImplFromValueClosureU16_2 {
            try_one_corpus: &raw const try_one_corpus,
            _of: std::marker::PhantomData,
        });
        core::mem::forget(_res);
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> VariantPrinterU16 {
        VariantPrinterU16 { inner: &raw const (*this).domains }
    }

    #[inline]
    pub unsafe fn parse_corpus(
        ret: *mut optional_2<VariantI8U16, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U16>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        parse_with_domain_variant::<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            VectorU16Allocator,
            UnionElementOfImplCorpusTypeI8U16,
            ElementOfImpl<VectorU16Allocator>,
            SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
            SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
            SequenceContainerOfImplU16,
        >(ret, &raw const (*this).domains, obj);
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const VariantI8U16) {
        serialize_with_domain_variant::<
            ElementOfImpl<VectorU16Allocator>,
            SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
            SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
            SequenceContainerOfImplU16,
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            VectorU16Allocator,
            UnionElementOfImplCorpusTypeI8U16,
        >(ret, &raw const (*this).domains, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const VariantI8U16) {
        switch_2::<Status, OneOfImplValidateCorpusValueClosureU16, 4>(
            ret,
            VariantI8U16::index(corpus_value),
            OneOfImplValidateCorpusValueClosureU16 { this_: this, corpus_value, _of: std::marker::PhantomData },
        );
    }
}

pub type OneOfImplU32 = OneOfImpl<ElementOfImpl<u32>, InRangeImpl<u32>, u32>;

pub type OneOfImplFuzzExtMulPairwiseTree = OneOfImplMapImpl<
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    MapImplU8,
    FuzzExtMulPairwiseTree,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    TupleElementOfImplCorpusTypeU8U8,
    CopyConstructorTriviallyAvailable<
        TraitsElementOfImplCorpusType,
        BaseElementOfImplCorpusTypeElementOfImplCorpusType,
    >,
>;

impl OneOfImplFuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleFuzzExtMulPairwiseTreeElementOfImpl::destroy(&raw mut (*this).domains);
        DomainBaseFuzzExtMulPairwiseTreeElementOfImplOneOfImpl::destroy(
            this as *mut DomainBaseFuzzExtMulPairwiseTreeElementOfImplOneOfImpl,
        );
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> VariantElementOfImplCorpusTypeElementOfImplCorpusType {
        let mut seed = DomainBaseFuzzExtMulPairwiseTreeElementOfImplOneOfImpl::maybe_get_random_seed_bit_gen_ref_6::<
            (),
            (),
        >(this as *mut DomainBaseFuzzExtMulPairwiseTreeElementOfImplOneOfImpl, prng);
        if optional_2::<
            VariantElementOfImplCorpusTypeElementOfImplCorpusType,
            OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
        >::to_bool_5(&raw const seed)
        {
            return *optional_2::<
                VariantElementOfImplCorpusTypeElementOfImplCorpusType,
                OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
            >::deref_mut_5(&raw mut seed);
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        switch_3::<
            OneOfImplInitClosureExtMulPairwiseTreeClosure,
            VariantElementOfImplCorpusTypeElementOfImplCorpusType,
            3,
        >(
            uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(&raw mut prng, 0, NUM_DOMAINS_MAP_IMPL),
            OneOfImplInitClosureExtMulPairwiseTreeClosure {
                this_: this,
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
        )
    }

    #[inline]
    pub unsafe fn get_value(
        this: *const Self,
        v: *const VariantElementOfImplCorpusTypeElementOfImplCorpusType,
    ) -> FuzzExtMulPairwiseTree {
        switch_3::<OneOfImplGetValueClosureExtMulPairwiseTreeClosure, FuzzExtMulPairwiseTree, 3>(
            VariantElementOfImplCorpusTypeElementOfImplCorpusType::index_element_of_impl_corpus_type(v),
            OneOfImplGetValueClosureExtMulPairwiseTreeClosure { this_: this, v, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn from_value(
        this: *const Self,
        v: *const FuzzExtMulPairwiseTree,
    ) -> optional_2<
        VariantElementOfImplCorpusTypeElementOfImplCorpusType,
        OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    > {
        let mut res = optional_2::<
            VariantElementOfImplCorpusTypeElementOfImplCorpusType,
            OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
        >::new();
        let try_one_corpus = OneOfImplFromValueClosureExtMulPairwiseTreeClosure {
            this_: this,
            v,
            res: &raw mut res,
            _of: std::marker::PhantomData,
        };
        apply_index_from_value_closure_3_2(OneOfImplFromValueClosureExtMulPairwiseTreeClosure_2 {
            try_one_corpus: &raw const try_one_corpus,
            _of: std::marker::PhantomData,
        });
        res
    }

    #[inline]
    pub unsafe fn parse_corpus(
        this: *const Self,
        obj: *const IRObject,
    ) -> optional_2<
        VariantElementOfImplCorpusTypeElementOfImplCorpusType,
        OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    > {
        parse_with_domain_variant_element_of_impl_corpus_type(&raw const (*this).domains, obj)
    }
}

pub type OneOfImplI8 = OneOfImpl<InRangeImpl<i8>, ElementOfImpl<i8>, i8, VariantElementOfImplCorpusTypeI8>;

pub type OneOfImplConstructorOfClosure =
    OneOfImpl<MapImplNumTypeVariant, MapImplNumType, ValType, VariantElementOfImplCorpusTypeTupleTuple>;

impl OneOfImplConstructorOfClosure {
    #[inline]
    pub unsafe fn destroy_constructor_of_closure(this: *mut Self) {
        tuple_2::<MapImplNumTypeVariant, MapImplNumType>::destroy_constructor_of_closure(&raw mut (*this).domains);
        DomainBaseConstructorOfClosureMapImplOneOfImpl::destroy(
            this as *mut DomainBaseConstructorOfClosureMapImplOneOfImpl,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, domains: *mut MapImplNumTypeVariant, domains_2: *mut MapImplNumType) {
        *(this as *mut DomainBaseConstructorOfClosureMapImplOneOfImpl) =
            DomainBaseConstructorOfClosureMapImplOneOfImpl::new();
        tuple_2::<MapImplNumTypeVariant, MapImplNumType>::construct_with_u(
            &raw mut (*this).domains,
            domains,
            domains_2,
        );
    }

    #[inline]
    pub unsafe fn init_constructor_of_closure(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> VariantElementOfImplCorpusTypeTupleTuple {
        let mut seed = DomainBaseConstructorOfClosureMapImplOneOfImpl::maybe_get_random_seed_bit_gen_ref_6::<(), ()>(
            this as *mut DomainBaseConstructorOfClosureMapImplOneOfImpl,
            prng,
        );
        if optional_2::<
            VariantElementOfImplCorpusTypeTupleTuple,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariant,
        >::to_bool_5(&raw const seed)
        {
            return *optional_2::<
                VariantElementOfImplCorpusTypeTupleTuple,
                OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariant,
            >::deref_mut_5(&raw mut seed);
        }
        // TODO(b/191368509): Consider the cardinality of the subdomains to weight
        // them.
        switch_3::<OneOfImplInitClosureConstructorOfClosure, VariantElementOfImplCorpusTypeTupleTuple, 2>(
            uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(&raw mut prng, 0, NUM_DOMAINS),
            OneOfImplInitClosureConstructorOfClosure {
                this_: this,
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
        )
    }

    #[inline]
    pub unsafe fn mutate_constructor_of_closure(
        this: *mut Self,
        val: *mut VariantElementOfImplCorpusTypeTupleTuple,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        // Switch to another domain 1% of the time when not reducing.
        if NUM_DOMAINS > 1 && !only_shrink && bernoulli(&raw mut prng, 0.01) {
            // Choose a different index.
            let offset = uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(&raw mut prng, 1, NUM_DOMAINS);
            let mut index = VariantElementOfImplCorpusTypeTupleTuple::index(val);
            index = index.wrapping_add(offset);
            if index >= NUM_DOMAINS {
                index -= NUM_DOMAINS;
            }
            switch::<OneOfImplMutateClosureConstructorOfClosure, 2>(
                index,
                OneOfImplMutateClosureConstructorOfClosure {
                    this_: this,
                    val,
                    prng: &raw mut prng,
                    _of: std::marker::PhantomData,
                },
            );
        } else {
            switch::<OneOfImplMutateClosureConstructorOfClosure_2, 2>(
                VariantElementOfImplCorpusTypeTupleTuple::index(val),
                OneOfImplMutateClosureConstructorOfClosure_2 {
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
    pub unsafe fn get_value_constructor_of_closure(
        this: *const Self,
        v: *const VariantElementOfImplCorpusTypeTupleTuple,
    ) -> ValType {
        switch_3::<OneOfImplGetValueClosureConstructorOfClosure, ValType, 2>(
            VariantElementOfImplCorpusTypeTupleTuple::index(v),
            OneOfImplGetValueClosureConstructorOfClosure { this_: this, v, _of: std::marker::PhantomData },
        )
    }

    #[inline]
    pub unsafe fn from_value(
        this: *const Self,
        v: *const ValType,
    ) -> optional_2<
        VariantElementOfImplCorpusTypeTupleTuple,
        OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariant,
    > {
        let mut res = optional_2::<
            VariantElementOfImplCorpusTypeTupleTuple,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariant,
        >::new();
        let try_one_corpus = OneOfImplFromValueClosureConstructorOfClosure {
            this_: this,
            v,
            res: &raw mut res,
            _of: std::marker::PhantomData,
        };
        apply_index_from_value_closure_2_5(OneOfImplFromValueClosureConstructorOfClosure_2 {
            try_one_corpus: &raw const try_one_corpus,
            _of: std::marker::PhantomData,
        });
        res
    }

    #[inline]
    pub unsafe fn validate_corpus_value_constructor_of_closure(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const VariantElementOfImplCorpusTypeTupleTuple,
    ) {
        switch_2::<Status, OneOfImplValidateCorpusValueClosureConstructorOfClosure, 2>(
            ret,
            VariantElementOfImplCorpusTypeTupleTuple::index(corpus_value),
            OneOfImplValidateCorpusValueClosureConstructorOfClosure {
                this_: this,
                corpus_value,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl ConstructCopy<*const OneOfImplRecursionGroup, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for OneOfImplRecursionGroup
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { OneOfImplRecursionGroup::construct_copy(this, p1) }
}

impl ConstructCopy<*mut OneOfImplRecursionGroup, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for OneOfImplRecursionGroup
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { OneOfImplRecursionGroup::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for OneOfImplRecursionGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { OneOfImplRecursionGroup::destroy(this) }
}

impl ConstructCopy<*const OneOfImplFlag, 0, (), (), (), (), (), (), (), (), (), (), 0> for OneOfImplFlag {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { OneOfImplFlag::construct_copy_flag(this, p1) }
}

impl ConstructCopy<*mut OneOfImplFlag, 0, (), (), (), (), (), (), (), (), (), (), 0> for OneOfImplFlag {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { OneOfImplFlag::construct_move_flag(this, p1) }
}

impl<T: Copy, U: Copy>
    ConstructCopy<*const OneOfImpl<ElementOfImpl<T>, U, T>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for OneOfImpl<ElementOfImpl<T>, U, T>
where
    VectorConstructTransaction<
        variant_2<ElementOfImplCorpusType, T, UnionTriviallyAvailable<0, ElementOfImplCorpusType, T, 1, 2>>,
        allocator<variant_2<ElementOfImplCorpusType, T, UnionTriviallyAvailable<0, ElementOfImplCorpusType, T, 1, 2>>>,
        vector<
            variant_2<ElementOfImplCorpusType, T, UnionTriviallyAvailable<0, ElementOfImplCorpusType, T, 1, 2>>,
            allocator<
                variant_2<ElementOfImplCorpusType, T, UnionTriviallyAvailable<0, ElementOfImplCorpusType, T, 1, 2>>,
            >,
        >,
    >: rt::Destroy,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    vector<T, allocator<T>>:
        ConstructCopy<*const vector<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    U: ConstructCopy<*const U, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <OneOfImpl<ElementOfImpl<T>, U, T>>::construct_copy(this, p1)
    }
}

impl ConstructCopy<*const OneOfImplI8, 0, (), (), (), (), (), (), (), (), (), (), 0> for OneOfImplI8 {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { OneOfImplI8::construct_copy(this, p1) }
}

impl ConstructCopy<*const OneOfImplConstructorOfClosure, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for OneOfImplConstructorOfClosure
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        OneOfImplConstructorOfClosure::construct_copy(this, p1)
    }
}

impl<T: Copy, U: Copy>
    ConstructCopy<*mut OneOfImpl<ElementOfImpl<T>, U, T>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for OneOfImpl<ElementOfImpl<T>, U, T>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    tuple_2<ElementOfImpl<T>, U>:
        ConstructCopy<*mut tuple_2<ElementOfImpl<T>, U>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        <OneOfImpl<ElementOfImpl<T>, U, T>>::construct_move(this, p1)
    }
}

impl ConstructCopy<*mut OneOfImplI8, 0, (), (), (), (), (), (), (), (), (), (), 0> for OneOfImplI8 {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { OneOfImplI8::construct_move(this, p1) }
}

impl ConstructCopy<*mut OneOfImplConstructorOfClosure, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for OneOfImplConstructorOfClosure
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { OneOfImplConstructorOfClosure::construct_move(this, p1) }
}

impl<Inner0: Copy, Inner1: Copy, T: Copy, U: Copy, V: Copy, W: Copy> Destroy<(), (), (), 0, 0, 0>
    for OneOfImpl<Inner0, Inner1, T, variant_2<U, V, W>>
where
    Inner1: Destroy<(), (), (), 0, 0, 0>,
    Inner0: Destroy<(), (), (), 0, 0, 0>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { OneOfImpl::<Inner0, Inner1, T, variant_2<U, V, W>>::destroy(this) }
}

impl Destroy<(), (), (), 0, 0, 0> for OneOfImplConstructorOfClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { OneOfImplConstructorOfClosure::destroy_constructor_of_closure(this) }
}

impl OneOfImplI32 {
    #[inline]
    pub unsafe fn construct(this: *mut Self, domains: *mut ElementOfImpl<i32>, domains_2: *mut ArbitraryImpl<i32>) {
        *(this as *mut DomainBaseI32ElementOfImplOneOfImpl) = DomainBaseI32ElementOfImplOneOfImpl::new();
        TupleI32ArbitraryImplI32::construct_with_u_move(&raw mut (*this).domains, domains, domains_2);
    }

    #[inline]
    pub unsafe fn from_value(this: *const Self, v: *const i32) -> optional<VariantI32> {
        let mut res = optional::<VariantI32>::new();
        let try_one_corpus =
            OneOfImplFromValueClosureI32 { this_: this, v, res: &raw mut res, _of: std::marker::PhantomData };
        apply_index_from_value_closure_2_3(OneOfImplFromValueClosureI32_2 {
            try_one_corpus: &raw const try_one_corpus,
            _of: std::marker::PhantomData,
        });
        res
    }
}

impl OneOfImplU32 {
    #[inline]
    pub unsafe fn construct(this: *mut Self, domains: *mut ElementOfImpl<u32>, domains_2: *mut InRangeImpl<u32>) {
        *(this as *mut DomainBaseU32ElementOfImplOneOfImpl) = DomainBaseU32ElementOfImplOneOfImpl::new();
        TupleU32InRangeImplU32::construct_with_u_u32(&raw mut (*this).domains, domains, domains_2);
    }

    #[inline]
    pub unsafe fn from_value(this: *const Self, v: *const u32) -> optional<VariantU32ElementOfImplCorpusType> {
        let mut res = optional::<VariantU32ElementOfImplCorpusType>::new();
        let try_one_corpus =
            OneOfImplFromValueClosureU32 { this_: this, v, res: &raw mut res, _of: std::marker::PhantomData };
        apply_index_from_value_closure_2_2(OneOfImplFromValueClosureU32_2 {
            try_one_corpus: &raw const try_one_corpus,
            _of: std::marker::PhantomData,
        });
        res
    }
}

impl OneOfImplI8 {
    #[inline]
    pub unsafe fn construct(this: *mut Self, domains: *mut InRangeImpl<i8>, domains_2: *mut ElementOfImpl<i8>) {
        *(this as *mut DomainBaseI8InRangeImplOneOfImpl) = DomainBaseI8InRangeImplOneOfImpl::new();
        TupleI8ElementOfImpl::construct_with_u_element_of_impl_move(&raw mut (*this).domains, domains, domains_2);
    }

    #[inline]
    pub unsafe fn from_value(this: *const Self, v: *const i8) -> optional<VariantElementOfImplCorpusTypeI8> {
        let mut res = optional::<VariantElementOfImplCorpusTypeI8>::new();
        let try_one_corpus =
            OneOfImplFromValueClosureI8 { this_: this, v, res: &raw mut res, _of: std::marker::PhantomData };
        apply_index_from_value_closure_2(OneOfImplFromValueClosureI8_2 {
            try_one_corpus: &raw const try_one_corpus,
            _of: std::marker::PhantomData,
        });
        res
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplInitClosure<
    Inner0,
    Inner1,
    T,
    U = variant_2<ElementOfImplCorpusType, T, UnionTriviallyAvailable<0, ElementOfImplCorpusType, T, 1, 2>>,
> {
    pub this_: *mut OneOfImpl<Inner0, Inner1, T, U>,
    pub prng: *mut BitGenRef,
    pub _of: std::marker::PhantomData<(T, U)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplInitClosure_2<Inner0, Inner1, Inner2, Inner3, T = OneOfImplU16> {
    pub this_: *mut T,
    pub prng: *mut BitGenRef,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, Inner3)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplInitClosureRecursionGroup {
    pub this_: *mut OneOfImplRecursionGroup,
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplInitClosureMapImpl<
    Inner0,
    Inner1,
    Inner2,
    T = Value,
    U = CopyableAny,
    V = tuple<list<U, allocator<U>>>,
    W = tuple<
        list<
            tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, U>,
            allocator<tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, U>>,
        >,
    >,
    X = __copy_constructor<__traits_2<U, V, W>, __base<1, U, V, W, UnionAvailable<0, U, V, W, 1, 2, 3>>>,
> {
    pub this_: *mut OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
    pub prng: *mut BitGenRef,
    pub _of: std::marker::PhantomData<(T, U, V, W, X)>,
}

impl OneOfImplInitClosureValue {
    #[inline]
    pub unsafe fn call_value(ret: *mut VariantCopyableAny, this: *const Self, i: integral_constant<usize>) {
        *ret = {
            rt::temp!(t, CopyableAny);
            Domain::<Value>::init(
                t.p(),
                get_0_tuple_ref_5::<Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>(
                    &raw mut (*(*this).this_).domains,
                ),
                *(*this).prng,
            );
            VariantCopyableAny::new_in_place_index_t::<*mut CopyableAny>(IN_PLACE_INDEX_0, t.live())
        };
    }

    #[inline]
    pub unsafe fn call_value_2(ret: *mut VariantCopyableAny, this: *const Self, i: integral_constant<usize>) {
        *ret = {
            rt::temp!(t, CopyableAny);
            Domain::<Value>::init(
                t.p(),
                get_1_tuple_ref_6::<Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>(
                    &raw mut (*(*this).this_).domains,
                ),
                *(*this).prng,
            );
            VariantCopyableAny::new_in_place_index_t_1(IN_PLACE_INDEX_1, t.live())
        };
    }

    #[inline]
    pub unsafe fn call_value_3(ret: *mut VariantCopyableAny, this: *const Self, i: integral_constant<usize>) {
        *ret = {
            rt::temp!(t, CopyableAny);
            Domain::<Value>::init(
                t.p(),
                get_2_tuple_ref_4::<Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>(
                    &raw mut (*(*this).this_).domains,
                ),
                *(*this).prng,
            );
            VariantCopyableAny::new_in_place_index_t_2(IN_PLACE_INDEX_2, t.live())
        };
    }

    #[inline]
    pub unsafe fn call_value_4(ret: *mut VariantCopyableAny, this: *const Self, i: integral_constant<usize>) {
        *ret = {
            rt::temp!(t, CopyableAny);
            Domain::<Value>::init(
                t.p(),
                get_3_tuple_ref_4::<Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>(
                    &raw mut (*(*this).this_).domains,
                ),
                *(*this).prng,
            );
            VariantCopyableAny::new_in_place_index_t_3(IN_PLACE_INDEX_3, t.live())
        };
    }
}

impl OneOfImplInitClosureFn {
    #[inline]
    pub unsafe fn call_value(ret: *mut VariantCopyableAnyListTuple, this: *const Self, i: integral_constant<usize>) {
        *ret = {
            rt::temp!(t, CopyableAny);
            Domain::<Value>::init(
                t.p(),
                get_0_3::<Domain<Value>, MapImplValueVector, MapImplStringMap>(&raw mut (*(*this).this_).domains),
                *(*this).prng,
            );
            VariantCopyableAnyListTuple::with_in_place_index_t::<*mut CopyableAny>(IN_PLACE_INDEX_0, t.live())
        };
    }

    #[inline]
    pub unsafe fn call_value_2(ret: *mut VariantCopyableAnyListTuple, this: *const Self, i: integral_constant<usize>) {
        {
            rt::temp!(t, tuple<ListCopyableAny>);
            MapImplValueVector::init::<Domain<Value>>(
                t.p(),
                get_1_2::<Domain<Value>, MapImplValueVector, MapImplStringMap>(&raw mut (*(*this).this_).domains),
                *(*this).prng,
            );
            VariantCopyableAnyListTuple::construct_in_place_index_t_1(ret, IN_PLACE_INDEX_1, t.live());
        }
    }

    #[inline]
    pub unsafe fn call_value_3(ret: *mut VariantCopyableAnyListTuple, this: *const Self, i: integral_constant<usize>) {
        {
            rt::temp!(t, tuple<ListString>);
            MapImplStringMap::init::<AggregateOfImplStringArbitraryImplStringPair>(
                t.p(),
                get_2_2::<Domain<Value>, MapImplValueVector, MapImplStringMap>(&raw mut (*(*this).this_).domains),
                *(*this).prng,
            );
            VariantCopyableAnyListTuple::construct_in_place_index_t_2(ret, IN_PLACE_INDEX_2, t.live());
        }
    }
}

impl OneOfImplInitClosureRecursionGroup {
    #[inline]
    pub unsafe fn call(
        ret: *mut VariantTupleListTupleVariantTupleListTuple,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, tuple_2<ListVariant, ElementOfImplCorpusType>);
            AggregateOfImplSubType::init::<(), ()>(
                t.p(),
                get_0_tuple_ref::<AggregateOfImplSubType, AggregateOfImplSubType>(&raw mut (*(*this).this_).domains),
                *(*this).prng,
            );
            VariantTupleListTupleVariantTupleListTuple::construct_in_place_index_t_0(ret, IN_PLACE_INDEX_0, t.live());
        }
    }

    #[inline]
    pub unsafe fn call_2(
        ret: *mut VariantTupleListTupleVariantTupleListTuple,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, tuple_2<ListVariant, ElementOfImplCorpusType>);
            AggregateOfImplSubType::init::<(), ()>(
                t.p(),
                get_1_tuple_ref::<AggregateOfImplSubType, AggregateOfImplSubType>(&raw mut (*(*this).this_).domains),
                *(*this).prng,
            );
            VariantTupleListTupleVariantTupleListTuple::construct_in_place_index_t_1(ret, IN_PLACE_INDEX_1, t.live());
        }
    }
}

impl<Inner0: Copy, Inner1: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    OneOfImplInitClosure<Inner0, Inner1, T, variant_2<U, V, W>>
{
    #[inline]
    pub unsafe fn call_usize(this: *const Self, i: integral_constant<usize>) -> variant_2<U, V, W>
    where
        W: v8_persistent_handle::New<in_place_index_t<0>, U, U>,
        Inner0: Init<U>,
    {
        variant_2::<U, V, W>::new_in_place_index_t(
            IN_PLACE_INDEX_0,
            <Inner0 as Init<U>>::init(
                get_0_tuple_ref::<Inner0, Inner1>(&raw mut (*(*this).this_).domains),
                *(*this).prng,
            ),
        )
    }
}

impl<Inner0: Copy, Inner1: Copy, T: Copy, U: Copy> OneOfImplInitClosure<Inner0, Inner1, T, U> {
    #[inline]
    pub unsafe fn call<V: Copy>(this: *const Self, i: integral_constant<usize>) -> U
    where
        U: New_3<1, V, V>,
        Inner1: Init<V>,
    {
        <U as New_3<1, V, V>>::new(
            IN_PLACE_INDEX_1,
            <Inner1 as Init<V>>::init(
                get_1_tuple_ref::<Inner0, Inner1>(&raw mut (*(*this).this_).domains),
                *(*this).prng,
            ),
        )
    }
}

impl OneOfImplInitClosureU8 {
    #[inline]
    pub unsafe fn call_u8(ret: *mut VariantI8U8, this: *const Self, i: integral_constant<usize>) {
        *ret = VariantI8U8::new_in_place_index_t::<ElementOfImplCorpusType>(
            IN_PLACE_INDEX_0,
            <ElementOfImpl<VectorWasmType>>::init_2(
                get_0_tuple_ref_5::<
                    ElementOfImpl<VectorWasmType>,
                    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
                    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
                    SequenceContainerOfImplU8,
                >(&raw mut (*(*this).this_).domains),
                *(*this).prng,
            ),
        );
    }

    #[inline]
    pub unsafe fn call_u8_2(ret: *mut VariantI8U8, this: *const Self, i: integral_constant<usize>) {
        {
            rt::temp!(t, ListI8VariantTupleAllocator);
            SequenceContainerOfImplBaseArbitraryBytesClosureI8U8::init(
                t.p(),
                get_1_tuple_ref_6::<
                    ElementOfImpl<VectorWasmType>,
                    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
                    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
                    SequenceContainerOfImplU8,
                >(&raw mut (*(*this).this_).domains)
                    as *mut SequenceContainerOfImplBaseArbitraryBytesClosureI8U8,
                *(*this).prng,
            );
            VariantI8U8::construct(ret, IN_PLACE_INDEX_1, t.live());
        }
    }

    #[inline]
    pub unsafe fn call_u8_3(ret: *mut VariantI8U8, this: *const Self, i: integral_constant<usize>) {
        {
            rt::temp!(t, ListI8TupleAllocator);
            SequenceContainerOfImplBaseArbitraryBytesClosureU8::init(
                t.p(),
                get_2_tuple_ref_4::<
                    ElementOfImpl<VectorWasmType>,
                    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
                    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
                    SequenceContainerOfImplU8,
                >(&raw mut (*(*this).this_).domains)
                    as *mut SequenceContainerOfImplBaseArbitraryBytesClosureU8,
                *(*this).prng,
            );
            VariantI8U8::construct_2(ret, IN_PLACE_INDEX_2, t.live());
        }
    }

    #[inline]
    pub unsafe fn call_u8_4(ret: *mut VariantI8U8, this: *const Self, i: integral_constant<usize>) {
        *ret = {
            rt::temp!(t, VectorWasmType);
            SequenceContainerOfImplBaseU8::init_4(
                t.p(),
                get_3_tuple_ref_4::<
                    ElementOfImpl<VectorWasmType>,
                    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
                    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
                    SequenceContainerOfImplU8,
                >(&raw mut (*(*this).this_).domains) as *mut SequenceContainerOfImplBaseU8,
                *(*this).prng,
            );
            VariantI8U8::new_in_place_index_t_3(IN_PLACE_INDEX_3, t.live())
        };
    }
}

impl OneOfImplInitClosureU16 {
    #[inline]
    pub unsafe fn call_u16(ret: *mut VariantI8U16, this: *const Self, i: integral_constant<usize>) {
        *ret = VariantI8U16::new_in_place_index_t::<ElementOfImplCorpusType>(
            IN_PLACE_INDEX_0,
            <ElementOfImpl<VectorU16Allocator>>::init_2(
                get_0_tuple_ref_5::<
                    ElementOfImpl<VectorU16Allocator>,
                    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
                    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
                    SequenceContainerOfImplU16,
                >(&raw mut (*(*this).this_).domains),
                *(*this).prng,
            ),
        );
    }

    #[inline]
    pub unsafe fn call_u16_2(ret: *mut VariantI8U16, this: *const Self, i: integral_constant<usize>) {
        {
            rt::temp!(t, ListI8VariantTupleAllocator);
            SequenceContainerOfImplBaseArbitraryBytesClosureI8U16::init(
                t.p(),
                get_1_tuple_ref_6::<
                    ElementOfImpl<VectorU16Allocator>,
                    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
                    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
                    SequenceContainerOfImplU16,
                >(&raw mut (*(*this).this_).domains)
                    as *mut SequenceContainerOfImplBaseArbitraryBytesClosureI8U16,
                *(*this).prng,
            );
            VariantI8U16::construct(ret, IN_PLACE_INDEX_1, t.live());
        }
    }

    #[inline]
    pub unsafe fn call_u16_3(ret: *mut VariantI8U16, this: *const Self, i: integral_constant<usize>) {
        {
            rt::temp!(t, ListI8TupleAllocator);
            SequenceContainerOfImplBaseArbitraryBytesClosureU16::init(
                t.p(),
                get_2_tuple_ref_4::<
                    ElementOfImpl<VectorU16Allocator>,
                    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
                    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
                    SequenceContainerOfImplU16,
                >(&raw mut (*(*this).this_).domains)
                    as *mut SequenceContainerOfImplBaseArbitraryBytesClosureU16,
                *(*this).prng,
            );
            VariantI8U16::construct_2(ret, IN_PLACE_INDEX_2, t.live());
        }
    }

    #[inline]
    pub unsafe fn call_u16_4(ret: *mut VariantI8U16, this: *const Self, i: integral_constant<usize>) {
        *ret = {
            rt::temp!(t, VectorU16Allocator);
            SequenceContainerOfImplBaseU16::init_4(
                t.p(),
                get_3_tuple_ref_4::<
                    ElementOfImpl<VectorU16Allocator>,
                    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
                    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
                    SequenceContainerOfImplU16,
                >(&raw mut (*(*this).this_).domains) as *mut SequenceContainerOfImplBaseU16,
                *(*this).prng,
            );
            VariantI8U16::new_in_place_index_t_3(IN_PLACE_INDEX_3, t.live())
        };
    }
}

impl OneOfImplInitClosureExtMulPairwiseTreeClosure {
    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> VariantElementOfImplCorpusTypeElementOfImplCorpusType {
        VariantElementOfImplCorpusTypeElementOfImplCorpusType::with_in_place_index_t::<ElementOfImplCorpusType>(
            IN_PLACE_INDEX_0,
            <ElementOfImpl<FuzzExtMulPairwiseTree>>::init_2(
                get_0_3::<ElementOfImpl<FuzzExtMulPairwiseTree>, ElementOfImpl<FuzzExtMulPairwiseTree>, MapImplU8>(
                    &raw mut (*(*this).this_).domains,
                ),
                *(*this).prng,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree_2(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> VariantElementOfImplCorpusTypeElementOfImplCorpusType {
        VariantElementOfImplCorpusTypeElementOfImplCorpusType::with_in_place_index_t_1(
            IN_PLACE_INDEX_1,
            <ElementOfImpl<FuzzExtMulPairwiseTree>>::init_2(
                get_1_2::<ElementOfImpl<FuzzExtMulPairwiseTree>, ElementOfImpl<FuzzExtMulPairwiseTree>, MapImplU8>(
                    &raw mut (*(*this).this_).domains,
                ),
                *(*this).prng,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree_3(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> VariantElementOfImplCorpusTypeElementOfImplCorpusType {
        VariantElementOfImplCorpusTypeElementOfImplCorpusType::with_in_place_index_t_2(
            IN_PLACE_INDEX_2,
            &mut MapImplU8::init(
                get_2_2::<ElementOfImpl<FuzzExtMulPairwiseTree>, ElementOfImpl<FuzzExtMulPairwiseTree>, MapImplU8>(
                    &raw mut (*(*this).this_).domains,
                ),
                *(*this).prng,
            ),
        )
    }
}

impl OneOfImplInitClosureConstructorOfClosure {
    #[inline]
    pub unsafe fn call_constructor_of_closure(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> VariantElementOfImplCorpusTypeTupleTuple {
        VariantElementOfImplCorpusTypeTupleTuple::new_0(
            IN_PLACE_INDEX_0,
            &mut MapImplNumTypeVariant::init_constructor_of_closure(
                get_0_tuple_ref::<MapImplNumTypeVariant, MapImplNumType>(&raw mut (*(*this).this_).domains),
                *(*this).prng,
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplMutateClosure_2<
    Inner0,
    Inner1,
    T,
    U = variant_2<ElementOfImplCorpusType, T, UnionTriviallyAvailable<0, ElementOfImplCorpusType, T, 1, 2>>,
> {
    pub this_: *mut OneOfImpl<Inner0, Inner1, T, U>,
    pub val: *mut U,
    pub prng: *mut BitGenRef,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplMutateClosure_3<
    Inner0,
    Inner1,
    Inner2,
    Inner3,
    T = OneOfImplU16,
    U = ElementOfImplCorpusType,
    V = list<
        tuple<variant_2<i8, U, UnionTriviallyAvailable_2<0, i8, U, 1, 2>>>,
        allocator<tuple<variant_2<i8, U, UnionTriviallyAvailable_2<0, i8, U, 1, 2>>>>,
    >,
    W = list<tuple<i8>, allocator<tuple<i8>>>,
    X = vector<u16, allocator<u16>>,
    Y = __union<0, V, W, X, UnionAvailable_3<1, V, W, X, UnionAvailable_2<2, W, X, UnionAvailable_5<3, X, 4>>>>,
> {
    pub this_: *mut T,
    pub val: *mut variant_3<
        U,
        V,
        W,
        X,
        __copy_assignment<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, __base_3<1, U, V, W, X, Y>>>,
    >,
    pub prng: *mut BitGenRef,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, Inner3, U, V, W, X)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplMutateClosureRecursionGroup {
    pub this_: *mut OneOfImplRecursionGroup,
    pub val: *mut VariantTupleListTupleVariantTupleListTuple,
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplMutateClosureMapImpl<
    Inner0,
    Inner1,
    Inner2,
    T = Value,
    U = CopyableAny,
    V = tuple<list<U, allocator<U>>>,
    W = tuple<
        list<
            tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, U>,
            allocator<tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, U>>,
        >,
    >,
    X = __copy_constructor<__traits_2<U, V, W>, __base<1, U, V, W, UnionAvailable<0, U, V, W, 1, 2, 3>>>,
> {
    pub this_: *mut OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
    pub val: *mut variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>,
    pub prng: *mut BitGenRef,
    pub _of: std::marker::PhantomData<(T, U, V, W)>,
}

impl OneOfImplMutateClosureValue {
    #[inline]
    pub unsafe fn call<const N: usize, T: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        *mut TupleValueDomainValue:
            Get_3<*mut Domain<Value>, N, Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>,
        AssignmentCopyableAnyCopyableAny: Emplace<CopyableAny, N, T, ()>,
    {
        let domain = <*mut TupleValueDomainValue as Get_3<
            *mut Domain<Value>,
            N,
            Domain<Value>,
            Domain<Value>,
            Domain<Value>,
            Domain<Value>,
        >>::get(&raw mut (*(*this).this_).domains);
        {
            rt::temp!(t, CopyableAny);
            VariantCopyableAny::emplace::<CopyableAny, N, T, ()>((*this).val, {
                Domain::<Value>::init(t.p(), domain, *(*this).prng);
                t.live()
            });
        }
    }
}

impl OneOfImplMutateClosureFn {
    #[inline]
    pub unsafe fn call<T: Copy, const N: usize, U: Copy, V: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        U: rt::Destroy,
        *mut TupleFnMapImpl: Get<*mut T, N, Domain<Value>, MapImplValueVector, MapImplStringMap>,
        VariantCopyableAnyListTuple: Emplace_5<U, N>,
        T: domain_core::Init<U, V, ()>,
    {
        let domain = <*mut TupleFnMapImpl as Get<*mut T, N, Domain<Value>, MapImplValueVector, MapImplStringMap>>::get(
            &raw mut (*(*this).this_).domains,
        );
        {
            rt::temp!(t, U);
            <VariantCopyableAnyListTuple as Emplace_5<U, N>>::emplace((*this).val, {
                <T as domain_core::Init<U, V, ()>>::init(t.p(), domain, *(*this).prng);
                t.live()
            });
        }
    }
}

impl OneOfImplMutateClosureRecursionGroup {
    #[inline]
    pub unsafe fn call<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *mut tuple_2<AggregateOfImplSubType, AggregateOfImplSubType>:
            Get_2<*mut AggregateOfImplSubType, N, AggregateOfImplSubType, AggregateOfImplSubType>,
        AssignmentList: Emplace_6<tuple_2<ListVariant, ElementOfImplCorpusType>, N>,
    {
        let domain = <*mut tuple_2<AggregateOfImplSubType, AggregateOfImplSubType> as Get_2<
            *mut AggregateOfImplSubType,
            N,
            AggregateOfImplSubType,
            AggregateOfImplSubType,
        >>::get(&raw mut (*(*this).this_).domains);
        {
            rt::temp!(t, tuple_2<ListVariant, ElementOfImplCorpusType>);
            VariantTupleListTupleVariantTupleListTuple::emplace::<N>((*this).val, {
                AggregateOfImplSubType::init::<(), ()>(t.p(), domain, *(*this).prng);
                t.live()
            });
        }
    }
}

impl<Inner0: Copy, Inner1: Copy, T: Copy, U: Copy> OneOfImplMutateClosure_2<Inner0, Inner1, T, U> {
    #[inline]
    pub unsafe fn call<V: Copy, const N: usize, W: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        *mut tuple_2<Inner0, Inner1>: Get_2<*mut V, N, Inner0, Inner1>,
        U: Emplace_7<W, N>,
        V: Init<W>,
    {
        let domain =
            <*mut tuple_2<Inner0, Inner1> as Get_2<*mut V, N, Inner0, Inner1>>::get(&raw mut (*(*this).this_).domains);
        <U as Emplace_7<W, N>>::emplace((*this).val, &mut <V as Init<W>>::init(domain, *(*this).prng));
    }
}

impl OneOfImplMutateClosureU8 {
    #[inline]
    pub unsafe fn call_u8(this: *const Self, i: integral_constant<usize>) {
        let domain = get_0_tuple_ref_5::<
            ElementOfImpl<VectorWasmType>,
            SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
            SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
            SequenceContainerOfImplU8,
        >(&raw mut (*(*this).this_).domains);
        VariantI8U8::emplace::<ElementOfImplCorpusType, 0, (), ()>(
            (*this).val,
            &mut <ElementOfImpl<VectorWasmType>>::init_2(domain, *(*this).prng),
        );
    }

    #[inline]
    pub unsafe fn call_usize<T: Copy, U: Copy, V: Copy, W: Copy, const N: usize, X: Copy, Y: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        U: rt::Destroy,
        *mut TupleU8VectorSequenceContainerOfImpl: Get_3<
                *mut SequenceContainerOfImpl<VectorWasmType, T, U, V, W>,
                N,
                ElementOfImpl<VectorWasmType>,
                SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
                SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
                SequenceContainerOfImplU8,
            >,
        AssignmentElementOfImplCorpusTypeTraitsI8U8: Emplace<U, N, X, Y>,
        SequenceContainerOfImplBase<VectorWasmType, T, U, V, W>: container_of_impl::Init<U>,
    {
        let domain = <*mut TupleU8VectorSequenceContainerOfImpl as Get_3<
            *mut SequenceContainerOfImpl<VectorWasmType, T, U, V, W>,
            N,
            ElementOfImpl<VectorWasmType>,
            SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
            SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
            SequenceContainerOfImplU8,
        >>::get(&raw mut (*(*this).this_).domains);
        {
            rt::temp!(t, U);
            VariantI8U8::emplace::<U, N, X, Y>((*this).val, {
                <SequenceContainerOfImplBase<VectorWasmType, T, U, V, W> as container_of_impl::Init<U>>::init(
                    t.p(),
                    domain as *mut SequenceContainerOfImplBase<VectorWasmType, T, U, V, W>,
                    *(*this).prng,
                );
                t.live()
            });
        }
    }
}

impl OneOfImplMutateClosureU16 {
    #[inline]
    pub unsafe fn call_u16(this: *const Self, i: integral_constant<usize>) {
        let domain = get_0_tuple_ref_5::<
            ElementOfImpl<VectorU16Allocator>,
            SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
            SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
            SequenceContainerOfImplU16,
        >(&raw mut (*(*this).this_).domains);
        VariantI8U16::emplace::<ElementOfImplCorpusType, 0, (), ()>(
            (*this).val,
            &mut <ElementOfImpl<VectorU16Allocator>>::init_2(domain, *(*this).prng),
        );
    }

    #[inline]
    pub unsafe fn call_usize<T: Copy, U: Copy, V: Copy, W: Copy, const N: usize, X: Copy, Y: Copy>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        U: rt::Destroy,
        *mut TupleU16VectorSequenceContainerOfImpl: Get_3<
                *mut SequenceContainerOfImpl<VectorU16Allocator, T, U, V, W>,
                N,
                ElementOfImpl<VectorU16Allocator>,
                SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
                SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
                SequenceContainerOfImplU16,
            >,
        AssignmentElementOfImplCorpusTypeTraitsI8U16: Emplace<U, N, X, Y>,
        SequenceContainerOfImplBase<VectorU16Allocator, T, U, V, W>: container_of_impl::Init<U>,
    {
        let domain = <*mut TupleU16VectorSequenceContainerOfImpl as Get_3<
            *mut SequenceContainerOfImpl<VectorU16Allocator, T, U, V, W>,
            N,
            ElementOfImpl<VectorU16Allocator>,
            SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
            SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
            SequenceContainerOfImplU16,
        >>::get(&raw mut (*(*this).this_).domains);
        {
            rt::temp!(t, U);
            VariantI8U16::emplace::<U, N, X, Y>((*this).val, {
                <SequenceContainerOfImplBase<VectorU16Allocator, T, U, V, W> as container_of_impl::Init<U>>::init(
                    t.p(),
                    domain as *mut SequenceContainerOfImplBase<VectorU16Allocator, T, U, V, W>,
                    *(*this).prng,
                );
                t.live()
            });
        }
    }
}

impl OneOfImplMutateClosureExtMulPairwiseTreeClosure {
    #[inline]
    pub unsafe fn call<T: Copy, const N: usize, U: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        *mut TupleFuzzExtMulPairwiseTreeElementOfImpl:
            Get<*mut T, N, ElementOfImpl<FuzzExtMulPairwiseTree>, ElementOfImpl<FuzzExtMulPairwiseTree>, MapImplU8>,
        AssignmentElementOfImplCorpusTypeTraitsElementOfImplCorpusType: Emplace_2<U, N, ()>,
        T: Init<U>,
    {
        let domain = <*mut TupleFuzzExtMulPairwiseTreeElementOfImpl as Get<
            *mut T,
            N,
            ElementOfImpl<FuzzExtMulPairwiseTree>,
            ElementOfImpl<FuzzExtMulPairwiseTree>,
            MapImplU8,
        >>::get(&raw mut (*(*this).this_).domains);
        VariantElementOfImplCorpusTypeElementOfImplCorpusType::emplace_with_args::<U, N>(
            (*this).val,
            &mut <T as Init<U>>::init(domain, *(*this).prng),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplMutateClosure<
    Inner0,
    Inner1,
    T,
    U = variant_2<ElementOfImplCorpusType, T, UnionTriviallyAvailable<0, ElementOfImplCorpusType, T, 1, 2>>,
> {
    pub this_: *mut OneOfImpl<Inner0, Inner1, T, U>,
    pub val: *mut U,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplMutateClosure_4<
    Inner0,
    Inner1,
    Inner2,
    Inner3,
    T = OneOfImplU16,
    U = ElementOfImplCorpusType,
    V = list<
        tuple<variant_2<i8, U, UnionTriviallyAvailable_2<0, i8, U, 1, 2>>>,
        allocator<tuple<variant_2<i8, U, UnionTriviallyAvailable_2<0, i8, U, 1, 2>>>>,
    >,
    W = list<tuple<i8>, allocator<tuple<i8>>>,
    X = vector<u16, allocator<u16>>,
    Y = __union<0, V, W, X, UnionAvailable_3<1, V, W, X, UnionAvailable_2<2, W, X, UnionAvailable_5<3, X, 4>>>>,
> {
    pub this_: *mut T,
    pub val: *mut variant_3<
        U,
        V,
        W,
        X,
        __copy_assignment<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, __base_3<1, U, V, W, X, Y>>>,
    >,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, Inner3, U, V, W, X)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplMutateClosureRecursionGroup_2 {
    pub this_: *mut OneOfImplRecursionGroup,
    pub val: *mut VariantTupleListTupleVariantTupleListTuple,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplMutateClosureMapImpl_2<
    Inner0,
    Inner1,
    Inner2,
    T = Value,
    U = CopyableAny,
    V = tuple<list<U, allocator<U>>>,
    W = tuple<
        list<
            tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, U>,
            allocator<tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, U>>,
        >,
    >,
    X = __copy_constructor<__traits_2<U, V, W>, __base<1, U, V, W, UnionAvailable<0, U, V, W, 1, 2, 3>>>,
> {
    pub this_: *mut OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
    pub val: *mut variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>,
    pub prng: *mut BitGenRef,
    pub metadata: *const MutationMetadata,
    pub only_shrink: *mut bool,
    pub _of: std::marker::PhantomData<(T, U, V, W)>,
}

impl OneOfImplMutateClosureValue_2 {
    #[inline]
    pub unsafe fn call<const N: usize, T: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        *mut TupleValueDomainValue:
            Get_3<*mut Domain<Value>, N, Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>,
        AccessBase: GetAlt_15<
                CopyableAny,
                CopyableAny,
                CopyableAny,
                CopyableAny,
                CopyAssignmentCopyableAny,
                N,
                CopyableAny,
                *mut ImplCopyableAnyCopyableAny,
                T,
                (),
            >,
    {
        let domain = <*mut TupleValueDomainValue as Get_3<
            *mut Domain<Value>,
            N,
            Domain<Value>,
            Domain<Value>,
            Domain<Value>,
            Domain<Value>,
        >>::get(&raw mut (*(*this).this_).domains);
        Domain::<Value>::mutate(
            domain,
            get::<VariantCopyableAny, CopyableAny, N, T, ()>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    OneOfImplMutateClosureMapImpl_2<Inner0, Inner1, Inner2, T, U, V, W, X>
{
    #[inline]
    pub unsafe fn call<Y: Copy, const N: usize, Z: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        *mut tuple_3<Inner0, Inner1, Inner2>: Get<*mut Y, N, Inner0, Inner1, Inner2>,
        Y: Mutate<Z, (), (), (), ()>,
        variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>: Index + ValuelessByException,
        __variant: GetAlt_3<
                variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>,
                N,
                Z,
                *mut variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>,
                (),
                (),
                0,
            >,
    {
        let domain = <*mut tuple_3<Inner0, Inner1, Inner2> as Get<*mut Y, N, Inner0, Inner1, Inner2>>::get(
            &raw mut (*(*this).this_).domains,
        );
        <Y as Mutate<Z, (), (), (), ()>>::mutate(
            domain,
            get::<variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>, Z, N, (), ()>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl OneOfImplMutateClosureFn_2 {
    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy, V: Copy, const N: usize, W: Copy, X: Copy, const M: bool>(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        *mut TupleFnMapImpl: Get<
                *mut MapImpl<Option<unsafe fn(*mut Value, *const T)>, U, Value, list<V, allocator<V>>>,
                N,
                Domain<Value>,
                MapImplValueVector,
                MapImplStringMap,
            >,
        ContainerOfImplBase<U, T, W, list<V, allocator<V>>>: container_of_impl::Mutate<list<V, allocator<V>>, X, M, 0>,
        AccessBase: GetAlt_16<
                ImplCopyableAnyCopyableAnyListTuple,
                N,
                tuple<list<V, allocator<V>>>,
                *mut ImplCopyableAnyCopyableAnyListTuple,
                (),
                0,
                (),
                (),
            >,
    {
        let domain = <*mut TupleFnMapImpl as Get<
            *mut MapImpl<Option<unsafe fn(*mut Value, *const T)>, U, Value, list<V, allocator<V>>>,
            N,
            Domain<Value>,
            MapImplValueVector,
            MapImplStringMap,
        >>::get(&raw mut (*(*this).this_).domains);
        <MapImpl<Option<unsafe fn(*mut Value, *const T)>, U, Value, list<V, allocator<V>>>>::mutate_2::<
            U,
            T,
            W,
            bool,
            optional<bool>,
            X,
            M,
        >(
            domain,
            get::<VariantCopyableAnyListTuple, tuple<list<V, allocator<V>>>, N, (), ()>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl OneOfImplMutateClosureRecursionGroup_2 {
    #[inline]
    pub unsafe fn call<const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *mut tuple_2<AggregateOfImplSubType, AggregateOfImplSubType>:
            Get_2<*mut AggregateOfImplSubType, N, AggregateOfImplSubType, AggregateOfImplSubType>,
        AccessBase: GetAlt<
                tuple_2<ListVariant, ElementOfImplCorpusType>,
                tuple_2<ListVariant, ElementOfImplCorpusType>,
                CopyAssignmentTupleListTupleVariantTupleListTuple,
                N,
                tuple_2<ListVariant, ElementOfImplCorpusType>,
                *mut ImplTuple,
                (),
                0,
            >,
    {
        let domain = <*mut tuple_2<AggregateOfImplSubType, AggregateOfImplSubType> as Get_2<
            *mut AggregateOfImplSubType,
            N,
            AggregateOfImplSubType,
            AggregateOfImplSubType,
        >>::get(&raw mut (*(*this).this_).domains);
        AggregateOfImplSubType::mutate(
            domain,
            get::<
                VariantTupleListTupleVariantTupleListTuple,
                tuple_2<ListVariant, ElementOfImplCorpusType>,
                N,
                *mut ImplTuple,
                (),
            >((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl<Inner0: Copy, Inner1: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    OneOfImplMutateClosure<Inner0, Inner1, T, variant_2<U, V, W>>
{
    #[inline]
    pub unsafe fn call<X: Copy, const N: usize, Y: Copy>(this: *const Self, i: integral_constant<usize>)
    where
        *mut tuple_2<Inner0, Inner1>: Get_2<*mut X, N, Inner0, Inner1>,
        X: Mutate<Y, (), (), (), ()>,
        AccessBase: GetAlt<
                U,
                V,
                CopyAssignmentTriviallyAvailable<__traits_3<U, V>, __base_2<0, U, V, W>>,
                N,
                Y,
                *mut __impl<U, V, CopyAssignmentTriviallyAvailable<__traits_3<U, V>, __base_2<0, U, V, W>>>,
                (),
                0,
            >,
    {
        let domain =
            <*mut tuple_2<Inner0, Inner1> as Get_2<*mut X, N, Inner0, Inner1>>::get(&raw mut (*(*this).this_).domains);
        <X as Mutate<Y, (), (), (), ()>>::mutate(
            domain,
            get_variant_ref::<U, V, W, Y, N>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl OneOfImplMutateClosureU8_2 {
    #[inline]
    pub unsafe fn call_u8(this: *const Self, i: integral_constant<usize>) {
        let domain = get_0_tuple_ref_5::<
            ElementOfImpl<VectorWasmType>,
            SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
            SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
            SequenceContainerOfImplU8,
        >(&raw mut (*(*this).this_).domains);
        <ElementOfImpl<VectorWasmType>>::mutate(
            domain,
            get::<VariantI8U8, ElementOfImplCorpusType, 0, (), ()>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_usize<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        const N: usize,
        X: Copy,
        const M: bool,
        const K: usize,
        Y: Copy,
        Z: Copy,
    >(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        *mut TupleU8VectorSequenceContainerOfImpl: Get_3<
                *mut SequenceContainerOfImpl<VectorWasmType, T, U, V, W>,
                N,
                ElementOfImpl<VectorWasmType>,
                SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
                SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
                SequenceContainerOfImplU8,
            >,
        ContainerOfImplBase<SequenceContainerOfImpl<VectorWasmType, T, U, V, W>, VectorWasmType, T, U, V, W>:
            container_of_impl::Mutate<U, X, M, K>,
        AccessBase: GetAlt_15<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                VectorWasmType,
                CopyAssignmentI8U8,
                N,
                U,
                *mut ImplElementOfImplCorpusTypeI8U8,
                Y,
                Z,
            >,
    {
        let domain = <*mut TupleU8VectorSequenceContainerOfImpl as Get_3<
            *mut SequenceContainerOfImpl<VectorWasmType, T, U, V, W>,
            N,
            ElementOfImpl<VectorWasmType>,
            SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
            SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
            SequenceContainerOfImplU8,
        >>::get(&raw mut (*(*this).this_).domains);
        <ContainerOfImplBase<SequenceContainerOfImpl<VectorWasmType, T, U, V, W>, VectorWasmType, T, U, V, W> as container_of_impl::Mutate<U, X, M, K>>::mutate(domain as *mut ContainerOfImplBase<SequenceContainerOfImpl<VectorWasmType, T, U, V, W>, VectorWasmType, T, U, V, W>, get::<VariantI8U8, U, N, Y, Z>((*this).val), *(*this).prng, (*this).metadata, *(*this).only_shrink);
    }
}

impl OneOfImplMutateClosureU16_2 {
    #[inline]
    pub unsafe fn call_u16(this: *const Self, i: integral_constant<usize>) {
        let domain = get_0_tuple_ref_5::<
            ElementOfImpl<VectorU16Allocator>,
            SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
            SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
            SequenceContainerOfImplU16,
        >(&raw mut (*(*this).this_).domains);
        <ElementOfImpl<VectorU16Allocator>>::mutate(
            domain,
            get::<VariantI8U16, ElementOfImplCorpusType, 0, (), ()>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_usize<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        const N: usize,
        X: Copy,
        const M: bool,
        const K: usize,
        Y: Copy,
        Z: Copy,
    >(
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        *mut TupleU16VectorSequenceContainerOfImpl: Get_3<
                *mut SequenceContainerOfImpl<VectorU16Allocator, T, U, V, W>,
                N,
                ElementOfImpl<VectorU16Allocator>,
                SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
                SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
                SequenceContainerOfImplU16,
            >,
        ContainerOfImplBase<SequenceContainerOfImpl<VectorU16Allocator, T, U, V, W>, VectorU16Allocator, T, U, V, W>:
            container_of_impl::Mutate<U, X, M, K>,
        AccessBase: GetAlt_15<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                VectorU16Allocator,
                CopyAssignmentI8U16,
                N,
                U,
                *mut ImplElementOfImplCorpusTypeI8U16,
                Y,
                Z,
            >,
    {
        let domain = <*mut TupleU16VectorSequenceContainerOfImpl as Get_3<
            *mut SequenceContainerOfImpl<VectorU16Allocator, T, U, V, W>,
            N,
            ElementOfImpl<VectorU16Allocator>,
            SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
            SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
            SequenceContainerOfImplU16,
        >>::get(&raw mut (*(*this).this_).domains);
        <ContainerOfImplBase<SequenceContainerOfImpl<VectorU16Allocator, T, U, V, W>, VectorU16Allocator, T, U, V, W> as container_of_impl::Mutate<U, X, M, K>>::mutate(domain as *mut ContainerOfImplBase<SequenceContainerOfImpl<VectorU16Allocator, T, U, V, W>, VectorU16Allocator, T, U, V, W>, get::<VariantI8U16, U, N, Y, Z>((*this).val), *(*this).prng, (*this).metadata, *(*this).only_shrink);
    }
}

impl OneOfImplMutateClosureConstructorOfClosure_2 {
    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy, const N: usize>(this: *const Self, i: integral_constant<usize>)
    where
        *mut tuple_2<MapImplNumTypeVariant, MapImplNumType>: Get_2<*mut MapImpl<ConstructorOfClosureValType<T>, T, ValType, U>, N, MapImplNumTypeVariant, MapImplNumType>,
        MapImplMutateClosure<ConstructorOfClosureValType<T>, T, ValType, U>: ApplyIndex_4,
        AccessBase: GetAlt<
                tuple<VariantElementOfImplCorpusTypeVariantTuple>,
                tuple<tuple<usize>>,
                CopyAssignmentElementOfImplCorpusTypeTupleTuple,
                N,
                tuple<U>,
                *mut ImplElementOfImplCorpusTypeTupleVariantTuple,
                (),
                0,
            >,
    {
        let domain = <*mut tuple_2<MapImplNumTypeVariant, MapImplNumType> as Get_2<
            *mut MapImpl<ConstructorOfClosureValType<T>, T, ValType, U>,
            N,
            MapImplNumTypeVariant,
            MapImplNumType,
        >>::get(&raw mut (*(*this).this_).domains);
        <MapImpl<ConstructorOfClosureValType<T>, T, ValType, U>>::mutate(
            domain,
            get::<VariantElementOfImplCorpusTypeTupleTuple, tuple<U>, N, (), ()>((*this).val),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplGetValueClosure<
    Inner0,
    Inner1,
    T,
    U = variant_2<ElementOfImplCorpusType, T, UnionTriviallyAvailable<0, ElementOfImplCorpusType, T, 1, 2>>,
> {
    pub this_: *const OneOfImpl<Inner0, Inner1, T, U>,
    pub v: *const U,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplGetValueClosure_2<
    Inner0,
    Inner1,
    Inner2,
    Inner3,
    T = OneOfImplU16,
    U = ElementOfImplCorpusType,
    V = list<
        tuple<variant_2<i8, U, UnionTriviallyAvailable_2<0, i8, U, 1, 2>>>,
        allocator<tuple<variant_2<i8, U, UnionTriviallyAvailable_2<0, i8, U, 1, 2>>>>,
    >,
    W = list<tuple<i8>, allocator<tuple<i8>>>,
    X = vector<u16, allocator<u16>>,
    Y = __union<0, V, W, X, UnionAvailable_3<1, V, W, X, UnionAvailable_2<2, W, X, UnionAvailable_5<3, X, 4>>>>,
> {
    pub this_: *const T,
    pub v: *const variant_3<
        U,
        V,
        W,
        X,
        __copy_assignment<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, __base_3<1, U, V, W, X, Y>>>,
    >,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, Inner3, U, V, W, X)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplGetValueClosureRecursionGroup {
    pub this_: *const OneOfImplRecursionGroup,
    pub v: *const VariantTupleListTupleVariantTupleListTuple,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplGetValueClosureMapImpl<
    Inner0,
    Inner1,
    Inner2,
    T = Value,
    U = CopyableAny,
    V = tuple<list<U, allocator<U>>>,
    W = tuple<
        list<
            tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, U>,
            allocator<tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, U>>,
        >,
    >,
    X = __copy_constructor<__traits_2<U, V, W>, __base<1, U, V, W, UnionAvailable<0, U, V, W, 1, 2, 3>>>,
> {
    pub this_: *const OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
    pub v: *const variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>,
    pub _of: std::marker::PhantomData<(T, U, V, W)>,
}

impl OneOfImplGetValueClosureValue {
    #[inline]
    pub unsafe fn call<const N: usize>(ret: *mut Value, this: *const Self, i: integral_constant<usize>)
    where
        *const TupleValueDomainValue:
            Get_3<*const Domain<Value>, N, Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>,
        AccessBase: GetAlt_7<
                CopyableAny,
                CopyableAny,
                CopyableAny,
                CopyableAny,
                UnionCopyableAny0CopyableAny,
                N,
                CopyableAny,
                *const ImplCopyableAnyCopyableAny,
            >,
    {
        let domain = <*const TupleValueDomainValue as Get_3<
            *const Domain<Value>,
            N,
            Domain<Value>,
            Domain<Value>,
            Domain<Value>,
            Domain<Value>,
        >>::get(&raw const (*(*this).this_).domains);
        Domain::<Value>::get_value_copyable_any(ret, domain, get_v::<VariantCopyableAny, CopyableAny, N>((*this).v));
    }
}

impl OneOfImplGetValueClosureFn {
    #[inline]
    pub unsafe fn call<T: Copy, const N: usize, U: Copy, V: Copy>(
        ret: *mut Value,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        *const TupleFnMapImpl: Get<*const T, N, Domain<Value>, MapImplValueVector, MapImplStringMap>,
        T: GetValue<Value, U, V>,
        AccessBase: GetAlt_8<
                CopyableAny,
                tuple<ListCopyableAny>,
                tuple<ListString>,
                CopyAssignmentCopyableAnyListTuple,
                N,
                U,
                *const ImplCopyableAnyCopyableAnyListTuple,
            >,
    {
        let domain =
            <*const TupleFnMapImpl as Get<*const T, N, Domain<Value>, MapImplValueVector, MapImplStringMap>>::get(
                &raw const (*(*this).this_).domains,
            );
        <T as GetValue<Value, U, V>>::get_value(ret, domain, get_v::<VariantCopyableAnyListTuple, U, N>((*this).v));
    }
}

impl OneOfImplGetValueClosureRecursionGroup {
    #[inline]
    pub unsafe fn call<const N: usize>(ret: *mut RecursionGroup, this: *const Self, i: integral_constant<usize>)
    where
        *const tuple_2<AggregateOfImplSubType, AggregateOfImplSubType>:
            Get_2<*const AggregateOfImplSubType, N, AggregateOfImplSubType, AggregateOfImplSubType>,
        AccessBase: GetAlt_17<
                tuple_2<ListVariant, ElementOfImplCorpusType>,
                tuple_2<ListVariant, ElementOfImplCorpusType>,
                UnionTupleListTupleVariantTupleListTuple0,
                N,
                tuple_2<ListVariant, ElementOfImplCorpusType>,
                *const ImplTuple,
            >,
    {
        let domain = <*const tuple_2<AggregateOfImplSubType, AggregateOfImplSubType> as Get_2<
            *const AggregateOfImplSubType,
            N,
            AggregateOfImplSubType,
            AggregateOfImplSubType,
        >>::get(&raw const (*(*this).this_).domains);
        AggregateOfImplSubType::get_value(
            ret,
            domain,
            get_v::<VariantTupleListTupleVariantTupleListTuple, tuple_2<ListVariant, ElementOfImplCorpusType>, N>(
                (*this).v,
            ),
        );
    }
}

impl<Inner0: Copy, Inner1: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    OneOfImplGetValueClosure<Inner0, Inner1, T, variant_2<U, V, W>>
{
    #[inline]
    pub unsafe fn call<X: Copy, const N: usize>(this: *const Self, i: integral_constant<usize>) -> T
    where
        *const tuple_2<Inner0, Inner1>: Get_2<*const X, N, Inner0, Inner1>,
        AccessBase: GetAlt_6<
                U,
                V,
                W,
                N,
                T,
                *const __impl<U, V, CopyAssignmentTriviallyAvailable<__traits_3<U, V>, __base_2<0, U, V, W>>>,
            >,
    {
        let domain = <*const tuple_2<Inner0, Inner1> as Get_2<*const X, N, Inner0, Inner1>>::get(
            &raw const (*(*this).this_).domains,
        );
        DomainBase::<X, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::get_value(
            domain as *const DomainBase<X, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>,
            *get_v_2::<U, V, W, T, N>((*this).v),
        )
    }

    #[inline]
    pub unsafe fn call_usize<const N: usize>(this: *const Self, i: integral_constant<usize>) -> T
    where
        *const tuple_2<Inner0, Inner1>: Get_2<*const ElementOfImpl<T>, N, Inner0, Inner1>,
        AccessBase: GetAlt_6<
                U,
                V,
                W,
                N,
                ElementOfImplCorpusType,
                *const __impl<U, V, CopyAssignmentTriviallyAvailable<__traits_3<U, V>, __base_2<0, U, V, W>>>,
            >,
    {
        let domain = <*const tuple_2<Inner0, Inner1> as Get_2<*const ElementOfImpl<T>, N, Inner0, Inner1>>::get(
            &raw const (*(*this).this_).domains,
        );
        <ElementOfImpl<T>>::get_value(domain, *get_v_2::<U, V, W, ElementOfImplCorpusType, N>((*this).v))
    }
}

impl OneOfImplGetValueClosureU8 {
    #[inline]
    pub unsafe fn call_u8(ret: *mut VectorWasmType, this: *const Self, i: integral_constant<usize>) {
        let domain = get_t_0_tuple::<
            ElementOfImpl<VectorWasmType>,
            SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
            SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
            SequenceContainerOfImplU8,
        >(&raw const (*(*this).this_).domains);
        <ElementOfImpl<VectorWasmType>>::get_value_element_of_impl_corpus_type(
            ret,
            domain,
            *get_v::<VariantI8U8, ElementOfImplCorpusType, 0>((*this).v),
        );
    }

    #[inline]
    pub unsafe fn call_usize<T: Copy, U: Copy, V: Copy, W: Copy, const N: usize>(
        ret: *mut VectorWasmType,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        *const TupleU8VectorSequenceContainerOfImpl: Get_3<
                *const SequenceContainerOfImpl<VectorWasmType, T, U, V, W>,
                N,
                ElementOfImpl<VectorWasmType>,
                SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
                SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
                SequenceContainerOfImplU8,
            >,
        ContainerOfImplBase<SequenceContainerOfImpl<VectorWasmType, T, U, V, W>, VectorWasmType, T, U, V, W>:
            container_of_impl::GetValue<VectorWasmType, U>,
        AccessBase: GetAlt_7<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                VectorWasmType,
                UnionElementOfImplCorpusTypeI8U8,
                N,
                U,
                *const ImplElementOfImplCorpusTypeI8U8,
            >,
    {
        let domain = <*const TupleU8VectorSequenceContainerOfImpl as Get_3<
            *const SequenceContainerOfImpl<VectorWasmType, T, U, V, W>,
            N,
            ElementOfImpl<VectorWasmType>,
            SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
            SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
            SequenceContainerOfImplU8,
        >>::get(&raw const (*(*this).this_).domains);
        <ContainerOfImplBase<SequenceContainerOfImpl<VectorWasmType, T, U, V, W>, VectorWasmType, T, U, V, W> as container_of_impl::GetValue<VectorWasmType, U>>::get_value(ret, domain as *const ContainerOfImplBase<SequenceContainerOfImpl<VectorWasmType, T, U, V, W>, VectorWasmType, T, U, V, W>, get_v::<VariantI8U8, U, N>((*this).v));
    }
}

impl OneOfImplGetValueClosureU16 {
    #[inline]
    pub unsafe fn call_u16(ret: *mut VectorU16Allocator, this: *const Self, i: integral_constant<usize>) {
        let domain = get_t_0_tuple::<
            ElementOfImpl<VectorU16Allocator>,
            SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
            SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
            SequenceContainerOfImplU16,
        >(&raw const (*(*this).this_).domains);
        <ElementOfImpl<VectorU16Allocator>>::get_value_element_of_impl_corpus_type(
            ret,
            domain,
            *get_v::<VariantI8U16, ElementOfImplCorpusType, 0>((*this).v),
        );
    }

    #[inline]
    pub unsafe fn call_usize<T: Copy, U: Copy, V: Copy, W: Copy, const N: usize>(
        ret: *mut VectorU16Allocator,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        *const TupleU16VectorSequenceContainerOfImpl: Get_3<
                *const SequenceContainerOfImpl<VectorU16Allocator, T, U, V, W>,
                N,
                ElementOfImpl<VectorU16Allocator>,
                SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
                SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
                SequenceContainerOfImplU16,
            >,
        ContainerOfImplBase<SequenceContainerOfImpl<VectorU16Allocator, T, U, V, W>, VectorU16Allocator, T, U, V, W>:
            container_of_impl::GetValue<VectorU16Allocator, U>,
        AccessBase: GetAlt_7<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                VectorU16Allocator,
                UnionElementOfImplCorpusTypeI8U16,
                N,
                U,
                *const ImplElementOfImplCorpusTypeI8U16,
            >,
    {
        let domain = <*const TupleU16VectorSequenceContainerOfImpl as Get_3<
            *const SequenceContainerOfImpl<VectorU16Allocator, T, U, V, W>,
            N,
            ElementOfImpl<VectorU16Allocator>,
            SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
            SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
            SequenceContainerOfImplU16,
        >>::get(&raw const (*(*this).this_).domains);
        <ContainerOfImplBase<SequenceContainerOfImpl<VectorU16Allocator, T, U, V, W>, VectorU16Allocator, T, U, V, W> as container_of_impl::GetValue<VectorU16Allocator, U>>::get_value(ret, domain as *const ContainerOfImplBase<SequenceContainerOfImpl<VectorU16Allocator, T, U, V, W>, VectorU16Allocator, T, U, V, W>, get_v::<VariantI8U16, U, N>((*this).v));
    }
}

impl OneOfImplGetValueClosureExtMulPairwiseTreeClosure {
    #[inline]
    pub unsafe fn call_usize<const N: usize>(this: *const Self, i: integral_constant<usize>) -> FuzzExtMulPairwiseTree
    where
        *const TupleFuzzExtMulPairwiseTreeElementOfImpl: Get<
                *const ElementOfImpl<FuzzExtMulPairwiseTree>,
                N,
                ElementOfImpl<FuzzExtMulPairwiseTree>,
                ElementOfImpl<FuzzExtMulPairwiseTree>,
                MapImplU8,
            >,
        __variant: GetAlt_2<
                VariantElementOfImplCorpusTypeElementOfImplCorpusType,
                N,
                ElementOfImplCorpusType,
                *const VariantElementOfImplCorpusTypeElementOfImplCorpusType,
            >,
    {
        let domain = <*const TupleFuzzExtMulPairwiseTreeElementOfImpl as Get<
            *const ElementOfImpl<FuzzExtMulPairwiseTree>,
            N,
            ElementOfImpl<FuzzExtMulPairwiseTree>,
            ElementOfImpl<FuzzExtMulPairwiseTree>,
            MapImplU8,
        >>::get(&raw const (*(*this).this_).domains);
        <ElementOfImpl<FuzzExtMulPairwiseTree>>::get_value(
            domain,
            *get_v::<VariantElementOfImplCorpusTypeElementOfImplCorpusType, ElementOfImplCorpusType, N>((*this).v),
        )
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> FuzzExtMulPairwiseTree {
        let domain = get_t_2_2::<ElementOfImpl<FuzzExtMulPairwiseTree>, ElementOfImpl<FuzzExtMulPairwiseTree>, MapImplU8>(
            &raw const (*(*this).this_).domains,
        );
        MapImplU8::get_value(
            domain,
            get_v::<VariantElementOfImplCorpusTypeElementOfImplCorpusType, TupleElementOfImplCorpusTypeU8U8, 2>(
                (*this).v,
            ),
        )
    }
}

impl OneOfImplGetValueClosureConstructorOfClosure {
    #[inline]
    pub unsafe fn call_constructor_of_closure(this: *const Self, i: integral_constant<usize>) -> ValType {
        let domain = get_t_0_tuple_2::<MapImplNumTypeVariant, MapImplNumType>(&raw const (*(*this).this_).domains);
        MapImplNumTypeVariant::get_value(
            domain,
            get_v::<VariantElementOfImplCorpusTypeTupleTuple, tuple<VariantElementOfImplCorpusTypeVariantTuple>, 0>(
                (*this).v,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_constructor_of_closure_2(this: *const Self, i: integral_constant<usize>) -> ValType {
        let domain = get_t_1_tuple_2::<MapImplNumTypeVariant, MapImplNumType>(&raw const (*(*this).this_).domains);
        MapImplNumType::get_value_tuple_2::<NumType>(
            domain,
            get_v::<VariantElementOfImplCorpusTypeTupleTuple, tuple<tuple<usize>>, 1>((*this).v),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplFromValueClosure_3<
    Inner0,
    Inner1,
    T,
    U = variant_2<ElementOfImplCorpusType, T, UnionTriviallyAvailable<0, ElementOfImplCorpusType, T, 1, 2>>,
    V = optional<U>,
> {
    pub this_: *const OneOfImpl<Inner0, Inner1, T, U>,
    pub v: *const T,
    pub res: *mut V,
    pub _of: std::marker::PhantomData<U>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplFromValueClosure<
    Inner0,
    Inner1,
    Inner2,
    Inner3,
    T = OneOfImplU16,
    U = Value,
    V = ElementOfImplCorpusType,
    W = list<
        tuple<variant_2<i8, V, UnionTriviallyAvailable_2<0, i8, V, 1, 2>>>,
        allocator<tuple<variant_2<i8, V, UnionTriviallyAvailable_2<0, i8, V, 1, 2>>>>,
    >,
    X = list<tuple<i8>, allocator<tuple<i8>>>,
    Y = U,
    Z = __union<0, W, X, U, UnionAvailable_3<1, W, X, U, UnionAvailable_2<2, X, U, UnionAvailable_5<3, U, 4>>>>,
> {
    pub this_: *const T,
    pub v: *const U,
    pub res: *mut optional_2<
        variant_3<
            V,
            W,
            X,
            Y,
            __copy_assignment<
                __traits<V, W, X, Y>,
                __copy_constructor<__traits<V, W, X, Y>, __base_3<1, V, W, X, Y, Z>>,
            >,
        >,
        __optional_move_base<
            variant_3<
                V,
                W,
                X,
                Y,
                __copy_assignment<
                    __traits<V, W, X, Y>,
                    __copy_constructor<__traits<V, W, X, Y>, __base_3<1, V, W, X, Y, Z>>,
                >,
            >,
            __optional_destruct_base<
                variant_3<
                    V,
                    W,
                    X,
                    Y,
                    __copy_assignment<
                        __traits<V, W, X, Y>,
                        __copy_constructor<__traits<V, W, X, Y>, __base_3<1, V, W, X, Y, Z>>,
                    >,
                >,
            >,
        >,
    >,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, Inner3, V, W, X, Y)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplFromValueClosureRecursionGroup_2 {
    pub this_: *const OneOfImplRecursionGroup,
    pub v: *const RecursionGroup,
    pub res: *mut optional_2<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplFromValueClosureMapImpl<
    Inner0,
    Inner1,
    Inner2,
    T = Value,
    U = CopyableAny,
    V = tuple<list<U, allocator<U>>>,
    W = tuple<
        list<
            tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, U>,
            allocator<tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, U>>,
        >,
    >,
    X = __copy_constructor<__traits_2<U, V, W>, __base<1, U, V, W, UnionAvailable<0, U, V, W, 1, 2, 3>>>,
    Y = OptionalMoveBaseTrue<
        variant<U, U, W, __copy_assignment<__traits_2<U, U, W>, X>>,
        __optional_copy_base<variant<U, U, W, __copy_assignment<__traits_2<U, U, W>, X>>>,
    >,
> {
    pub this_: *const OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
    pub v: *const T,
    pub res: *mut optional_2<variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>, Y>,
    pub _of: std::marker::PhantomData<(U, V, W, X)>,
}

impl OneOfImplFromValueClosureValue {
    #[inline]
    pub unsafe fn call_value(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = rt::room!(optional_2<CopyableAny, OptionalMoveBaseCopyableAny>);
        Domain::<Value>::from_value_2::<
            unsafe fn(*mut Value, *mut TypedDomainConceptVtable<Value>, BitGenRef),
            unsafe fn(*mut Value, *const TypedDomainConceptVtable<Value>, *const CopyableAny),
        >(
            &raw mut corpus_value,
            get_t_0_tuple::<Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>(
                &raw const (*(*this).this_).domains,
            ),
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !OptionalStorageBaseCopyableAny::has_value_2(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        Domain::<Value>::validate_corpus_value(
            &raw mut valid,
            get_t_0_tuple::<Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>(
                &raw const (*(*this).this_).domains,
            ),
            optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<VariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAny>::emplace_in_place_index_t::<
            0,
            CopyableAny,
        >(
            (*this).res,
            IN_PLACE_INDEX_0_STATIC.p(),
            optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut_6(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_value_2(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = rt::room!(optional_2<CopyableAny, OptionalMoveBaseCopyableAny>);
        Domain::<Value>::from_value_2::<
            unsafe fn(*mut Value, *mut TypedDomainConceptVtable<Value>, BitGenRef),
            unsafe fn(*mut Value, *const TypedDomainConceptVtable<Value>, *const CopyableAny),
        >(
            &raw mut corpus_value,
            get_t_1_tuple::<Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>(
                &raw const (*(*this).this_).domains,
            ),
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !OptionalStorageBaseCopyableAny::has_value_2(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        Domain::<Value>::validate_corpus_value(
            &raw mut valid,
            get_t_1_tuple::<Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>(
                &raw const (*(*this).this_).domains,
            ),
            optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<VariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAny>::emplace_in_place_index_t::<
            1,
            CopyableAny,
        >(
            (*this).res,
            IN_PLACE_INDEX_1_STATIC.p(),
            optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut_6(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_value_3(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = rt::room!(optional_2<CopyableAny, OptionalMoveBaseCopyableAny>);
        Domain::<Value>::from_value_2::<
            unsafe fn(*mut Value, *mut TypedDomainConceptVtable<Value>, BitGenRef),
            unsafe fn(*mut Value, *const TypedDomainConceptVtable<Value>, *const CopyableAny),
        >(
            &raw mut corpus_value,
            get_t_2_tuple::<Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>(
                &raw const (*(*this).this_).domains,
            ),
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !OptionalStorageBaseCopyableAny::has_value_2(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        Domain::<Value>::validate_corpus_value(
            &raw mut valid,
            get_t_2_tuple::<Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>(
                &raw const (*(*this).this_).domains,
            ),
            optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<VariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAny>::emplace_in_place_index_t::<
            2,
            CopyableAny,
        >(
            (*this).res,
            IN_PLACE_INDEX_2_STATIC.p(),
            optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut_6(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_value_4(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = rt::room!(optional_2<CopyableAny, OptionalMoveBaseCopyableAny>);
        Domain::<Value>::from_value_2::<
            unsafe fn(*mut Value, *mut TypedDomainConceptVtable<Value>, BitGenRef),
            unsafe fn(*mut Value, *const TypedDomainConceptVtable<Value>, *const CopyableAny),
        >(
            &raw mut corpus_value,
            get_t_3::<Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>(&raw const (*(*this).this_).domains),
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !OptionalStorageBaseCopyableAny::has_value_2(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        Domain::<Value>::validate_corpus_value(
            &raw mut valid,
            get_t_3::<Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>(&raw const (*(*this).this_).domains),
            optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<VariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAny>::emplace_in_place_index_t::<
            3,
            CopyableAny,
        >(
            (*this).res,
            IN_PLACE_INDEX_3_STATIC.p(),
            optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut_6(&raw mut corpus_value),
        );
        true
    }
}

impl OneOfImplFromValueClosureFn {
    #[inline]
    pub unsafe fn call_value(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = rt::room!(optional_2<CopyableAny, OptionalMoveBaseCopyableAny>);
        Domain::<Value>::from_value_2::<
            unsafe fn(*mut Value, *mut TypedDomainConceptVtable<Value>, BitGenRef),
            unsafe fn(*mut Value, *const TypedDomainConceptVtable<Value>, *const CopyableAny),
        >(
            &raw mut corpus_value,
            get_t_0_2::<Domain<Value>, MapImplValueVector, MapImplStringMap>(&raw const (*(*this).this_).domains),
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !OptionalStorageBaseCopyableAny::has_value_2(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        Domain::<Value>::validate_corpus_value(
            &raw mut valid,
            get_t_0_2::<Domain<Value>, MapImplValueVector, MapImplStringMap>(&raw const (*(*this).this_).domains),
            optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<VariantCopyableAnyListTuple, OptionalMoveBaseCopyableAnyVariantCopyableAnyListTuple>::emplace_in_place_index_t::<0, CopyableAny>((*this).res, IN_PLACE_INDEX_0_STATIC.p(), optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut_6(&raw mut corpus_value));
        true
    }

    #[inline]
    pub unsafe fn call_value_2(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = rt::room!(OptionalCopyableAnyListTuple);
        MapImplValueVector::from_value_2(
            &raw mut corpus_value,
            get_t_1::<Domain<Value>, MapImplValueVector, MapImplStringMap>(&raw const (*(*this).this_).domains),
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !OptionalStorageBaseCopyableAnyListTuple::has_value_2(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        MapImplValueVector::validate_corpus_value_2::<
            SequenceContainerOfImplValue,
            VectorValueAllocator,
            Domain<Value>,
            bool,
            optional<bool>,
        >(
            &raw mut valid,
            get_t_1::<Domain<Value>, MapImplValueVector, MapImplStringMap>(&raw const (*(*this).this_).domains),
            OptionalCopyableAnyListTuple::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<VariantCopyableAnyListTuple, OptionalMoveBaseCopyableAnyVariantCopyableAnyListTuple>::emplace_in_place_index_t::<1, tuple<ListCopyableAny>>((*this).res, IN_PLACE_INDEX_1_STATIC.p(), OptionalCopyableAnyListTuple::deref_mut_6(&raw mut corpus_value));
        true
    }

    #[inline]
    pub unsafe fn call_value_3(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = rt::room!(OptionalStringTupleListTuple);
        MapImplStringMap::from_value_2(
            &raw mut corpus_value,
            get_t_2_2::<Domain<Value>, MapImplValueVector, MapImplStringMap>(&raw const (*(*this).this_).domains),
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !OptionalStorageBaseStringTupleListTuple::has_value_2(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        MapImplStringMap::validate_corpus_value_2::<
            AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
            MapValueString,
            AggregateOfImplStringArbitraryImplStringPair,
            bool,
            optional<bool>,
        >(
            &raw mut valid,
            get_t_2_2::<Domain<Value>, MapImplValueVector, MapImplStringMap>(&raw const (*(*this).this_).domains),
            OptionalStringTupleListTuple::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<VariantCopyableAnyListTuple, OptionalMoveBaseCopyableAnyVariantCopyableAnyListTuple>::emplace_in_place_index_t::<2, tuple<ListString>>((*this).res, IN_PLACE_INDEX_2_STATIC.p(), OptionalStringTupleListTuple::deref_mut_6(&raw mut corpus_value));
        true
    }
}

impl OneOfImplFromValueClosureRecursionGroup_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = rt::room!(OptionalTupleListTupleVariantTupleListTuple);
        AggregateOfImplSubType::from_value::<(), ()>(
            &raw mut corpus_value,
            get_t_0_tuple_2::<AggregateOfImplSubType, AggregateOfImplSubType>(&raw const (*(*this).this_).domains),
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !OptionalStorageBaseTupleListTupleVariantTupleListTuple::has_value_2(
            &raw const corpus_value.base.base.base.base.base,
        ) {
            return false;
        }
        let mut valid = rt::room!(Status);
        AggregateOfImplSubType::validate_corpus_value_recursion_group(
            &raw mut valid,
            get_t_0_tuple_2::<AggregateOfImplSubType, AggregateOfImplSubType>(&raw const (*(*this).this_).domains),
            OptionalTupleListTupleVariantTupleListTuple::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>::emplace_in_place_index_t_tuple_2::<0>((*this).res, IN_PLACE_INDEX_0_STATIC.p(), OptionalTupleListTupleVariantTupleListTuple::deref_mut_6(&raw mut corpus_value));
        true
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = rt::room!(OptionalTupleListTupleVariantTupleListTuple);
        AggregateOfImplSubType::from_value::<(), ()>(
            &raw mut corpus_value,
            get_t_1_tuple_2::<AggregateOfImplSubType, AggregateOfImplSubType>(&raw const (*(*this).this_).domains),
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !OptionalStorageBaseTupleListTupleVariantTupleListTuple::has_value_2(
            &raw const corpus_value.base.base.base.base.base,
        ) {
            return false;
        }
        let mut valid = rt::room!(Status);
        AggregateOfImplSubType::validate_corpus_value_recursion_group(
            &raw mut valid,
            get_t_1_tuple_2::<AggregateOfImplSubType, AggregateOfImplSubType>(&raw const (*(*this).this_).domains),
            OptionalTupleListTupleVariantTupleListTuple::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>::emplace_in_place_index_t_tuple_2::<1>((*this).res, IN_PLACE_INDEX_1_STATIC.p(), OptionalTupleListTupleVariantTupleListTuple::deref_mut_6(&raw mut corpus_value));
        true
    }
}

impl OneOfImplFromValueClosureFlag {
    #[inline]
    pub unsafe fn call_flag(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = DomainBaseFlagBitFlagCombinationOfImpl::from_value(
            get_t_0_tuple_2::<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl>(&raw const (*(*this).this_).domains)
                as *const DomainBaseFlagBitFlagCombinationOfImpl,
            *(*this).v,
        );
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        BitFlagCombinationOfImpl::validate_corpus_value(
            &raw mut valid,
            get_t_0_tuple_2::<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl>(&raw const (*(*this).this_).domains),
            *optional::<i32>::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional::<VariantFlag>::emplace_in_place_index_t::<0, Flag>(
            (*this).res,
            IN_PLACE_INDEX_0_STATIC.p(),
            optional::<i32>::deref_mut_3(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_flag_2(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = DomainBaseFlagBitFlagCombinationOfImpl::from_value(
            get_t_1_tuple_2::<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl>(&raw const (*(*this).this_).domains)
                as *const DomainBaseFlagBitFlagCombinationOfImpl,
            *(*this).v,
        );
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        BitFlagCombinationOfImpl::validate_corpus_value(
            &raw mut valid,
            get_t_1_tuple_2::<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl>(&raw const (*(*this).this_).domains),
            *optional::<i32>::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional::<VariantFlag>::emplace_in_place_index_t::<1, Flag>(
            (*this).res,
            IN_PLACE_INDEX_1_STATIC.p(),
            optional::<i32>::deref_mut_3(&raw mut corpus_value),
        );
        true
    }
}

impl<T: Copy, Inner1: Copy> OneOfImplFromValueClosure_3<ElementOfImpl<T>, Inner1, T> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool
    where
        *const T: ConstexprWmemchr<T>,
    {
        let mut corpus_value = <ElementOfImpl<T>>::from_value_3(
            get_t_0_tuple_2::<ElementOfImpl<T>, Inner1>(&raw const (*(*this).this_).domains),
            *(*this).v,
        );
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        <ElementOfImpl<T>>::validate_corpus_value(
            &raw mut valid,
            get_t_0_tuple_2::<ElementOfImpl<T>, Inner1>(&raw const (*(*this).this_).domains),
            *optional::<usize>::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional::<variant_2<ElementOfImplCorpusType, T, UnionTriviallyAvailable<0, ElementOfImplCorpusType, T, 1, 2>>>::emplace_in_place_index_t::<0, ElementOfImplCorpusType>((*this).res, IN_PLACE_INDEX_0_STATIC.p(), optional::<usize>::deref_mut_3(&raw mut corpus_value));
        true
    }

    #[inline]
    pub unsafe fn call_usize(this: *const Self, i: integral_constant<usize>) -> bool
    where
        Inner1: ValidateCorpusValue<T, (), (), (), (), ()>,
    {
        let mut corpus_value = DomainBase::<Inner1, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>::from_value(
            get_t_1_tuple_2::<ElementOfImpl<T>, Inner1>(&raw const (*(*this).this_).domains)
                as *const DomainBase<Inner1, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>,
            *(*this).v,
        );
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        <Inner1 as ValidateCorpusValue<T, (), (), (), (), ()>>::validate_corpus_value(
            &raw mut valid,
            get_t_1_tuple_2::<ElementOfImpl<T>, Inner1>(&raw const (*(*this).this_).domains),
            optional::<T>::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional::<variant_2<ElementOfImplCorpusType, T, UnionTriviallyAvailable<0, ElementOfImplCorpusType, T, 1, 2>>>::emplace_in_place_index_t::<1, T>((*this).res, IN_PLACE_INDEX_1_STATIC.p(), optional::<T>::deref_mut_3(&raw mut corpus_value));
        true
    }
}

impl OneOfImplFromValueClosureU8 {
    #[inline]
    pub unsafe fn call_u8(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = <ElementOfImpl<VectorWasmType>>::from_value_2(
            get_t_0_tuple::<
                ElementOfImpl<VectorWasmType>,
                SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
                SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
                SequenceContainerOfImplU8,
            >(&raw const (*(*this).this_).domains),
            (*this).v,
        );
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        <ElementOfImpl<VectorWasmType>>::validate_corpus_value(
            &raw mut valid,
            get_t_0_tuple::<
                ElementOfImpl<VectorWasmType>,
                SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
                SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
                SequenceContainerOfImplU8,
            >(&raw const (*(*this).this_).domains),
            *optional::<usize>::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<VariantI8U8, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U8>::emplace_0_move::<
            in_place_index_t<0>,
            ElementOfImplCorpusType,
        >((*this).res, IN_PLACE_INDEX_0_STATIC.p(), optional::<usize>::deref_mut_3(&raw mut corpus_value));
        true
    }

    #[inline]
    pub unsafe fn call_u8_2(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = rt::room!(optional_2<ListI8VariantTupleAllocator, OptionalMoveBaseI8VariantTupleList>);
        ContainerOfImplBaseArbitraryBytesClosureI8U8::from_value(
            &raw mut corpus_value,
            get_t_1_tuple::<
                ElementOfImpl<VectorWasmType>,
                SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
                SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
                SequenceContainerOfImplU8,
            >(&raw const (*(*this).this_).domains) as *const ContainerOfImplBaseArbitraryBytesClosureI8U8,
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !OptionalStorageBaseI8VariantTupleList::has_value_2(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        ContainerOfImplBaseArbitraryBytesClosureI8U8::validate_corpus_value::<tuple<VariantElementOfImplCorpusTypeI8>>(
            &raw mut valid,
            get_t_1_tuple::<
                ElementOfImpl<VectorWasmType>,
                SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
                SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
                SequenceContainerOfImplU8,
            >(&raw const (*(*this).this_).domains) as *const ContainerOfImplBaseArbitraryBytesClosureI8U8,
            optional_2::<ListI8VariantTupleAllocator, OptionalMoveBaseI8VariantTupleList>::deref_mut(
                &raw mut corpus_value,
            ),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<VariantI8U8, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U8>::emplace_in_place_index_t::<
            1,
            ListI8VariantTupleAllocator,
        >(
            (*this).res,
            IN_PLACE_INDEX_1_STATIC.p(),
            optional_2::<ListI8VariantTupleAllocator, OptionalMoveBaseI8VariantTupleList>::deref_mut_6(
                &raw mut corpus_value,
            ),
        );
        true
    }

    #[inline]
    pub unsafe fn call_u8_3(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = rt::room!(optional_2<ListI8TupleAllocator, OptionalMoveBaseI8TupleList>);
        ContainerOfImplBaseArbitraryBytesClosureU8::from_value_vector_2(
            &raw mut corpus_value,
            get_t_2_tuple::<
                ElementOfImpl<VectorWasmType>,
                SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
                SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
                SequenceContainerOfImplU8,
            >(&raw const (*(*this).this_).domains) as *const ContainerOfImplBaseArbitraryBytesClosureU8,
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !OptionalStorageBaseI8TupleList::has_value_2(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        ContainerOfImplBaseArbitraryBytesClosureU8::validate_corpus_value::<tuple<i8>>(
            &raw mut valid,
            get_t_2_tuple::<
                ElementOfImpl<VectorWasmType>,
                SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
                SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
                SequenceContainerOfImplU8,
            >(&raw const (*(*this).this_).domains) as *const ContainerOfImplBaseArbitraryBytesClosureU8,
            optional_2::<ListI8TupleAllocator, OptionalMoveBaseI8TupleList>::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<VariantI8U8, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U8>::emplace_in_place_index_t::<
            2,
            ListI8TupleAllocator,
        >(
            (*this).res,
            IN_PLACE_INDEX_2_STATIC.p(),
            optional_2::<ListI8TupleAllocator, OptionalMoveBaseI8TupleList>::deref_mut_6(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_u8_4(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = rt::room!(optional_2<VectorWasmType, OptionalMoveBaseU8Vector>);
        ContainerOfImplBaseU8::from_value_2(
            &raw mut corpus_value,
            get_t_3::<
                ElementOfImpl<VectorWasmType>,
                SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
                SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
                SequenceContainerOfImplU8,
            >(&raw const (*(*this).this_).domains) as *const ContainerOfImplBaseU8,
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !OptionalStorageBaseU8Vector::has_value_2(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        ContainerOfImplBaseU8::validate_corpus_value_2::<u8>(
            &raw mut valid,
            get_t_3::<
                ElementOfImpl<VectorWasmType>,
                SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
                SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
                SequenceContainerOfImplU8,
            >(&raw const (*(*this).this_).domains) as *const ContainerOfImplBaseU8,
            optional_2::<VectorWasmType, OptionalMoveBaseU8Vector>::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<VariantI8U8, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U8>::emplace_in_place_index_t::<
            3,
            VectorWasmType,
        >(
            (*this).res,
            IN_PLACE_INDEX_3_STATIC.p(),
            optional_2::<VectorWasmType, OptionalMoveBaseU8Vector>::deref_mut_6(&raw mut corpus_value),
        );
        true
    }
}

impl OneOfImplFromValueClosureU16 {
    #[inline]
    pub unsafe fn call_u16(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = <ElementOfImpl<VectorU16Allocator>>::from_value_2(
            get_t_0_tuple::<
                ElementOfImpl<VectorU16Allocator>,
                SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
                SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
                SequenceContainerOfImplU16,
            >(&raw const (*(*this).this_).domains),
            (*this).v,
        );
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        <ElementOfImpl<VectorU16Allocator>>::validate_corpus_value(
            &raw mut valid,
            get_t_0_tuple::<
                ElementOfImpl<VectorU16Allocator>,
                SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
                SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
                SequenceContainerOfImplU16,
            >(&raw const (*(*this).this_).domains),
            *optional::<usize>::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<VariantI8U16, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U16>::emplace_0_move::<
            in_place_index_t<0>,
            ElementOfImplCorpusType,
        >((*this).res, IN_PLACE_INDEX_0_STATIC.p(), optional::<usize>::deref_mut_3(&raw mut corpus_value));
        true
    }

    #[inline]
    pub unsafe fn call_u16_2(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = rt::room!(optional_2<ListI8VariantTupleAllocator, OptionalMoveBaseI8VariantTupleList>);
        ContainerOfImplBaseArbitraryBytesClosureI8U16::from_value(
            &raw mut corpus_value,
            get_t_1_tuple::<
                ElementOfImpl<VectorU16Allocator>,
                SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
                SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
                SequenceContainerOfImplU16,
            >(&raw const (*(*this).this_).domains) as *const ContainerOfImplBaseArbitraryBytesClosureI8U16,
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !OptionalStorageBaseI8VariantTupleList::has_value_2(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        ContainerOfImplBaseArbitraryBytesClosureI8U16::validate_corpus_value::<tuple<VariantElementOfImplCorpusTypeI8>>(
            &raw mut valid,
            get_t_1_tuple::<
                ElementOfImpl<VectorU16Allocator>,
                SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
                SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
                SequenceContainerOfImplU16,
            >(&raw const (*(*this).this_).domains) as *const ContainerOfImplBaseArbitraryBytesClosureI8U16,
            optional_2::<ListI8VariantTupleAllocator, OptionalMoveBaseI8VariantTupleList>::deref_mut(
                &raw mut corpus_value,
            ),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<VariantI8U16, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U16>::emplace_in_place_index_t::<
            1,
            ListI8VariantTupleAllocator,
        >(
            (*this).res,
            IN_PLACE_INDEX_1_STATIC.p(),
            optional_2::<ListI8VariantTupleAllocator, OptionalMoveBaseI8VariantTupleList>::deref_mut_6(
                &raw mut corpus_value,
            ),
        );
        true
    }

    #[inline]
    pub unsafe fn call_u16_3(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = rt::room!(optional_2<ListI8TupleAllocator, OptionalMoveBaseI8TupleList>);
        ContainerOfImplBaseArbitraryBytesClosureU16::from_value_vector_2(
            &raw mut corpus_value,
            get_t_2_tuple::<
                ElementOfImpl<VectorU16Allocator>,
                SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
                SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
                SequenceContainerOfImplU16,
            >(&raw const (*(*this).this_).domains) as *const ContainerOfImplBaseArbitraryBytesClosureU16,
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !OptionalStorageBaseI8TupleList::has_value_2(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        ContainerOfImplBaseArbitraryBytesClosureU16::validate_corpus_value::<tuple<i8>>(
            &raw mut valid,
            get_t_2_tuple::<
                ElementOfImpl<VectorU16Allocator>,
                SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
                SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
                SequenceContainerOfImplU16,
            >(&raw const (*(*this).this_).domains) as *const ContainerOfImplBaseArbitraryBytesClosureU16,
            optional_2::<ListI8TupleAllocator, OptionalMoveBaseI8TupleList>::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<VariantI8U16, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U16>::emplace_in_place_index_t::<
            2,
            ListI8TupleAllocator,
        >(
            (*this).res,
            IN_PLACE_INDEX_2_STATIC.p(),
            optional_2::<ListI8TupleAllocator, OptionalMoveBaseI8TupleList>::deref_mut_6(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_u16_4(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = rt::room!(optional_2<VectorU16Allocator, OptionalMoveBaseU16Vector>);
        ContainerOfImplBaseU16::from_value_2(
            &raw mut corpus_value,
            get_t_3::<
                ElementOfImpl<VectorU16Allocator>,
                SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
                SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
                SequenceContainerOfImplU16,
            >(&raw const (*(*this).this_).domains) as *const ContainerOfImplBaseU16,
            (*this).v,
        );
        let _corpus_value = rt::guard(&raw mut corpus_value);
        if !OptionalStorageBaseU16Vector::has_value_2(&raw const corpus_value.base.base.base.base.base) {
            return false;
        }
        let mut valid = rt::room!(Status);
        ContainerOfImplBaseU16::validate_corpus_value_2::<u16>(
            &raw mut valid,
            get_t_3::<
                ElementOfImpl<VectorU16Allocator>,
                SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
                SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
                SequenceContainerOfImplU16,
            >(&raw const (*(*this).this_).domains) as *const ContainerOfImplBaseU16,
            optional_2::<VectorU16Allocator, OptionalMoveBaseU16Vector>::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<VariantI8U16, OptionalMoveBaseElementOfImplCorpusTypeVariantI8U16>::emplace_in_place_index_t::<
            3,
            VectorU16Allocator,
        >(
            (*this).res,
            IN_PLACE_INDEX_3_STATIC.p(),
            optional_2::<VectorU16Allocator, OptionalMoveBaseU16Vector>::deref_mut_6(&raw mut corpus_value),
        );
        true
    }
}

impl OneOfImplFromValueClosureExtMulPairwiseTreeClosure {
    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = <ElementOfImpl<FuzzExtMulPairwiseTree>>::from_value_2(
            get_t_0_2::<ElementOfImpl<FuzzExtMulPairwiseTree>, ElementOfImpl<FuzzExtMulPairwiseTree>, MapImplU8>(
                &raw const (*(*this).this_).domains,
            ),
            (*this).v,
        );
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        <ElementOfImpl<FuzzExtMulPairwiseTree>>::validate_corpus_value(
            &raw mut valid,
            get_t_0_2::<ElementOfImpl<FuzzExtMulPairwiseTree>, ElementOfImpl<FuzzExtMulPairwiseTree>, MapImplU8>(
                &raw const (*(*this).this_).domains,
            ),
            *optional::<usize>::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<
            VariantElementOfImplCorpusTypeElementOfImplCorpusType,
            OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
        >::emplace_in_place_index_t_2::<0, ElementOfImplCorpusType>(
            (*this).res,
            IN_PLACE_INDEX_0_STATIC.p(),
            optional::<usize>::deref_mut_3(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree_2(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = <ElementOfImpl<FuzzExtMulPairwiseTree>>::from_value_2(
            get_t_1::<ElementOfImpl<FuzzExtMulPairwiseTree>, ElementOfImpl<FuzzExtMulPairwiseTree>, MapImplU8>(
                &raw const (*(*this).this_).domains,
            ),
            (*this).v,
        );
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        <ElementOfImpl<FuzzExtMulPairwiseTree>>::validate_corpus_value(
            &raw mut valid,
            get_t_1::<ElementOfImpl<FuzzExtMulPairwiseTree>, ElementOfImpl<FuzzExtMulPairwiseTree>, MapImplU8>(
                &raw const (*(*this).this_).domains,
            ),
            *optional::<usize>::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<
            VariantElementOfImplCorpusTypeElementOfImplCorpusType,
            OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
        >::emplace_in_place_index_t_2::<1, ElementOfImplCorpusType>(
            (*this).res,
            IN_PLACE_INDEX_1_STATIC.p(),
            optional::<usize>::deref_mut_3(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree_3(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = MapImplU8::from_value(
            get_t_2_2::<ElementOfImpl<FuzzExtMulPairwiseTree>, ElementOfImpl<FuzzExtMulPairwiseTree>, MapImplU8>(
                &raw const (*(*this).this_).domains,
            ),
            (*this).v,
        );
        if !OptionalStorageBaseElementOfImplCorpusTypeTupleU8U8::has_value_3(
            &raw const corpus_value.base.base.base.base.base,
        ) {
            return false;
        }
        let mut valid = rt::room!(Status);
        MapImplU8::validate_corpus_value(&raw mut valid, get_t_2_2::<ElementOfImpl<FuzzExtMulPairwiseTree>, ElementOfImpl<FuzzExtMulPairwiseTree>, MapImplU8>(&raw const (*(*this).this_).domains), optional_2::<TupleElementOfImplCorpusTypeU8U8, OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8>::deref_mut_5(&raw mut corpus_value));
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<VariantElementOfImplCorpusTypeElementOfImplCorpusType, OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType>::emplace_in_place_index_t_tuple::<2, TupleElementOfImplCorpusTypeU8U8>((*this).res, IN_PLACE_INDEX_2_STATIC.p(), optional_2::<TupleElementOfImplCorpusTypeU8U8, OptionalMoveBaseElementOfImplCorpusTypeTupleU8U8>::deref_mut_10(&raw mut corpus_value));
        true
    }
}

impl OneOfImplFromValueClosureI8 {
    #[inline]
    pub unsafe fn call_i8(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = DomainBaseI8InRangeImpl::from_value(
            get_t_0_tuple_2::<InRangeImpl<i8>, ElementOfImpl<i8>>(&raw const (*(*this).this_).domains)
                as *const DomainBaseI8InRangeImpl,
            *(*this).v,
        );
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        InRangeImpl::<i8>::validate_corpus_value(
            &raw mut valid,
            get_t_0_tuple_2::<InRangeImpl<i8>, ElementOfImpl<i8>>(&raw const (*(*this).this_).domains),
            optional::<i8>::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional::<VariantElementOfImplCorpusTypeI8>::emplace_in_place_index_t::<0, i8>(
            (*this).res,
            IN_PLACE_INDEX_0_STATIC.p(),
            optional::<i8>::deref_mut_3(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_i8_2(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = <ElementOfImpl<i8>>::from_value_i8(
            get_t_1_tuple_2::<InRangeImpl<i8>, ElementOfImpl<i8>>(&raw const (*(*this).this_).domains),
            *(*this).v,
        );
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        <ElementOfImpl<i8>>::validate_corpus_value(
            &raw mut valid,
            get_t_1_tuple_2::<InRangeImpl<i8>, ElementOfImpl<i8>>(&raw const (*(*this).this_).domains),
            *optional::<usize>::deref_mut(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional::<VariantElementOfImplCorpusTypeI8>::emplace_in_place_index_t::<1, ElementOfImplCorpusType>(
            (*this).res,
            IN_PLACE_INDEX_1_STATIC.p(),
            optional::<usize>::deref_mut_3(&raw mut corpus_value),
        );
        true
    }
}

impl OneOfImplFromValueClosureConstructorOfClosure {
    #[inline]
    pub unsafe fn call_constructor_of_closure(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = MapImplNumTypeVariant::from_value(
            get_t_0_tuple_2::<MapImplNumTypeVariant, MapImplNumType>(&raw const (*(*this).this_).domains),
            (*this).v,
        );
        if !OptionalStorageBaseElementOfImplCorpusTypeTupleVariantTuple::has_value_3(
            &raw const corpus_value.base.base.base.base.base,
        ) {
            return false;
        }
        let mut valid = rt::room!(Status);
        MapImplNumTypeVariant::validate_corpus_value(
            &raw mut valid,
            get_t_0_tuple_2::<MapImplNumTypeVariant, MapImplNumType>(&raw const (*(*this).this_).domains),
            OptionalElementOfImplCorpusTypeTupleVariantTuple::deref_mut_4(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<
            VariantElementOfImplCorpusTypeTupleTuple,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariant,
        >::emplace_in_place_index_t_tuple::<0, tuple<VariantElementOfImplCorpusTypeVariantTuple>>(
            (*this).res,
            IN_PLACE_INDEX_0_STATIC.p(),
            OptionalElementOfImplCorpusTypeTupleVariantTuple::deref_mut_9(&raw mut corpus_value),
        );
        true
    }

    #[inline]
    pub unsafe fn call_constructor_of_closure_2(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut corpus_value = MapImplNumType::from_value(
            get_t_1_tuple_2::<MapImplNumTypeVariant, MapImplNumType>(&raw const (*(*this).this_).domains),
            (*this).v,
        );
        if !corpus_value.base.base.base.base.base.has_value() {
            return false;
        }
        let mut valid = rt::room!(Status);
        MapImplNumType::validate_corpus_value(
            &raw mut valid,
            get_t_1_tuple_2::<MapImplNumTypeVariant, MapImplNumType>(&raw const (*(*this).this_).domains),
            OptionalElementOfImplCorpusTypeTupleTuple::deref_mut_3(&raw mut corpus_value),
        );
        let _valid = rt::guard(&raw mut valid);
        if !Status::ok(&raw const valid) {
            return false;
        }
        optional_2::<
            VariantElementOfImplCorpusTypeTupleTuple,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariant,
        >::emplace_in_place_index_t_2::<1, tuple<tuple<usize>>>(
            (*this).res,
            IN_PLACE_INDEX_1_STATIC.p(),
            OptionalElementOfImplCorpusTypeTupleTuple::deref_mut_7(&raw mut corpus_value),
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplFromValueClosure_2<
    Inner0,
    Inner1,
    T,
    U = variant_2<ElementOfImplCorpusType, T, UnionTriviallyAvailable<0, ElementOfImplCorpusType, T, 1, 2>>,
    V = optional<U>,
> {
    pub try_one_corpus: *const OneOfImplFromValueClosure_3<Inner0, Inner1, T, U, V>,
    pub _of: std::marker::PhantomData<U>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplFromValueClosure_4<
    Inner0,
    Inner1,
    Inner2,
    Inner3,
    T = OneOfImplU16,
    U = Value,
    V = ElementOfImplCorpusType,
    W = list<
        tuple<variant_2<i8, V, UnionTriviallyAvailable_2<0, i8, V, 1, 2>>>,
        allocator<tuple<variant_2<i8, V, UnionTriviallyAvailable_2<0, i8, V, 1, 2>>>>,
    >,
    X = list<tuple<i8>, allocator<tuple<i8>>>,
    Y = U,
    Z = __union<0, W, X, U, UnionAvailable_3<1, W, X, U, UnionAvailable_2<2, X, U, UnionAvailable_5<3, U, 4>>>>,
> {
    pub try_one_corpus: *const OneOfImplFromValueClosure<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y, Z>,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, Inner3, V, W, X, Y)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplFromValueClosureMapImpl_2<
    Inner0,
    Inner1,
    Inner2,
    T = Value,
    U = CopyableAny,
    V = tuple<list<U, allocator<U>>>,
    W = tuple<
        list<
            tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, U>,
            allocator<tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, U>>,
        >,
    >,
    X = __copy_constructor<__traits_2<U, V, W>, __base<1, U, V, W, UnionAvailable<0, U, V, W, 1, 2, 3>>>,
    Y = OptionalMoveBaseTrue<
        variant<U, U, W, __copy_assignment<__traits_2<U, U, W>, X>>,
        __optional_copy_base<variant<U, U, W, __copy_assignment<__traits_2<U, U, W>, X>>>,
    >,
> {
    pub try_one_corpus: *const OneOfImplFromValueClosureMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X, Y>,
    pub _of: std::marker::PhantomData<(U, V, W, X)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplFromValueClosureRecursionGroup {
    pub try_one_corpus: *const OneOfImplFromValueClosureRecursionGroup_2,
}

impl<
    Inner0: Copy,
    Inner1: Copy,
    Inner2: Copy,
    Inner3: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
> OneOfImplFromValueClosure_4<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y, Z>
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) where
        OneOfImplFromValueClosure<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y, Z>:
            Call_5 + Call_6 + Call_7 + Call_8,
    {
        if !<OneOfImplFromValueClosure<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y, Z> as Call_5>::call(
            (*this).try_one_corpus,
            i,
        ) {
            if !<OneOfImplFromValueClosure<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y, Z> as Call_6>::call(
                (*this).try_one_corpus,
                i_2,
            ) {
                if !<OneOfImplFromValueClosure<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y, Z> as Call_7>::call(
                    (*this).try_one_corpus,
                    i_3,
                ) {
                    <OneOfImplFromValueClosure<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y, Z> as Call_8>::call(
                        (*this).try_one_corpus,
                        i_4,
                    );
                }
            }
        }
    }
}

impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    OneOfImplFromValueClosureMapImpl_2<Inner0, Inner1, Inner2, T, U, V, W, X, Y>
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) where
        OneOfImplFromValueClosureMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X, Y>: Call_11 + Call_12 + Call_13,
    {
        if !<OneOfImplFromValueClosureMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X, Y> as Call_11>::call(
            (*this).try_one_corpus,
            i,
        ) {
            if !<OneOfImplFromValueClosureMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X, Y> as Call_12>::call(
                (*this).try_one_corpus,
                i_2,
            ) {
                <OneOfImplFromValueClosureMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X, Y> as Call_13>::call(
                    (*this).try_one_corpus,
                    i_3,
                );
            }
        }
    }
}

impl OneOfImplFromValueClosureRecursionGroup {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        if !OneOfImplFromValueClosureRecursionGroup_2::call((*this).try_one_corpus, i) {
            OneOfImplFromValueClosureRecursionGroup_2::call_2((*this).try_one_corpus, i_2);
        }
    }
}

impl<Inner0: Copy, Inner1: Copy, T: Copy, U: Copy, V: Copy> OneOfImplFromValueClosure_2<Inner0, Inner1, T, U, V> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>)
    where
        OneOfImplFromValueClosure_3<Inner0, Inner1, T, U, V>: Call_9 + Call_10,
    {
        if !<OneOfImplFromValueClosure_3<Inner0, Inner1, T, U, V> as Call_9>::call((*this).try_one_corpus, i) {
            <OneOfImplFromValueClosure_3<Inner0, Inner1, T, U, V> as Call_10>::call((*this).try_one_corpus, i_2);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplValidateCorpusValueClosure<
    Inner0,
    Inner1,
    T,
    U = variant_2<ElementOfImplCorpusType, T, UnionTriviallyAvailable<0, ElementOfImplCorpusType, T, 1, 2>>,
> {
    pub this_: *const OneOfImpl<Inner0, Inner1, T, U>,
    pub corpus_value: *const U,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplValidateCorpusValueClosure_2<
    Inner0,
    Inner1,
    Inner2,
    Inner3,
    T = OneOfImplU16,
    U = ElementOfImplCorpusType,
    V = list<
        tuple<variant_2<i8, U, UnionTriviallyAvailable_2<0, i8, U, 1, 2>>>,
        allocator<tuple<variant_2<i8, U, UnionTriviallyAvailable_2<0, i8, U, 1, 2>>>>,
    >,
    W = list<tuple<i8>, allocator<tuple<i8>>>,
    X = vector<u16, allocator<u16>>,
    Y = __union<0, V, W, X, UnionAvailable_3<1, V, W, X, UnionAvailable_2<2, W, X, UnionAvailable_5<3, X, 4>>>>,
> {
    pub this_: *const T,
    pub corpus_value: *const variant_3<
        U,
        V,
        W,
        X,
        __copy_assignment<__traits<U, V, W, X>, __copy_constructor<__traits<U, V, W, X>, __base_3<1, U, V, W, X, Y>>>,
    >,
    pub _of: std::marker::PhantomData<(Inner0, Inner1, Inner2, Inner3, U, V, W, X)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplValidateCorpusValueClosureRecursionGroup {
    pub this_: *const OneOfImplRecursionGroup,
    pub corpus_value: *const VariantTupleListTupleVariantTupleListTuple,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneOfImplValidateCorpusValueClosureMapImpl<
    Inner0,
    Inner1,
    Inner2,
    T = Value,
    U = CopyableAny,
    V = tuple<list<U, allocator<U>>>,
    W = tuple<
        list<
            tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, U>,
            allocator<tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, U>>,
        >,
    >,
    X = __copy_constructor<__traits_2<U, V, W>, __base<1, U, V, W, UnionAvailable<0, U, V, W, 1, 2, 3>>>,
> {
    pub this_: *const OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
    pub corpus_value: *const variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>,
    pub _of: std::marker::PhantomData<(T, U, V, W)>,
}

impl OneOfImplValidateCorpusValueClosureValue {
    #[inline]
    pub unsafe fn call<const N: usize>(ret: *mut Status, this: *const Self, i: integral_constant<usize>)
    where
        *const TupleValueDomainValue:
            Get_3<*const Domain<Value>, N, Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>,
        AccessBase: GetAlt_7<
                CopyableAny,
                CopyableAny,
                CopyableAny,
                CopyableAny,
                UnionCopyableAny0CopyableAny,
                N,
                CopyableAny,
                *const ImplCopyableAnyCopyableAny,
            >,
    {
        let mut s = rt::room!(Status);
        Domain::<Value>::validate_corpus_value(
            &raw mut s,
            <*const TupleValueDomainValue as Get_3<
                *const Domain<Value>,
                N,
                Domain<Value>,
                Domain<Value>,
                Domain<Value>,
                Domain<Value>,
            >>::get(&raw const (*(*this).this_).domains),
            get_v::<VariantCopyableAny, CopyableAny, N>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Invalid value for OneOf() domain".as_ptr(),
                __size: 32,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    OneOfImplValidateCorpusValueClosureMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>
{
    #[inline]
    pub unsafe fn call<Y: Copy, Z: Copy, T2: Copy, const N: usize>(
        ret: *mut Status,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        Y: ValidateCorpusValue<Z, T2, (), (), (), ()>,
        *const tuple_3<Inner0, Inner1, Inner2>: Get<*const Y, N, Inner0, Inner1, Inner2>,
        variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>: Index + ValuelessByException,
        __variant: GetAlt_2<
                variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>,
                N,
                Z,
                *const variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>,
            >,
    {
        let mut s = rt::room!(Status);
        <Y as ValidateCorpusValue<Z, T2, (), (), (), ()>>::validate_corpus_value(
            &raw mut s,
            <*const tuple_3<Inner0, Inner1, Inner2> as Get<*const Y, N, Inner0, Inner1, Inner2>>::get(
                &raw const (*(*this).this_).domains,
            ),
            get_v::<variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>, Z, N>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Invalid value for OneOf() domain".as_ptr(),
                __size: 32,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl OneOfImplValidateCorpusValueClosureRecursionGroup {
    #[inline]
    pub unsafe fn call<const N: usize>(ret: *mut Status, this: *const Self, i: integral_constant<usize>)
    where
        *const tuple_2<AggregateOfImplSubType, AggregateOfImplSubType>:
            Get_2<*const AggregateOfImplSubType, N, AggregateOfImplSubType, AggregateOfImplSubType>,
        AccessBase: GetAlt_17<
                tuple_2<ListVariant, ElementOfImplCorpusType>,
                tuple_2<ListVariant, ElementOfImplCorpusType>,
                UnionTupleListTupleVariantTupleListTuple0,
                N,
                tuple_2<ListVariant, ElementOfImplCorpusType>,
                *const ImplTuple,
            >,
    {
        let mut s = rt::room!(Status);
        AggregateOfImplSubType::validate_corpus_value_recursion_group(
            &raw mut s,
            <*const tuple_2<AggregateOfImplSubType, AggregateOfImplSubType> as Get_2<
                *const AggregateOfImplSubType,
                N,
                AggregateOfImplSubType,
                AggregateOfImplSubType,
            >>::get(&raw const (*(*this).this_).domains),
            get_v::<VariantTupleListTupleVariantTupleListTuple, tuple_2<ListVariant, ElementOfImplCorpusType>, N>(
                (*this).corpus_value,
            ),
        );
        let _s = rt::guard(&raw mut s);
        prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Invalid value for OneOf() domain".as_ptr(),
                __size: 32,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl<Inner0: Copy, Inner1: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    OneOfImplValidateCorpusValueClosure<Inner0, Inner1, T, variant_2<U, V, W>>
{
    #[inline]
    pub unsafe fn call<X: Copy, Y: Copy, const N: usize>(
        ret: *mut Status,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        X: bit_flag_combination_of_impl::ValidateCorpusValue<Y>,
        *const tuple_2<Inner0, Inner1>: Get_2<*const X, N, Inner0, Inner1>,
        AccessBase: GetAlt_6<
                U,
                V,
                W,
                N,
                Y,
                *const __impl<U, V, CopyAssignmentTriviallyAvailable<__traits_3<U, V>, __base_2<0, U, V, W>>>,
            >,
    {
        let mut s = rt::room!(Status);
        <X as bit_flag_combination_of_impl::ValidateCorpusValue<Y>>::validate_corpus_value(
            &raw mut s,
            <*const tuple_2<Inner0, Inner1> as Get_2<*const X, N, Inner0, Inner1>>::get(
                &raw const (*(*this).this_).domains,
            ),
            *get_v_2::<U, V, W, Y, N>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Invalid value for OneOf() domain".as_ptr(),
                __size: 32,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn call_2<X: Copy, const N: usize>(ret: *mut Status, this: *const Self, i: integral_constant<usize>)
    where
        X: ValidateCorpusValue<T, (), (), (), (), ()>,
        *const tuple_2<Inner0, Inner1>: Get_2<*const X, N, Inner0, Inner1>,
        AccessBase: GetAlt_6<
                U,
                V,
                W,
                N,
                T,
                *const __impl<U, V, CopyAssignmentTriviallyAvailable<__traits_3<U, V>, __base_2<0, U, V, W>>>,
            >,
    {
        let mut s = rt::room!(Status);
        <X as ValidateCorpusValue<T, (), (), (), (), ()>>::validate_corpus_value(
            &raw mut s,
            <*const tuple_2<Inner0, Inner1> as Get_2<*const X, N, Inner0, Inner1>>::get(
                &raw const (*(*this).this_).domains,
            ),
            get_v_2::<U, V, W, T, N>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Invalid value for OneOf() domain".as_ptr(),
                __size: 32,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl OneOfImplValidateCorpusValueClosureU8 {
    #[inline]
    pub unsafe fn call_u8(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        let mut s = rt::room!(Status);
        <ElementOfImpl<VectorWasmType>>::validate_corpus_value(
            &raw mut s,
            get_t_0_tuple::<
                ElementOfImpl<VectorWasmType>,
                SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
                SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
                SequenceContainerOfImplU8,
            >(&raw const (*(*this).this_).domains),
            *get_v::<VariantI8U8, ElementOfImplCorpusType, 0>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Invalid value for OneOf() domain".as_ptr(),
                __size: 32,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn call_usize<T: Copy, U: Copy, V: Copy, W: Copy, const N: usize>(
        ret: *mut Status,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        ContainerOfImplBase<SequenceContainerOfImpl<VectorWasmType, T, U, V, W>, VectorWasmType, T, U, V, W>:
            container_of_impl::ValidateCorpusValue<U>,
        *const TupleU8VectorSequenceContainerOfImpl: Get_3<
                *const SequenceContainerOfImpl<VectorWasmType, T, U, V, W>,
                N,
                ElementOfImpl<VectorWasmType>,
                SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
                SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
                SequenceContainerOfImplU8,
            >,
        AccessBase: GetAlt_7<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                VectorWasmType,
                UnionElementOfImplCorpusTypeI8U8,
                N,
                U,
                *const ImplElementOfImplCorpusTypeI8U8,
            >,
    {
        let mut s = rt::room!(Status);
        <ContainerOfImplBase<SequenceContainerOfImpl<VectorWasmType, T, U, V, W>, VectorWasmType, T, U, V, W> as container_of_impl::ValidateCorpusValue<U>>::validate_corpus_value(&raw mut s, <*const TupleU8VectorSequenceContainerOfImpl as Get_3<*const SequenceContainerOfImpl<VectorWasmType, T, U, V, W>, N, ElementOfImpl<VectorWasmType>, SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl, SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl, SequenceContainerOfImplU8>>::get(&raw const (*(*this).this_).domains) as *const ContainerOfImplBase<SequenceContainerOfImpl<VectorWasmType, T, U, V, W>, VectorWasmType, T, U, V, W>, get_v::<VariantI8U8, U, N>((*this).corpus_value));
        let _s = rt::guard(&raw mut s);
        prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Invalid value for OneOf() domain".as_ptr(),
                __size: 32,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl OneOfImplValidateCorpusValueClosureU16 {
    #[inline]
    pub unsafe fn call_u16(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        let mut s = rt::room!(Status);
        <ElementOfImpl<VectorU16Allocator>>::validate_corpus_value(
            &raw mut s,
            get_t_0_tuple::<
                ElementOfImpl<VectorU16Allocator>,
                SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
                SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
                SequenceContainerOfImplU16,
            >(&raw const (*(*this).this_).domains),
            *get_v::<VariantI8U16, ElementOfImplCorpusType, 0>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Invalid value for OneOf() domain".as_ptr(),
                __size: 32,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn call_usize<T: Copy, U: Copy, V: Copy, W: Copy, const N: usize>(
        ret: *mut Status,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        ContainerOfImplBase<SequenceContainerOfImpl<VectorU16Allocator, T, U, V, W>, VectorU16Allocator, T, U, V, W>:
            container_of_impl::ValidateCorpusValue<U>,
        *const TupleU16VectorSequenceContainerOfImpl: Get_3<
                *const SequenceContainerOfImpl<VectorU16Allocator, T, U, V, W>,
                N,
                ElementOfImpl<VectorU16Allocator>,
                SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
                SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
                SequenceContainerOfImplU16,
            >,
        AccessBase: GetAlt_7<
                ElementOfImplCorpusType,
                ListI8VariantTupleAllocator,
                ListI8TupleAllocator,
                VectorU16Allocator,
                UnionElementOfImplCorpusTypeI8U16,
                N,
                U,
                *const ImplElementOfImplCorpusTypeI8U16,
            >,
    {
        let mut s = rt::room!(Status);
        <ContainerOfImplBase<SequenceContainerOfImpl<VectorU16Allocator, T, U, V, W>, VectorU16Allocator, T, U, V, W> as container_of_impl::ValidateCorpusValue<U>>::validate_corpus_value(&raw mut s, <*const TupleU16VectorSequenceContainerOfImpl as Get_3<*const SequenceContainerOfImpl<VectorU16Allocator, T, U, V, W>, N, ElementOfImpl<VectorU16Allocator>, SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl, SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl, SequenceContainerOfImplU16>>::get(&raw const (*(*this).this_).domains) as *const ContainerOfImplBase<SequenceContainerOfImpl<VectorU16Allocator, T, U, V, W>, VectorU16Allocator, T, U, V, W>, get_v::<VariantI8U16, U, N>((*this).corpus_value));
        let _s = rt::guard(&raw mut s);
        prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Invalid value for OneOf() domain".as_ptr(),
                __size: 32,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl OneOfImplValidateCorpusValueClosureExtMulPairwiseTreeClosure {
    #[inline]
    pub unsafe fn call_2<const N: usize>(ret: *mut Status, this: *const Self, i: integral_constant<usize>)
    where
        *const TupleFuzzExtMulPairwiseTreeElementOfImpl: Get<
                *const ElementOfImpl<FuzzExtMulPairwiseTree>,
                N,
                ElementOfImpl<FuzzExtMulPairwiseTree>,
                ElementOfImpl<FuzzExtMulPairwiseTree>,
                MapImplU8,
            >,
        __variant: GetAlt_2<
                VariantElementOfImplCorpusTypeElementOfImplCorpusType,
                N,
                ElementOfImplCorpusType,
                *const VariantElementOfImplCorpusTypeElementOfImplCorpusType,
            >,
    {
        let mut s = rt::room!(Status);
        <ElementOfImpl<FuzzExtMulPairwiseTree>>::validate_corpus_value(
            &raw mut s,
            <*const TupleFuzzExtMulPairwiseTreeElementOfImpl as Get<
                *const ElementOfImpl<FuzzExtMulPairwiseTree>,
                N,
                ElementOfImpl<FuzzExtMulPairwiseTree>,
                ElementOfImpl<FuzzExtMulPairwiseTree>,
                MapImplU8,
            >>::get(&raw const (*(*this).this_).domains),
            *get_v::<VariantElementOfImplCorpusTypeElementOfImplCorpusType, ElementOfImplCorpusType, N>(
                (*this).corpus_value,
            ),
        );
        let _s = rt::guard(&raw mut s);
        prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Invalid value for OneOf() domain".as_ptr(),
                __size: 32,
                _of: std::marker::PhantomData,
            },
        );
    }
}

impl OneOfImplValidateCorpusValueClosureConstructorOfClosure {
    #[inline]
    pub unsafe fn call_3<T: Copy, U: Copy, const N: usize>(
        ret: *mut Status,
        this: *const Self,
        i: integral_constant<usize>,
    ) where
        MapImplValidateCorpusValueClosure<ConstructorOfClosureValType<T>, T, ValType, U>: ApplyIndex_3,
        *const tuple_2<MapImplNumTypeVariant, MapImplNumType>: Get_2<
                *const MapImpl<ConstructorOfClosureValType<T>, T, ValType, U>,
                N,
                MapImplNumTypeVariant,
                MapImplNumType,
            >,
        AccessBase: GetAlt_18<
                VariantElementOfImplCorpusTypeVariantTuple,
                tuple<tuple<usize>>,
                UnionElementOfImplCorpusTypeTupleVariantTuple,
                N,
                tuple<U>,
                *const ImplElementOfImplCorpusTypeTupleVariantTuple,
            >,
    {
        let mut s = rt::room!(Status);
        <MapImpl<ConstructorOfClosureValType<T>, T, ValType, U>>::validate_corpus_value(
            &raw mut s,
            <*const tuple_2<MapImplNumTypeVariant, MapImplNumType> as Get_2<
                *const MapImpl<ConstructorOfClosureValType<T>, T, ValType, U>,
                N,
                MapImplNumTypeVariant,
                MapImplNumType,
            >>::get(&raw const (*(*this).this_).domains),
            get_v::<VariantElementOfImplCorpusTypeTupleTuple, tuple<U>, N>((*this).corpus_value),
        );
        let _s = rt::guard(&raw mut s);
        prefix(
            ret,
            &raw const s,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Invalid value for OneOf() domain".as_ptr(),
                __size: 32,
                _of: std::marker::PhantomData,
            },
        );
    }
}

pub const NUM_DOMAINS_2: usize = 4;

pub const NUM_DOMAINS_MAP_IMPL: usize = 3;

pub const NUM_DOMAINS: usize = 2;

impl rt::Destroy for OneOfImplValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImplValue) { OneOfImplValue::destroy(this) }
}

impl rt::Destroy for OneOfImplFn {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImplFn) { OneOfImplFn::destroy(this) }
}

impl rt::Destroy for OneOfImplRecursionGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImplRecursionGroup) { OneOfImplRecursionGroup::destroy(this) }
}

impl rt::Destroy for OneOfImplFlag {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImplFlag) { OneOfImplFlag::destroy_flag(this) }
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

impl rt::Destroy for OneOfImplFuzzExtMulPairwiseTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImplFuzzExtMulPairwiseTree) { OneOfImplFuzzExtMulPairwiseTree::destroy(this) }
}

impl rt::Destroy for OneOfImplI8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImplI8) { OneOfImplI8::destroy(this) }
}

impl rt::Destroy for OneOfImplConstructorOfClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut OneOfImplConstructorOfClosure) {
        OneOfImplConstructorOfClosure::destroy_constructor_of_closure(this)
    }
}

pub trait Construct_2<Inner0, Inner1>: Sized {
    unsafe fn construct(this: *mut Self, domains: *mut Inner0, domains_2: *mut Inner1);
}

pub trait Construct_3<Inner0, Inner1>: Sized {
    unsafe fn construct(this: *mut Self, domains: *mut Inner0, domains_2: *mut Inner1);
}

pub trait Construct<T>: Sized {
    unsafe fn construct(
        this: *mut Self,
        domains: *mut ElementOfImpl<vector<T, allocator<T>>>,
        domains_2: *mut SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                VariantElementOfImplCorpusTypeI8,
                vector<T, allocator<T>>,
            >,
            ListI8VariantTupleAllocator,
        >,
        domains_3: *mut SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
            ListI8TupleAllocator,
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
    );
}

impl Construct_2<AggregateOfImplSubType, AggregateOfImplSubType> for OneOfImplRecursionGroup {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, domains: *mut AggregateOfImplSubType, domains_2: *mut AggregateOfImplSubType) {
        OneOfImplRecursionGroup::construct(this, domains, domains_2)
    }
}

impl Construct_3<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl> for OneOfImplFlag {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        domains: *mut BitFlagCombinationOfImpl,
        domains_2: *mut BitFlagCombinationOfImpl,
    ) {
        OneOfImplFlag::construct(this, domains, domains_2)
    }
}

impl Construct_3<ElementOfImpl<i32>, ArbitraryImpl<i32>> for OneOfImplI32 {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, domains: *mut ElementOfImpl<i32>, domains_2: *mut ArbitraryImpl<i32>) {
        OneOfImplI32::construct(this, domains, domains_2)
    }
}

impl Construct<u8> for OneOfImplU8 {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        domains: *mut ElementOfImpl<VectorWasmType>,
        domains_2: *mut SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
        domains_3: *mut SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
        domains_4: *mut SequenceContainerOfImplU8,
    ) {
        OneOfImplU8::construct(this, domains, domains_2, domains_3, domains_4)
    }
}

impl Construct<u16> for OneOfImplU16 {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        domains: *mut ElementOfImpl<VectorU16Allocator>,
        domains_2: *mut SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
        domains_3: *mut SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
        domains_4: *mut SequenceContainerOfImplU16,
    ) {
        OneOfImplU16::construct(this, domains, domains_2, domains_3, domains_4)
    }
}

impl Construct_2<MapImplNumTypeVariant, MapImplNumType> for OneOfImplConstructorOfClosure {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, domains: *mut MapImplNumTypeVariant, domains_2: *mut MapImplNumType) {
        OneOfImplConstructorOfClosure::construct(this, domains, domains_2)
    }
}

impl domain_core::Init<VariantCopyableAny, (), ()> for OneOfImplValue {
    #[inline(always)]
    unsafe fn init(ret: *mut VariantCopyableAny, this: *mut Self, prng: BitGenRef) {
        OneOfImplValue::init(ret, this, prng)
    }
}

impl domain_core::Init<VariantCopyableAnyListTuple, (), ()> for OneOfImplFn {
    #[inline(always)]
    unsafe fn init(ret: *mut VariantCopyableAnyListTuple, this: *mut Self, prng: BitGenRef) {
        OneOfImplFn::init(ret, this, prng)
    }
}

impl domain_core::Init<VariantTupleListTupleVariantTupleListTuple, (), ()> for OneOfImplRecursionGroup {
    #[inline(always)]
    unsafe fn init(ret: *mut VariantTupleListTupleVariantTupleListTuple, this: *mut Self, prng: BitGenRef) {
        OneOfImplRecursionGroup::init(ret, this, prng)
    }
}

impl Init<VariantFlag> for OneOfImplFlag {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> VariantFlag { OneOfImplFlag::init_flag(this, prng) }
}

impl<T: Copy, U: Copy>
    Init<variant_2<ElementOfImplCorpusType, T, UnionTriviallyAvailable<0, ElementOfImplCorpusType, T, 1, 2>>>
    for OneOfImpl<ElementOfImpl<T>, U, T>
where
    vector<T, allocator<T>>: rt::Destroy,
    __split_buffer<variant_2<ElementOfImplCorpusType, T, UnionTriviallyAvailable<0, ElementOfImplCorpusType, T, 1, 2>>>:
        rt::Destroy,
    Self: FromValue<T, ElementOfImplCorpusType, T, UnionTriviallyAvailable<0, ElementOfImplCorpusType, T, 1, 2>>,
    DomainBase<
        Self,
        T,
        variant_2<ElementOfImplCorpusType, T, UnionTriviallyAvailable<0, ElementOfImplCorpusType, T, 1, 2>>,
    >: ReportBadSeedAndExit<T>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
    SwitchClosure<2, OneOfImplInitClosure<ElementOfImpl<T>, U, T>>: aggregate_of_impl::Call<
            *const Option<
                unsafe fn(
                    *mut OneOfImplInitClosure<ElementOfImpl<T>, U, T>,
                ) -> variant_2<
                    ElementOfImplCorpusType,
                    T,
                    UnionTriviallyAvailable<0, ElementOfImplCorpusType, T, 1, 2>,
                >,
            >,
            (),
            (),
        >,
    SwitchClosure<2, OneOfImplValidateCorpusValueClosure<ElementOfImpl<T>, U, T>>: aggregate_of_impl::Call<
            *const Option<unsafe fn(*mut Status, *mut OneOfImplValidateCorpusValueClosure<ElementOfImpl<T>, U, T>)>,
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn init(
        this: *mut Self,
        prng: BitGenRef,
    ) -> variant_2<ElementOfImplCorpusType, T, UnionTriviallyAvailable<0, ElementOfImplCorpusType, T, 1, 2>> {
        <OneOfImpl<ElementOfImpl<T>, U, T>>::init(this, prng)
    }
}

impl Init<VariantElementOfImplCorpusTypeI8> for OneOfImplI8 {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> VariantElementOfImplCorpusTypeI8 {
        OneOfImplI8::init(this, prng)
    }
}

impl Init<VariantElementOfImplCorpusTypeElementOfImplCorpusType> for OneOfImplFuzzExtMulPairwiseTree {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> VariantElementOfImplCorpusTypeElementOfImplCorpusType {
        OneOfImplFuzzExtMulPairwiseTree::init(this, prng)
    }
}

impl Init<VariantElementOfImplCorpusTypeTupleTuple> for OneOfImplConstructorOfClosure {
    #[inline(always)]
    unsafe fn init(this: *mut Self, prng: BitGenRef) -> VariantElementOfImplCorpusTypeTupleTuple {
        OneOfImplConstructorOfClosure::init_constructor_of_closure(this, prng)
    }
}

pub type OneOfImplInitClosureI32 = OneOfImplInitClosure<ElementOfImpl<i32>, ArbitraryImpl<i32>, i32>;

pub type OneOfImplInitClosureU16 = OneOfImplInitClosure_2<
    ElementOfImpl<VectorU16Allocator>,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
    SequenceContainerOfImplU16,
>;

pub type OneOfImplInitClosureExtMulPairwiseTreeClosure = OneOfImplInitClosureMapImpl<
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    MapImplU8,
    FuzzExtMulPairwiseTree,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    TupleElementOfImplCorpusTypeU8U8,
    CopyConstructorTriviallyAvailable<
        TraitsElementOfImplCorpusType,
        BaseElementOfImplCorpusTypeElementOfImplCorpusType,
    >,
>;

pub type OneOfImplInitClosureFlag =
    OneOfImplInitClosure<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl, Flag, VariantFlag>;

pub type OneOfImplInitClosureFn = OneOfImplInitClosureMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>;

pub type OneOfImplInitClosureI8 =
    OneOfImplInitClosure<InRangeImpl<i8>, ElementOfImpl<i8>, i8, VariantElementOfImplCorpusTypeI8>;

pub type OneOfImplInitClosureU32 = OneOfImplInitClosure<ElementOfImpl<u32>, InRangeImpl<u32>, u32>;

pub type OneOfImplInitClosureValue =
    OneOfImplInitClosure_2<Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>, OneOfImplValue>;

pub type OneOfImplInitClosureU8 = OneOfImplInitClosure_2<
    ElementOfImpl<VectorWasmType>,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
    SequenceContainerOfImplU8,
    OneOfImplU8,
>;

pub type OneOfImplInitClosureConstructorOfClosure =
    OneOfImplInitClosure<MapImplNumTypeVariant, MapImplNumType, ValType, VariantElementOfImplCorpusTypeTupleTuple>;

pub trait Call<T, const N: usize, U, V, W, X>: Sized {
    unsafe fn call(ret: *mut T, this: *const Self, i: integral_constant<usize>);
}

pub trait Call_3<T, U, V, W, const N: usize>: Sized {
    unsafe fn call(ret: *mut T, this: *const Self, i: integral_constant<usize>);
}

pub trait Call_4<T, U, V, const N: usize>: Sized {
    unsafe fn call(ret: *mut T, this: *const Self, i: integral_constant<usize>);
}

pub trait Call_2<T, U, const N: usize>: Sized {
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> T;
}

impl Call<VariantCopyableAny, 0, (), (), (), ()> for OneOfImplInitClosureValue {
    #[inline(always)]
    unsafe fn call(ret: *mut VariantCopyableAny, this: *const Self, i: integral_constant<usize>) {
        OneOfImplInitClosureValue::call_value(ret, this, i)
    }
}

impl Call_3<VariantCopyableAnyListTuple, (), (), (), 0> for OneOfImplInitClosureFn {
    #[inline(always)]
    unsafe fn call(ret: *mut VariantCopyableAnyListTuple, this: *const Self, i: integral_constant<usize>) {
        OneOfImplInitClosureFn::call_value(ret, this, i)
    }
}

impl Call_4<VariantTupleListTupleVariantTupleListTuple, (), (), 0> for OneOfImplInitClosureRecursionGroup {
    #[inline(always)]
    unsafe fn call(
        ret: *mut VariantTupleListTupleVariantTupleListTuple,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        OneOfImplInitClosureRecursionGroup::call(ret, this, i)
    }
}

impl<U: Copy, Inner0: Copy, Inner1: Copy, T: Copy, V: Copy> Call_2<U, V, 0>
    for OneOfImplInitClosure<Inner0, Inner1, T, U>
where
    U: New_3<1, V, V>,
    Inner1: Init<V>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> U {
        OneOfImplInitClosure::<Inner0, Inner1, T, U>::call::<V>(this, i)
    }
}

impl Call<VariantI8U8, 0, (), (), (), ()> for OneOfImplInitClosureU8 {
    #[inline(always)]
    unsafe fn call(ret: *mut VariantI8U8, this: *const Self, i: integral_constant<usize>) {
        OneOfImplInitClosureU8::call_u8(ret, this, i)
    }
}

impl Call<VariantI8U16, 0, (), (), (), ()> for OneOfImplInitClosureU16 {
    #[inline(always)]
    unsafe fn call(ret: *mut VariantI8U16, this: *const Self, i: integral_constant<usize>) {
        OneOfImplInitClosureU16::call_u16(ret, this, i)
    }
}

impl in_grammar_impl::Call<VariantElementOfImplCorpusTypeElementOfImplCorpusType, false, 0>
    for OneOfImplInitClosureExtMulPairwiseTreeClosure
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
    ) -> VariantElementOfImplCorpusTypeElementOfImplCorpusType {
        OneOfImplInitClosureExtMulPairwiseTreeClosure::call_fuzz_ext_mul_pairwise_tree(this, i)
    }
}

impl Mutate<VariantCopyableAny, (), (), (), ()> for OneOfImplValue {
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut VariantCopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        OneOfImplValue::mutate(this, val, prng, metadata, only_shrink)
    }
}

impl<U: Copy, V: Copy, W: Copy, X: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy>
    Mutate<variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>, (), (), (), ()>
    for OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>
where
    variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>: Index,
    SwitchClosure<3, OneOfImplMutateClosureMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>>: aggregate_of_impl::Call_2<
            *const Option<unsafe fn(*mut OneOfImplMutateClosureMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>)>,
        >,
    SwitchClosure<3, OneOfImplMutateClosureMapImpl_2<Inner0, Inner1, Inner2, T, U, V, W, X>>: aggregate_of_impl::Call_2<
            *const Option<unsafe fn(*mut OneOfImplMutateClosureMapImpl_2<Inner0, Inner1, Inner2, T, U, V, W, X>)>,
        >,
{
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        OneOfImplMapImpl::<Inner0, Inner1, Inner2, T, U, V, W, X>::mutate(this, val, prng, metadata, only_shrink)
    }
}

impl Mutate<VariantTupleListTupleVariantTupleListTuple, (), (), (), ()> for OneOfImplRecursionGroup {
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut VariantTupleListTupleVariantTupleListTuple,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        OneOfImplRecursionGroup::mutate(this, val, prng, metadata, only_shrink)
    }
}

impl<U: Copy, V: Copy, W: Copy, Inner0: Copy, Inner1: Copy, T: Copy> Mutate<variant_2<U, V, W>, (), (), (), ()>
    for OneOfImpl<Inner0, Inner1, T, variant_2<U, V, W>>
where
    SwitchClosure<2, OneOfImplMutateClosure_2<Inner0, Inner1, T, variant_2<U, V, W>>>: aggregate_of_impl::Call<
            *const Option<unsafe fn(*mut OneOfImplMutateClosure_2<Inner0, Inner1, T, variant_2<U, V, W>>)>,
            (),
            (),
        >,
    SwitchClosure<2, OneOfImplMutateClosure<Inner0, Inner1, T, variant_2<U, V, W>>>: aggregate_of_impl::Call<
            *const Option<unsafe fn(*mut OneOfImplMutateClosure<Inner0, Inner1, T, variant_2<U, V, W>>)>,
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut variant_2<U, V, W>,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        OneOfImpl::<Inner0, Inner1, T, variant_2<U, V, W>>::mutate(this, val, prng, metadata, only_shrink)
    }
}

impl Mutate<VariantElementOfImplCorpusTypeTupleTuple, (), (), (), ()> for OneOfImplConstructorOfClosure {
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut VariantElementOfImplCorpusTypeTupleTuple,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        OneOfImplConstructorOfClosure::mutate_constructor_of_closure(this, val, prng, metadata, only_shrink)
    }
}

pub type OneOfImplMutateClosureI32 = OneOfImplMutateClosure_2<ElementOfImpl<i32>, ArbitraryImpl<i32>, i32>;

pub type OneOfImplMutateClosureU16 = OneOfImplMutateClosure_3<
    ElementOfImpl<VectorU16Allocator>,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
    SequenceContainerOfImplU16,
>;

pub type OneOfImplMutateClosureExtMulPairwiseTreeClosure = OneOfImplMutateClosureMapImpl<
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    MapImplU8,
    FuzzExtMulPairwiseTree,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    TupleElementOfImplCorpusTypeU8U8,
    CopyConstructorTriviallyAvailable<
        TraitsElementOfImplCorpusType,
        BaseElementOfImplCorpusTypeElementOfImplCorpusType,
    >,
>;

pub type OneOfImplMutateClosureFlag =
    OneOfImplMutateClosure_2<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl, Flag, VariantFlag>;

pub type OneOfImplMutateClosureFn = OneOfImplMutateClosureMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>;

pub type OneOfImplMutateClosureI8 =
    OneOfImplMutateClosure_2<InRangeImpl<i8>, ElementOfImpl<i8>, i8, VariantElementOfImplCorpusTypeI8>;

pub type OneOfImplMutateClosureU32 = OneOfImplMutateClosure_2<ElementOfImpl<u32>, InRangeImpl<u32>, u32>;

pub type OneOfImplMutateClosureValue = OneOfImplMutateClosure_3<
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    OneOfImplValue,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    UnionCopyableAny0CopyableAny,
>;

pub type OneOfImplMutateClosureU8 = OneOfImplMutateClosure_3<
    ElementOfImpl<VectorWasmType>,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
    SequenceContainerOfImplU8,
    OneOfImplU8,
    ElementOfImplCorpusType,
    ListI8VariantTupleAllocator,
    ListI8TupleAllocator,
    VectorWasmType,
>;

pub type OneOfImplMutateClosureConstructorOfClosure =
    OneOfImplMutateClosure_2<MapImplNumTypeVariant, MapImplNumType, ValType, VariantElementOfImplCorpusTypeTupleTuple>;

impl<const N: usize, T: Copy>
    aggregate_of_impl::Call_12<T, (), (), N, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), false, 0>
    for OneOfImplMutateClosureValue
where
    *mut TupleValueDomainValue:
        Get_3<*mut Domain<Value>, N, Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>,
    AssignmentCopyableAnyCopyableAny: Emplace<CopyableAny, N, T, ()>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        OneOfImplMutateClosureValue::call::<N, T>(this, i)
    }
}

impl<T: Copy, const N: usize, U: Copy, V: Copy> aggregate_of_impl::Call_13<T, U, V, (), 0, (), (), (), N>
    for OneOfImplMutateClosureFn
where
    U: rt::Destroy,
    *mut TupleFnMapImpl: Get<*mut T, N, Domain<Value>, MapImplValueVector, MapImplStringMap>,
    VariantCopyableAnyListTuple: Emplace_5<U, N>,
    T: domain_core::Init<U, V, ()>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        OneOfImplMutateClosureFn::call::<T, N, U, V>(this, i)
    }
}

impl<const N: usize>
    aggregate_of_impl::Call_9<(), (), (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), N>
    for OneOfImplMutateClosureRecursionGroup
where
    *mut tuple_2<AggregateOfImplSubType, AggregateOfImplSubType>:
        Get_2<*mut AggregateOfImplSubType, N, AggregateOfImplSubType, AggregateOfImplSubType>,
    AssignmentList: Emplace_6<tuple_2<ListVariant, ElementOfImplCorpusType>, N>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        OneOfImplMutateClosureRecursionGroup::call::<N>(this, i)
    }
}

impl<Inner0: Copy, Inner1: Copy, T: Copy, U: Copy, V: Copy, const N: usize, W: Copy>
    aggregate_of_impl::Call_9<V, W, (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), N>
    for OneOfImplMutateClosure_2<Inner0, Inner1, T, U>
where
    *mut tuple_2<Inner0, Inner1>: Get_2<*mut V, N, Inner0, Inner1>,
    U: Emplace_7<W, N>,
    V: Init<W>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        OneOfImplMutateClosure_2::<Inner0, Inner1, T, U>::call::<V, N, W>(this, i)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, const N: usize, X: Copy, Y: Copy>
    aggregate_of_impl::Call_12<T, U, V, N, W, X, Y, (), (), (), (), (), (), (), (), (), (), (), (), (), false, 0>
    for OneOfImplMutateClosureU8
where
    U: rt::Destroy,
    *mut TupleU8VectorSequenceContainerOfImpl: Get_3<
            *mut SequenceContainerOfImpl<VectorWasmType, T, U, V, W>,
            N,
            ElementOfImpl<VectorWasmType>,
            SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
            SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
            SequenceContainerOfImplU8,
        >,
    AssignmentElementOfImplCorpusTypeTraitsI8U8: Emplace<U, N, X, Y>,
    SequenceContainerOfImplBase<VectorWasmType, T, U, V, W>: container_of_impl::Init<U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        OneOfImplMutateClosureU8::call_usize::<T, U, V, W, N, X, Y>(this, i)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, const N: usize, X: Copy, Y: Copy>
    aggregate_of_impl::Call_12<T, U, V, N, W, X, Y, (), (), (), (), (), (), (), (), (), (), (), (), (), false, 0>
    for OneOfImplMutateClosureU16
where
    U: rt::Destroy,
    *mut TupleU16VectorSequenceContainerOfImpl: Get_3<
            *mut SequenceContainerOfImpl<VectorU16Allocator, T, U, V, W>,
            N,
            ElementOfImpl<VectorU16Allocator>,
            SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
            SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
            SequenceContainerOfImplU16,
        >,
    AssignmentElementOfImplCorpusTypeTraitsI8U16: Emplace<U, N, X, Y>,
    SequenceContainerOfImplBase<VectorU16Allocator, T, U, V, W>: container_of_impl::Init<U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        OneOfImplMutateClosureU16::call_usize::<T, U, V, W, N, X, Y>(this, i)
    }
}

impl<T: Copy, const N: usize, U: Copy> aggregate_of_impl::Call_13<T, U, (), (), 0, (), (), (), N>
    for OneOfImplMutateClosureExtMulPairwiseTreeClosure
where
    *mut TupleFuzzExtMulPairwiseTreeElementOfImpl:
        Get<*mut T, N, ElementOfImpl<FuzzExtMulPairwiseTree>, ElementOfImpl<FuzzExtMulPairwiseTree>, MapImplU8>,
    AssignmentElementOfImplCorpusTypeTraitsElementOfImplCorpusType: Emplace_2<U, N, ()>,
    T: Init<U>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        OneOfImplMutateClosureExtMulPairwiseTreeClosure::call::<T, N, U>(this, i)
    }
}

pub type OneOfImplMutateClosureI32_2 = OneOfImplMutateClosure<ElementOfImpl<i32>, ArbitraryImpl<i32>, i32>;

pub type OneOfImplMutateClosureU16_2 = OneOfImplMutateClosure_4<
    ElementOfImpl<VectorU16Allocator>,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
    SequenceContainerOfImplU16,
>;

pub type OneOfImplMutateClosureExtMulPairwiseTreeClosure_2 = OneOfImplMutateClosureMapImpl_2<
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    MapImplU8,
    FuzzExtMulPairwiseTree,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    TupleElementOfImplCorpusTypeU8U8,
    CopyConstructorTriviallyAvailable<
        TraitsElementOfImplCorpusType,
        BaseElementOfImplCorpusTypeElementOfImplCorpusType,
    >,
>;

pub type OneOfImplMutateClosureFlag_2 =
    OneOfImplMutateClosure<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl, Flag, VariantFlag>;

pub type OneOfImplMutateClosureFn_2 =
    OneOfImplMutateClosureMapImpl_2<Domain<Value>, MapImplValueVector, MapImplStringMap>;

pub type OneOfImplMutateClosureI8_2 =
    OneOfImplMutateClosure<InRangeImpl<i8>, ElementOfImpl<i8>, i8, VariantElementOfImplCorpusTypeI8>;

pub type OneOfImplMutateClosureU32_2 = OneOfImplMutateClosure<ElementOfImpl<u32>, InRangeImpl<u32>, u32>;

pub type OneOfImplMutateClosureValue_2 = OneOfImplMutateClosure_4<
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    OneOfImplValue,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    UnionCopyableAny0CopyableAny,
>;

pub type OneOfImplMutateClosureU8_2 = OneOfImplMutateClosure_4<
    ElementOfImpl<VectorWasmType>,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
    SequenceContainerOfImplU8,
    OneOfImplU8,
    ElementOfImplCorpusType,
    ListI8VariantTupleAllocator,
    ListI8TupleAllocator,
    VectorWasmType,
>;

pub type OneOfImplMutateClosureConstructorOfClosure_2 =
    OneOfImplMutateClosure<MapImplNumTypeVariant, MapImplNumType, ValType, VariantElementOfImplCorpusTypeTupleTuple>;

impl<const N: usize, T: Copy>
    aggregate_of_impl::Call_12<T, (), (), N, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), false, 0>
    for OneOfImplMutateClosureValue_2
where
    *mut TupleValueDomainValue:
        Get_3<*mut Domain<Value>, N, Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>,
    AccessBase: GetAlt_15<
            CopyableAny,
            CopyableAny,
            CopyableAny,
            CopyableAny,
            CopyAssignmentCopyableAny,
            N,
            CopyableAny,
            *mut ImplCopyableAnyCopyableAny,
            T,
            (),
        >,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        OneOfImplMutateClosureValue_2::call::<N, T>(this, i)
    }
}

impl<
    Inner0: Copy,
    Inner1: Copy,
    Inner2: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    const N: usize,
    Z: Copy,
> aggregate_of_impl::Call_13<Y, Z, (), (), 0, (), (), (), N>
    for OneOfImplMutateClosureMapImpl_2<Inner0, Inner1, Inner2, T, U, V, W, X>
where
    *mut tuple_3<Inner0, Inner1, Inner2>: Get<*mut Y, N, Inner0, Inner1, Inner2>,
    Y: Mutate<Z, (), (), (), ()>,
    variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>: Index + ValuelessByException,
    __variant: GetAlt_3<
            variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>,
            N,
            Z,
            *mut variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>,
            (),
            (),
            0,
        >,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        OneOfImplMutateClosureMapImpl_2::<Inner0, Inner1, Inner2, T, U, V, W, X>::call::<Y, N, Z>(this, i)
    }
}

impl<const N: usize>
    aggregate_of_impl::Call_9<(), (), (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), N>
    for OneOfImplMutateClosureRecursionGroup_2
where
    *mut tuple_2<AggregateOfImplSubType, AggregateOfImplSubType>:
        Get_2<*mut AggregateOfImplSubType, N, AggregateOfImplSubType, AggregateOfImplSubType>,
    AccessBase: GetAlt<
            tuple_2<ListVariant, ElementOfImplCorpusType>,
            tuple_2<ListVariant, ElementOfImplCorpusType>,
            CopyAssignmentTupleListTupleVariantTupleListTuple,
            N,
            tuple_2<ListVariant, ElementOfImplCorpusType>,
            *mut ImplTuple,
            (),
            0,
        >,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        OneOfImplMutateClosureRecursionGroup_2::call::<N>(this, i)
    }
}

impl<Inner0: Copy, Inner1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const N: usize, Y: Copy>
    aggregate_of_impl::Call_9<X, Y, (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), N>
    for OneOfImplMutateClosure<Inner0, Inner1, T, variant_2<U, V, W>>
where
    *mut tuple_2<Inner0, Inner1>: Get_2<*mut X, N, Inner0, Inner1>,
    X: Mutate<Y, (), (), (), ()>,
    AccessBase: GetAlt<
            U,
            V,
            CopyAssignmentTriviallyAvailable<__traits_3<U, V>, __base_2<0, U, V, W>>,
            N,
            Y,
            *mut __impl<U, V, CopyAssignmentTriviallyAvailable<__traits_3<U, V>, __base_2<0, U, V, W>>>,
            (),
            0,
        >,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        OneOfImplMutateClosure::<Inner0, Inner1, T, variant_2<U, V, W>>::call::<X, N, Y>(this, i)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, const N: usize, X: Copy, const M: bool, const K: usize, Y: Copy, Z: Copy>
    aggregate_of_impl::Call_12<T, U, V, N, W, X, Y, Z, (), (), (), (), (), (), (), (), (), (), (), (), M, K>
    for OneOfImplMutateClosureU8_2
where
    *mut TupleU8VectorSequenceContainerOfImpl: Get_3<
            *mut SequenceContainerOfImpl<VectorWasmType, T, U, V, W>,
            N,
            ElementOfImpl<VectorWasmType>,
            SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
            SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
            SequenceContainerOfImplU8,
        >,
    ContainerOfImplBase<SequenceContainerOfImpl<VectorWasmType, T, U, V, W>, VectorWasmType, T, U, V, W>:
        container_of_impl::Mutate<U, X, M, K>,
    AccessBase: GetAlt_15<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            VectorWasmType,
            CopyAssignmentI8U8,
            N,
            U,
            *mut ImplElementOfImplCorpusTypeI8U8,
            Y,
            Z,
        >,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        OneOfImplMutateClosureU8_2::call_usize::<T, U, V, W, N, X, M, K, Y, Z>(this, i)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, const N: usize, X: Copy, const M: bool, const K: usize, Y: Copy, Z: Copy>
    aggregate_of_impl::Call_12<T, U, V, N, W, X, Y, Z, (), (), (), (), (), (), (), (), (), (), (), (), M, K>
    for OneOfImplMutateClosureU16_2
where
    *mut TupleU16VectorSequenceContainerOfImpl: Get_3<
            *mut SequenceContainerOfImpl<VectorU16Allocator, T, U, V, W>,
            N,
            ElementOfImpl<VectorU16Allocator>,
            SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
            SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
            SequenceContainerOfImplU16,
        >,
    ContainerOfImplBase<SequenceContainerOfImpl<VectorU16Allocator, T, U, V, W>, VectorU16Allocator, T, U, V, W>:
        container_of_impl::Mutate<U, X, M, K>,
    AccessBase: GetAlt_15<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            VectorU16Allocator,
            CopyAssignmentI8U16,
            N,
            U,
            *mut ImplElementOfImplCorpusTypeI8U16,
            Y,
            Z,
        >,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        OneOfImplMutateClosureU16_2::call_usize::<T, U, V, W, N, X, M, K, Y, Z>(this, i)
    }
}

impl<T: Copy, U: Copy, const N: usize>
    aggregate_of_impl::Call_9<T, U, (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), N>
    for OneOfImplMutateClosureConstructorOfClosure_2
where
    *mut tuple_2<MapImplNumTypeVariant, MapImplNumType>:
        Get_2<*mut MapImpl<ConstructorOfClosureValType<T>, T, ValType, U>, N, MapImplNumTypeVariant, MapImplNumType>,
    MapImplMutateClosure<ConstructorOfClosureValType<T>, T, ValType, U>: ApplyIndex_4,
    AccessBase: GetAlt<
            tuple<VariantElementOfImplCorpusTypeVariantTuple>,
            tuple<tuple<usize>>,
            CopyAssignmentElementOfImplCorpusTypeTupleTuple,
            N,
            tuple<U>,
            *mut ImplElementOfImplCorpusTypeTupleVariantTuple,
            (),
            0,
        >,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) {
        OneOfImplMutateClosureConstructorOfClosure_2::call_2::<T, U, N>(this, i)
    }
}

impl GetValue<Value, VariantCopyableAny, ()> for OneOfImplValue {
    #[inline(always)]
    unsafe fn get_value(ret: *mut Value, this: *const Self, v: *const VariantCopyableAny) {
        OneOfImplValue::get_value(ret, this, v)
    }
}

impl GetValue<Value, VariantCopyableAnyListTuple, ()> for OneOfImplFn {
    #[inline(always)]
    unsafe fn get_value(ret: *mut Value, this: *const Self, v: *const VariantCopyableAnyListTuple) {
        OneOfImplFn::get_value(ret, this, v)
    }
}

impl GetValue<RecursionGroup, VariantTupleListTupleVariantTupleListTuple, ()> for OneOfImplRecursionGroup {
    #[inline(always)]
    unsafe fn get_value(
        ret: *mut RecursionGroup,
        this: *const Self,
        v: *const VariantTupleListTupleVariantTupleListTuple,
    ) {
        OneOfImplRecursionGroup::get_value(ret, this, v)
    }
}

impl<U: Copy, V: Copy, W: Copy, T: Copy, Inner0: Copy, Inner1: Copy>
    aggregate_of_impl::GetValue<variant_2<U, V, W>, T, ()> for OneOfImpl<Inner0, Inner1, T, variant_2<U, V, W>>
where
    SwitchClosure<2, OneOfImplGetValueClosure<Inner0, Inner1, T, variant_2<U, V, W>>>: aggregate_of_impl::Call<
            *const Option<unsafe fn(*mut OneOfImplGetValueClosure<Inner0, Inner1, T, variant_2<U, V, W>>) -> T>,
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn get_value(this: *const Self, v: *const variant_2<U, V, W>) -> T {
        OneOfImpl::<Inner0, Inner1, T, variant_2<U, V, W>>::get_value(this, v)
    }
}

impl aggregate_of_impl::GetValue<VariantElementOfImplCorpusTypeElementOfImplCorpusType, FuzzExtMulPairwiseTree, ()>
    for OneOfImplFuzzExtMulPairwiseTree
{
    #[inline(always)]
    unsafe fn get_value(
        this: *const Self,
        v: *const VariantElementOfImplCorpusTypeElementOfImplCorpusType,
    ) -> FuzzExtMulPairwiseTree {
        OneOfImplFuzzExtMulPairwiseTree::get_value(this, v)
    }
}

impl aggregate_of_impl::GetValue<VariantElementOfImplCorpusTypeTupleTuple, ValType, ()>
    for OneOfImplConstructorOfClosure
{
    #[inline(always)]
    unsafe fn get_value(this: *const Self, v: *const VariantElementOfImplCorpusTypeTupleTuple) -> ValType {
        OneOfImplConstructorOfClosure::get_value_constructor_of_closure(this, v)
    }
}

pub type OneOfImplGetValueClosureI32 = OneOfImplGetValueClosure<ElementOfImpl<i32>, ArbitraryImpl<i32>, i32>;

pub type OneOfImplGetValueClosureU16 = OneOfImplGetValueClosure_2<
    ElementOfImpl<VectorU16Allocator>,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
    SequenceContainerOfImplU16,
>;

pub type OneOfImplGetValueClosureExtMulPairwiseTreeClosure = OneOfImplGetValueClosureMapImpl<
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    MapImplU8,
    FuzzExtMulPairwiseTree,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    TupleElementOfImplCorpusTypeU8U8,
    CopyConstructorTriviallyAvailable<
        TraitsElementOfImplCorpusType,
        BaseElementOfImplCorpusTypeElementOfImplCorpusType,
    >,
>;

pub type OneOfImplGetValueClosureFlag =
    OneOfImplGetValueClosure<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl, Flag, VariantFlag>;

pub type OneOfImplGetValueClosureFn =
    OneOfImplGetValueClosureMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>;

pub type OneOfImplGetValueClosureI8 =
    OneOfImplGetValueClosure<InRangeImpl<i8>, ElementOfImpl<i8>, i8, VariantElementOfImplCorpusTypeI8>;

pub type OneOfImplGetValueClosureU32 = OneOfImplGetValueClosure<ElementOfImpl<u32>, InRangeImpl<u32>, u32>;

pub type OneOfImplGetValueClosureValue = OneOfImplGetValueClosure_2<
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    OneOfImplValue,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    UnionCopyableAny0CopyableAny,
>;

pub type OneOfImplGetValueClosureU8 = OneOfImplGetValueClosure_2<
    ElementOfImpl<VectorWasmType>,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
    SequenceContainerOfImplU8,
    OneOfImplU8,
    ElementOfImplCorpusType,
    ListI8VariantTupleAllocator,
    ListI8TupleAllocator,
    VectorWasmType,
>;

pub type OneOfImplGetValueClosureConstructorOfClosure =
    OneOfImplGetValueClosure<MapImplNumTypeVariant, MapImplNumType, ValType, VariantElementOfImplCorpusTypeTupleTuple>;

impl<const N: usize> Call<Value, N, (), (), (), ()> for OneOfImplGetValueClosureValue
where
    *const TupleValueDomainValue:
        Get_3<*const Domain<Value>, N, Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>,
    AccessBase: GetAlt_7<
            CopyableAny,
            CopyableAny,
            CopyableAny,
            CopyableAny,
            UnionCopyableAny0CopyableAny,
            N,
            CopyableAny,
            *const ImplCopyableAnyCopyableAny,
        >,
{
    #[inline(always)]
    unsafe fn call(ret: *mut Value, this: *const Self, i: integral_constant<usize>) {
        OneOfImplGetValueClosureValue::call::<N>(ret, this, i)
    }
}

impl<T: Copy, const N: usize, U: Copy, V: Copy> Call_3<Value, T, U, V, N> for OneOfImplGetValueClosureFn
where
    *const TupleFnMapImpl: Get<*const T, N, Domain<Value>, MapImplValueVector, MapImplStringMap>,
    T: GetValue<Value, U, V>,
    AccessBase: GetAlt_8<
            CopyableAny,
            tuple<ListCopyableAny>,
            tuple<ListString>,
            CopyAssignmentCopyableAnyListTuple,
            N,
            U,
            *const ImplCopyableAnyCopyableAnyListTuple,
        >,
{
    #[inline(always)]
    unsafe fn call(ret: *mut Value, this: *const Self, i: integral_constant<usize>) {
        OneOfImplGetValueClosureFn::call::<T, N, U, V>(ret, this, i)
    }
}

impl<const N: usize> Call_4<RecursionGroup, (), (), N> for OneOfImplGetValueClosureRecursionGroup
where
    *const tuple_2<AggregateOfImplSubType, AggregateOfImplSubType>:
        Get_2<*const AggregateOfImplSubType, N, AggregateOfImplSubType, AggregateOfImplSubType>,
    AccessBase: GetAlt_17<
            tuple_2<ListVariant, ElementOfImplCorpusType>,
            tuple_2<ListVariant, ElementOfImplCorpusType>,
            UnionTupleListTupleVariantTupleListTuple0,
            N,
            tuple_2<ListVariant, ElementOfImplCorpusType>,
            *const ImplTuple,
        >,
{
    #[inline(always)]
    unsafe fn call(ret: *mut RecursionGroup, this: *const Self, i: integral_constant<usize>) {
        OneOfImplGetValueClosureRecursionGroup::call::<N>(ret, this, i)
    }
}

impl<T: Copy, Inner0: Copy, Inner1: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const N: usize> Call_2<T, X, N>
    for OneOfImplGetValueClosure<Inner0, Inner1, T, variant_2<U, V, W>>
where
    *const tuple_2<Inner0, Inner1>: Get_2<*const X, N, Inner0, Inner1>,
    AccessBase: GetAlt_6<
            U,
            V,
            W,
            N,
            T,
            *const __impl<U, V, CopyAssignmentTriviallyAvailable<__traits_3<U, V>, __base_2<0, U, V, W>>>,
        >,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> T {
        OneOfImplGetValueClosure::<Inner0, Inner1, T, variant_2<U, V, W>>::call::<X, N>(this, i)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, const N: usize> Call<VectorWasmType, N, T, U, V, W>
    for OneOfImplGetValueClosureU8
where
    *const TupleU8VectorSequenceContainerOfImpl: Get_3<
            *const SequenceContainerOfImpl<VectorWasmType, T, U, V, W>,
            N,
            ElementOfImpl<VectorWasmType>,
            SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
            SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
            SequenceContainerOfImplU8,
        >,
    ContainerOfImplBase<SequenceContainerOfImpl<VectorWasmType, T, U, V, W>, VectorWasmType, T, U, V, W>:
        container_of_impl::GetValue<VectorWasmType, U>,
    AccessBase: GetAlt_7<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            VectorWasmType,
            UnionElementOfImplCorpusTypeI8U8,
            N,
            U,
            *const ImplElementOfImplCorpusTypeI8U8,
        >,
{
    #[inline(always)]
    unsafe fn call(ret: *mut VectorWasmType, this: *const Self, i: integral_constant<usize>) {
        OneOfImplGetValueClosureU8::call_usize::<T, U, V, W, N>(ret, this, i)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, const N: usize> Call<VectorU16Allocator, N, T, U, V, W>
    for OneOfImplGetValueClosureU16
where
    *const TupleU16VectorSequenceContainerOfImpl: Get_3<
            *const SequenceContainerOfImpl<VectorU16Allocator, T, U, V, W>,
            N,
            ElementOfImpl<VectorU16Allocator>,
            SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
            SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
            SequenceContainerOfImplU16,
        >,
    ContainerOfImplBase<SequenceContainerOfImpl<VectorU16Allocator, T, U, V, W>, VectorU16Allocator, T, U, V, W>:
        container_of_impl::GetValue<VectorU16Allocator, U>,
    AccessBase: GetAlt_7<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            VectorU16Allocator,
            UnionElementOfImplCorpusTypeI8U16,
            N,
            U,
            *const ImplElementOfImplCorpusTypeI8U16,
        >,
{
    #[inline(always)]
    unsafe fn call(ret: *mut VectorU16Allocator, this: *const Self, i: integral_constant<usize>) {
        OneOfImplGetValueClosureU16::call_usize::<T, U, V, W, N>(ret, this, i)
    }
}

impl<const N: usize> in_grammar_impl::Call<FuzzExtMulPairwiseTree, false, N>
    for OneOfImplGetValueClosureExtMulPairwiseTreeClosure
where
    *const TupleFuzzExtMulPairwiseTreeElementOfImpl: Get<
            *const ElementOfImpl<FuzzExtMulPairwiseTree>,
            N,
            ElementOfImpl<FuzzExtMulPairwiseTree>,
            ElementOfImpl<FuzzExtMulPairwiseTree>,
            MapImplU8,
        >,
    __variant: GetAlt_2<
            VariantElementOfImplCorpusTypeElementOfImplCorpusType,
            N,
            ElementOfImplCorpusType,
            *const VariantElementOfImplCorpusTypeElementOfImplCorpusType,
        >,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> FuzzExtMulPairwiseTree {
        OneOfImplGetValueClosureExtMulPairwiseTreeClosure::call_usize::<N>(this, i)
    }
}

impl Call_2<ValType, (), 0> for OneOfImplGetValueClosureConstructorOfClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> ValType {
        OneOfImplGetValueClosureConstructorOfClosure::call_constructor_of_closure(this, i)
    }
}

pub trait FromValue<T, U, V, W>: Sized {
    unsafe fn from_value(this: *const Self, v: *const T) -> optional<variant_2<U, V, W>>;
}

impl
    aggregate_of_impl::FromValue<
        VariantCopyableAny,
        OptionalMoveBaseCopyableAnyVariantCopyableAny,
        Value,
        (),
        (),
        (),
        (),
        (),
    > for OneOfImplValue
{
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<VariantCopyableAny, OptionalMoveBaseCopyableAnyVariantCopyableAny>,
        this: *const Self,
        v: *const Value,
    ) {
        OneOfImplValue::from_value(ret, this, v)
    }
}

impl
    aggregate_of_impl::FromValue<
        VariantCopyableAnyListTuple,
        OptionalMoveBaseCopyableAnyVariantCopyableAnyListTuple,
        Value,
        (),
        (),
        (),
        (),
        (),
    > for OneOfImplFn
{
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<VariantCopyableAnyListTuple, OptionalMoveBaseCopyableAnyVariantCopyableAnyListTuple>,
        this: *const Self,
        v: *const Value,
    ) {
        OneOfImplFn::from_value(ret, this, v)
    }
}

impl
    aggregate_of_impl::FromValue<
        VariantTupleListTupleVariantTupleListTuple,
        OptionalMoveBaseList,
        RecursionGroup,
        (),
        (),
        (),
        (),
        (),
    > for OneOfImplRecursionGroup
{
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>,
        this: *const Self,
        v: *const RecursionGroup,
    ) {
        OneOfImplRecursionGroup::from_value(ret, this, v)
    }
}

impl FromValue<i32, ElementOfImplCorpusType, i32, UnionElementOfImplCorpusTypeI32> for OneOfImplI32 {
    #[inline(always)]
    unsafe fn from_value(this: *const Self, v: *const i32) -> optional<VariantI32> { OneOfImplI32::from_value(this, v) }
}

impl FromValue<u32, ElementOfImplCorpusType, u32, UnionElementOfImplCorpusTypeU32> for OneOfImplU32 {
    #[inline(always)]
    unsafe fn from_value(this: *const Self, v: *const u32) -> optional<VariantU32ElementOfImplCorpusType> {
        OneOfImplU32::from_value(this, v)
    }
}

impl
    FromValue_2<
        FuzzExtMulPairwiseTree,
        optional_2<
            VariantElementOfImplCorpusTypeElementOfImplCorpusType,
            OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
        >,
        (),
        (),
    > for OneOfImplFuzzExtMulPairwiseTree
{
    #[inline(always)]
    unsafe fn from_value(
        this: *const Self,
        v: *const FuzzExtMulPairwiseTree,
    ) -> optional_2<
        VariantElementOfImplCorpusTypeElementOfImplCorpusType,
        OptionalMoveBaseElementOfImplCorpusTypeVariantElementOfImplCorpusType,
    > {
        OneOfImplFuzzExtMulPairwiseTree::from_value(this, v)
    }
}

impl FromValue<i8, i8, ElementOfImplCorpusType, UnionI8> for OneOfImplI8 {
    #[inline(always)]
    unsafe fn from_value(this: *const Self, v: *const i8) -> optional<VariantElementOfImplCorpusTypeI8> {
        OneOfImplI8::from_value(this, v)
    }
}

impl
    FromValue_2<
        ValType,
        optional_2<
            VariantElementOfImplCorpusTypeTupleTuple,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariant,
        >,
        (),
        (),
    > for OneOfImplConstructorOfClosure
{
    #[inline(always)]
    unsafe fn from_value(
        this: *const Self,
        v: *const ValType,
    ) -> optional_2<
        VariantElementOfImplCorpusTypeTupleTuple,
        OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariant,
    > {
        OneOfImplConstructorOfClosure::from_value(this, v)
    }
}

pub type OneOfImplFromValueClosureI32 = OneOfImplFromValueClosure_3<ElementOfImpl<i32>, ArbitraryImpl<i32>, i32>;

pub type OneOfImplFromValueClosureU16 = OneOfImplFromValueClosure<
    ElementOfImpl<VectorU16Allocator>,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
    SequenceContainerOfImplU16,
    OneOfImplU16,
    VectorU16Allocator,
>;

pub type OneOfImplFromValueClosureExtMulPairwiseTreeClosure = OneOfImplFromValueClosureMapImpl<
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    MapImplU8,
    FuzzExtMulPairwiseTree,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    TupleElementOfImplCorpusTypeU8U8,
    CopyConstructorTriviallyAvailable<
        TraitsElementOfImplCorpusType,
        BaseElementOfImplCorpusTypeElementOfImplCorpusType,
    >,
>;

pub type OneOfImplFromValueClosureFlag =
    OneOfImplFromValueClosure_3<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl, Flag, VariantFlag>;

pub type OneOfImplFromValueClosureFn = OneOfImplFromValueClosureMapImpl<
    Domain<Value>,
    MapImplValueVector,
    MapImplStringMap,
    Value,
    CopyableAny,
    tuple<ListCopyableAny>,
    tuple<ListString>,
    __copy_constructor<TraitsCopyableAnyCopyableAnyListTuple, BaseCopyableAnyCopyableAnyListTuple>,
    OptionalMoveBaseCopyableAnyVariantCopyableAnyListTuple,
>;

pub type OneOfImplFromValueClosureI8 =
    OneOfImplFromValueClosure_3<InRangeImpl<i8>, ElementOfImpl<i8>, i8, VariantElementOfImplCorpusTypeI8>;

pub type OneOfImplFromValueClosureU32 = OneOfImplFromValueClosure_3<ElementOfImpl<u32>, InRangeImpl<u32>, u32>;

pub type OneOfImplFromValueClosureValue = OneOfImplFromValueClosure<
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    OneOfImplValue,
    Value,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    UnionCopyableAny0CopyableAny,
>;

pub type OneOfImplFromValueClosureU8 = OneOfImplFromValueClosure<
    ElementOfImpl<VectorWasmType>,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
    SequenceContainerOfImplU8,
    OneOfImplU8,
    VectorWasmType,
>;

pub type OneOfImplFromValueClosureConstructorOfClosure = OneOfImplFromValueClosure_3<
    MapImplNumTypeVariant,
    MapImplNumType,
    ValType,
    VariantElementOfImplCorpusTypeTupleTuple,
    optional_2<
        VariantElementOfImplCorpusTypeTupleTuple,
        OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariant,
    >,
>;

pub trait Call_5: Sized {
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool;
}

pub trait Call_6: Sized {
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool;
}

pub trait Call_7: Sized {
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool;
}

pub trait Call_8: Sized {
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool;
}

pub trait Call_11: Sized {
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool;
}

pub trait Call_12: Sized {
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool;
}

pub trait Call_13: Sized {
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool;
}

pub trait Call_9: Sized {
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool;
}

pub trait Call_10: Sized {
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool;
}

impl Call_5 for OneOfImplFromValueClosureValue {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        OneOfImplFromValueClosureValue::call_value(this, i)
    }
}

impl Call_6 for OneOfImplFromValueClosureValue {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        OneOfImplFromValueClosureValue::call_value_2(this, i)
    }
}

impl Call_7 for OneOfImplFromValueClosureValue {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        OneOfImplFromValueClosureValue::call_value_3(this, i)
    }
}

impl Call_8 for OneOfImplFromValueClosureValue {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        OneOfImplFromValueClosureValue::call_value_4(this, i)
    }
}

impl Call_11 for OneOfImplFromValueClosureFn {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        OneOfImplFromValueClosureFn::call_value(this, i)
    }
}

impl Call_12 for OneOfImplFromValueClosureFn {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        OneOfImplFromValueClosureFn::call_value_2(this, i)
    }
}

impl Call_13 for OneOfImplFromValueClosureFn {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        OneOfImplFromValueClosureFn::call_value_3(this, i)
    }
}

impl Call_9 for OneOfImplFromValueClosureFlag {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        OneOfImplFromValueClosureFlag::call_flag(this, i)
    }
}

impl Call_10 for OneOfImplFromValueClosureFlag {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        OneOfImplFromValueClosureFlag::call_flag_2(this, i)
    }
}

impl<T: Copy, Inner1: Copy> Call_9 for OneOfImplFromValueClosure_3<ElementOfImpl<T>, Inner1, T>
where
    *const T: ConstexprWmemchr<T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        <OneOfImplFromValueClosure_3<ElementOfImpl<T>, Inner1, T>>::call(this, i)
    }
}

impl<T: Copy, Inner1: Copy> Call_10 for OneOfImplFromValueClosure_3<ElementOfImpl<T>, Inner1, T>
where
    Inner1: ValidateCorpusValue<T, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        <OneOfImplFromValueClosure_3<ElementOfImpl<T>, Inner1, T>>::call_usize(this, i)
    }
}

impl Call_5 for OneOfImplFromValueClosureU8 {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        OneOfImplFromValueClosureU8::call_u8(this, i)
    }
}

impl Call_6 for OneOfImplFromValueClosureU8 {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        OneOfImplFromValueClosureU8::call_u8_2(this, i)
    }
}

impl Call_7 for OneOfImplFromValueClosureU8 {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        OneOfImplFromValueClosureU8::call_u8_3(this, i)
    }
}

impl Call_8 for OneOfImplFromValueClosureU8 {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        OneOfImplFromValueClosureU8::call_u8_4(this, i)
    }
}

impl Call_5 for OneOfImplFromValueClosureU16 {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        OneOfImplFromValueClosureU16::call_u16(this, i)
    }
}

impl Call_6 for OneOfImplFromValueClosureU16 {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        OneOfImplFromValueClosureU16::call_u16_2(this, i)
    }
}

impl Call_7 for OneOfImplFromValueClosureU16 {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        OneOfImplFromValueClosureU16::call_u16_3(this, i)
    }
}

impl Call_8 for OneOfImplFromValueClosureU16 {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        OneOfImplFromValueClosureU16::call_u16_4(this, i)
    }
}

impl Call_11 for OneOfImplFromValueClosureExtMulPairwiseTreeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        OneOfImplFromValueClosureExtMulPairwiseTreeClosure::call_fuzz_ext_mul_pairwise_tree(this, i)
    }
}

impl Call_12 for OneOfImplFromValueClosureExtMulPairwiseTreeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        OneOfImplFromValueClosureExtMulPairwiseTreeClosure::call_fuzz_ext_mul_pairwise_tree_2(this, i)
    }
}

impl Call_13 for OneOfImplFromValueClosureExtMulPairwiseTreeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        OneOfImplFromValueClosureExtMulPairwiseTreeClosure::call_fuzz_ext_mul_pairwise_tree_3(this, i)
    }
}

impl Call_9 for OneOfImplFromValueClosureI8 {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        OneOfImplFromValueClosureI8::call_i8(this, i)
    }
}

impl Call_10 for OneOfImplFromValueClosureI8 {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        OneOfImplFromValueClosureI8::call_i8_2(this, i)
    }
}

impl Call_9 for OneOfImplFromValueClosureConstructorOfClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        OneOfImplFromValueClosureConstructorOfClosure::call_constructor_of_closure(this, i)
    }
}

impl Call_10 for OneOfImplFromValueClosureConstructorOfClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> bool {
        OneOfImplFromValueClosureConstructorOfClosure::call_constructor_of_closure_2(this, i)
    }
}

pub type OneOfImplFromValueClosureI32_2 = OneOfImplFromValueClosure_2<ElementOfImpl<i32>, ArbitraryImpl<i32>, i32>;

pub type OneOfImplFromValueClosureI8_2 =
    OneOfImplFromValueClosure_2<InRangeImpl<i8>, ElementOfImpl<i8>, i8, VariantElementOfImplCorpusTypeI8>;

pub type OneOfImplFromValueClosureU8_2 = OneOfImplFromValueClosure_4<
    ElementOfImpl<VectorWasmType>,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
    SequenceContainerOfImplU8,
    OneOfImplU8,
    VectorWasmType,
>;

pub type OneOfImplFromValueClosureU16_2 = OneOfImplFromValueClosure_4<
    ElementOfImpl<VectorU16Allocator>,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
    SequenceContainerOfImplU16,
    OneOfImplU16,
    VectorU16Allocator,
>;

pub type OneOfImplFromValueClosureExtMulPairwiseTreeClosure_2 = OneOfImplFromValueClosureMapImpl_2<
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    MapImplU8,
    FuzzExtMulPairwiseTree,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    TupleElementOfImplCorpusTypeU8U8,
    CopyConstructorTriviallyAvailable<
        TraitsElementOfImplCorpusType,
        BaseElementOfImplCorpusTypeElementOfImplCorpusType,
    >,
>;

pub type OneOfImplFromValueClosureFlag_2 =
    OneOfImplFromValueClosure_2<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl, Flag, VariantFlag>;

pub type OneOfImplFromValueClosureConstructorOfClosure_2 = OneOfImplFromValueClosure_2<
    MapImplNumTypeVariant,
    MapImplNumType,
    ValType,
    VariantElementOfImplCorpusTypeTupleTuple,
    optional_2<
        VariantElementOfImplCorpusTypeTupleTuple,
        OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariant,
    >,
>;

pub type OneOfImplFromValueClosureFn_2 = OneOfImplFromValueClosureMapImpl_2<
    Domain<Value>,
    MapImplValueVector,
    MapImplStringMap,
    Value,
    CopyableAny,
    tuple<ListCopyableAny>,
    tuple<ListString>,
    __copy_constructor<TraitsCopyableAnyCopyableAnyListTuple, BaseCopyableAnyCopyableAnyListTuple>,
    OptionalMoveBaseCopyableAnyVariantCopyableAnyListTuple,
>;

pub type OneOfImplFromValueClosureU32_2 = OneOfImplFromValueClosure_2<ElementOfImpl<u32>, InRangeImpl<u32>, u32>;

pub type OneOfImplFromValueClosureValue_2 = OneOfImplFromValueClosure_4<
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    OneOfImplValue,
    Value,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    UnionCopyableAny0CopyableAny,
>;

impl<
    Inner0: Copy,
    Inner1: Copy,
    Inner2: Copy,
    Inner3: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
>
    aggregate_of_impl::Call_4<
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
    > for OneOfImplFromValueClosure_4<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y, Z>
where
    OneOfImplFromValueClosure<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y, Z>: Call_5 + Call_6 + Call_7 + Call_8,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        OneOfImplFromValueClosure_4::<Inner0, Inner1, Inner2, Inner3, T, U, V, W, X, Y, Z>::call(this, i, i_2, i_3, i_4)
    }
}

impl GetPrinter<VariantPrinterValueValue> for OneOfImplValue {
    #[inline(always)]
    unsafe fn get_printer(this: *const Self) -> VariantPrinterValueValue { OneOfImplValue::get_printer(this) }
}

impl<Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    GetPrinter<VariantPrinter_3<Inner0, Inner1, Inner2>> for OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>
{
    #[inline(always)]
    unsafe fn get_printer(this: *const Self) -> VariantPrinter_3<Inner0, Inner1, Inner2> {
        OneOfImplMapImpl::<Inner0, Inner1, Inner2, T, U, V, W, X>::get_printer(this)
    }
}

impl GetPrinter<VariantPrinter<AggregateOfImplSubType, AggregateOfImplSubType>> for OneOfImplRecursionGroup {
    #[inline(always)]
    unsafe fn get_printer(this: *const Self) -> VariantPrinter<AggregateOfImplSubType, AggregateOfImplSubType> {
        OneOfImplRecursionGroup::get_printer(this)
    }
}

impl<Inner0: Copy, Inner1: Copy, T: Copy, U: Copy> GetPrinter<VariantPrinter<Inner0, Inner1>>
    for OneOfImpl<Inner0, Inner1, T, U>
{
    #[inline(always)]
    unsafe fn get_printer(this: *const Self) -> VariantPrinter<Inner0, Inner1> {
        OneOfImpl::<Inner0, Inner1, T, U>::get_printer(this)
    }
}

impl GetPrinter<VariantPrinterU8> for OneOfImplU8 {
    #[inline(always)]
    unsafe fn get_printer(this: *const Self) -> VariantPrinterU8 { OneOfImplU8::get_printer(this) }
}

impl GetPrinter<VariantPrinterU16> for OneOfImplU16 {
    #[inline(always)]
    unsafe fn get_printer(this: *const Self) -> VariantPrinterU16 { OneOfImplU16::get_printer(this) }
}

impl ParseCorpus<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList, (), ()> for OneOfImplRecursionGroup {
    #[inline(always)]
    unsafe fn parse_corpus(
        ret: *mut optional_2<VariantTupleListTupleVariantTupleListTuple, OptionalMoveBaseList>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        OneOfImplRecursionGroup::parse_corpus(ret, this, obj)
    }
}

impl<V: Copy, Inner0: Copy, Inner1: Copy, T: Copy, U: Copy> ParseCorpus_2<V> for OneOfImpl<Inner0, Inner1, T, U>
where
    V: modules_fuzztest::New<nullopt_t, false, (), (), (), false>,
    SwitchClosure<2, ParseWithDomainVariantClosure<Inner0, Inner1, U>>: aggregate_of_impl::Call<
            *const Option<unsafe fn(*mut ParseWithDomainVariantClosure<Inner0, Inner1, U>) -> V>,
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> V {
        OneOfImpl::<Inner0, Inner1, T, U>::parse_corpus::<V>(this, obj)
    }
}

impl SerializeCorpus<VariantTupleListTupleVariantTupleListTuple, ()> for OneOfImplRecursionGroup {
    #[inline(always)]
    unsafe fn serialize_corpus(
        ret: *mut IRObject,
        this: *const Self,
        v: *const VariantTupleListTupleVariantTupleListTuple,
    ) {
        OneOfImplRecursionGroup::serialize_corpus(ret, this, v)
    }
}

impl<U: Copy, Inner0: Copy, Inner1: Copy, T: Copy> SerializeCorpus<U, ()> for OneOfImpl<Inner0, Inner1, T, U>
where
    *mut IRObject: SerializeWithDomainVariant<Inner0, Inner1, U>,
{
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const U) {
        OneOfImpl::<Inner0, Inner1, T, U>::serialize_corpus(ret, this, v)
    }
}

impl ValidateCorpusValue<VariantCopyableAny, (), (), (), (), ()> for OneOfImplValue {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const VariantCopyableAny) {
        OneOfImplValue::validate_corpus_value(ret, this, corpus_value)
    }
}

impl<U: Copy, V: Copy, W: Copy, X: Copy, Inner0: Copy, Inner1: Copy, Inner2: Copy, T: Copy>
    ValidateCorpusValue<variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>, (), (), (), (), ()>
    for OneOfImplMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>
where
    variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>: Index,
    SwitchClosure<3, OneOfImplValidateCorpusValueClosureMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>>:
        aggregate_of_impl::Call_2<
                *const Option<
                    unsafe fn(
                        *mut Status,
                        *mut OneOfImplValidateCorpusValueClosureMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>,
                    ),
                >,
            >,
{
    #[inline(always)]
    unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>,
    ) {
        OneOfImplMapImpl::<Inner0, Inner1, Inner2, T, U, V, W, X>::validate_corpus_value(ret, this, corpus_value)
    }
}

impl ValidateCorpusValue<VariantTupleListTupleVariantTupleListTuple, (), (), (), (), ()> for OneOfImplRecursionGroup {
    #[inline(always)]
    unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const VariantTupleListTupleVariantTupleListTuple,
    ) {
        OneOfImplRecursionGroup::validate_corpus_value(ret, this, corpus_value)
    }
}

impl<U: Copy, V: Copy, W: Copy, Inner0: Copy, Inner1: Copy, T: Copy>
    ValidateCorpusValue<variant_2<U, V, W>, (), (), (), (), ()> for OneOfImpl<Inner0, Inner1, T, variant_2<U, V, W>>
where
    SwitchClosure<2, OneOfImplValidateCorpusValueClosure<Inner0, Inner1, T, variant_2<U, V, W>>>:
        aggregate_of_impl::Call<
                *const Option<
                    unsafe fn(
                        *mut Status,
                        *mut OneOfImplValidateCorpusValueClosure<Inner0, Inner1, T, variant_2<U, V, W>>,
                    ),
                >,
                (),
                (),
            >,
{
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const variant_2<U, V, W>) {
        OneOfImpl::<Inner0, Inner1, T, variant_2<U, V, W>>::validate_corpus_value(ret, this, corpus_value)
    }
}

impl ValidateCorpusValue<VariantElementOfImplCorpusTypeTupleTuple, (), (), (), (), ()>
    for OneOfImplConstructorOfClosure
{
    #[inline(always)]
    unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const VariantElementOfImplCorpusTypeTupleTuple,
    ) {
        OneOfImplConstructorOfClosure::validate_corpus_value_constructor_of_closure(ret, this, corpus_value)
    }
}

pub type OneOfImplValidateCorpusValueClosureI32 =
    OneOfImplValidateCorpusValueClosure<ElementOfImpl<i32>, ArbitraryImpl<i32>, i32>;

pub type OneOfImplValidateCorpusValueClosureU16 = OneOfImplValidateCorpusValueClosure_2<
    ElementOfImpl<VectorU16Allocator>,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
    SequenceContainerOfImplU16,
>;

pub type OneOfImplValidateCorpusValueClosureExtMulPairwiseTreeClosure = OneOfImplValidateCorpusValueClosureMapImpl<
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    ElementOfImpl<FuzzExtMulPairwiseTree>,
    MapImplU8,
    FuzzExtMulPairwiseTree,
    ElementOfImplCorpusType,
    ElementOfImplCorpusType,
    TupleElementOfImplCorpusTypeU8U8,
    CopyConstructorTriviallyAvailable<
        TraitsElementOfImplCorpusType,
        BaseElementOfImplCorpusTypeElementOfImplCorpusType,
    >,
>;

pub type OneOfImplValidateCorpusValueClosureFlag =
    OneOfImplValidateCorpusValueClosure<BitFlagCombinationOfImpl, BitFlagCombinationOfImpl, Flag, VariantFlag>;

pub type OneOfImplValidateCorpusValueClosureFn =
    OneOfImplValidateCorpusValueClosureMapImpl<Domain<Value>, MapImplValueVector, MapImplStringMap>;

pub type OneOfImplValidateCorpusValueClosureI8 =
    OneOfImplValidateCorpusValueClosure<InRangeImpl<i8>, ElementOfImpl<i8>, i8, VariantElementOfImplCorpusTypeI8>;

pub type OneOfImplValidateCorpusValueClosureU32 =
    OneOfImplValidateCorpusValueClosure<ElementOfImpl<u32>, InRangeImpl<u32>, u32>;

pub type OneOfImplValidateCorpusValueClosureValue = OneOfImplValidateCorpusValueClosure_2<
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    Domain<Value>,
    OneOfImplValue,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    CopyableAny,
    UnionCopyableAny0CopyableAny,
>;

pub type OneOfImplValidateCorpusValueClosureU8 = OneOfImplValidateCorpusValueClosure_2<
    ElementOfImpl<VectorWasmType>,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
    SequenceContainerOfImplU8,
    OneOfImplU8,
    ElementOfImplCorpusType,
    ListI8VariantTupleAllocator,
    ListI8TupleAllocator,
    VectorWasmType,
>;

pub type OneOfImplValidateCorpusValueClosureConstructorOfClosure = OneOfImplValidateCorpusValueClosure<
    MapImplNumTypeVariant,
    MapImplNumType,
    ValType,
    VariantElementOfImplCorpusTypeTupleTuple,
>;

impl<const N: usize> Call<Status, N, (), (), (), ()> for OneOfImplValidateCorpusValueClosureValue
where
    *const TupleValueDomainValue:
        Get_3<*const Domain<Value>, N, Domain<Value>, Domain<Value>, Domain<Value>, Domain<Value>>,
    AccessBase: GetAlt_7<
            CopyableAny,
            CopyableAny,
            CopyableAny,
            CopyableAny,
            UnionCopyableAny0CopyableAny,
            N,
            CopyableAny,
            *const ImplCopyableAnyCopyableAny,
        >,
{
    #[inline(always)]
    unsafe fn call(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        OneOfImplValidateCorpusValueClosureValue::call::<N>(ret, this, i)
    }
}

impl<
    Inner0: Copy,
    Inner1: Copy,
    Inner2: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    const N: usize,
> Call_3<Status, Y, Z, T2, N> for OneOfImplValidateCorpusValueClosureMapImpl<Inner0, Inner1, Inner2, T, U, V, W, X>
where
    Y: ValidateCorpusValue<Z, T2, (), (), (), ()>,
    *const tuple_3<Inner0, Inner1, Inner2>: Get<*const Y, N, Inner0, Inner1, Inner2>,
    variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>: Index + ValuelessByException,
    __variant: GetAlt_2<
            variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>,
            N,
            Z,
            *const variant<U, V, W, __copy_assignment<__traits_2<U, V, W>, X>>,
        >,
{
    #[inline(always)]
    unsafe fn call(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        OneOfImplValidateCorpusValueClosureMapImpl::<Inner0, Inner1, Inner2, T, U, V, W, X>::call::<Y, Z, T2, N>(
            ret, this, i,
        )
    }
}

impl<const N: usize> Call_4<Status, (), (), N> for OneOfImplValidateCorpusValueClosureRecursionGroup
where
    *const tuple_2<AggregateOfImplSubType, AggregateOfImplSubType>:
        Get_2<*const AggregateOfImplSubType, N, AggregateOfImplSubType, AggregateOfImplSubType>,
    AccessBase: GetAlt_17<
            tuple_2<ListVariant, ElementOfImplCorpusType>,
            tuple_2<ListVariant, ElementOfImplCorpusType>,
            UnionTupleListTupleVariantTupleListTuple0,
            N,
            tuple_2<ListVariant, ElementOfImplCorpusType>,
            *const ImplTuple,
        >,
{
    #[inline(always)]
    unsafe fn call(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        OneOfImplValidateCorpusValueClosureRecursionGroup::call::<N>(ret, this, i)
    }
}

impl<Inner0: Copy, Inner1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, const N: usize>
    Call_4<Status, X, Y, N> for OneOfImplValidateCorpusValueClosure<Inner0, Inner1, T, variant_2<U, V, W>>
where
    X: bit_flag_combination_of_impl::ValidateCorpusValue<Y>,
    *const tuple_2<Inner0, Inner1>: Get_2<*const X, N, Inner0, Inner1>,
    AccessBase: GetAlt_6<
            U,
            V,
            W,
            N,
            Y,
            *const __impl<U, V, CopyAssignmentTriviallyAvailable<__traits_3<U, V>, __base_2<0, U, V, W>>>,
        >,
{
    #[inline(always)]
    unsafe fn call(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        OneOfImplValidateCorpusValueClosure::<Inner0, Inner1, T, variant_2<U, V, W>>::call::<X, Y, N>(ret, this, i)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, const N: usize> Call<Status, N, T, U, V, W>
    for OneOfImplValidateCorpusValueClosureU8
where
    ContainerOfImplBase<SequenceContainerOfImpl<VectorWasmType, T, U, V, W>, VectorWasmType, T, U, V, W>:
        container_of_impl::ValidateCorpusValue<U>,
    *const TupleU8VectorSequenceContainerOfImpl: Get_3<
            *const SequenceContainerOfImpl<VectorWasmType, T, U, V, W>,
            N,
            ElementOfImpl<VectorWasmType>,
            SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
            SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
            SequenceContainerOfImplU8,
        >,
    AccessBase: GetAlt_7<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            VectorWasmType,
            UnionElementOfImplCorpusTypeI8U8,
            N,
            U,
            *const ImplElementOfImplCorpusTypeI8U8,
        >,
{
    #[inline(always)]
    unsafe fn call(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        OneOfImplValidateCorpusValueClosureU8::call_usize::<T, U, V, W, N>(ret, this, i)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, const N: usize> Call<Status, N, T, U, V, W>
    for OneOfImplValidateCorpusValueClosureU16
where
    ContainerOfImplBase<SequenceContainerOfImpl<VectorU16Allocator, T, U, V, W>, VectorU16Allocator, T, U, V, W>:
        container_of_impl::ValidateCorpusValue<U>,
    *const TupleU16VectorSequenceContainerOfImpl: Get_3<
            *const SequenceContainerOfImpl<VectorU16Allocator, T, U, V, W>,
            N,
            ElementOfImpl<VectorU16Allocator>,
            SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
            SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
            SequenceContainerOfImplU16,
        >,
    AccessBase: GetAlt_7<
            ElementOfImplCorpusType,
            ListI8VariantTupleAllocator,
            ListI8TupleAllocator,
            VectorU16Allocator,
            UnionElementOfImplCorpusTypeI8U16,
            N,
            U,
            *const ImplElementOfImplCorpusTypeI8U16,
        >,
{
    #[inline(always)]
    unsafe fn call(ret: *mut Status, this: *const Self, i: integral_constant<usize>) {
        OneOfImplValidateCorpusValueClosureU16::call_usize::<T, U, V, W, N>(ret, this, i)
    }
}
