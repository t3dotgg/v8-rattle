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
// From third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h

use std::marker::PhantomData;
use crate::experimental::fuzztests::modules_fuzztest::{
    DriverActionSpec, EdgeSpec, SourceModuleSpec, StmtSpec, SyntheticModuleKind,
};
use crate::imports::{construct_with_file_and_failure_msg, str_cat, str_cat_with_alpha_num_and_alpha_num};
use crate::include::v8_maybe::NewWithZone;
use crate::lib::{functional, map, memory};
use crate::lib::absl::functional::function_ref;
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::absl::log::internal::log_message::LogMessageFatal;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::{uniform_bit_gen_ref, zipf};
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate2;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::strings::str_format::str_format_with_2_args;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::absl::types::span::Span;
use crate::lib::algorithm::max;
use crate::lib::functional::{Eq, New, NewCopy, NewMove, __policy_func, __policy_storage, eq, equal_to, function};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, next};
use crate::lib::json::value::Value;
use crate::lib::list::{
    CreateNode, DeleteNode, ListConstIteratorElementOfImplCorpusType, ListElementOfImplCorpusType,
    ListIteratorElementOfImplCorpusType, __list_const_iterator, __list_imp, __list_iterator, list, ne,
    ne_list_const_iterator,
};
use crate::lib::map::{MapConstIteratorValue, MapValueString};
use crate::lib::memory::{ConstructAtChunkSourceChunk, DestroyAt, allocator};
use crate::lib::optional::{
    NULLOPT, OptionalCopyableAny, OptionalCopyableAnyList, OptionalElementOfImplCorpusTypeList,
    OptionalElementOfImplCorpusTypeListElementOfImplCorpusType, OptionalFnFunction_2, OptionalFnFunction_3,
    OptionalI32List, OptionalI32Vector, OptionalI32VectorDictionaryEntry, OptionalList, OptionalMoveBaseFnFunction_10,
    OptionalMoveBaseFnFunction_11, OptionalMoveBaseFnFunction_12, OptionalMoveBaseFnFunction_16,
    OptionalMoveBaseFnFunction_17, OptionalMoveBaseStringDictionaryEntry, OptionalMoveBaseTrue,
    OptionalStringBasicString, OptionalStringList, OptionalStringTupleCopyableAny, OptionalTupleVariantList,
    OptionalTupleVariantList_2, OptionalU16DictionaryEntry, OptionalU8DictionaryEntry, OptionalU8ListTuple,
    OptionalU8TupleList_2, OptionalVariantTuple, __optional_copy_base, __optional_destruct_base, __optional_move_base,
    optional, optional_2,
};
use crate::lib::set::SetI32AllocatorI32;
use crate::lib::split_buffer::__split_buffer;
use crate::lib::string::string;
use crate::lib::tree::ne_tree_const_iterator;
use crate::lib::tuple::{TupleElementOfImplCorpusTypeVariantList, TupleI8Variant, TupleU8ListU8, tuple_2, tuple_4};
use crate::lib::type_traits::{CallWith2InnerDriverActionKind, CallWithInner};
use crate::lib::utility::pair;
use crate::lib::variant::VariantVariant;
use crate::lib::vector::{
    Emplace, VectorConstructTransaction, VectorRecursionGroup, VectorSourceModuleSpec, VectorStmtSpec, VectorSubType,
    VectorSyntheticModuleKind, vector,
};
use crate::src::compiler::turboshaft::fast_hash::Get;
use crate::test_::unittests::copies::lib::tuple::{
    TupleElementOfImplCorpusTypeU8, TupleElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeVariantVariant,
    TupleI8, TupleStringBasicStringCopyableAny, TupleU8ElementOfImplCorpusType,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::invalid_argument_error;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::AggregateOfImplU8InRangeImplSourceModuleSpec;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::{
    erase_random_chunk, insert_random_chunk,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::OneOfImplRecursionGroup;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzBinopOp;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, Module, RecursionGroup, SubType, ValType};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, flat_hash_set};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::HashKey;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    FindOrPrepareInsertSmallString, raw_hash_set_2,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{Hash, HashWithSeedWithValue, MixingHashState};
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::{
    OperatorBase, OperatorBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType, StatusOrData, StatusOrData_2,
};
use crate::third_party::abseil_cpp::absl::status::status::{Status, ok_status};
use crate::third_party::abseil_cpp::absl::status::statusor::{
    ConstructInPlaceTDuration, StatusOr, StatusOrElementOfImplCorpusTypeTupleElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::common::fuzztest_status_macros::fuzztest_return_if_not_ok;
use crate::third_party::fuzztest::src::fuzztest::domain_core::Ctor;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{
    aggregate_of_impl, container_mutation_helpers, domain_base, domain_type_erasure, map_impl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl, AggregateOfImplConstructorOfClosure, AggregateOfImplDriverActionKind,
    AggregateOfImplFromValueClosure, AggregateOfImplGetValueClosure, AggregateOfImplInitClosure_2,
    AggregateOfImplMutateClosure, AggregateOfImplOpKind, AggregateOfImplStringValue, AggregateOfImplU8, BindAggregate,
    Deref_3, InitWithTraversalCtxDomain, InitWithTraversalCtxU8, MaybeGetRandomSeed, MutateI8, MutateI8_2, MutateMut,
    Ok, RequireCustomCorpusType, SerializeWithDomainTuple, ToBool,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::{
    ApplyDictionaryMutationAndSavePermanentCandidateClosure, ApplyDictionaryMutationAndSavePermanentCandidateClosure_2,
    MemoryDictionaryMutationClosure, MemoryDictionaryMutationClosure_2, RunOne, RunOneMemoryDictionaryMutationClosure,
    memory_dictionary_mutation,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{Assign, Domain};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    ConstructWithValue, DomainBase, DomainBaseI32SetAssociativeContainerOfImpl,
    DomainBaseI32VectorSequenceContainerOfImpl, DomainBaseRecursionGroup, DomainBaseSourceModuleSpec,
    DomainBaseStmtSpecVector, DomainBaseStringSequenceContainerOfImplArbitraryImpl,
    DomainBaseStringSequenceContainerOfImplInRangeImpl, DomainBaseSubType, DomainBaseSyntheticModuleKind,
    HAS_CUSTOM_CORPUS_TYPE, HasProbabilityToReturnSeed, HasProbabilityToReturnSeed_12, HasProbabilityToReturnSeed_8,
    ReportBadSeedAndExit, WithSeeds,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    DomainModel, UpdateMemoryDictionaryString,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl, MapImplBoolArbitraryImpl, MapImplGetValueClosure, MapImplI32InRangeImpl, MapImplI8, MapImplI8InRangeImpl,
    MapImplI8InRangeImpl_2, MapImplI8_2, MapImplInitClosure, MapImplNumTypeVariant,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers::{
    ParseCorpus_2, ParseCorpus_3, ParseWithDomainTupleClosure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::{
    InitTraversalContext, TraversalContext,
};
use crate::third_party::fuzztest::src::fuzztest::internal::logging::abort_in_test;
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    CallWithUsize, CallWithUsize_2, CallWithUsize_3, CallWithUsize_8, Call_2, Call_4, IS_VECTOR_V, IS_VECTOR_V_2,
    SwitchClosure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::status::prefix;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    AddMatchingIntegerDictionaryEntriesFromTorc, BUF_SIZE_VALUE_MASK_I32_2, BUF_SIZE_VALUE_MASK_STRING_2,
    ContainerDictionary, DictionaryEntry, GetMatchingContainerDictionaryEntries, MakeContainer,
    TableOfRecentlyComparedBuffers, TablesOfRecentCompares, choose_offset,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{ContainerPrinter, StringPrinter};
use rt::{Place as _, Ptr, Text as _};

/// Used for choose_position();
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IncludeEnd {
    Yes,
    No,
}

/// Default maximum size for FuzzTest containers/lists.
pub const DEFAULT_CONTAINER_MAX_SIZE: usize = 5000;

pub static DEFAULT_CONTAINER_MAX_SIZE_STATIC: rt::Const<usize> = rt::Const::new(DEFAULT_CONTAINER_MAX_SIZE);

/// For cases where the type is a container, choose one of the elements in the
/// container.
pub unsafe fn choose_position_list<T: Copy>(
    val: Ptr<list<T, allocator<T>>>,
    include_end: IncludeEnd,
    mut prng: BitGenRef,
) -> __list_iterator<T> {
    let i = uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(
        prng.p(),
        0,
        if matches!(include_end, IncludeEnd::Yes) { val.size().wrapping_add(1) } else { val.size() },
    );
    next(val.begin_mut(), i as isize)
}

pub unsafe fn choose_position_string(
    val: Ptr<string>,
    include_end: IncludeEnd,
    mut prng: BitGenRef,
) -> __wrap_iter<Ptr<i8>> {
    let i = uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(
        prng.p(),
        0,
        if matches!(include_end, IncludeEnd::Yes) { val.size().wrapping_add(1) } else { val.size() },
    );
    next(val.begin_mut(), i as isize)
}

pub unsafe fn choose_position<T: Copy>(
    val: Ptr<vector<T, allocator<T>>>,
    include_end: IncludeEnd,
    mut prng: BitGenRef,
) -> __wrap_iter<Ptr<T>> {
    let i = uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(
        prng.p(),
        0,
        if matches!(include_end, IncludeEnd::Yes) { val.size().wrapping_add(1) } else { val.size() },
    );
    next(val.begin_mut(), i as isize)
}

pub trait ConstructCopyString: Sized {
    unsafe fn construct_copy(&self, other: Ptr<Self>);
}

pub trait Destroy_3: Sized {
    unsafe fn destroy(&self);
}

/// Common base for container domains. Provides common APIs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerOfImplBase<Derived, T, InnerDomainT, U, V = bool, W = optional_2<V>> {
    pub base: DomainBase<Derived, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>,
    pub inner: InnerDomainT,
    /// DO NOT use directly. Use min_size() and max_size() instead.
    pub min_size: usize,
    pub max_size: optional_2<usize>,
    pub validate_max_size: bool,
    /// Temporary memory dictionary. Collected from tracing the program
    /// execution. It will always be empty if no execution_coverage is found,
    /// for example when running with other fuzzer engines.
    pub temporary_dict: V,
    /// Dictionary provided by the user. It has the same type requirements as
    /// memory dictionaries, but it could be made more general.
    /// TODO(JunyangShao): make it more general.
    pub manual_dict: V,
    pub manual_dict_provider: optional<
        function<*mut vector<T, allocator<T>>>,
        __optional_move_base<
            function<*mut vector<T, allocator<T>>>,
            __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
        >,
    >,
    /// Permanent memory dictionary. Contains entries upgraded from
    /// temporary_dict. Upgrade happens when a temporary_dict entry
    /// leads to new coverage.
    pub permanent_dict: V,
    /// Keep tracks of what temporary_dict entry was used in the last dictionary
    /// mutation. Will get upgraded into permanent_dict if it leads to new
    /// coverages.
    pub permanent_dict_candidate: W,
    pub _of: PhantomData<Derived>,
}

rt::derives!([Derived: Copy, T: Copy, InnerDomainT: Copy, U: Copy, V: Copy, W: Copy] ContainerOfImplBase<Derived, T, InnerDomainT, U, V, W>, base: DomainBase<Derived, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>);

pub type ContainerOfImplBaseString = ContainerOfImplBase<
    AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>,
    MapValueString,
    AggregateOfImplStringValue,
    list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
>;

impl<Derived: Copy, T: Copy, U: Copy, const N: i32, V: Copy, W: Copy, X: Copy, Y: Copy>
    ContainerOfImplBase<Derived, T, AggregateOfImpl<U, N, V, W, X, Y>, list<X, allocator<X>>>
{
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        AggregateOfImpl<U, N, V, W, X, Y>: Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>,
    {
        *self.p().cast::<DomainBase<Derived, T, list<X, allocator<X>>>>().m() =
            <DomainBase<Derived, T, list<X, allocator<X>>>>::new_move(other.cast());
        <AggregateOfImpl<U, N, V, W, X, Y> as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>>::ctor(
            &self.inner,
            other.inner.p(),
        );
        self.m().min_size = other.min_size;
        self.m().max_size = other.max_size;
        self.m().validate_max_size = other.validate_max_size;
        self.m().temporary_dict = other.temporary_dict;
        self.m().manual_dict = other.manual_dict;
        self.manual_dict_provider.construct_move(other.manual_dict_provider.p());
        self.m().permanent_dict = other.permanent_dict;
        self.m().permanent_dict_candidate = other.permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        VectorConstructTransaction<
            list<X, allocator<X>>,
            allocator<list<X, allocator<X>>>,
            vector<list<X, allocator<X>>, allocator<list<X, allocator<X>>>>,
        >: rt::Destroy,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
        AggregateOfImpl<U, N, V, W, X, Y>: ConstructCopyString,
        __list_imp<X, allocator<X>>: CreateNode<X, X, Ptr<X>>,
    {
        *self.p().cast::<DomainBase<Derived, T, list<X, allocator<X>>>>().m() =
            <DomainBase<Derived, T, list<X, allocator<X>>>>::new_copy(other.cast());
        <AggregateOfImpl<U, N, V, W, X, Y> as ConstructCopyString>::construct_copy(&self.inner, other.inner.p());
        self.m().min_size = other.min_size;
        self.m().max_size = other.max_size;
        self.m().validate_max_size = other.validate_max_size;
        self.m().temporary_dict = other.temporary_dict;
        self.m().manual_dict = other.manual_dict;
        self.manual_dict_provider.construct_copy_optional(other.manual_dict_provider.p());
        self.m().permanent_dict = other.permanent_dict;
        self.m().permanent_dict_candidate = other.permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        AggregateOfImpl<U, N, V, W, X, Y>: Destroy_3,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
        __list_imp<X, allocator<X>>: DeleteNode<X, ()>,
    {
        self.manual_dict_provider.destroy();
        <AggregateOfImpl<U, N, V, W, X, Y> as Destroy_3>::destroy(&self.inner);
        <DomainBase<Derived, T, list<X, allocator<X>>>>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_with_inner(&self, inner: Ptr<AggregateOfImpl<U, N, V, W, X, Y>>)
    where
        DomainModel<Derived, T>: rt::Destroy + domain_base::Construct<Derived>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: New,
        AggregateOfImpl<U, N, V, W, X, Y>: Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>,
    {
        *self.p().cast::<DomainBase<Derived, T, list<X, allocator<X>>>>().m() =
            <DomainBase<Derived, T, list<X, allocator<X>>>>::new();
        <AggregateOfImpl<U, N, V, W, X, Y> as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>>::ctor(
            &self.inner,
            inner,
        );
        self.m().min_size = 0;
        self.m().max_size = optional_2::<usize>::from_nullopt_t(NULLOPT);
        self.m().validate_max_size = true;
        self.m().temporary_dict = false;
        self.m().manual_dict = false;
        self.m().manual_dict_provider = optional::<
            function<*mut vector<T, allocator<T>>>,
            __optional_move_base<
                function<*mut vector<T, allocator<T>>>,
                __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
            >,
        >::new();
        self.m().permanent_dict = false;
        self.m().permanent_dict_candidate = optional_2::<bool>::from_nullopt_t(NULLOPT);
    }

    #[inline]
    pub unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<list<X, allocator<X>>>)
    where
        Ptr<IRObject>: SerializeWithDomainTuple<Y, X>,
    {
        *ret.m() = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = ret.mutable_subs();
        let begin = v.begin();
        let end = v.end();
        while ne_list_const_iterator(begin, end) {
            {
                let elem = begin.deref();
                rt::object!(IRObject, t = self.inner.serialize_corpus(elem));
                subs.push_back_move_2(t);
            }
            begin.inc();
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<list<X, allocator<X>>>)
    where
        AggregateOfImpl<U, N, V, W, X, Y>: ValidateCorpusValueCopyableAny<X>,
    {
        // Check size.
        if corpus_value.size() < self.min_size() {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = AlphaNum::new(c"Invalid size: ".p());
                t.construct_from_usize(corpus_value.size());
                let mut t_4 = AlphaNum::new(c". Min size: ".p());
                t_2.construct_from_usize(self.min_size());
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(t_5.p().raw(), t_3.p().raw(), t.raw(), t_4.p().raw(), t_2.raw());
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".p(),
                    ),
                );
            }
            return;
        }
        if self.validate_max_size() && corpus_value.size() > self.max_size() {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = AlphaNum::new(c"Invalid size: ".p());
                t.construct_from_usize(corpus_value.size());
                let mut t_4 = AlphaNum::new(c". Max size: ".p());
                t_2.construct_from_usize(self.max_size());
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(t_5.p().raw(), t_3.p().raw(), t.raw(), t_4.p().raw(), t_2.raw());
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".p(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let begin = corpus_value.begin();
        let end = corpus_value.end();
        while ne_list_const_iterator(begin, end) {
            {
                let elem = begin.deref();
                rt::object!(Status, mut s => <AggregateOfImpl<U, N, V, W, X, Y> as ValidateCorpusValueCopyableAny<X>>::validate_corpus_value(&self.inner, s.p(), elem));
                if !s.ok() {
                    {
                        rt::local!(t, AlphaNum);
                        let mut t_2 = AlphaNum::new(c"Invalid value in container at index ".p());
                        t.construct(i);
                        rt::temp!(t_3, string);
                        str_cat(t_3.p().raw(), t_2.p().raw(), t.raw());
                        prefix(ret, s.p(), t_3.live().to_basic_string_view());
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            begin.inc();
        }
        ok_status(ret);
    }
}

pub type ContainerOfImplBaseI32Allocator = ContainerOfImplBase<
    AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>,
    SetI32AllocatorI32,
    InRangeImpl<i32>,
    list<i32, allocator<i32>>,
>;

impl ContainerOfImplBaseI32Allocator {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseI32SetAssociativeContainerOfImpl>().m() =
            DomainBaseI32SetAssociativeContainerOfImpl::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
        self.m().min_size = other.min_size;
        self.m().max_size = other.max_size;
        self.m().validate_max_size = other.validate_max_size;
        self.m().temporary_dict = other.temporary_dict;
        self.m().manual_dict = other.manual_dict;
        self.manual_dict_provider.construct_move(other.manual_dict_provider.p());
        self.m().permanent_dict = other.permanent_dict;
        self.m().permanent_dict_candidate = other.permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseI32SetAssociativeContainerOfImpl>().m() =
            DomainBaseI32SetAssociativeContainerOfImpl::new_copy(other.cast());
        self.inner.construct_copy(other.inner.p());
        self.m().min_size = other.min_size;
        self.m().max_size = other.max_size;
        self.m().validate_max_size = other.validate_max_size;
        self.m().temporary_dict = other.temporary_dict;
        self.m().manual_dict = other.manual_dict;
        self.manual_dict_provider.construct_copy_optional(other.manual_dict_provider.p());
        self.m().permanent_dict = other.permanent_dict;
        self.m().permanent_dict_candidate = other.permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.manual_dict_provider.destroy();
        self.inner.destroy();
        DomainBaseI32SetAssociativeContainerOfImpl::destroy(self);
    }

    /// Some container mutation only applies to vector or string types which do
    /// not have a custom corpus type.
    pub const IS_VECTOR_OR_STRING: bool =
        !DomainBaseI32SetAssociativeContainerOfImpl::HAS_CUSTOM_CORPUS_TYPE && IS_VECTOR_V;

    /// The current implementation of container dictionary only supports
    /// vector or string container value_type, whose InnerDomain is
    /// an `ArbitraryImpl<T2>` where T2 is an integral type.
    pub const CONTAINER_HAS_MEMORY_DICT: bool = Self::IS_VECTOR_OR_STRING;

    #[inline]
    pub unsafe fn construct_with_inner(&self, inner: Ptr<InRangeImpl<i32>>) {
        *self.p().cast::<DomainBaseI32SetAssociativeContainerOfImpl>().m() =
            DomainBaseI32SetAssociativeContainerOfImpl::new();
        self.inner.construct_move(inner);
        self.m().min_size = 0;
        self.m().max_size = optional_2::<usize>::from_nullopt_t(NULLOPT);
        self.m().validate_max_size = true;
        self.m().temporary_dict = false;
        self.m().manual_dict = false;
        self.m().manual_dict_provider = OptionalFnFunction_2::new();
        self.m().permanent_dict = false;
        self.m().permanent_dict_candidate = optional_2::<bool>::from_nullopt_t(NULLOPT);
    }

    #[inline]
    pub unsafe fn get_value(&self, ret: Ptr<SetI32AllocatorI32>, value: Ptr<list<i32, allocator<i32>>>) {
        ret.construct();
        let _result = rt::guard(ret);
        let begin = value.begin();
        let end = value.end();
        while ne_list_const_iterator(begin, end) {
            let v = begin.deref();
            ret.insert_tree_const_iterator(ret.end_mut_2(), Ptr::to(&mut self.inner.get_value(*v)));
            begin.inc();
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_value(&self, ret: Ptr<OptionalI32List>, value: Ptr<SetI32AllocatorI32>) {
        rt::object!(copus_value = list::<i32, allocator<i32>>::construct());
        let begin = value.begin_2();
        let end = value.end_2();
        while ne_tree_const_iterator(begin, end) {
            let elem = begin.deref();
            let inner_value = self.inner.from_value(*elem);
            if !inner_value.to_bool() {
                *ret.m() = OptionalI32List::from_nullopt_t(NULLOPT);
                return;
            }
            copus_value.push_back(inner_value.deref_move());
            begin.inc();
        }
        ret.construct_from_value(copus_value);
    }

    #[inline]
    pub unsafe fn parse_corpus(&self, ret: Ptr<OptionalI32List>, obj: Ptr<IRObject>) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        let subs = obj.subs();
        if !subs.to_bool_2() {
            *ret.m() = OptionalI32List::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(res = list::<i32, allocator<i32>>::construct());
        let range = subs.deref_mut();
        for elem in rt::each(range.begin(), range.end()) {
            let parsed_elem = self.inner.parse_corpus(elem);
            if parsed_elem.to_bool() {
                res.insert(__list_const_iterator::from___list_iterator(res.end_mut()), parsed_elem.deref_mut());
            } else {
                *ret.m() = OptionalI32List::from_nullopt_t(NULLOPT);
                return;
            }
        }
        ret.construct_from_value(res);
    }

    #[inline]
    pub unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<list<i32, allocator<i32>>>) {
        *ret.m() = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = ret.mutable_subs();
        let begin = v.begin();
        let end = v.end();
        while ne_list_const_iterator(begin, end) {
            {
                let elem = begin.deref();
                rt::object!(IRObject, t = self.inner.serialize_corpus(*elem));
                subs.push_back_move_2(t);
            }
            begin.inc();
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<list<i32, allocator<i32>>>) {
        // Check size.
        if corpus_value.size() < self.min_size() {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = AlphaNum::new(c"Invalid size: ".p());
                t.construct_from_usize(corpus_value.size());
                let mut t_4 = AlphaNum::new(c". Min size: ".p());
                t_2.construct_from_usize(self.min_size());
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(t_5.p().raw(), t_3.p().raw(), t.raw(), t_4.p().raw(), t_2.raw());
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".p(),
                    ),
                );
            }
            return;
        }
        if self.validate_max_size() && corpus_value.size() > self.max_size() {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = AlphaNum::new(c"Invalid size: ".p());
                t.construct_from_usize(corpus_value.size());
                let mut t_4 = AlphaNum::new(c". Max size: ".p());
                t_2.construct_from_usize(self.max_size());
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(t_5.p().raw(), t_3.p().raw(), t.raw(), t_4.p().raw(), t_2.raw());
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".p(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let begin = corpus_value.begin();
        let end = corpus_value.end();
        while ne_list_const_iterator(begin, end) {
            {
                let elem = begin.deref();
                rt::object!(Status, mut s = self.inner.validate_corpus_value(elem));
                if !s.ok() {
                    {
                        rt::local!(t, AlphaNum);
                        let mut t_2 = AlphaNum::new(c"Invalid value in container at index ".p());
                        t.construct(i);
                        rt::temp!(t_3, string);
                        str_cat(t_3.p().raw(), t_2.p().raw(), t.raw());
                        prefix(ret, s.p(), t_3.live().to_basic_string_view());
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            begin.inc();
        }
        ok_status(ret);
    }
}

pub type ContainerOfImplBaseI8CharTraits = ContainerOfImplBase<
    SequenceContainerOfImplI8ArbitraryImpl,
    string,
    ArbitraryImpl<i8>,
    string,
    ContainerDictionary<string>,
    optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
>;

impl<T: Copy, U: Copy>
    ContainerOfImplBase<
        SequenceContainerOfImpl<
            T,
            ArbitraryImpl<U>,
            T,
            ContainerDictionary<T>,
            optional<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
        ArbitraryImpl<U>,
        T,
        ContainerDictionary<T>,
        optional<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: NewMove,
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
    {
        *self
            .p()
            .cast::<DomainBase<
                SequenceContainerOfImpl<
                    T,
                    ArbitraryImpl<U>,
                    T,
                    ContainerDictionary<T>,
                    optional<
                        DictionaryEntry<T>,
                        __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                    >,
                >,
                T,
                T,
                vector<T, allocator<T>>,
                vector<T, allocator<T>>,
            >>()
            .m() = DomainBase::<
            SequenceContainerOfImpl<
                T,
                ArbitraryImpl<U>,
                T,
                ContainerDictionary<T>,
                optional<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            T,
            vector<T, allocator<T>>,
            vector<T, allocator<T>>,
        >::new_move(other.cast());
        self.m().inner = ArbitraryImpl::<U>::new_move(other.inner.p());
        self.m().min_size = other.min_size;
        self.m().max_size = other.max_size;
        self.m().validate_max_size = other.validate_max_size;
        self.m().temporary_dict = ContainerDictionary::new_move(other.temporary_dict.p());
        self.m().manual_dict = ContainerDictionary::new_move(other.manual_dict.p());
        self.manual_dict_provider.construct_move(other.manual_dict_provider.p());
        self.m().permanent_dict = ContainerDictionary::new_move(other.permanent_dict.p());
        self.permanent_dict_candidate.construct_move(other.permanent_dict_candidate.p());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        VectorConstructTransaction<U, allocator<U>, vector<U, allocator<U>>>: rt::Destroy,
        VectorConstructTransaction<
            DictionaryEntry<T>,
            allocator<DictionaryEntry<T>>,
            vector<DictionaryEntry<T>, allocator<DictionaryEntry<T>>>,
        >: rt::Destroy,
        Ptr<T>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<T>, 0, 0, false>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
        __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: NewCopy,
        DictionaryEntry<T>: NewWithZone<Ptr<DictionaryEntry<T>>, false, (), (), (), false>,
    {
        *self
            .p()
            .cast::<DomainBase<
                SequenceContainerOfImpl<
                    T,
                    ArbitraryImpl<U>,
                    T,
                    ContainerDictionary<T>,
                    optional<
                        DictionaryEntry<T>,
                        __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                    >,
                >,
                T,
                T,
                vector<T, allocator<T>>,
                vector<T, allocator<T>>,
            >>()
            .m() = DomainBase::<
            SequenceContainerOfImpl<
                T,
                ArbitraryImpl<U>,
                T,
                ContainerDictionary<T>,
                optional<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            T,
            vector<T, allocator<T>>,
            vector<T, allocator<T>>,
        >::new_copy(other.cast());
        self.m().inner = ArbitraryImpl::<U>::new_copy(other.inner.p());
        self.m().min_size = other.min_size;
        self.m().max_size = other.max_size;
        self.m().validate_max_size = other.validate_max_size;
        self.m().temporary_dict = ContainerDictionary::<T>::new_copy(other.temporary_dict.p());
        self.m().manual_dict = ContainerDictionary::<T>::new_copy(other.manual_dict.p());
        optional::<
            function<*mut vector<T, allocator<T>>>,
            __optional_move_base<
                function<*mut vector<T, allocator<T>>>,
                __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
            >,
        >::construct_copy_optional(&self.manual_dict_provider, other.manual_dict_provider.p());
        self.m().permanent_dict = ContainerDictionary::<T>::new_copy(other.permanent_dict.p());
        optional::<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >::construct_copy_optional(&self.permanent_dict_candidate, other.permanent_dict_candidate.p());
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: functional::Destroy,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
        DictionaryEntry<T>: memory::Destroy_2,
        Ptr<T>: DestroyAt<()>,
    {
        self.permanent_dict_candidate.destroy();
        self.permanent_dict.destroy();
        self.manual_dict_provider.destroy();
        self.manual_dict.destroy();
        self.temporary_dict.destroy();
        self.inner.destroy();
        DomainBase::<
            SequenceContainerOfImpl<
                T,
                ArbitraryImpl<U>,
                T,
                ContainerDictionary<T>,
                optional<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            T,
            vector<T, allocator<T>>,
            vector<T, allocator<T>>,
        >::destroy(self);
    }
}

pub type ContainerOfImplBaseI8Allocator = ContainerOfImplBase<
    SequenceContainerOfImplI8InRangeImpl,
    string,
    InRangeImpl<i8>,
    string,
    ContainerDictionary<string>,
    optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
>;

impl<T: Copy, U: Copy>
    ContainerOfImplBase<
        SequenceContainerOfImpl<
            T,
            InRangeImpl<U>,
            T,
            ContainerDictionary<T>,
            optional<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
        InRangeImpl<U>,
        T,
        ContainerDictionary<T>,
        optional<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        VectorConstructTransaction<U, allocator<U>, vector<U, allocator<U>>>: rt::Destroy,
        VectorConstructTransaction<
            DictionaryEntry<T>,
            allocator<DictionaryEntry<T>>,
            vector<DictionaryEntry<T>, allocator<DictionaryEntry<T>>>,
        >: rt::Destroy,
        Ptr<T>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<T>, 0, 0, false>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
        __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: NewCopy,
        DictionaryEntry<T>: NewWithZone<Ptr<DictionaryEntry<T>>, false, (), (), (), false>,
    {
        *self
            .p()
            .cast::<DomainBase<
                SequenceContainerOfImpl<
                    T,
                    InRangeImpl<U>,
                    T,
                    ContainerDictionary<T>,
                    optional<
                        DictionaryEntry<T>,
                        __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                    >,
                >,
                T,
                T,
                vector<T, allocator<T>>,
                vector<T, allocator<T>>,
            >>()
            .m() = DomainBase::<
            SequenceContainerOfImpl<
                T,
                InRangeImpl<U>,
                T,
                ContainerDictionary<T>,
                optional<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            T,
            vector<T, allocator<T>>,
            vector<T, allocator<T>>,
        >::new_copy(other.cast());
        self.inner.construct_copy(other.inner.p());
        self.m().min_size = other.min_size;
        self.m().max_size = other.max_size;
        self.m().validate_max_size = other.validate_max_size;
        self.m().temporary_dict = ContainerDictionary::<T>::new_copy(other.temporary_dict.p());
        self.m().manual_dict = ContainerDictionary::<T>::new_copy(other.manual_dict.p());
        optional::<
            function<*mut vector<T, allocator<T>>>,
            __optional_move_base<
                function<*mut vector<T, allocator<T>>>,
                __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
            >,
        >::construct_copy_optional(&self.manual_dict_provider, other.manual_dict_provider.p());
        self.m().permanent_dict = ContainerDictionary::<T>::new_copy(other.permanent_dict.p());
        optional::<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >::construct_copy_optional(&self.permanent_dict_candidate, other.permanent_dict_candidate.p());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: NewMove,
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
    {
        *self
            .p()
            .cast::<DomainBase<
                SequenceContainerOfImpl<
                    T,
                    InRangeImpl<U>,
                    T,
                    ContainerDictionary<T>,
                    optional<
                        DictionaryEntry<T>,
                        __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                    >,
                >,
                T,
                T,
                vector<T, allocator<T>>,
                vector<T, allocator<T>>,
            >>()
            .m() = DomainBase::<
            SequenceContainerOfImpl<
                T,
                InRangeImpl<U>,
                T,
                ContainerDictionary<T>,
                optional<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            T,
            vector<T, allocator<T>>,
            vector<T, allocator<T>>,
        >::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
        self.m().min_size = other.min_size;
        self.m().max_size = other.max_size;
        self.m().validate_max_size = other.validate_max_size;
        self.m().temporary_dict = ContainerDictionary::new_move(other.temporary_dict.p());
        self.m().manual_dict = ContainerDictionary::new_move(other.manual_dict.p());
        self.manual_dict_provider.construct_move(other.manual_dict_provider.p());
        self.m().permanent_dict = ContainerDictionary::new_move(other.permanent_dict.p());
        self.permanent_dict_candidate.construct_move(other.permanent_dict_candidate.p());
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: functional::Destroy,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
        DictionaryEntry<T>: memory::Destroy_2,
        Ptr<T>: DestroyAt<()>,
    {
        self.permanent_dict_candidate.destroy();
        self.permanent_dict.destroy();
        self.manual_dict_provider.destroy();
        self.manual_dict.destroy();
        self.temporary_dict.destroy();
        self.inner.destroy();
        DomainBase::<
            SequenceContainerOfImpl<
                T,
                InRangeImpl<U>,
                T,
                ContainerDictionary<T>,
                optional<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            T,
            vector<T, allocator<T>>,
            vector<T, allocator<T>>,
        >::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_with_inner(&self, inner: Ptr<InRangeImpl<U>>)
    where
        DomainModel<
            SequenceContainerOfImpl<
                T,
                InRangeImpl<U>,
                T,
                ContainerDictionary<T>,
                optional<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
        >: rt::Destroy
            + domain_base::Construct<
                SequenceContainerOfImpl<
                    T,
                    InRangeImpl<U>,
                    T,
                    ContainerDictionary<T>,
                    optional<
                        DictionaryEntry<T>,
                        __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                    >,
                >,
            >,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: New,
        __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: NewMove,
    {
        *self
            .p()
            .cast::<DomainBase<
                SequenceContainerOfImpl<
                    T,
                    InRangeImpl<U>,
                    T,
                    ContainerDictionary<T>,
                    optional<
                        DictionaryEntry<T>,
                        __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                    >,
                >,
                T,
                T,
                vector<T, allocator<T>>,
                vector<T, allocator<T>>,
            >>()
            .m() = DomainBase::<
            SequenceContainerOfImpl<
                T,
                InRangeImpl<U>,
                T,
                ContainerDictionary<T>,
                optional<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            T,
            vector<T, allocator<T>>,
            vector<T, allocator<T>>,
        >::new();
        self.inner.construct_move(inner);
        self.m().min_size = 0;
        self.m().max_size = optional_2::<usize>::from_nullopt_t(NULLOPT);
        self.m().validate_max_size = true;
        self.m().temporary_dict = ContainerDictionary::<T>::new();
        self.m().manual_dict = ContainerDictionary::<T>::new();
        self.m().manual_dict_provider = optional::<
            function<*mut vector<T, allocator<T>>>,
            __optional_move_base<
                function<*mut vector<T, allocator<T>>>,
                __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
            >,
        >::new();
        self.m().permanent_dict = ContainerDictionary::<T>::new();
        self.m().permanent_dict_candidate = optional::<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >::from_nullopt_t(NULLOPT);
    }
}

pub type ContainerOfImplBaseValue = ContainerOfImplBase<
    SequenceContainerOfImplValue,
    vector<Value, allocator<Value>>,
    Domain<Value>,
    list<CopyableAny, allocator<CopyableAny>>,
>;

impl<T: Copy>
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        vector<T, allocator<T>>,
        Domain<T>,
        list<CopyableAny, allocator<CopyableAny>>,
    >
{
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: NewCopy,
        Domain<T>: Assign<(), (), (), (), (), (), (), (), (), ()>,
    {
        *self
            .p()
            .cast::<DomainBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
                vector<T, allocator<T>>,
                list<CopyableAny, allocator<CopyableAny>>,
            >>()
            .m() = <DomainBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            vector<T, allocator<T>>,
            list<CopyableAny, allocator<CopyableAny>>,
        >>::new_copy(other.cast());
        self.inner.construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(other.inner.p());
        self.m().min_size = other.min_size;
        self.m().max_size = other.max_size;
        self.m().validate_max_size = other.validate_max_size;
        self.m().temporary_dict = other.temporary_dict;
        self.m().manual_dict = other.manual_dict;
        self.manual_dict_provider.construct_copy_optional(other.manual_dict_provider.p());
        self.m().permanent_dict = other.permanent_dict;
        self.m().permanent_dict_candidate = other.permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: NewMove,
        Domain<T>: Assign<(), (), (), (), (), (), (), (), (), ()>,
    {
        *self
            .p()
            .cast::<DomainBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
                vector<T, allocator<T>>,
                list<CopyableAny, allocator<CopyableAny>>,
            >>()
            .m() = <DomainBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            vector<T, allocator<T>>,
            list<CopyableAny, allocator<CopyableAny>>,
        >>::new_move(other.cast());
        self.inner.construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(other.inner.p());
        self.m().min_size = other.min_size;
        self.m().max_size = other.max_size;
        self.m().validate_max_size = other.validate_max_size;
        self.m().temporary_dict = other.temporary_dict;
        self.m().manual_dict = other.manual_dict;
        self.manual_dict_provider.construct_move(other.manual_dict_provider.p());
        self.m().permanent_dict = other.permanent_dict;
        self.m().permanent_dict_candidate = other.permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        Domain<T>: Destroy,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: functional::Destroy,
    {
        self.manual_dict_provider.destroy();
        <Domain<T> as Destroy>::destroy(&self.inner);
        <DomainBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            vector<T, allocator<T>>,
            list<CopyableAny, allocator<CopyableAny>>,
        >>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_with_inner(&self, inner: Ptr<Domain<T>>)
    where
        DomainModel<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            vector<T, allocator<T>>,
        >: rt::Destroy
            + domain_base::Construct<
                SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            >,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: New,
        Domain<T>: Assign<(), (), (), (), (), (), (), (), (), ()>,
    {
        *self
            .p()
            .cast::<DomainBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
                vector<T, allocator<T>>,
                list<CopyableAny, allocator<CopyableAny>>,
            >>()
            .m() = <DomainBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            vector<T, allocator<T>>,
            list<CopyableAny, allocator<CopyableAny>>,
        >>::new();
        self.inner.construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(inner);
        self.m().min_size = 0;
        self.m().max_size = optional_2::<usize>::from_nullopt_t(NULLOPT);
        self.m().validate_max_size = true;
        self.m().temporary_dict = false;
        self.m().manual_dict = false;
        self.m().manual_dict_provider = optional::<
            function<*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
            __optional_move_base<
                function<*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
                __optional_destruct_base<
                    function<*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
                >,
            >,
        >::new();
        self.m().permanent_dict = false;
        self.m().permanent_dict_candidate = optional_2::<bool>::from_nullopt_t(NULLOPT);
    }

    #[inline]
    pub unsafe fn get_value(
        &self,
        ret: Ptr<vector<T, allocator<T>>>,
        value: Ptr<list<CopyableAny, allocator<CopyableAny>>>,
    ) where
        vector<T, allocator<T>>: rt::Destroy + Emplace<T, T>,
        T: rt::Destroy,
        Domain<T>: GetValue<T>,
    {
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        let begin = value.begin();
        let end = value.end();
        while ne_list_const_iterator(begin, end) {
            {
                let v = begin.deref();
                let a = __wrap_iter::from_ptr(ret.end_mut());
                rt::object!(T, t => <Domain<T> as GetValue<T>>::get_value(&self.inner, t, v));
                ret.insert(a, t);
            }
            begin.inc();
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_value(&self, ret: Ptr<OptionalCopyableAnyList>, value: Ptr<vector<T, allocator<T>>>)
    where
        Domain<T>: FromValue<T, (), (), (), (), ()>,
    {
        rt::object!(copus_value = list::<CopyableAny, allocator<CopyableAny>>::construct());
        for elem in rt::each(value.begin().__i, value.end().__i) {
            rt::object!(OptionalCopyableAny, mut inner_value => <Domain<T> as FromValue<T, (), (), (), (), ()>>::from_value(&self.inner, inner_value.p(), elem));
            if !inner_value.to_bool() {
                *ret.m() = OptionalCopyableAnyList::from_nullopt_t(NULLOPT);
                return;
            }
            copus_value.push_back(inner_value.deref_move());
        }
        ret.construct_from_value(copus_value);
    }

    #[inline]
    pub unsafe fn parse_corpus(&self, ret: Ptr<OptionalCopyableAnyList>, obj: Ptr<IRObject>)
    where
        Domain<T>: ParseCorpus,
    {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        let subs = obj.subs();
        if !subs.to_bool_2() {
            *ret.m() = OptionalCopyableAnyList::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(res = list::<CopyableAny, allocator<CopyableAny>>::construct());
        let range = subs.deref_mut();
        for elem in rt::each(range.begin(), range.end()) {
            rt::object!(OptionalCopyableAny, mut parsed_elem => <Domain<T> as ParseCorpus>::parse_corpus(&self.inner, parsed_elem.p(), elem));
            if parsed_elem.to_bool() {
                res.insert(__list_const_iterator::from___list_iterator(res.end_mut()), parsed_elem.deref_mut());
            } else {
                *ret.m() = OptionalCopyableAnyList::from_nullopt_t(NULLOPT);
                return;
            }
        }
        ret.construct_from_value(res);
    }

    #[inline]
    pub unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<list<CopyableAny, allocator<CopyableAny>>>)
    where
        Domain<T>: SerializeCorpus,
    {
        *ret.m() = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = ret.mutable_subs();
        let begin = v.begin();
        let end = v.end();
        while ne_list_const_iterator(begin, end) {
            {
                let elem = begin.deref();
                rt::object!(IRObject, t => <Domain<T> as SerializeCorpus>::serialize_corpus(&self.inner, t, elem));
                subs.push_back_move_2(t);
            }
            begin.inc();
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        &self,
        ret: Ptr<Status>,
        corpus_value: Ptr<list<CopyableAny, allocator<CopyableAny>>>,
    ) where
        Domain<T>: ValidateCorpusValueCopyableAnyCopyableAny<(), (), (), (), ()>,
    {
        // Check size.
        if corpus_value.size() < self.min_size() {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = AlphaNum::new(c"Invalid size: ".p());
                t.construct_from_usize(corpus_value.size());
                let mut t_4 = AlphaNum::new(c". Min size: ".p());
                t_2.construct_from_usize(self.min_size());
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(t_5.p().raw(), t_3.p().raw(), t.raw(), t_4.p().raw(), t_2.raw());
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".p(),
                    ),
                );
            }
            return;
        }
        if self.validate_max_size() && corpus_value.size() > self.max_size() {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = AlphaNum::new(c"Invalid size: ".p());
                t.construct_from_usize(corpus_value.size());
                let mut t_4 = AlphaNum::new(c". Max size: ".p());
                t_2.construct_from_usize(self.max_size());
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(t_5.p().raw(), t_3.p().raw(), t.raw(), t_4.p().raw(), t_2.raw());
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".p(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let begin = corpus_value.begin();
        let end = corpus_value.end();
        while ne_list_const_iterator(begin, end) {
            {
                let elem = begin.deref();
                rt::object!(Status, mut s => <Domain<T> as ValidateCorpusValueCopyableAnyCopyableAny<(), (), (), (), ()>>::validate_corpus_value(&self.inner, s.p(), elem));
                if !s.ok() {
                    {
                        rt::local!(t, AlphaNum);
                        let mut t_2 = AlphaNum::new(c"Invalid value in container at index ".p());
                        t.construct(i);
                        rt::temp!(t_3, string);
                        str_cat(t_3.p().raw(), t_2.p().raw(), t.raw());
                        prefix(ret, s.p(), t_3.live().to_basic_string_view());
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            begin.inc();
        }
        ok_status(ret);
    }
}

pub type ContainerOfImplBaseI32 = ContainerOfImplBase<
    SequenceContainerOfImplI32,
    vector<i32, allocator<i32>>,
    InRangeImpl<i32>,
    vector<i32, allocator<i32>>,
    ContainerDictionary<vector<i32, allocator<i32>>>,
    OptionalI32VectorDictionaryEntry,
>;

pub type ContainerOfImplBaseU8 = ContainerOfImplBase<
    SequenceContainerOfImplU8,
    vector<u8, allocator<u8>>,
    ArbitraryImpl<u8>,
    vector<u8, allocator<u8>>,
    ContainerDictionary<vector<u8, allocator<u8>>>,
    OptionalU8DictionaryEntry,
>;

pub type ContainerOfImplBaseArbitraryBytesClosureU8 = ContainerOfImplBase<
    SequenceContainerOfImplArbitraryBytesClosureU8,
    vector<u8, allocator<u8>>,
    MapImplI8,
    list<TupleI8, allocator<TupleI8>>,
>;

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            list<W, allocator<W>>,
        >,
        vector<T, allocator<T>>,
        MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
        list<W, allocator<W>>,
    >
{
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: NewMove,
        MapImpl<U, V, T, W, X, vector<T, allocator<T>>>: Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>,
    {
        *self
            .p()
            .cast::<DomainBase<
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
                    list<W, allocator<W>>,
                >,
                vector<T, allocator<T>>,
                list<W, allocator<W>>,
            >>()
            .m() = <DomainBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
                list<W, allocator<W>>,
            >,
            vector<T, allocator<T>>,
            list<W, allocator<W>>,
        >>::new_move(other.cast());
        <MapImpl<U, V, T, W, X, vector<T, allocator<T>>> as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>>::ctor(
            &self.inner,
            other.inner.p(),
        );
        self.m().min_size = other.min_size;
        self.m().max_size = other.max_size;
        self.m().validate_max_size = other.validate_max_size;
        self.m().temporary_dict = other.temporary_dict;
        self.m().manual_dict = other.manual_dict;
        self.manual_dict_provider.construct_move(other.manual_dict_provider.p());
        self.m().permanent_dict = other.permanent_dict;
        self.m().permanent_dict_candidate = other.permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        VectorConstructTransaction<
            list<W, allocator<W>>,
            allocator<list<W, allocator<W>>>,
            vector<list<W, allocator<W>>, allocator<list<W, allocator<W>>>>,
        >: rt::Destroy,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: NewCopy,
        MapImpl<U, V, T, W, X, vector<T, allocator<T>>>: ConstructCopyArbitraryFlagsClosure,
        __list_imp<W, allocator<W>>: CreateNode<W, W, Ptr<W>>,
    {
        *self
            .p()
            .cast::<DomainBase<
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
                    list<W, allocator<W>>,
                >,
                vector<T, allocator<T>>,
                list<W, allocator<W>>,
            >>()
            .m() = <DomainBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
                list<W, allocator<W>>,
            >,
            vector<T, allocator<T>>,
            list<W, allocator<W>>,
        >>::new_copy(other.cast());
        <MapImpl<U, V, T, W, X, vector<T, allocator<T>>> as ConstructCopyArbitraryFlagsClosure>::construct_copy(
            &self.inner,
            other.inner.p(),
        );
        self.m().min_size = other.min_size;
        self.m().max_size = other.max_size;
        self.m().validate_max_size = other.validate_max_size;
        self.m().temporary_dict = other.temporary_dict;
        self.m().manual_dict = other.manual_dict;
        self.manual_dict_provider.construct_copy_optional(other.manual_dict_provider.p());
        self.m().permanent_dict = other.permanent_dict;
        self.m().permanent_dict_candidate = other.permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        MapImpl<U, V, T, W, X, vector<T, allocator<T>>>: Destroy_4,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: functional::Destroy,
        __list_imp<W, allocator<W>>: DeleteNode<W, ()>,
    {
        self.manual_dict_provider.destroy();
        <MapImpl<U, V, T, W, X, vector<T, allocator<T>>> as Destroy_4>::destroy(&self.inner);
        <DomainBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
                list<W, allocator<W>>,
            >,
            vector<T, allocator<T>>,
            list<W, allocator<W>>,
        >>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_with_inner(&self, inner: Ptr<MapImpl<U, V, T, W, X, vector<T, allocator<T>>>>)
    where
        DomainModel<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
                list<W, allocator<W>>,
            >,
            vector<T, allocator<T>>,
        >: rt::Destroy
            + domain_base::Construct<
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
                    list<W, allocator<W>>,
                >,
            >,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: New,
        MapImpl<U, V, T, W, X, vector<T, allocator<T>>>: Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>,
    {
        *self
            .p()
            .cast::<DomainBase<
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
                    list<W, allocator<W>>,
                >,
                vector<T, allocator<T>>,
                list<W, allocator<W>>,
            >>()
            .m() = <DomainBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
                list<W, allocator<W>>,
            >,
            vector<T, allocator<T>>,
            list<W, allocator<W>>,
        >>::new();
        <MapImpl<U, V, T, W, X, vector<T, allocator<T>>> as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>>::ctor(
            &self.inner,
            inner,
        );
        self.m().min_size = 0;
        self.m().max_size = optional_2::<usize>::from_nullopt_t(NULLOPT);
        self.m().validate_max_size = true;
        self.m().temporary_dict = false;
        self.m().manual_dict = false;
        self.m().manual_dict_provider = optional::<
            function<*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
            __optional_move_base<
                function<*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
                __optional_destruct_base<
                    function<*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
                >,
            >,
        >::new();
        self.m().permanent_dict = false;
        self.m().permanent_dict_candidate = optional_2::<bool>::from_nullopt_t(NULLOPT);
    }

    #[inline]
    pub unsafe fn get_value(&self, ret: Ptr<vector<T, allocator<T>>>, value: Ptr<list<W, allocator<W>>>)
    where
        vector<T, allocator<T>>: rt::Destroy + Emplace<T, T>,
        MapImplGetValueClosure<MapImpl<U, V, T, W, X, vector<T, allocator<T>>>, W>: Call_4<T>,
    {
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        let begin = value.begin();
        let end = value.end();
        while ne_list_const_iterator(begin, end) {
            let v = begin.deref();
            ret.insert(__wrap_iter::from_ptr(ret.end_mut()), Ptr::to(&mut self.inner.get_value(v)));
            begin.inc();
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_value(
        &self,
        ret: Ptr<
            optional<
                list<W, allocator<W>>,
                __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
            >,
        >,
        value: Ptr<vector<T, allocator<T>>>,
    ) where
        list<W, allocator<W>>: rt::Destroy,
        optional<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>>: ToBool + Deref<W>,
        __list_imp<W, allocator<W>>: CreateNode<W, W, W>,
    {
        rt::object!(copus_value = list::<W, allocator<W>>::construct());
        for elem in rt::each(value.begin().__i, value.end().__i) {
            let inner_value = self.inner.from_value(elem);
            if !<optional<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>> as ToBool>::to_bool(&inner_value) {
                *ret.m() = optional::from_nullopt_t(NULLOPT);
                return;
            }
            copus_value.push_back(<optional<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>> as Deref<W>>::deref(
                &inner_value,
            ));
        }
        ret.construct_from_value(copus_value);
    }

    #[inline]
    pub unsafe fn parse_corpus(
        &self,
        ret: Ptr<
            optional<
                list<W, allocator<W>>,
                __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
            >,
        >,
        obj: Ptr<IRObject>,
    ) where
        list<W, allocator<W>>: rt::Destroy,
        ParseWithDomainTupleClosure<X>: Call_2<W>,
        optional<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>>: ToBool + aggregate_of_impl::Deref<W>,
        __list_imp<W, allocator<W>>: CreateNode<W, W, W>,
    {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        let subs = obj.subs();
        if !subs.to_bool_2() {
            *ret.m() = optional::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(res = list::<W, allocator<W>>::construct());
        let range = subs.deref_mut();
        for elem in rt::each(range.begin(), range.end()) {
            let parsed_elem = self.inner.parse_corpus(elem);
            if <optional<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>> as ToBool>::to_bool(&parsed_elem) {
                res.insert(__list_const_iterator::from___list_iterator(res.end_mut()), <optional<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>> as aggregate_of_impl::Deref<W>>::deref(&parsed_elem));
            } else {
                *ret.m() = optional::from_nullopt_t(NULLOPT);
                return;
            }
        }
        ret.construct_from_value(res);
    }

    #[inline]
    pub unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<list<W, allocator<W>>>)
    where
        Ptr<IRObject>: map_impl::SerializeWithDomainTuple<X, W>,
    {
        *ret.m() = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = ret.mutable_subs();
        let begin = v.begin();
        let end = v.end();
        while ne_list_const_iterator(begin, end) {
            {
                let elem = begin.deref();
                rt::object!(IRObject, t = self.inner.serialize_corpus(elem));
                subs.push_back_move_2(t);
            }
            begin.inc();
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<list<W, allocator<W>>>)
    where
        MapImpl<U, V, T, W, X, vector<T, allocator<T>>>: ValidateCorpusValue<W>,
    {
        // Check size.
        if corpus_value.size() < self.min_size() {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = AlphaNum::new(c"Invalid size: ".p());
                t.construct_from_usize(corpus_value.size());
                let mut t_4 = AlphaNum::new(c". Min size: ".p());
                t_2.construct_from_usize(self.min_size());
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(t_5.p().raw(), t_3.p().raw(), t.raw(), t_4.p().raw(), t_2.raw());
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".p(),
                    ),
                );
            }
            return;
        }
        if self.validate_max_size() && corpus_value.size() > self.max_size() {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = AlphaNum::new(c"Invalid size: ".p());
                t.construct_from_usize(corpus_value.size());
                let mut t_4 = AlphaNum::new(c". Max size: ".p());
                t_2.construct_from_usize(self.max_size());
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(t_5.p().raw(), t_3.p().raw(), t.raw(), t_4.p().raw(), t_2.raw());
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".p(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let begin = corpus_value.begin();
        let end = corpus_value.end();
        while ne_list_const_iterator(begin, end) {
            {
                let elem = begin.deref();
                rt::object!(Status, mut s => <MapImpl<U, V, T, W, X, vector<T, allocator<T>>> as ValidateCorpusValue<W>>::validate_corpus_value(&self.inner, s.p(), elem));
                if !s.ok() {
                    {
                        rt::local!(t, AlphaNum);
                        let mut t_2 = AlphaNum::new(c"Invalid value in container at index ".p());
                        t.construct(i);
                        rt::temp!(t_3, string);
                        str_cat(t_3.p().raw(), t_2.p().raw(), t.raw());
                        prefix(ret, s.p(), t_3.live().to_basic_string_view());
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            begin.inc();
        }
        ok_status(ret);
    }
}

pub type ContainerOfImplBaseArbitraryBytesClosureI8U8 = ContainerOfImplBase<
    SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl,
    vector<u8, allocator<u8>>,
    MapImplI8InRangeImpl,
    list<TupleI8Variant, allocator<TupleI8Variant>>,
>;

pub type ContainerOfImplBaseU16 = ContainerOfImplBase<
    SequenceContainerOfImplU16,
    vector<u16, allocator<u16>>,
    ArbitraryImpl<u16>,
    vector<u16, allocator<u16>>,
    ContainerDictionary<vector<u16, allocator<u16>>>,
    OptionalU16DictionaryEntry,
>;

pub type ContainerOfImplBaseArbitraryBytesClosureU16 = ContainerOfImplBase<
    SequenceContainerOfImplArbitraryBytesClosureU16,
    vector<u16, allocator<u16>>,
    MapImplI8_2,
    list<TupleI8, allocator<TupleI8>>,
>;

pub type ContainerOfImplBaseArbitraryBytesClosureI8U16 = ContainerOfImplBase<
    SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl,
    vector<u16, allocator<u16>>,
    MapImplI8InRangeImpl_2,
    list<TupleI8Variant, allocator<TupleI8Variant>>,
>;

pub type ContainerOfImplBaseDriverActionSpec = ContainerOfImplBase<
    SequenceContainerOfImplDriverActionSpec,
    vector<DriverActionSpec, allocator<DriverActionSpec>>,
    AggregateOfImplDriverActionKind,
    list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
>;

pub type ContainerOfImplBaseEdgeSpec = ContainerOfImplBase<
    SequenceContainerOfImplEdgeSpec,
    vector<EdgeSpec, allocator<EdgeSpec>>,
    AggregateOfImplU8,
    list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
>;

pub type ContainerOfImplBaseU8InRangeImpl = ContainerOfImplBase<
    SequenceContainerOfImplSourceModuleSpec,
    vector<SourceModuleSpec, allocator<SourceModuleSpec>>,
    AggregateOfImplU8InRangeImplSourceModuleSpec,
    list<TupleU8ListU8, allocator<TupleU8ListU8>>,
>;

impl ContainerOfImplBaseU8InRangeImpl {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseSourceModuleSpec>().m() = DomainBaseSourceModuleSpec::new_copy(other.cast());
        self.inner.construct_copy(other.inner.p());
        self.m().min_size = other.min_size;
        self.m().max_size = other.max_size;
        self.m().validate_max_size = other.validate_max_size;
        self.m().temporary_dict = other.temporary_dict;
        self.m().manual_dict = other.manual_dict;
        self.manual_dict_provider.construct_copy_optional(other.manual_dict_provider.p());
        self.m().permanent_dict = other.permanent_dict;
        self.m().permanent_dict_candidate = other.permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseSourceModuleSpec>().m() = DomainBaseSourceModuleSpec::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
        self.m().min_size = other.min_size;
        self.m().max_size = other.max_size;
        self.m().validate_max_size = other.validate_max_size;
        self.m().temporary_dict = other.temporary_dict;
        self.m().manual_dict = other.manual_dict;
        self.manual_dict_provider.construct_move(other.manual_dict_provider.p());
        self.m().permanent_dict = other.permanent_dict;
        self.m().permanent_dict_candidate = other.permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.manual_dict_provider.destroy();
        self.inner.destroy();
        DomainBaseSourceModuleSpec::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_with_inner(&self, inner: Ptr<AggregateOfImplU8InRangeImplSourceModuleSpec>) {
        *self.p().cast::<DomainBaseSourceModuleSpec>().m() = DomainBaseSourceModuleSpec::new();
        self.inner.construct_move(inner);
        self.m().min_size = 0;
        self.m().max_size = optional_2::<usize>::from_nullopt_t(NULLOPT);
        self.m().validate_max_size = true;
        self.m().temporary_dict = false;
        self.m().manual_dict = false;
        self.m().manual_dict_provider =
            optional::<function<*mut VectorSourceModuleSpec>, OptionalMoveBaseFnFunction_10>::new();
        self.m().permanent_dict = false;
        self.m().permanent_dict_candidate = optional_2::<bool>::from_nullopt_t(NULLOPT);
    }

    #[inline]
    pub unsafe fn get_value(
        &self,
        ret: Ptr<vector<SourceModuleSpec, allocator<SourceModuleSpec>>>,
        value: Ptr<list<TupleU8ListU8, allocator<TupleU8ListU8>>>,
    ) {
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        let begin = value.begin();
        let end = value.end();
        while ne_list_const_iterator(begin, end) {
            {
                let v = begin.deref();
                let a = __wrap_iter::from_ptr(ret.end_mut());
                rt::object!(SourceModuleSpec, t = self.inner.get_value(v));
                ret.insert(a, t);
            }
            begin.inc();
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_value(
        &self,
        ret: Ptr<OptionalU8ListTuple>,
        value: Ptr<vector<SourceModuleSpec, allocator<SourceModuleSpec>>>,
    ) {
        rt::object!(copus_value = list::<TupleU8ListU8, allocator<TupleU8ListU8>>::construct());
        for elem in rt::each(value.begin().__i, value.end().__i) {
            rt::object!(OptionalU8TupleList_2, mut inner_value = self.inner.from_value(elem));
            if !inner_value.to_bool_2() {
                *ret.m() = OptionalU8ListTuple::from_nullopt_t(NULLOPT);
                return;
            }
            copus_value.push_back(inner_value.deref_move_2());
        }
        ret.construct_from_value(copus_value);
    }

    #[inline]
    pub unsafe fn parse_corpus_source_module_spec(&self, ret: Ptr<OptionalU8ListTuple>, obj: Ptr<IRObject>) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        let subs = obj.subs();
        if !subs.to_bool_2() {
            *ret.m() = OptionalU8ListTuple::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(res = list::<TupleU8ListU8, allocator<TupleU8ListU8>>::construct());
        let range = subs.deref_mut();
        for elem in rt::each(range.begin(), range.end()) {
            rt::object!(OptionalU8TupleList_2, mut parsed_elem = self.inner.parse_corpus(elem));
            if parsed_elem.to_bool_2() {
                res.insert(__list_const_iterator::from___list_iterator(res.end_mut()), parsed_elem.deref_mut_2());
            } else {
                *ret.m() = OptionalU8ListTuple::from_nullopt_t(NULLOPT);
                return;
            }
        }
        ret.construct_from_value(res);
    }

    #[inline]
    pub unsafe fn serialize_corpus_source_module_spec(
        &self,
        ret: Ptr<IRObject>,
        v: Ptr<list<TupleU8ListU8, allocator<TupleU8ListU8>>>,
    ) {
        *ret.m() = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = ret.mutable_subs();
        let begin = v.begin();
        let end = v.end();
        while ne_list_const_iterator(begin, end) {
            {
                let elem = begin.deref();
                rt::object!(IRObject, t = self.inner.serialize_corpus(elem));
                subs.push_back_move_2(t);
            }
            begin.inc();
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        &self,
        ret: Ptr<Status>,
        corpus_value: Ptr<list<TupleU8ListU8, allocator<TupleU8ListU8>>>,
    ) {
        // Check size.
        if corpus_value.size() < self.min_size() {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = AlphaNum::new(c"Invalid size: ".p());
                t.construct_from_usize(corpus_value.size());
                let mut t_4 = AlphaNum::new(c". Min size: ".p());
                t_2.construct_from_usize(self.min_size());
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(t_5.p().raw(), t_3.p().raw(), t.raw(), t_4.p().raw(), t_2.raw());
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".p(),
                    ),
                );
            }
            return;
        }
        if self.validate_max_size() && corpus_value.size() > self.max_size() {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = AlphaNum::new(c"Invalid size: ".p());
                t.construct_from_usize(corpus_value.size());
                let mut t_4 = AlphaNum::new(c". Max size: ".p());
                t_2.construct_from_usize(self.max_size());
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(t_5.p().raw(), t_3.p().raw(), t.raw(), t_4.p().raw(), t_2.raw());
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".p(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let begin = corpus_value.begin();
        let end = corpus_value.end();
        while ne_list_const_iterator(begin, end) {
            {
                let elem = begin.deref();
                rt::object!(Status, mut s = self.inner.validate_corpus_value(elem));
                if !s.ok() {
                    {
                        rt::local!(t, AlphaNum);
                        let mut t_2 = AlphaNum::new(c"Invalid value in container at index ".p());
                        t.construct(i);
                        rt::temp!(t_3, string);
                        str_cat(t_3.p().raw(), t_2.p().raw(), t.raw());
                        prefix(ret, s.p(), t_3.live().to_basic_string_view());
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            begin.inc();
        }
        ok_status(ret);
    }
}

pub type ContainerOfImplBaseOpKind = ContainerOfImplBase<
    SequenceContainerOfImplStmtSpec,
    vector<StmtSpec, allocator<StmtSpec>>,
    AggregateOfImplOpKind,
    ListElementOfImplCorpusType,
>;

impl ContainerOfImplBaseOpKind {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseStmtSpecVector>().m() = DomainBaseStmtSpecVector::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
        self.m().min_size = other.min_size;
        self.m().max_size = other.max_size;
        self.m().validate_max_size = other.validate_max_size;
        self.m().temporary_dict = other.temporary_dict;
        self.m().manual_dict = other.manual_dict;
        self.manual_dict_provider.construct_move(other.manual_dict_provider.p());
        self.m().permanent_dict = other.permanent_dict;
        self.m().permanent_dict_candidate = other.permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseStmtSpecVector>().m() = DomainBaseStmtSpecVector::new_copy(other.cast());
        self.inner.construct_copy(other.inner.p());
        self.m().min_size = other.min_size;
        self.m().max_size = other.max_size;
        self.m().validate_max_size = other.validate_max_size;
        self.m().temporary_dict = other.temporary_dict;
        self.m().manual_dict = other.manual_dict;
        self.manual_dict_provider.construct_copy_optional(other.manual_dict_provider.p());
        self.m().permanent_dict = other.permanent_dict;
        self.m().permanent_dict_candidate = other.permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.manual_dict_provider.destroy();
        self.inner.destroy_2();
        DomainBaseStmtSpecVector::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_with_inner(&self, inner: Ptr<AggregateOfImplOpKind>) {
        *self.p().cast::<DomainBaseStmtSpecVector>().m() = DomainBaseStmtSpecVector::new();
        self.inner.construct_move(inner);
        self.m().min_size = 0;
        self.m().max_size = optional_2::<usize>::from_nullopt_t(NULLOPT);
        self.m().validate_max_size = true;
        self.m().temporary_dict = false;
        self.m().manual_dict = false;
        self.m().manual_dict_provider = optional::<function<*mut VectorStmtSpec>, OptionalMoveBaseFnFunction_11>::new();
        self.m().permanent_dict = false;
        self.m().permanent_dict_candidate = optional_2::<bool>::from_nullopt_t(NULLOPT);
    }

    #[inline]
    pub unsafe fn get_value(
        &self,
        ret: Ptr<vector<StmtSpec, allocator<StmtSpec>>>,
        value: Ptr<ListElementOfImplCorpusType>,
    ) {
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        let begin = value.begin();
        let end = value.end();
        while ne_list_const_iterator(begin, end) {
            let v = begin.deref();
            ret.insert(__wrap_iter::from_ptr(ret.end_mut()), Ptr::to(&mut self.inner.get_value(v)));
            begin.inc();
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_value(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeListElementOfImplCorpusType>,
        value: Ptr<vector<StmtSpec, allocator<StmtSpec>>>,
    ) {
        rt::object!(copus_value = ListElementOfImplCorpusType::construct());
        for elem in rt::each(value.begin().__i, value.end().__i) {
            let inner_value = self.inner.from_value_stmt_spec(elem);
            if !inner_value.to_bool() {
                *ret.m() = OptionalElementOfImplCorpusTypeListElementOfImplCorpusType::from_nullopt_t(NULLOPT);
                return;
            }
            copus_value.push_back(inner_value.deref_move());
        }
        ret.construct_from_value(copus_value);
    }

    #[inline]
    pub unsafe fn parse_corpus_stmt_spec(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeListElementOfImplCorpusType>,
        obj: Ptr<IRObject>,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        let subs = obj.subs();
        if !subs.to_bool_2() {
            *ret.m() = OptionalElementOfImplCorpusTypeListElementOfImplCorpusType::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(res = ListElementOfImplCorpusType::construct());
        let range = subs.deref_mut();
        for elem in rt::each(range.begin(), range.end()) {
            let parsed_elem = self.inner.parse_corpus_stmt_spec(elem);
            if parsed_elem.to_bool() {
                res.insert(
                    ListConstIteratorElementOfImplCorpusType::from___list_iterator(res.end_mut()),
                    parsed_elem.deref_mut_2(),
                );
            } else {
                *ret.m() = OptionalElementOfImplCorpusTypeListElementOfImplCorpusType::from_nullopt_t(NULLOPT);
                return;
            }
        }
        ret.construct_from_value(res);
    }

    #[inline]
    pub unsafe fn serialize_corpus_stmt_spec(&self, ret: Ptr<IRObject>, v: Ptr<ListElementOfImplCorpusType>) {
        *ret.m() = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = ret.mutable_subs();
        let begin = v.begin();
        let end = v.end();
        while ne_list_const_iterator(begin, end) {
            {
                let elem = begin.deref();
                rt::object!(IRObject, t = self.inner.serialize_corpus(elem));
                subs.push_back_move_2(t);
            }
            begin.inc();
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<ListElementOfImplCorpusType>) {
        // Check size.
        if corpus_value.size() < self.min_size() {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = AlphaNum::new(c"Invalid size: ".p());
                t.construct_from_usize(corpus_value.size());
                let mut t_4 = AlphaNum::new(c". Min size: ".p());
                t_2.construct_from_usize(self.min_size());
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(t_5.p().raw(), t_3.p().raw(), t.raw(), t_4.p().raw(), t_2.raw());
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".p(),
                    ),
                );
            }
            return;
        }
        if self.validate_max_size() && corpus_value.size() > self.max_size() {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = AlphaNum::new(c"Invalid size: ".p());
                t.construct_from_usize(corpus_value.size());
                let mut t_4 = AlphaNum::new(c". Max size: ".p());
                t_2.construct_from_usize(self.max_size());
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(t_5.p().raw(), t_3.p().raw(), t.raw(), t_4.p().raw(), t_2.raw());
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".p(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let begin = corpus_value.begin();
        let end = corpus_value.end();
        while ne_list_const_iterator(begin, end) {
            {
                let elem = begin.deref();
                rt::object!(Status, mut s = self.inner.validate_corpus_value(elem));
                if !s.ok() {
                    {
                        rt::local!(t, AlphaNum);
                        let mut t_2 = AlphaNum::new(c"Invalid value in container at index ".p());
                        t.construct(i);
                        rt::temp!(t_3, string);
                        str_cat(t_3.p().raw(), t_2.p().raw(), t.raw());
                        prefix(ret, s.p(), t_3.live().to_basic_string_view());
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            begin.inc();
        }
        ok_status(ret);
    }
}

pub type ContainerOfImplBaseSyntheticModuleKind = ContainerOfImplBase<
    SequenceContainerOfImplSyntheticModuleKind,
    vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
    ElementOfImpl<SyntheticModuleKind>,
    list<ElementOfImplCorpusType, allocator<usize>>,
>;

impl ContainerOfImplBaseSyntheticModuleKind {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseSyntheticModuleKind>().m() = DomainBaseSyntheticModuleKind::new_move(other.cast());
        self.m().inner = ElementOfImpl::new_move(other.inner.p());
        self.m().min_size = other.min_size;
        self.m().max_size = other.max_size;
        self.m().validate_max_size = other.validate_max_size;
        self.m().temporary_dict = other.temporary_dict;
        self.m().manual_dict = other.manual_dict;
        self.manual_dict_provider.construct_move(other.manual_dict_provider.p());
        self.m().permanent_dict = other.permanent_dict;
        self.m().permanent_dict_candidate = other.permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseSyntheticModuleKind>().m() = DomainBaseSyntheticModuleKind::new_copy(other.cast());
        self.m().inner = ElementOfImpl::new_copy(other.inner.p());
        self.m().min_size = other.min_size;
        self.m().max_size = other.max_size;
        self.m().validate_max_size = other.validate_max_size;
        self.m().temporary_dict = other.temporary_dict;
        self.m().manual_dict = other.manual_dict;
        self.manual_dict_provider.construct_copy_optional(other.manual_dict_provider.p());
        self.m().permanent_dict = other.permanent_dict;
        self.m().permanent_dict_candidate = other.permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.manual_dict_provider.destroy();
        self.inner.destroy();
        DomainBaseSyntheticModuleKind::destroy_synthetic_module_kind(self);
    }

    #[inline]
    pub unsafe fn construct_with_inner(&self, inner: Ptr<ElementOfImpl<SyntheticModuleKind>>) {
        *self.p().cast::<DomainBaseSyntheticModuleKind>().m() = DomainBaseSyntheticModuleKind::new();
        self.m().inner = ElementOfImpl::new_move(inner);
        self.m().min_size = 0;
        self.m().max_size = optional_2::<usize>::from_nullopt_t(NULLOPT);
        self.m().validate_max_size = true;
        self.m().temporary_dict = false;
        self.m().manual_dict = false;
        self.m().manual_dict_provider =
            optional::<function<*mut VectorSyntheticModuleKind>, OptionalMoveBaseFnFunction_12>::new();
        self.m().permanent_dict = false;
        self.m().permanent_dict_candidate = optional_2::<bool>::from_nullopt_t(NULLOPT);
    }

    #[inline]
    pub unsafe fn get_value(
        &self,
        ret: Ptr<vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>>,
        value: Ptr<list<ElementOfImplCorpusType, allocator<usize>>>,
    ) {
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        let begin = value.begin();
        let end = value.end();
        while ne_list_const_iterator(begin, end) {
            let v = begin.deref();
            ret.insert(__wrap_iter::from_ptr(ret.end_mut()), Ptr::to(&mut self.inner.get_value(*v)));
            begin.inc();
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_value(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeList>,
        value: Ptr<vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>>,
    ) {
        rt::object!(copus_value = list::<ElementOfImplCorpusType, allocator<usize>>::construct());
        for elem in rt::each(value.begin().__i, value.end().__i) {
            let inner_value = self.inner.from_value(*elem);
            if !inner_value.to_bool() {
                *ret.m() = OptionalElementOfImplCorpusTypeList::from_nullopt_t(NULLOPT);
                return;
            }
            copus_value.push_back(inner_value.deref_move());
        }
        ret.construct_from_value(copus_value);
    }

    #[inline]
    pub unsafe fn parse_corpus_synthetic_module_kind(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeList>,
        obj: Ptr<IRObject>,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        let subs = obj.subs();
        if !subs.to_bool_2() {
            *ret.m() = OptionalElementOfImplCorpusTypeList::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(res = list::<ElementOfImplCorpusType, allocator<usize>>::construct());
        let range = subs.deref_mut();
        for elem in rt::each(range.begin(), range.end()) {
            let parsed_elem = self.inner.parse_corpus(elem);
            if parsed_elem.to_bool() {
                res.insert(__list_const_iterator::from___list_iterator(res.end_mut()), parsed_elem.deref_mut());
            } else {
                *ret.m() = OptionalElementOfImplCorpusTypeList::from_nullopt_t(NULLOPT);
                return;
            }
        }
        ret.construct_from_value(res);
    }

    #[inline]
    pub unsafe fn serialize_corpus_synthetic_module_kind(
        &self,
        ret: Ptr<IRObject>,
        v: Ptr<list<ElementOfImplCorpusType, allocator<usize>>>,
    ) {
        *ret.m() = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = ret.mutable_subs();
        let begin = v.begin();
        let end = v.end();
        while ne_list_const_iterator(begin, end) {
            {
                let elem = begin.deref();
                rt::object!(IRObject, t = self.inner.serialize_corpus(*elem));
                subs.push_back_move_2(t);
            }
            begin.inc();
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        &self,
        ret: Ptr<Status>,
        corpus_value: Ptr<list<ElementOfImplCorpusType, allocator<usize>>>,
    ) {
        // Check size.
        if corpus_value.size() < self.min_size() {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = AlphaNum::new(c"Invalid size: ".p());
                t.construct_from_usize(corpus_value.size());
                let mut t_4 = AlphaNum::new(c". Min size: ".p());
                t_2.construct_from_usize(self.min_size());
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(t_5.p().raw(), t_3.p().raw(), t.raw(), t_4.p().raw(), t_2.raw());
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".p(),
                    ),
                );
            }
            return;
        }
        if self.validate_max_size() && corpus_value.size() > self.max_size() {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = AlphaNum::new(c"Invalid size: ".p());
                t.construct_from_usize(corpus_value.size());
                let mut t_4 = AlphaNum::new(c". Max size: ".p());
                t_2.construct_from_usize(self.max_size());
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(t_5.p().raw(), t_3.p().raw(), t.raw(), t_4.p().raw(), t_2.raw());
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".p(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let begin = corpus_value.begin();
        let end = corpus_value.end();
        while ne_list_const_iterator(begin, end) {
            {
                let elem = begin.deref();
                rt::object!(Status, mut s = self.inner.validate_corpus_value(*elem));
                if !s.ok() {
                    {
                        rt::local!(t, AlphaNum);
                        let mut t_2 = AlphaNum::new(c"Invalid value in container at index ".p());
                        t.construct(i);
                        rt::temp!(t_3, string);
                        str_cat(t_3.p().raw(), t_2.p().raw(), t.raw());
                        prefix(ret, s.p(), t_3.live().to_basic_string_view());
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            begin.inc();
        }
        ok_status(ret);
    }
}

pub type ContainerOfImplBaseFuzzBinopOp = ContainerOfImplBase<
    SequenceContainerOfImplFuzzBinopOp,
    vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
    Domain<FuzzBinopOp>,
    list<CopyableAny, allocator<CopyableAny>>,
>;

pub type ContainerOfImplBaseFieldType = ContainerOfImplBase<
    SequenceContainerOfImplFieldType,
    vector<FieldType, allocator<FieldType>>,
    AggregateOfImplConstructorOfClosure,
    list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
>;

pub type ContainerOfImplBaseModule = ContainerOfImplBase<
    SequenceContainerOfImplModule,
    vector<Module, allocator<Module>>,
    Domain<Module>,
    list<CopyableAny, allocator<CopyableAny>>,
>;

pub type ContainerOfImplBaseRecursionGroup = ContainerOfImplBase<
    SequenceContainerOfImplRecursionGroup,
    vector<RecursionGroup, allocator<RecursionGroup>>,
    OneOfImplRecursionGroup,
    list<VariantVariant, allocator<VariantVariant>>,
>;

impl ContainerOfImplBaseRecursionGroup {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseRecursionGroup>().m() = DomainBaseRecursionGroup::new_copy(other.cast());
        self.inner.construct_copy(other.inner.p());
        self.m().min_size = other.min_size;
        self.m().max_size = other.max_size;
        self.m().validate_max_size = other.validate_max_size;
        self.m().temporary_dict = other.temporary_dict;
        self.m().manual_dict = other.manual_dict;
        self.manual_dict_provider.construct_copy_optional(other.manual_dict_provider.p());
        self.m().permanent_dict = other.permanent_dict;
        self.m().permanent_dict_candidate = other.permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseRecursionGroup>().m() = DomainBaseRecursionGroup::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
        self.m().min_size = other.min_size;
        self.m().max_size = other.max_size;
        self.m().validate_max_size = other.validate_max_size;
        self.m().temporary_dict = other.temporary_dict;
        self.m().manual_dict = other.manual_dict;
        self.manual_dict_provider.construct_move(other.manual_dict_provider.p());
        self.m().permanent_dict = other.permanent_dict;
        self.m().permanent_dict_candidate = other.permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.manual_dict_provider.destroy();
        self.inner.destroy();
        DomainBaseRecursionGroup::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_with_inner(&self, inner: Ptr<OneOfImplRecursionGroup>) {
        *self.p().cast::<DomainBaseRecursionGroup>().m() = DomainBaseRecursionGroup::new();
        self.inner.construct_move(inner);
        self.m().min_size = 0;
        self.m().max_size = optional_2::<usize>::from_nullopt_t(NULLOPT);
        self.m().validate_max_size = true;
        self.m().temporary_dict = false;
        self.m().manual_dict = false;
        self.m().manual_dict_provider =
            optional::<function<*mut VectorRecursionGroup>, OptionalMoveBaseFnFunction_16>::new();
        self.m().permanent_dict = false;
        self.m().permanent_dict_candidate = optional_2::<bool>::from_nullopt_t(NULLOPT);
    }

    #[inline]
    pub unsafe fn get_value(
        &self,
        ret: Ptr<vector<RecursionGroup, allocator<RecursionGroup>>>,
        value: Ptr<list<VariantVariant, allocator<VariantVariant>>>,
    ) {
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        let begin = value.begin();
        let end = value.end();
        while ne_list_const_iterator(begin, end) {
            {
                let v = begin.deref();
                let a = __wrap_iter::from_ptr(ret.end_mut());
                rt::object!(RecursionGroup, t = self.inner.get_value(v));
                ret.insert(a, t);
            }
            begin.inc();
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_value(
        &self,
        ret: Ptr<OptionalTupleVariantList>,
        value: Ptr<vector<RecursionGroup, allocator<RecursionGroup>>>,
    ) {
        rt::object!(copus_value = list::<VariantVariant, allocator<VariantVariant>>::construct());
        for elem in rt::each(value.begin().__i, value.end().__i) {
            rt::object!(OptionalList, mut inner_value = self.inner.from_value(elem));
            if !inner_value.to_bool() {
                *ret.m() = OptionalTupleVariantList::from_nullopt_t(NULLOPT);
                return;
            }
            copus_value.push_back(inner_value.deref_move());
        }
        ret.construct_from_value(copus_value);
    }

    #[inline]
    pub unsafe fn parse_corpus_recursion_group(&self, ret: Ptr<OptionalTupleVariantList>, obj: Ptr<IRObject>) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        let subs = obj.subs();
        if !subs.to_bool_2() {
            *ret.m() = OptionalTupleVariantList::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(res = list::<VariantVariant, allocator<VariantVariant>>::construct());
        let range = subs.deref_mut();
        for elem in rt::each(range.begin(), range.end()) {
            rt::object!(OptionalList, mut parsed_elem = self.inner.parse_corpus(elem));
            if parsed_elem.to_bool() {
                res.insert(__list_const_iterator::from___list_iterator(res.end_mut()), parsed_elem.deref_mut());
            } else {
                *ret.m() = OptionalTupleVariantList::from_nullopt_t(NULLOPT);
                return;
            }
        }
        ret.construct_from_value(res);
    }

    #[inline]
    pub unsafe fn serialize_corpus_recursion_group(
        &self,
        ret: Ptr<IRObject>,
        v: Ptr<list<VariantVariant, allocator<VariantVariant>>>,
    ) {
        *ret.m() = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = ret.mutable_subs();
        let begin = v.begin();
        let end = v.end();
        while ne_list_const_iterator(begin, end) {
            {
                let elem = begin.deref();
                rt::object!(IRObject, t = self.inner.serialize_corpus(elem));
                subs.push_back_move_2(t);
            }
            begin.inc();
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        &self,
        ret: Ptr<Status>,
        corpus_value: Ptr<list<VariantVariant, allocator<VariantVariant>>>,
    ) {
        // Check size.
        if corpus_value.size() < self.min_size() {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = AlphaNum::new(c"Invalid size: ".p());
                t.construct_from_usize(corpus_value.size());
                let mut t_4 = AlphaNum::new(c". Min size: ".p());
                t_2.construct_from_usize(self.min_size());
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(t_5.p().raw(), t_3.p().raw(), t.raw(), t_4.p().raw(), t_2.raw());
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".p(),
                    ),
                );
            }
            return;
        }
        if self.validate_max_size() && corpus_value.size() > self.max_size() {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = AlphaNum::new(c"Invalid size: ".p());
                t.construct_from_usize(corpus_value.size());
                let mut t_4 = AlphaNum::new(c". Max size: ".p());
                t_2.construct_from_usize(self.max_size());
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(t_5.p().raw(), t_3.p().raw(), t.raw(), t_4.p().raw(), t_2.raw());
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".p(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let begin = corpus_value.begin();
        let end = corpus_value.end();
        while ne_list_const_iterator(begin, end) {
            {
                let elem = begin.deref();
                rt::object!(Status, mut s = self.inner.validate_corpus_value(elem));
                if !s.ok() {
                    {
                        rt::local!(t, AlphaNum);
                        let mut t_2 = AlphaNum::new(c"Invalid value in container at index ".p());
                        t.construct(i);
                        rt::temp!(t_3, string);
                        str_cat(t_3.p().raw(), t_2.p().raw(), t.raw());
                        prefix(ret, s.p(), t_3.live().to_basic_string_view());
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            begin.inc();
        }
        ok_status(ret);
    }
}

pub type ContainerOfImplBaseSubType = ContainerOfImplBase<
    SequenceContainerOfImplConstructorOfClosureSubType,
    vector<SubType, allocator<SubType>>,
    MapImplBoolArbitraryImpl,
    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
>;

impl ContainerOfImplBaseSubType {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseSubType>().m() = DomainBaseSubType::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
        self.m().min_size = other.min_size;
        self.m().max_size = other.max_size;
        self.m().validate_max_size = other.validate_max_size;
        self.m().temporary_dict = other.temporary_dict;
        self.m().manual_dict = other.manual_dict;
        self.manual_dict_provider.construct_move(other.manual_dict_provider.p());
        self.m().permanent_dict = other.permanent_dict;
        self.m().permanent_dict_candidate = other.permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseSubType>().m() = DomainBaseSubType::new_copy(other.cast());
        self.inner.construct_copy(other.inner.p());
        self.m().min_size = other.min_size;
        self.m().max_size = other.max_size;
        self.m().validate_max_size = other.validate_max_size;
        self.m().temporary_dict = other.temporary_dict;
        self.m().manual_dict = other.manual_dict;
        self.manual_dict_provider.construct_copy_optional(other.manual_dict_provider.p());
        self.m().permanent_dict = other.permanent_dict;
        self.m().permanent_dict_candidate = other.permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.manual_dict_provider.destroy();
        self.inner.destroy_constructor_of_closure();
        DomainBaseSubType::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_with_inner(&self, inner: Ptr<MapImplBoolArbitraryImpl>) {
        *self.p().cast::<DomainBaseSubType>().m() = DomainBaseSubType::new();
        self.inner.construct_move(inner);
        self.m().min_size = 0;
        self.m().max_size = optional_2::<usize>::from_nullopt_t(NULLOPT);
        self.m().validate_max_size = true;
        self.m().temporary_dict = false;
        self.m().manual_dict = false;
        self.m().manual_dict_provider = optional::<function<*mut VectorSubType>, OptionalMoveBaseFnFunction_17>::new();
        self.m().permanent_dict = false;
        self.m().permanent_dict_candidate = optional_2::<bool>::from_nullopt_t(NULLOPT);
    }

    /// These are specific for containers only. They are not part of the common
    /// Domain API.
    #[inline]
    pub unsafe fn with_size(&self, s: usize) -> Ptr<SequenceContainerOfImplConstructorOfClosureSubType> {
        self.m().min_size = s;
        self.m().max_size = optional_2::from_value_2(self.min_size);
        self.self_()
    }

    #[inline]
    pub unsafe fn get_value(
        &self,
        ret: Ptr<vector<SubType, allocator<SubType>>>,
        value: Ptr<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>,
    ) {
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        let begin = value.begin();
        let end = value.end();
        while ne_list_const_iterator(begin, end) {
            {
                let v = begin.deref();
                let a = __wrap_iter::from_ptr(ret.end_mut());
                rt::object!(SubType, t = self.inner.get_value_constructor_of_closure(v));
                ret.insert(a, t);
            }
            begin.inc();
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_value(&self, ret: Ptr<OptionalVariantTuple>, value: Ptr<vector<SubType, allocator<SubType>>>) {
        rt::object!(
            copus_value = list::<
                TupleElementOfImplCorpusTypeVariantList,
                allocator<TupleElementOfImplCorpusTypeVariantList>,
            >::construct()
        );
        for elem in rt::each(value.begin().__i, value.end().__i) {
            rt::object!(OptionalTupleVariantList_2, inner_value = self.inner.from_value_constructor_of_closure(elem));
            if !inner_value.to_bool_2() {
                *ret.m() = OptionalVariantTuple::from_nullopt_t(NULLOPT);
                return;
            }
            copus_value.push_back((*inner_value).deref_move_2());
        }
        ret.construct_from_value(copus_value);
    }

    #[inline]
    pub unsafe fn parse_corpus_sub_type(&self, ret: Ptr<OptionalVariantTuple>, obj: Ptr<IRObject>) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        let subs = obj.subs();
        if !subs.to_bool_2() {
            *ret.m() = OptionalVariantTuple::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(res = list::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::construct());
        let range = subs.deref_mut();
        for elem in rt::each(range.begin(), range.end()) {
            rt::object!(OptionalTupleVariantList_2, parsed_elem = self.inner.parse_corpus_constructor_of_closure(elem));
            if parsed_elem.to_bool_2() {
                res.insert(__list_const_iterator::from___list_iterator(res.end_mut()), (*parsed_elem).deref_mut_2());
            } else {
                *ret.m() = OptionalVariantTuple::from_nullopt_t(NULLOPT);
                return;
            }
        }
        ret.construct_from_value(res);
    }

    #[inline]
    pub unsafe fn serialize_corpus_sub_type(
        &self,
        ret: Ptr<IRObject>,
        v: Ptr<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>,
    ) {
        *ret.m() = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = ret.mutable_subs();
        let begin = v.begin();
        let end = v.end();
        while ne_list_const_iterator(begin, end) {
            {
                let elem = begin.deref();
                rt::object!(IRObject, t = self.inner.serialize_corpus(elem));
                subs.push_back_move_2(t);
            }
            begin.inc();
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        &self,
        ret: Ptr<Status>,
        corpus_value: Ptr<
            list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
        >,
    ) {
        // Check size.
        if corpus_value.size() < self.min_size() {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = AlphaNum::new(c"Invalid size: ".p());
                t.construct_from_usize(corpus_value.size());
                let mut t_4 = AlphaNum::new(c". Min size: ".p());
                t_2.construct_from_usize(self.min_size());
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(t_5.p().raw(), t_3.p().raw(), t.raw(), t_4.p().raw(), t_2.raw());
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".p(),
                    ),
                );
            }
            return;
        }
        if self.validate_max_size() && corpus_value.size() > self.max_size() {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = AlphaNum::new(c"Invalid size: ".p());
                t.construct_from_usize(corpus_value.size());
                let mut t_4 = AlphaNum::new(c". Max size: ".p());
                t_2.construct_from_usize(self.max_size());
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(t_5.p().raw(), t_3.p().raw(), t.raw(), t_4.p().raw(), t_2.raw());
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".p(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let begin = corpus_value.begin();
        let end = corpus_value.end();
        while ne_list_const_iterator(begin, end) {
            {
                let elem = begin.deref();
                rt::object!(Status, mut s = self.inner.validate_corpus_value(elem));
                if !s.ok() {
                    {
                        rt::local!(t, AlphaNum);
                        let mut t_2 = AlphaNum::new(c"Invalid value in container at index ".p());
                        t.construct(i);
                        rt::temp!(t_3, string);
                        str_cat(t_3.p().raw(), t_2.p().raw(), t.raw());
                        prefix(ret, s.p(), t_3.live().to_basic_string_view());
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            begin.inc();
        }
        ok_status(ret);
    }
}

pub type ContainerOfImplBaseConstructorOfClosure = ContainerOfImplBase<
    SequenceContainerOfImplConstructorOfClosureValType,
    vector<ValType, allocator<ValType>>,
    MapImplNumTypeVariant,
    list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
>;

pub trait Destroy: Sized {
    unsafe fn destroy(&self);
}

pub trait Destroy_4: Sized {
    unsafe fn destroy(&self);
}

pub trait ConstructCopyArbitraryFlagsClosure: Sized {
    unsafe fn construct_copy(&self, other: Ptr<Self>);
}

impl<Derived: Copy, T: Copy, U: Copy, const N: i32, V: Copy, W: Copy, X: Copy, Y: Copy> ConstructMove
    for ContainerOfImplBase<Derived, T, AggregateOfImpl<U, N, V, W, X, Y>, list<X, allocator<X>>>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    AggregateOfImpl<U, N, V, W, X, Y>: Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct_move(
        &self,
        other: Ptr<ContainerOfImplBase<Derived, T, AggregateOfImpl<U, N, V, W, X, Y>, list<X, allocator<X>>>>,
    ) {
        <ContainerOfImplBase<Derived, T, AggregateOfImpl<U, N, V, W, X, Y>, list<X, allocator<X>>>>::construct_move(
            self, other,
        )
    }
}

impl<Derived: Copy, T: Copy, U: Copy, const N: i32, V: Copy, W: Copy, X: Copy, Y: Copy> ConstructCopy
    for ContainerOfImplBase<Derived, T, AggregateOfImpl<U, N, V, W, X, Y>, list<X, allocator<X>>>
where
    VectorConstructTransaction<
        list<X, allocator<X>>,
        allocator<list<X, allocator<X>>>,
        vector<list<X, allocator<X>>, allocator<list<X, allocator<X>>>>,
    >: rt::Destroy,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    AggregateOfImpl<U, N, V, W, X, Y>: ConstructCopyString,
    __list_imp<X, allocator<X>>: CreateNode<X, X, Ptr<X>>,
{
    #[inline(always)]
    unsafe fn construct_copy(
        &self,
        other: Ptr<ContainerOfImplBase<Derived, T, AggregateOfImpl<U, N, V, W, X, Y>, list<X, allocator<X>>>>,
    ) {
        <ContainerOfImplBase<Derived, T, AggregateOfImpl<U, N, V, W, X, Y>, list<X, allocator<X>>>>::construct_copy(
            self, other,
        )
    }
}

impl<Derived: Copy, T: Copy, U: Copy, const N: i32, V: Copy, W: Copy, X: Copy, Y: Copy> Destroy_2
    for ContainerOfImplBase<Derived, T, AggregateOfImpl<U, N, V, W, X, Y>, list<X, allocator<X>>>
where
    AggregateOfImpl<U, N, V, W, X, Y>: Destroy_3,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    __list_imp<X, allocator<X>>: DeleteNode<X, ()>,
{
    #[inline(always)]
    unsafe fn destroy(&self) {
        <ContainerOfImplBase<Derived, T, AggregateOfImpl<U, N, V, W, X, Y>, list<X, allocator<X>>>>::destroy(self)
    }
}

rt::forward!(ContainerOfImplBaseI32Allocator as ConstructMove: construct_move(&self, other: Ptr<ContainerOfImplBaseI32Allocator>) = Self::construct_move);
rt::forward!(ContainerOfImplBaseI32Allocator as ConstructCopy: construct_copy(&self, other: Ptr<ContainerOfImplBaseI32Allocator>) = Self::construct_copy);
rt::forward!(ContainerOfImplBaseI32Allocator as Destroy_2: destroy(&self) = Self::destroy);

impl<T: Copy, U: Copy> ConstructMove
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            T,
            ArbitraryImpl<U>,
            T,
            ContainerDictionary<T>,
            optional<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
        ArbitraryImpl<U>,
        T,
        ContainerDictionary<T>,
        optional<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: NewMove,
    T: NewWithZone<Ptr<T>, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn construct_move(
        &self,
        other: Ptr<
            ContainerOfImplBase<
                SequenceContainerOfImpl<
                    T,
                    ArbitraryImpl<U>,
                    T,
                    ContainerDictionary<T>,
                    optional<
                        DictionaryEntry<T>,
                        __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                    >,
                >,
                T,
                ArbitraryImpl<U>,
                T,
                ContainerDictionary<T>,
                optional<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
        >,
    ) {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                T,
                ArbitraryImpl<U>,
                T,
                ContainerDictionary<T>,
                optional<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            ArbitraryImpl<U>,
            T,
            ContainerDictionary<T>,
            optional<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >::construct_move(self, other)
    }
}

impl<T: Copy, U: Copy> ConstructCopy
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            T,
            ArbitraryImpl<U>,
            T,
            ContainerDictionary<T>,
            optional<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
        ArbitraryImpl<U>,
        T,
        ContainerDictionary<T>,
        optional<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    VectorConstructTransaction<U, allocator<U>, vector<U, allocator<U>>>: rt::Destroy,
    VectorConstructTransaction<
        DictionaryEntry<T>,
        allocator<DictionaryEntry<T>>,
        vector<DictionaryEntry<T>, allocator<DictionaryEntry<T>>>,
    >: rt::Destroy,
    Ptr<T>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<T>, 0, 0, false>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: NewCopy,
    DictionaryEntry<T>: NewWithZone<Ptr<DictionaryEntry<T>>, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn construct_copy(
        &self,
        other: Ptr<
            ContainerOfImplBase<
                SequenceContainerOfImpl<
                    T,
                    ArbitraryImpl<U>,
                    T,
                    ContainerDictionary<T>,
                    optional<
                        DictionaryEntry<T>,
                        __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                    >,
                >,
                T,
                ArbitraryImpl<U>,
                T,
                ContainerDictionary<T>,
                optional<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
        >,
    ) {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                T,
                ArbitraryImpl<U>,
                T,
                ContainerDictionary<T>,
                optional<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            ArbitraryImpl<U>,
            T,
            ContainerDictionary<T>,
            optional<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >::construct_copy(self, other)
    }
}

impl<T: Copy, U: Copy> Destroy_2
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            T,
            ArbitraryImpl<U>,
            T,
            ContainerDictionary<T>,
            optional<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
        ArbitraryImpl<U>,
        T,
        ContainerDictionary<T>,
        optional<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
where
    __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: functional::Destroy,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    DictionaryEntry<T>: memory::Destroy_2,
    Ptr<T>: DestroyAt<()>,
{
    #[inline(always)]
    unsafe fn destroy(&self) {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                T,
                ArbitraryImpl<U>,
                T,
                ContainerDictionary<T>,
                optional<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            ArbitraryImpl<U>,
            T,
            ContainerDictionary<T>,
            optional<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >::destroy(self)
    }
}

impl<T: Copy, U: Copy> ConstructCopy
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            T,
            InRangeImpl<U>,
            T,
            ContainerDictionary<T>,
            optional<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
        InRangeImpl<U>,
        T,
        ContainerDictionary<T>,
        optional<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    VectorConstructTransaction<U, allocator<U>, vector<U, allocator<U>>>: rt::Destroy,
    VectorConstructTransaction<
        DictionaryEntry<T>,
        allocator<DictionaryEntry<T>>,
        vector<DictionaryEntry<T>, allocator<DictionaryEntry<T>>>,
    >: rt::Destroy,
    Ptr<T>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<T>, 0, 0, false>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: NewCopy,
    DictionaryEntry<T>: NewWithZone<Ptr<DictionaryEntry<T>>, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn construct_copy(
        &self,
        other: Ptr<
            ContainerOfImplBase<
                SequenceContainerOfImpl<
                    T,
                    InRangeImpl<U>,
                    T,
                    ContainerDictionary<T>,
                    optional<
                        DictionaryEntry<T>,
                        __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                    >,
                >,
                T,
                InRangeImpl<U>,
                T,
                ContainerDictionary<T>,
                optional<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
        >,
    ) {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                T,
                InRangeImpl<U>,
                T,
                ContainerDictionary<T>,
                optional<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            InRangeImpl<U>,
            T,
            ContainerDictionary<T>,
            optional<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >::construct_copy(self, other)
    }
}

impl<T: Copy, U: Copy> ConstructMove
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            T,
            InRangeImpl<U>,
            T,
            ContainerDictionary<T>,
            optional<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
        InRangeImpl<U>,
        T,
        ContainerDictionary<T>,
        optional<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: NewMove,
    T: NewWithZone<Ptr<T>, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn construct_move(
        &self,
        other: Ptr<
            ContainerOfImplBase<
                SequenceContainerOfImpl<
                    T,
                    InRangeImpl<U>,
                    T,
                    ContainerDictionary<T>,
                    optional<
                        DictionaryEntry<T>,
                        __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                    >,
                >,
                T,
                InRangeImpl<U>,
                T,
                ContainerDictionary<T>,
                optional<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
        >,
    ) {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                T,
                InRangeImpl<U>,
                T,
                ContainerDictionary<T>,
                optional<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            InRangeImpl<U>,
            T,
            ContainerDictionary<T>,
            optional<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >::construct_move(self, other)
    }
}

impl<T: Copy, U: Copy> Destroy_2
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            T,
            InRangeImpl<U>,
            T,
            ContainerDictionary<T>,
            optional<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
        InRangeImpl<U>,
        T,
        ContainerDictionary<T>,
        optional<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
where
    __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: functional::Destroy,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    DictionaryEntry<T>: memory::Destroy_2,
    Ptr<T>: DestroyAt<()>,
{
    #[inline(always)]
    unsafe fn destroy(&self) {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                T,
                InRangeImpl<U>,
                T,
                ContainerDictionary<T>,
                optional<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            InRangeImpl<U>,
            T,
            ContainerDictionary<T>,
            optional<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >::destroy(self)
    }
}

impl<T: Copy> ConstructCopy
    for ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        vector<T, allocator<T>>,
        Domain<T>,
        list<CopyableAny, allocator<CopyableAny>>,
    >
where
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: NewCopy,
    Domain<T>: Assign<(), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct_copy(
        &self,
        other: Ptr<
            ContainerOfImplBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
                vector<T, allocator<T>>,
                Domain<T>,
                list<CopyableAny, allocator<CopyableAny>>,
            >,
        >,
    ) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            vector<T, allocator<T>>,
            Domain<T>,
            list<CopyableAny, allocator<CopyableAny>>,
        >>::construct_copy(self, other)
    }
}

impl<T: Copy> ConstructMove
    for ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        vector<T, allocator<T>>,
        Domain<T>,
        list<CopyableAny, allocator<CopyableAny>>,
    >
where
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: NewMove,
    Domain<T>: Assign<(), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct_move(
        &self,
        other: Ptr<
            ContainerOfImplBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
                vector<T, allocator<T>>,
                Domain<T>,
                list<CopyableAny, allocator<CopyableAny>>,
            >,
        >,
    ) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            vector<T, allocator<T>>,
            Domain<T>,
            list<CopyableAny, allocator<CopyableAny>>,
        >>::construct_move(self, other)
    }
}

impl<T: Copy> Destroy_2
    for ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        vector<T, allocator<T>>,
        Domain<T>,
        list<CopyableAny, allocator<CopyableAny>>,
    >
where
    Domain<T>: Destroy,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: functional::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(&self) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            vector<T, allocator<T>>,
            Domain<T>,
            list<CopyableAny, allocator<CopyableAny>>,
        >>::destroy(self)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> ConstructMove
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            list<W, allocator<W>>,
        >,
        vector<T, allocator<T>>,
        MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
        list<W, allocator<W>>,
    >
where
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: NewMove,
    MapImpl<U, V, T, W, X, vector<T, allocator<T>>>: Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct_move(
        &self,
        other: Ptr<
            ContainerOfImplBase<
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
                    list<W, allocator<W>>,
                >,
                vector<T, allocator<T>>,
                MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
                list<W, allocator<W>>,
            >,
        >,
    ) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
                list<W, allocator<W>>,
            >,
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            list<W, allocator<W>>,
        >>::construct_move(self, other)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> ConstructCopy
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            list<W, allocator<W>>,
        >,
        vector<T, allocator<T>>,
        MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
        list<W, allocator<W>>,
    >
where
    VectorConstructTransaction<
        list<W, allocator<W>>,
        allocator<list<W, allocator<W>>>,
        vector<list<W, allocator<W>>, allocator<list<W, allocator<W>>>>,
    >: rt::Destroy,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: NewCopy,
    MapImpl<U, V, T, W, X, vector<T, allocator<T>>>: ConstructCopyArbitraryFlagsClosure,
    __list_imp<W, allocator<W>>: CreateNode<W, W, Ptr<W>>,
{
    #[inline(always)]
    unsafe fn construct_copy(
        &self,
        other: Ptr<
            ContainerOfImplBase<
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
                    list<W, allocator<W>>,
                >,
                vector<T, allocator<T>>,
                MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
                list<W, allocator<W>>,
            >,
        >,
    ) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
                list<W, allocator<W>>,
            >,
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            list<W, allocator<W>>,
        >>::construct_copy(self, other)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> Destroy_2
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            list<W, allocator<W>>,
        >,
        vector<T, allocator<T>>,
        MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
        list<W, allocator<W>>,
    >
where
    MapImpl<U, V, T, W, X, vector<T, allocator<T>>>: Destroy_4,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: functional::Destroy,
    __list_imp<W, allocator<W>>: DeleteNode<W, ()>,
{
    #[inline(always)]
    unsafe fn destroy(&self) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
                list<W, allocator<W>>,
            >,
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            list<W, allocator<W>>,
        >>::destroy(self)
    }
}

rt::forward!(ContainerOfImplBaseU8InRangeImpl as ConstructCopy: construct_copy(&self, other: Ptr<ContainerOfImplBaseU8InRangeImpl>) = Self::construct_copy);
rt::forward!(ContainerOfImplBaseU8InRangeImpl as ConstructMove: construct_move(&self, other: Ptr<ContainerOfImplBaseU8InRangeImpl>) = Self::construct_move);
rt::forward!(ContainerOfImplBaseU8InRangeImpl as Destroy_2: destroy(&self) = Self::destroy);
rt::forward!(ContainerOfImplBaseOpKind as ConstructMove: construct_move(&self, other: Ptr<ContainerOfImplBaseOpKind>) = Self::construct_move);
rt::forward!(ContainerOfImplBaseOpKind as ConstructCopy: construct_copy(&self, other: Ptr<ContainerOfImplBaseOpKind>) = Self::construct_copy);
rt::forward!(ContainerOfImplBaseOpKind as Destroy_2: destroy(&self) = Self::destroy);
rt::forward!(ContainerOfImplBaseSyntheticModuleKind as ConstructMove: construct_move(&self, other: Ptr<ContainerOfImplBaseSyntheticModuleKind>) = Self::construct_move);
rt::forward!(ContainerOfImplBaseSyntheticModuleKind as ConstructCopy: construct_copy(&self, other: Ptr<ContainerOfImplBaseSyntheticModuleKind>) = Self::construct_copy);
rt::forward!(ContainerOfImplBaseSyntheticModuleKind as Destroy_2: destroy(&self) = Self::destroy);
rt::forward!(ContainerOfImplBaseRecursionGroup as ConstructCopy: construct_copy(&self, other: Ptr<ContainerOfImplBaseRecursionGroup>) = Self::construct_copy);
rt::forward!(ContainerOfImplBaseRecursionGroup as ConstructMove: construct_move(&self, other: Ptr<ContainerOfImplBaseRecursionGroup>) = Self::construct_move);
rt::forward!(ContainerOfImplBaseRecursionGroup as Destroy_2: destroy(&self) = Self::destroy);
rt::forward!(ContainerOfImplBaseSubType as ConstructMove: construct_move(&self, other: Ptr<ContainerOfImplBaseSubType>) = Self::construct_move);
rt::forward!(ContainerOfImplBaseSubType as ConstructCopy: construct_copy(&self, other: Ptr<ContainerOfImplBaseSubType>) = Self::construct_copy);
rt::forward!(ContainerOfImplBaseSubType as Destroy_2: destroy(&self) = Self::destroy);

impl ContainerOfImplBaseI8CharTraits {
    pub const IS_VECTOR_OR_STRING: bool = !HAS_CUSTOM_CORPUS_TYPE;

    pub const CONTAINER_HAS_MEMORY_DICT: bool = Self::IS_VECTOR_OR_STRING;

    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<DomainBaseStringSequenceContainerOfImplArbitraryImpl>().m() =
            DomainBaseStringSequenceContainerOfImplArbitraryImpl::new();
        self.m().inner = ArbitraryImpl::<i8>::new();
        self.m().min_size = 0;
        self.m().max_size = optional_2::<usize>::from_nullopt_t(NULLOPT);
        self.m().validate_max_size = true;
        self.m().temporary_dict = ContainerDictionary::<string>::new();
        self.m().manual_dict = ContainerDictionary::<string>::new();
        self.m().manual_dict_provider = OptionalFnFunction_3::new();
        self.m().permanent_dict = ContainerDictionary::<string>::new();
        self.m().permanent_dict_candidate =
            optional::<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>::from_nullopt_t(NULLOPT);
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<string>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) {
        self.permanent_dict_candidate.assign(NULLOPT);
        if !self.validate_max_size() {
            if !(self.min_size() <= val.size()) {
                rt::temp!(t, LogMessageFatal);
                construct_with_file_and_failure_msg(
                    t.p().raw(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    121,
                    c"min_size() <= val.size()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(
                    t.live()
                        .internal_stream()
                        .shl_i8::<6>(Ptr::new(rt::literal(b"Size \0")))
                        .shl_usize(val.size())
                        .shl_i8::<27>(Ptr::new(rt::literal(b" is smaller than min size \0")))
                        .shl_usize(self.min_size()),
                );
            }
        } else if !(self.min_size() <= val.size() && val.size() <= self.max_size()) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                125,
                c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<6>(Ptr::new(rt::literal(b"Size \0")))
                    .shl_usize(val.size())
                    .shl_i8::<17>(Ptr::new(rt::literal(b" is not between \0")))
                    .shl_usize(self.min_size())
                    .shl_i8::<6>(Ptr::new(rt::literal(b" and \0")))
                    .shl_usize(self.max_size()),
            );
        }
        let can_shrink = val.size() > self.min_size();
        let can_grow = !only_shrink && val.size() < self.max_size();
        let can_change = val.size() != 0;
        let can_use_memory_dict =
            !only_shrink && Self::CONTAINER_HAS_MEMORY_DICT && can_change && !metadata.cmp_tables.is_null();
        let action_count = can_shrink as i32 + can_grow as i32 + can_change as i32 + can_use_memory_dict as i32;
        if action_count == 0 {
            return;
        }
        let mut action = uniform_bit_gen_ref(prng.p(), 0, action_count);
        if can_shrink {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                erase_random_chunk(val, prng, self.min_size());
                return;
            }
        }
        if can_grow {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                let element_val = self.inner.init_2(prng);
                insert_random_chunk(val, prng, self.max_size(), element_val);
                return;
            }
        }
        if can_change {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                // If possible, mutate a consecutive chunk.
                let changes: usize = if val.size() == 1 {
                    1
                } else {
                    1usize.wrapping_add(zipf(prng.p(), val.size().wrapping_sub(1), 2.0, 1.0))
                };
                let change_offset = choose_offset(val.size().wrapping_sub(changes).wrapping_add(1), prng);
                let mut it_start = next(val.begin_mut(), change_offset as isize);
                let it_end = next(it_start, changes as isize);
                while !eq_wrap_iter(it_start, it_end) {
                    SequenceContainerOfImplBaseI8CharTraits::mutate_element(
                        &*self.self_(),
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        it_start,
                    );
                    it_start = next(it_start, 1);
                }
                return;
            }
        }
        if can_use_memory_dict {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                rt::scoped!(string, old_val = string::new_copy(val));
                let mut mutated = memory_dictionary_mutation::<_, { BUF_SIZE_VALUE_MASK_STRING_2 }, i8>(
                    val,
                    prng,
                    metadata.cmp_tables,
                    self.temporary_dict.p(),
                    self.get_manual_dict(),
                    self.permanent_dict.p(),
                    self.permanent_dict_candidate.p(),
                    self.max_size(),
                );
                // Applying memory dictionary may violate the inner domain - fail the
                // mutation if so.
                if mutated && {
                    rt::object!(Status, t = self.validate_corpus_value(val));
                    !t.ok()
                } {
                    val.assign_move(old_val.p());
                    mutated = false;
                }
                // If dict failed, fall back to changing an element.
                if !mutated {
                    SequenceContainerOfImplBaseI8CharTraits::mutate_element(
                        &*self.self_(),
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        choose_position_string(val, IncludeEnd::No, prng),
                    );
                }
            }
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<string>) {
        // Check size.
        if corpus_value.size() < self.min_size() {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = AlphaNum::new(c"Invalid size: ".p());
                t.construct_from_usize(corpus_value.size());
                let mut t_4 = AlphaNum::new(c". Min size: ".p());
                t_2.construct_from_usize(self.min_size());
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(t_5.p().raw(), t_3.p().raw(), t.raw(), t_4.p().raw(), t_2.raw());
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".p(),
                    ),
                );
            }
            return;
        }
        if self.validate_max_size() && corpus_value.size() > self.max_size() {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = AlphaNum::new(c"Invalid size: ".p());
                t.construct_from_usize(corpus_value.size());
                let mut t_4 = AlphaNum::new(c". Max size: ".p());
                t_2.construct_from_usize(self.max_size());
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(t_5.p().raw(), t_3.p().raw(), t.raw(), t_4.p().raw(), t_2.raw());
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".p(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        for elem in rt::each(corpus_value.begin().__i, corpus_value.end().__i) {
            rt::object!(Status, mut s = self.inner.validate_corpus_value(elem));
            if !s.ok() {
                {
                    rt::local!(t, AlphaNum);
                    let mut t_2 = AlphaNum::new(c"Invalid value in container at index ".p());
                    t.construct(i);
                    rt::temp!(t_3, string);
                    str_cat(t_3.p().raw(), t_2.p().raw(), t.raw());
                    prefix(ret, s.p(), t_3.live().to_basic_string_view());
                }
                return;
            }
            i = i.wrapping_add(1);
        }
        ok_status(ret);
    }
}

impl ContainerOfImplBaseI8Allocator {
    pub const IS_VECTOR_OR_STRING: bool = !HAS_CUSTOM_CORPUS_TYPE;

    pub const CONTAINER_HAS_MEMORY_DICT: bool = Self::IS_VECTOR_OR_STRING;

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<string>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) {
        self.permanent_dict_candidate.assign(NULLOPT);
        if !self.validate_max_size() {
            if !(self.min_size() <= val.size()) {
                rt::temp!(t, LogMessageFatal);
                construct_with_file_and_failure_msg(
                    t.p().raw(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    121,
                    c"min_size() <= val.size()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(
                    t.live()
                        .internal_stream()
                        .shl_i8::<6>(Ptr::new(rt::literal(b"Size \0")))
                        .shl_usize(val.size())
                        .shl_i8::<27>(Ptr::new(rt::literal(b" is smaller than min size \0")))
                        .shl_usize(self.min_size()),
                );
            }
        } else if !(self.min_size() <= val.size() && val.size() <= self.max_size()) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                125,
                c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<6>(Ptr::new(rt::literal(b"Size \0")))
                    .shl_usize(val.size())
                    .shl_i8::<17>(Ptr::new(rt::literal(b" is not between \0")))
                    .shl_usize(self.min_size())
                    .shl_i8::<6>(Ptr::new(rt::literal(b" and \0")))
                    .shl_usize(self.max_size()),
            );
        }
        let can_shrink = val.size() > self.min_size();
        let can_grow = !only_shrink && val.size() < self.max_size();
        let can_change = val.size() != 0;
        let can_use_memory_dict =
            !only_shrink && Self::CONTAINER_HAS_MEMORY_DICT && can_change && !metadata.cmp_tables.is_null();
        let action_count = can_shrink as i32 + can_grow as i32 + can_change as i32 + can_use_memory_dict as i32;
        if action_count == 0 {
            return;
        }
        let mut action = uniform_bit_gen_ref(prng.p(), 0, action_count);
        if can_shrink {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                erase_random_chunk(val, prng, self.min_size());
                return;
            }
        }
        if can_grow {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                let element_val = self.inner.init(prng);
                insert_random_chunk(val, prng, self.max_size(), element_val);
                return;
            }
        }
        if can_change {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                // If possible, mutate a consecutive chunk.
                let changes: usize = if val.size() == 1 {
                    1
                } else {
                    1usize.wrapping_add(zipf(prng.p(), val.size().wrapping_sub(1), 2.0, 1.0))
                };
                let change_offset = choose_offset(val.size().wrapping_sub(changes).wrapping_add(1), prng);
                let mut it_start = next(val.begin_mut(), change_offset as isize);
                let it_end = next(it_start, changes as isize);
                while !eq_wrap_iter(it_start, it_end) {
                    SequenceContainerOfImplBaseI8Allocator::mutate_element(
                        &*self.self_(),
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        it_start,
                    );
                    it_start = next(it_start, 1);
                }
                return;
            }
        }
        if can_use_memory_dict {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                rt::scoped!(string, old_val = string::new_copy(val));
                let mut mutated = memory_dictionary_mutation::<_, { BUF_SIZE_VALUE_MASK_STRING_2 }, i8>(
                    val,
                    prng,
                    metadata.cmp_tables,
                    self.temporary_dict.p(),
                    self.get_manual_dict(),
                    self.permanent_dict.p(),
                    self.permanent_dict_candidate.p(),
                    self.max_size(),
                );
                // Applying memory dictionary may violate the inner domain - fail the
                // mutation if so.
                if mutated && {
                    rt::object!(Status, t = self.validate_corpus_value(val));
                    !t.ok()
                } {
                    val.assign_move(old_val.p());
                    mutated = false;
                }
                // If dict failed, fall back to changing an element.
                if !mutated {
                    SequenceContainerOfImplBaseI8Allocator::mutate_element(
                        &*self.self_(),
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        choose_position_string(val, IncludeEnd::No, prng),
                    );
                }
            }
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<string>) {
        // Check size.
        if corpus_value.size() < self.min_size() {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = AlphaNum::new(c"Invalid size: ".p());
                t.construct_from_usize(corpus_value.size());
                let mut t_4 = AlphaNum::new(c". Min size: ".p());
                t_2.construct_from_usize(self.min_size());
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(t_5.p().raw(), t_3.p().raw(), t.raw(), t_4.p().raw(), t_2.raw());
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".p(),
                    ),
                );
            }
            return;
        }
        if self.validate_max_size() && corpus_value.size() > self.max_size() {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = AlphaNum::new(c"Invalid size: ".p());
                t.construct_from_usize(corpus_value.size());
                let mut t_4 = AlphaNum::new(c". Max size: ".p());
                t_2.construct_from_usize(self.max_size());
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(t_5.p().raw(), t_3.p().raw(), t.raw(), t_4.p().raw(), t_2.raw());
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".p(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        for elem in rt::each(corpus_value.begin().__i, corpus_value.end().__i) {
            rt::object!(Status, mut s = self.inner.validate_corpus_value(elem));
            if !s.ok() {
                {
                    rt::local!(t, AlphaNum);
                    let mut t_2 = AlphaNum::new(c"Invalid value in container at index ".p());
                    t.construct(i);
                    rt::temp!(t_3, string);
                    str_cat(t_3.p().raw(), t_2.p().raw(), t.raw());
                    prefix(ret, s.p(), t_3.live().to_basic_string_view());
                }
                return;
            }
            i = i.wrapping_add(1);
        }
        ok_status(ret);
    }
}

impl ContainerOfImplBaseI32 {
    pub const IS_VECTOR_OR_STRING: bool = !HAS_CUSTOM_CORPUS_TYPE && IS_VECTOR_V_2;

    pub const CONTAINER_HAS_MEMORY_DICT: bool = Self::IS_VECTOR_OR_STRING;

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<vector<i32, allocator<i32>>>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) {
        self.permanent_dict_candidate.assign(NULLOPT);
        if !self.validate_max_size() {
            if !(self.min_size() <= val.size()) {
                rt::temp!(t, LogMessageFatal);
                construct_with_file_and_failure_msg(
                    t.p().raw(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    121,
                    c"min_size() <= val.size()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(
                    t.live()
                        .internal_stream()
                        .shl_i8::<6>(Ptr::new(rt::literal(b"Size \0")))
                        .shl_usize(val.size())
                        .shl_i8::<27>(Ptr::new(rt::literal(b" is smaller than min size \0")))
                        .shl_usize(self.min_size()),
                );
            }
        } else if !(self.min_size() <= val.size() && val.size() <= self.max_size()) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                125,
                c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<6>(Ptr::new(rt::literal(b"Size \0")))
                    .shl_usize(val.size())
                    .shl_i8::<17>(Ptr::new(rt::literal(b" is not between \0")))
                    .shl_usize(self.min_size())
                    .shl_i8::<6>(Ptr::new(rt::literal(b" and \0")))
                    .shl_usize(self.max_size()),
            );
        }
        let can_shrink = val.size() > self.min_size();
        let can_grow = !only_shrink && val.size() < self.max_size();
        let can_change = val.size() != 0;
        let can_use_memory_dict =
            !only_shrink && Self::CONTAINER_HAS_MEMORY_DICT && can_change && !metadata.cmp_tables.is_null();
        let action_count = can_shrink as i32 + can_grow as i32 + can_change as i32 + can_use_memory_dict as i32;
        if action_count == 0 {
            return;
        }
        let mut action = uniform_bit_gen_ref(prng.p(), 0, action_count);
        if can_shrink {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                container_mutation_helpers::erase_random_chunk(val, prng, self.min_size());
                return;
            }
        }
        if can_grow {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                let element_val = self.inner.init(prng);
                container_mutation_helpers::insert_random_chunk(val, prng, self.max_size(), element_val);
                return;
            }
        }
        if can_change {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                // If possible, mutate a consecutive chunk.
                let changes: usize = if val.size() == 1 {
                    1
                } else {
                    1usize.wrapping_add(zipf(prng.p(), val.size().wrapping_sub(1), 2.0, 1.0))
                };
                let change_offset = choose_offset(val.size().wrapping_sub(changes).wrapping_add(1), prng);
                let mut it_start = next(val.begin_mut(), change_offset as isize);
                let it_end = next(it_start, changes as isize);
                while !eq_wrap_iter(it_start, it_end) {
                    SequenceContainerOfImplBaseI32::mutate_element(
                        &*self.self_(),
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        it_start,
                    );
                    it_start = next(it_start, 1);
                }
                return;
            }
        }
        if can_use_memory_dict {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                rt::scoped!(vector<i32, allocator<i32>>, old_val = vector::new_copy(val));
                let mut mutated = memory_dictionary_mutation::<_, { BUF_SIZE_VALUE_MASK_I32_2 }, _>(
                    val,
                    prng,
                    metadata.cmp_tables,
                    self.temporary_dict.p(),
                    self.get_manual_dict(),
                    self.permanent_dict.p(),
                    self.permanent_dict_candidate.p(),
                    self.max_size(),
                );
                // Applying memory dictionary may violate the inner domain - fail the
                // mutation if so.
                if mutated && {
                    rt::object!(Status, t = self.validate_corpus_value(val));
                    !t.ok()
                } {
                    val.assign_move(old_val.p());
                    mutated = false;
                }
                // If dict failed, fall back to changing an element.
                if !mutated {
                    SequenceContainerOfImplBaseI32::mutate_element(
                        &*self.self_(),
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        choose_position(val, IncludeEnd::No, prng),
                    );
                }
            }
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<vector<i32, allocator<i32>>>) {
        // Check size.
        if corpus_value.size() < self.min_size() {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = AlphaNum::new(c"Invalid size: ".p());
                t.construct_from_usize(corpus_value.size());
                let mut t_4 = AlphaNum::new(c". Min size: ".p());
                t_2.construct_from_usize(self.min_size());
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(t_5.p().raw(), t_3.p().raw(), t.raw(), t_4.p().raw(), t_2.raw());
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".p(),
                    ),
                );
            }
            return;
        }
        if self.validate_max_size() && corpus_value.size() > self.max_size() {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = AlphaNum::new(c"Invalid size: ".p());
                t.construct_from_usize(corpus_value.size());
                let mut t_4 = AlphaNum::new(c". Max size: ".p());
                t_2.construct_from_usize(self.max_size());
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(t_5.p().raw(), t_3.p().raw(), t.raw(), t_4.p().raw(), t_2.raw());
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".p(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        for elem in rt::each(corpus_value.begin().__i, corpus_value.end().__i) {
            rt::object!(Status, mut s = self.inner.validate_corpus_value(elem));
            if !s.ok() {
                {
                    rt::local!(t, AlphaNum);
                    let mut t_2 = AlphaNum::new(c"Invalid value in container at index ".p());
                    t.construct(i);
                    rt::temp!(t_3, string);
                    str_cat(t_3.p().raw(), t_2.p().raw(), t.raw());
                    prefix(ret, s.p(), t_3.live().to_basic_string_view());
                }
                return;
            }
            i = i.wrapping_add(1);
        }
        ok_status(ret);
    }
}

impl ContainerOfImplBaseU8 {
    pub const IS_VECTOR_OR_STRING: bool = !HAS_CUSTOM_CORPUS_TYPE && IS_VECTOR_V_2;

    pub const CONTAINER_HAS_MEMORY_DICT: bool = Self::IS_VECTOR_OR_STRING;
}

impl ContainerOfImplBaseU16 {
    pub const IS_VECTOR_OR_STRING: bool = !HAS_CUSTOM_CORPUS_TYPE && IS_VECTOR_V_2;

    pub const CONTAINER_HAS_MEMORY_DICT: bool = Self::IS_VECTOR_OR_STRING;
}

pub const CONTAINER_HAS_MEMORY_DICT: bool = false;

impl<T: Copy>
    ContainerOfImplBase<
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
    >
{
    #[inline]
    pub unsafe fn construct_with_inner(&self, inner: Ptr<ArbitraryImpl<T>>)
    where
        DomainModel<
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
        >: rt::Destroy
            + domain_base::Construct<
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
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: New,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    {
        *self
            .p()
            .cast::<DomainBase<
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
            >>()
            .m() = DomainBase::<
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
        >::new();
        self.m().inner = ArbitraryImpl::<T>::new_move(inner);
        self.m().min_size = 0;
        self.m().max_size = optional_2::<usize>::from_nullopt_t(NULLOPT);
        self.m().validate_max_size = true;
        self.m().temporary_dict = ContainerDictionary::<vector<T, allocator<T>>>::new();
        self.m().manual_dict = ContainerDictionary::<vector<T, allocator<T>>>::new();
        self.m().manual_dict_provider = optional::<
            function<*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
            __optional_move_base<
                function<*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
                __optional_destruct_base<
                    function<*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
                >,
            >,
        >::new();
        self.m().permanent_dict = ContainerDictionary::<vector<T, allocator<T>>>::new();
        self.m().permanent_dict_candidate = optional::<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >::from_nullopt_t(NULLOPT);
    }

    #[inline]
    pub unsafe fn mutate<const N: bool, const M: usize>(
        &self,
        val: Ptr<vector<T, allocator<T>>>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        DictionaryEntry<vector<T, allocator<T>>>: rt::Destroy,
        optional<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >: rt::Destroy
            + table_of_recent_compares::Assign<vector<T, allocator<T>>, Ptr<DictionaryEntry<vector<T, allocator<T>>>>>,
        vector<DictionaryEntry<vector<T, allocator<T>>>, allocator<DictionaryEntry<vector<T, allocator<T>>>>>:
            rt::Destroy,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        __split_buffer<DictionaryEntry<vector<T, allocator<T>>>>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy + Emplace<T, Ptr<T>>,
        ArbitraryImpl<T>: Init<T> + MutateI8<T>,
        BitGenRef: RunOne<
                vector<T, allocator<T>>,
                ApplyDictionaryMutationAndSavePermanentCandidateClosure<vector<T, allocator<T>>>,
                ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<vector<T, allocator<T>>>,
            > + RunOneMemoryDictionaryMutationClosure<
                vector<T, allocator<T>>,
                MemoryDictionaryMutationClosure<vector<T, allocator<T>>>,
                MemoryDictionaryMutationClosure_2<vector<T, allocator<T>>>,
            >,
        TableOfRecentlyComparedBuffers:
            GetMatchingContainerDictionaryEntries<vector<T, allocator<T>>> + MakeContainer<vector<T, allocator<T>>, T>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: functional::Destroy,
    {
        self.permanent_dict_candidate.assign(NULLOPT);
        if !self.validate_max_size() {
            if !(self.min_size() <= val.size()) {
                rt::temp!(t, LogMessageFatal);
                construct_with_file_and_failure_msg(
                    t.p().raw(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    121,
                    c"min_size() <= val.size()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(
                    t.live()
                        .internal_stream()
                        .shl_i8::<6>(Ptr::new(rt::literal(b"Size \0")))
                        .shl_usize(val.size())
                        .shl_i8::<27>(Ptr::new(rt::literal(b" is smaller than min size \0")))
                        .shl_usize(self.min_size()),
                );
            }
        } else if !(self.min_size() <= val.size() && val.size() <= self.max_size()) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                125,
                c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<6>(Ptr::new(rt::literal(b"Size \0")))
                    .shl_usize(val.size())
                    .shl_i8::<17>(Ptr::new(rt::literal(b" is not between \0")))
                    .shl_usize(self.min_size())
                    .shl_i8::<6>(Ptr::new(rt::literal(b" and \0")))
                    .shl_usize(self.max_size()),
            );
        }
        let can_shrink = val.size() > self.min_size();
        let can_grow = !only_shrink && val.size() < self.max_size();
        let can_change = val.size() != 0;
        let can_use_memory_dict = !only_shrink && N && can_change && !metadata.cmp_tables.is_null();
        let action_count = can_shrink as i32 + can_grow as i32 + can_change as i32 + can_use_memory_dict as i32;
        if action_count == 0 {
            return;
        }
        let mut action = uniform_bit_gen_ref(prng.p(), 0, action_count);
        if can_shrink {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                container_mutation_helpers::erase_random_chunk(val, prng, self.min_size());
                return;
            }
        }
        if can_grow {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                let element_val = <ArbitraryImpl<T> as Init<T>>::init(&self.inner, prng);
                container_mutation_helpers::insert_random_chunk(val, prng, self.max_size(), element_val);
                return;
            }
        }
        if can_change {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                // If possible, mutate a consecutive chunk.
                let changes: usize = if val.size() == 1 {
                    1
                } else {
                    1usize.wrapping_add(zipf(prng.p(), val.size().wrapping_sub(1), 2.0, 1.0))
                };
                let change_offset = choose_offset(val.size().wrapping_sub(changes).wrapping_add(1), prng);
                let mut it_start = next(val.begin_mut(), change_offset as isize);
                let it_end = next(it_start, changes as isize);
                while !eq_wrap_iter(it_start, it_end) {
                    self.self_().mutate_element(val, prng, metadata, only_shrink, it_start);
                    it_start = next(it_start, 1);
                }
                return;
            }
        }
        if can_use_memory_dict {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                rt::scoped!(vector<T, allocator<T>>, old_val = vector::new_copy(val));
                let mut mutated = memory_dictionary_mutation::<_, M, T>(
                    val,
                    prng,
                    metadata.cmp_tables,
                    self.temporary_dict.p(),
                    self.get_manual_dict(),
                    self.permanent_dict.p(),
                    self.permanent_dict_candidate.p(),
                    self.max_size(),
                );
                // Applying memory dictionary may violate the inner domain - fail the
                // mutation if so.
                if mutated && {
                    rt::object!(Status, t = self.validate_corpus_value(val));
                    !t.ok()
                } {
                    val.assign_move(old_val.p());
                    mutated = false;
                }
                // If dict failed, fall back to changing an element.
                if !mutated {
                    self.self_().mutate_element(
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        choose_position(val, IncludeEnd::No, prng),
                    );
                }
            }
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<vector<T, allocator<T>>>) {
        // Check size.
        if corpus_value.size() < self.min_size() {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = AlphaNum::new(c"Invalid size: ".p());
                t.construct_from_usize(corpus_value.size());
                let mut t_4 = AlphaNum::new(c". Min size: ".p());
                t_2.construct_from_usize(self.min_size());
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(t_5.p().raw(), t_3.p().raw(), t.raw(), t_4.p().raw(), t_2.raw());
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".p(),
                    ),
                );
            }
            return;
        }
        if self.validate_max_size() && corpus_value.size() > self.max_size() {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = AlphaNum::new(c"Invalid size: ".p());
                t.construct_from_usize(corpus_value.size());
                let mut t_4 = AlphaNum::new(c". Max size: ".p());
                t_2.construct_from_usize(self.max_size());
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(t_5.p().raw(), t_3.p().raw(), t.raw(), t_4.p().raw(), t_2.raw());
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".p(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        for elem in rt::each(corpus_value.begin().__i, corpus_value.end().__i) {
            rt::object!(Status, mut s = self.inner.validate_corpus_value(elem));
            if !s.ok() {
                {
                    rt::local!(t, AlphaNum);
                    let mut t_2 = AlphaNum::new(c"Invalid value in container at index ".p());
                    t.construct(i);
                    rt::temp!(t_3, string);
                    str_cat(t_3.p().raw(), t_2.p().raw(), t.raw());
                    prefix(ret, s.p(), t_3.live().to_basic_string_view());
                }
                return;
            }
            i = i.wrapping_add(1);
        }
        ok_status(ret);
    }
}

impl<T: Copy, InnerDomainT: Copy, U: Copy>
    ContainerOfImplBase<AssociativeContainerOfImpl<T, InnerDomainT, U>, T, InnerDomainT, list<U, allocator<U>>>
{
    #[inline]
    pub unsafe fn mutate<const N: bool>(
        &self,
        val: Ptr<list<U, allocator<U>>>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) where
        __list_imp<U, allocator<U>>: DeleteNode<U, ()>,
        AssociativeContainerOfImpl<T, InnerDomainT, U>: Grow<U> + MutateElementWithVal<U>,
    {
        self.permanent_dict_candidate.assign(NULLOPT);
        if !self.validate_max_size() {
            if !(self.min_size() <= val.size()) {
                rt::temp!(t, LogMessageFatal);
                construct_with_file_and_failure_msg(
                    t.p().raw(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    121,
                    c"min_size() <= val.size()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(
                    t.live()
                        .internal_stream()
                        .shl_i8::<6>(Ptr::new(rt::literal(b"Size \0")))
                        .shl_usize(val.size())
                        .shl_i8::<27>(Ptr::new(rt::literal(b" is smaller than min size \0")))
                        .shl_usize(self.min_size()),
                );
            }
        } else if !(self.min_size() <= val.size() && val.size() <= self.max_size()) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                125,
                c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<6>(Ptr::new(rt::literal(b"Size \0")))
                    .shl_usize(val.size())
                    .shl_i8::<17>(Ptr::new(rt::literal(b" is not between \0")))
                    .shl_usize(self.min_size())
                    .shl_i8::<6>(Ptr::new(rt::literal(b" and \0")))
                    .shl_usize(self.max_size()),
            );
        }
        let can_shrink = val.size() > self.min_size();
        let can_grow = !only_shrink && val.size() < self.max_size();
        let can_change = val.size() != 0;
        let can_use_memory_dict = !only_shrink && N && can_change && !metadata.cmp_tables.is_null();
        let action_count = can_shrink as i32 + can_grow as i32 + can_change as i32 + can_use_memory_dict as i32;
        if action_count == 0 {
            return;
        }
        let mut action = uniform_bit_gen_ref(prng.p(), 0, action_count);
        if can_shrink {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                val.erase::<()>(__list_const_iterator::from___list_iterator(choose_position_list(
                    val,
                    IncludeEnd::No,
                    prng,
                )));
                return;
            }
        }
        if can_grow {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                self.self_().grow_one(val, prng);
                return;
            }
        }
        if can_change {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                // If possible, mutate a consecutive chunk.
                <AssociativeContainerOfImpl<T, InnerDomainT, U> as MutateElementWithVal<U>>::mutate_element(
                    &self.self_(),
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    choose_position_list(val, IncludeEnd::No, prng),
                );
            }
        }
    }
}

impl<T: Copy, InnerDomainT: Copy, U: Copy>
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomainT, list<U, allocator<U>>>,
        vector<T, allocator<T>>,
        InnerDomainT,
        list<U, allocator<U>>,
    >
{
    #[inline]
    pub unsafe fn mutate<V: Copy, W: Copy, X: Copy>(
        &self,
        val: Ptr<list<U, allocator<U>>>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) where
        __list_imp<U, allocator<U>>: DeleteNode<U, V>,
        SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomainT, list<U, allocator<U>>>:
            GrowOne<U> + MutateElement<U, W, X>,
    {
        self.permanent_dict_candidate.assign(NULLOPT);
        if !self.validate_max_size() {
            if !(self.min_size() <= val.size()) {
                rt::temp!(t, LogMessageFatal);
                construct_with_file_and_failure_msg(
                    t.p().raw(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    121,
                    c"min_size() <= val.size()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(
                    t.live()
                        .internal_stream()
                        .shl_i8::<6>(Ptr::new(rt::literal(b"Size \0")))
                        .shl_usize(val.size())
                        .shl_i8::<27>(Ptr::new(rt::literal(b" is smaller than min size \0")))
                        .shl_usize(self.min_size()),
                );
            }
        } else if !(self.min_size() <= val.size() && val.size() <= self.max_size()) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                125,
                c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<6>(Ptr::new(rt::literal(b"Size \0")))
                    .shl_usize(val.size())
                    .shl_i8::<17>(Ptr::new(rt::literal(b" is not between \0")))
                    .shl_usize(self.min_size())
                    .shl_i8::<6>(Ptr::new(rt::literal(b" and \0")))
                    .shl_usize(self.max_size()),
            );
        }
        let can_shrink = val.size() > self.min_size();
        let can_grow = !only_shrink && val.size() < self.max_size();
        let can_change = val.size() != 0;
        let can_use_memory_dict =
            !only_shrink && CONTAINER_HAS_MEMORY_DICT && can_change && !metadata.cmp_tables.is_null();
        let action_count = can_shrink as i32 + can_grow as i32 + can_change as i32 + can_use_memory_dict as i32;
        if action_count == 0 {
            return;
        }
        let mut action = uniform_bit_gen_ref(prng.p(), 0, action_count);
        if can_shrink {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                val.erase::<V>(__list_const_iterator::from___list_iterator(choose_position_list(
                    val,
                    IncludeEnd::No,
                    prng,
                )));
                return;
            }
        }
        if can_grow {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                <SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomainT, list<U, allocator<U>>> as GrowOne<U>>::grow_one(&self.self_(), val, prng);
                return;
            }
        }
        if can_change {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                // If possible, mutate a consecutive chunk.
                <SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomainT, list<U, allocator<U>>> as MutateElement<U, W, X>>::mutate_element(&self.self_(), val, prng, metadata, only_shrink, choose_position_list(val, IncludeEnd::No, prng));
            }
        }
    }
}

impl<Derived: Copy, T: Copy, InnerDomainT: Copy, U: Copy>
    ContainerOfImplBase<Derived, T, InnerDomainT, list<U, allocator<U>>>
{
    #[inline]
    pub unsafe fn update_memory_dictionary(
        &self,
        val: Ptr<list<U, allocator<U>>>,
        cmp_tables: Ptr<TablesOfRecentCompares>,
    ) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
    }
}

impl<T: Copy, InnerDomainT: Copy>
    ContainerOfImplBase<
        SequenceContainerOfImpl<
            T,
            InnerDomainT,
            T,
            ContainerDictionary<T>,
            optional<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
        InnerDomainT,
        T,
        ContainerDictionary<T>,
        optional<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn update_memory_dictionary(&self, val: Ptr<T>, cmp_tables: Ptr<TablesOfRecentCompares>)
    where
        VectorConstructTransaction<
            DictionaryEntry<T>,
            allocator<DictionaryEntry<T>>,
            vector<DictionaryEntry<T>, allocator<DictionaryEntry<T>>>,
        >: rt::Destroy,
        flat_hash_set<
            DictionaryEntry<T>,
            Hash<DictionaryEntry<T>>,
            equal_to<DictionaryEntry<T>>,
            allocator<DictionaryEntry<T>>,
            raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<T>>>,
        >: rt::Destroy,
        vector<DictionaryEntry<T>, allocator<DictionaryEntry<T>>>: rt::Destroy,
        __split_buffer<DictionaryEntry<T>>: rt::Destroy,
        TableOfRecentlyComparedBuffers: GetMatchingContainerDictionaryEntries<T>,
        raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<T>>>: FindOrPrepareInsertSmallString<T>,
        MixingHashState: HashWithSeedWithValue<Ptr<DictionaryEntry<T>>, DictionaryEntry<T>>,
        FlatHashSetPolicy<DictionaryEntry<T>>: raw_hash_set::Value,
        Ptr<DictionaryEntry<T>>: Eq<T>,
        DictionaryEntry<T>: NewWithZone<Ptr<DictionaryEntry<T>>, false, (), (), (), false> + memory::Destroy_2,
        ContainerDictionary<T>: AddMatchingIntegerDictionaryEntriesFromTorc<T>,
        FunctionRef<unsafe fn(usize, usize) -> usize>: function_ref::New<
                HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, Ptr<DictionaryEntry<T>>>,
                HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, Ptr<DictionaryEntry<T>>>,
            >,
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
    {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
        if !cmp_tables.is_null() {
            self.temporary_dict.match_entries_from_table_of_recent_compares(val, cmp_tables);
            if self.permanent_dict_candidate.base.has_value() && self.permanent_dict.size() < PERMANENT_DICT_MAX_SIZE {
                self.permanent_dict.add_entry(self.permanent_dict_candidate.deref_mut());
                self.permanent_dict_candidate.assign(NULLOPT);
            }
        }
    }

    #[inline]
    pub unsafe fn parse_corpus(
        &self,
        ret: Ptr<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>,
        obj: Ptr<IRObject>,
    ) where
        IRObject: ToCorpus<T>,
    {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        <IRObject as ToCorpus<T>>::to_corpus(&obj, ret);
    }

    #[inline]
    pub unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<T>)
    where
        IRObject: FromCorpus<T>,
    {
        <IRObject as FromCorpus<T>>::from_corpus(ret, v);
    }

    #[inline]
    pub unsafe fn get_manual_dict(&self) -> Ptr<ContainerDictionary<T>>
    where
        vector<T, allocator<T>>: rt::Destroy,
        Self: WithDictionary<T, InnerDomainT>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    {
        if self.manual_dict_provider.base.has_value() && !eq(self.manual_dict_provider.deref_mut(), Ptr::null()) {
            rt::object!(vector<T, allocator<T>>, mut manual_dict = self.manual_dict_provider.deref_mut().call());
            <Self as WithDictionary<T, InnerDomainT>>::with_dictionary(
                self,
                Span::with_array(manual_dict.data_mut(), manual_dict.size()),
            );
            self.manual_dict_provider.assign(NULLOPT);
        }
        self.manual_dict.p()
    }
}

impl<T: Copy, InnerDomainT: Copy, U: Copy, V: Copy, W: Copy>
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomainT, U, V, W>,
        vector<T, allocator<T>>,
        InnerDomainT,
        U,
        V,
        W,
    >
{
    #[inline]
    pub unsafe fn with_min_size(
        &self,
        s: usize,
    ) -> Ptr<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomainT, U, V, W>> {
        if !(!self.max_size.has_value() || s <= *self.max_size.deref_mut()) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                233,
                c"!max_size_.has_value() || s <= *max_size_".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .shl_i8::<14>(Ptr::new(rt::literal(b"Minimal size \0")))
                    .shl_usize(s)
                    .shl_i8::<37>(Ptr::new(rt::literal(b" cannot be larger than maximal size \0")))
                    .shl_usize(*self.max_size.deref_mut()),
            );
        }
        self.m().min_size = s;
        self.self_()
    }

    #[inline]
    pub unsafe fn with_max_size(
        &self,
        s: usize,
    ) -> Ptr<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomainT, U, V, W>> {
        if !(self.min_size <= s) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                240,
                c"min_size_ <= s".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .shl_i8::<14>(Ptr::new(rt::literal(b"Maximal size \0")))
                    .shl_usize(s)
                    .shl_i8::<38>(Ptr::new(rt::literal(b" cannot be smaller than minimal size \0")))
                    .shl_usize(self.min_size),
            );
        }
        self.m().max_size = optional_2::from_value_2(s);
        self.m().validate_max_size = true;
        self.self_()
    }
}

impl<InnerDomainT: Copy>
    ContainerOfImplBase<
        SequenceContainerOfImpl<
            string,
            InnerDomainT,
            string,
            ContainerDictionary<string>,
            optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >,
        string,
        InnerDomainT,
        string,
        ContainerDictionary<string>,
        optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
    >
{
    #[inline]
    pub unsafe fn with_dictionary(
        &self,
        manual_dict: Span<string>,
    ) -> Ptr<
        SequenceContainerOfImpl<
            string,
            InnerDomainT,
            string,
            ContainerDictionary<string>,
            optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >,
    > {
        for entry in rt::each(manual_dict.begin(), manual_dict.end()) {
            if !(entry.size() <= self.max_size()) {
                rt::temp!(t, LogMessageFatal);
                construct_with_file_and_failure_msg(
                    t.p().raw(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    260,
                    c"entry.size() <= max_size()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(t.live().internal_stream().shl_i8::<65>(Ptr::new(rt::literal(
                    b"At least one dictionary entry is larger than max container size.\0",
                ))));
            }
            self.manual_dict.add_entry(Ptr::to(
                &mut rt::scoped(DictionaryEntry::<string> {
                    position_hint: optional_2::<usize>::from_nullopt_t(NULLOPT),
                    value: string::new_copy(entry),
                })
                .0,
            ));
        }
        self.self_()
    }

    #[inline]
    pub unsafe fn get_value(&self, ret: Ptr<string>, value: Ptr<string>) { *ret.m() = string::new_copy(value); }

    #[inline]
    pub unsafe fn from_value(&self, ret: Ptr<OptionalStringBasicString>, value: Ptr<string>) {
        *ret.m() = OptionalStringBasicString::from_value_3(value);
    }
}

impl<T: Copy, InnerDomainT: Copy>
    ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            InnerDomainT,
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
        InnerDomainT,
        vector<T, allocator<T>>,
        ContainerDictionary<vector<T, allocator<T>>>,
        optional<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn with_dictionary(
        &self,
        manual_dict: Span<vector<T, allocator<T>>>,
    ) -> Ptr<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            InnerDomainT,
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
    >
    where
        __split_buffer<DictionaryEntry<vector<T, allocator<T>>>>: rt::Destroy,
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        DictionaryEntry<vector<T, allocator<T>>>: rt::Destroy,
    {
        for entry in rt::each(manual_dict.begin(), manual_dict.end()) {
            if !(entry.size() <= self.max_size()) {
                rt::temp!(t, LogMessageFatal);
                construct_with_file_and_failure_msg(
                    t.p().raw(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    260,
                    c"entry.size() <= max_size()".as_ptr(),
                );
                rt::zeroed!(Voidify).and(t.live().internal_stream().shl_i8::<65>(Ptr::new(rt::literal(
                    b"At least one dictionary entry is larger than max container size.\0",
                ))));
            }
            self.manual_dict.add_entry(Ptr::to(
                &mut rt::scoped(DictionaryEntry::<vector<T, allocator<T>>> {
                    position_hint: optional_2::<usize>::from_nullopt_t(NULLOPT),
                    value: vector::new_copy(entry),
                })
                .0,
            ));
        }
        self.self_()
    }

    #[inline]
    pub unsafe fn get_value(&self, ret: Ptr<vector<T, allocator<T>>>, value: Ptr<vector<T, allocator<T>>>)
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        *ret.m() = vector::new_copy(value);
    }

    #[inline]
    pub unsafe fn from_value(
        &self,
        ret: Ptr<
            optional<
                vector<T, allocator<T>>,
                __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
            >,
        >,
        value: Ptr<vector<T, allocator<T>>>,
    ) where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        *ret.m() = optional::<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >::from_value_3(value);
    }
}

impl<Derived: Copy, T: Copy, InnerDomainT: Copy, U: Copy, V: Copy, W: Copy>
    ContainerOfImplBase<Derived, T, InnerDomainT, U, V, W>
{
    #[inline]
    pub unsafe fn get_printer(&self) -> ContainerPrinter<Derived, InnerDomainT> {
        ContainerPrinter::<Derived, InnerDomainT> { inner_domain: self.inner.p(), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn choose_random_initial_size(&self, mut prng: BitGenRef) -> usize {
        // The container size should not be empty (unless max_size = 0) because the
        // initialization should be random if possible.
        // TODO(changochen): Increase the number of generated elements.
        // Currently we make container generate zero or one element to avoid
        // infinite recursion in recursive data structures. For the example, we want
        // to build a domain for `struct X{ int leaf; vector<X> recursive`, the
        // expected generated length is `E(X) = E(leaf) + E(recursive)`. If the
        // container generate `0-10` elements when calling `Init`, then
        // `E(recursive) =  4.5 E(X)`, which will make `E(X) = Infinite`.
        // Make some smallish random seed containers.
        uniform_bit_gen_ref::<_, uniform_int_distribution<usize>>(
            prng.p(),
            self.min_size(),
            self.max_size().wrapping_add(1).min(self.min_size().wrapping_add(2)),
        )
    }

    #[inline]
    pub unsafe fn min_size(&self) -> usize { self.min_size }

    #[inline]
    pub unsafe fn max_size(&self) -> usize {
        self.max_size.value_or(max(self.min_size.p(), DEFAULT_CONTAINER_MAX_SIZE_STATIC.p()))
    }

    #[inline]
    pub unsafe fn validate_max_size(&self) -> bool { self.validate_max_size }

    #[inline]
    pub unsafe fn self_(&self) -> Ptr<Derived> { self.p().cast() }
}

impl<T: Copy, InnerDomainT: Copy, U: Copy, V: Copy, W: Copy>
    ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomainT, U, V, W>, T, InnerDomainT, U, V, W>
{
    #[inline]
    pub unsafe fn get_printer_2(&self) -> StringPrinter {
        // std::string has special handling for better output
        StringPrinter { _empty: 0 }
    }
}

impl ContainerOfImplBaseString {
    #[inline]
    pub unsafe fn get_value(
        &self,
        ret: Ptr<MapValueString>,
        value: Ptr<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
    ) {
        ret.construct();
        let _result = rt::guard(ret);
        let begin = value.begin();
        let end = value.end();
        while ne_list_const_iterator(begin, end) {
            {
                let v = begin.deref();
                let a = MapConstIteratorValue::from___value_type_tree_iterator(ret.end_mut());
                rt::object!(pair<string, Value>, t = self.inner.get_value(v));
                ret.insert_string(a, t);
            }
            begin.inc();
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_value(&self, ret: Ptr<OptionalStringList>, value: Ptr<MapValueString>) {
        rt::object!(
            copus_value =
                list::<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>::construct()
        );
        let begin = value.begin();
        let end = value.end();
        while map::ne_tree_const_iterator(begin, end) {
            {
                let elem = begin.deref();
                let mut inner_value = rt::room!(OptionalStringTupleCopyableAny);
                {
                    rt::object!(t = pair::<string, Value>::construct_from_string(elem));
                    self.inner.from_value::<(), ()>(inner_value.p(), t);
                }
                let _inner_value = rt::guard(inner_value.p());
                if !inner_value.to_bool() {
                    *ret.m() = OptionalStringList::from_nullopt_t(NULLOPT);
                    return;
                }
                copus_value.push_back(inner_value.deref_move());
            }
            begin.inc();
        }
        ret.construct_from_value(copus_value);
    }

    #[inline]
    pub unsafe fn parse_corpus(&self, ret: Ptr<OptionalStringList>, obj: Ptr<IRObject>) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        let subs = obj.subs();
        if !subs.to_bool_2() {
            *ret.m() = OptionalStringList::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(
            res = list::<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>::construct()
        );
        let range = subs.deref_mut();
        for elem in rt::each(range.begin(), range.end()) {
            rt::object!(OptionalStringTupleCopyableAny, mut parsed_elem = self.inner.parse_corpus::<(), (), ()>(elem));
            if parsed_elem.to_bool() {
                res.insert(__list_const_iterator::from___list_iterator(res.end_mut()), parsed_elem.deref_mut());
            } else {
                *ret.m() = OptionalStringList::from_nullopt_t(NULLOPT);
                return;
            }
        }
        ret.construct_from_value(res);
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list<W, allocator<W>>,
        >,
        vector<T, allocator<T>>,
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
        list<W, allocator<W>>,
    >
{
    #[inline]
    pub unsafe fn get_value(&self, ret: Ptr<vector<T, allocator<T>>>, value: Ptr<list<W, allocator<W>>>)
    where
        vector<T, allocator<T>>: rt::Destroy + Emplace<T, T>,
        AggregateOfImplGetValueClosure<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>, W>:
            CallWithUsize_2<T>,
    {
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        let begin = value.begin();
        let end = value.end();
        while ne_list_const_iterator(begin, end) {
            let v = begin.deref();
            ret.insert(__wrap_iter::from_ptr(ret.end_mut()), Ptr::to(&mut self.inner.get_value_2(v)));
            begin.inc();
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_value(
        &self,
        ret: Ptr<
            optional<
                list<W, allocator<W>>,
                __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
            >,
        >,
        value: Ptr<vector<T, allocator<T>>>,
    ) where
        list<W, allocator<W>>: rt::Destroy,
        optional<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>>: ToBool + Deref<W>,
        __list_imp<W, allocator<W>>: CreateNode<W, W, W>,
        AggregateOfImplFromValueClosure<T, AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>>:
            CallWithUsize_3<W>,
    {
        rt::object!(copus_value = list::<W, allocator<W>>::construct());
        for elem in rt::each(value.begin().__i, value.end().__i) {
            let inner_value = self.inner.from_value_2(elem);
            if !<optional<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>> as ToBool>::to_bool(&inner_value) {
                *ret.m() = optional::from_nullopt_t(NULLOPT);
                return;
            }
            copus_value.push_back(<optional<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>> as Deref<W>>::deref(
                &inner_value,
            ));
        }
        ret.construct_from_value(copus_value);
    }

    #[inline]
    pub unsafe fn parse_corpus(
        &self,
        ret: Ptr<
            optional<
                list<W, allocator<W>>,
                __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
            >,
        >,
        obj: Ptr<IRObject>,
    ) where
        list<W, allocator<W>>: rt::Destroy,
        optional<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>>: ToBool + aggregate_of_impl::Deref<W>,
        __list_imp<W, allocator<W>>: CreateNode<W, W, W>,
        ParseWithDomainTupleClosure<X>: CallWithUsize_8<W>,
    {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        let subs = obj.subs();
        if !subs.to_bool_2() {
            *ret.m() = optional::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(res = list::<W, allocator<W>>::construct());
        let range = subs.deref_mut();
        for elem in rt::each(range.begin(), range.end()) {
            let parsed_elem = self.inner.parse_corpus_2(elem);
            if <optional<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>> as ToBool>::to_bool(&parsed_elem) {
                res.insert(__list_const_iterator::from___list_iterator(res.end_mut()), <optional<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>> as aggregate_of_impl::Deref<W>>::deref(&parsed_elem));
            } else {
                *ret.m() = optional::from_nullopt_t(NULLOPT);
                return;
            }
        }
        ret.construct_from_value(res);
    }
}

impl ContainerOfImplBaseFuzzBinopOp {
    #[inline]
    pub unsafe fn get_value_fuzz_binop_op(
        &self,
        ret: Ptr<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
        value: Ptr<list<CopyableAny, allocator<CopyableAny>>>,
    ) {
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        let begin = value.begin();
        let end = value.end();
        while ne_list_const_iterator(begin, end) {
            let v = begin.deref();
            ret.insert(
                __wrap_iter::from_ptr(ret.end_mut()),
                Ptr::to(&mut self.inner.get_value::<MapImplI32InRangeImpl>(v)),
            );
            begin.inc();
        }
        core::mem::forget(_result);
    }
}

pub const PERMANENT_DICT_MAX_SIZE: usize = 512;

impl<U: Copy, const N: i32, V: Copy, W: Copy, X: Copy, Y: Copy, Derived: Copy, T: Copy>
    Construct<AggregateOfImpl<U, N, V, W, X, Y>>
    for ContainerOfImplBase<Derived, T, AggregateOfImpl<U, N, V, W, X, Y>, list<X, allocator<X>>>
where
    DomainModel<Derived, T>: rt::Destroy + domain_base::Construct<Derived>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: New,
    AggregateOfImpl<U, N, V, W, X, Y>: Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct(&self, inner: Ptr<AggregateOfImpl<U, N, V, W, X, Y>>) {
        <ContainerOfImplBase<Derived, T, AggregateOfImpl<U, N, V, W, X, Y>, list<X, allocator<X>>>>::construct_with_inner(self, inner)
    }
}

rt::forward!(ContainerOfImplBaseI32Allocator as Construct<InRangeImpl<i32>>: construct(&self, inner: Ptr<InRangeImpl<i32>>) = Self::construct_with_inner);

impl<U: Copy, T: Copy> Construct<InRangeImpl<U>>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            T,
            InRangeImpl<U>,
            T,
            ContainerDictionary<T>,
            optional<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
        InRangeImpl<U>,
        T,
        ContainerDictionary<T>,
        optional<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
where
    DomainModel<
        SequenceContainerOfImpl<
            T,
            InRangeImpl<U>,
            T,
            ContainerDictionary<T>,
            optional<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
    >: rt::Destroy
        + domain_base::Construct<
            SequenceContainerOfImpl<
                T,
                InRangeImpl<U>,
                T,
                ContainerDictionary<T>,
                optional<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
        >,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: New,
    __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: NewMove,
{
    #[inline(always)]
    unsafe fn construct(&self, inner: Ptr<InRangeImpl<U>>) {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                T,
                InRangeImpl<U>,
                T,
                ContainerDictionary<T>,
                optional<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            InRangeImpl<U>,
            T,
            ContainerDictionary<T>,
            optional<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >::construct_with_inner(self, inner)
    }
}

impl<T: Copy> Construct<Domain<T>>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        vector<T, allocator<T>>,
        Domain<T>,
        list<CopyableAny, allocator<CopyableAny>>,
    >
where
    DomainModel<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        vector<T, allocator<T>>,
    >: rt::Destroy
        + domain_base::Construct<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        >,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: New,
    Domain<T>: Assign<(), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct(&self, inner: Ptr<Domain<T>>) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            vector<T, allocator<T>>,
            Domain<T>,
            list<CopyableAny, allocator<CopyableAny>>,
        >>::construct_with_inner(self, inner)
    }
}

impl<U: Copy, V: Copy, T: Copy, W: Copy, X: Copy> Construct<MapImpl<U, V, T, W, X, vector<T, allocator<T>>>>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            list<W, allocator<W>>,
        >,
        vector<T, allocator<T>>,
        MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
        list<W, allocator<W>>,
    >
where
    DomainModel<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            list<W, allocator<W>>,
        >,
        vector<T, allocator<T>>,
    >: rt::Destroy
        + domain_base::Construct<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
                list<W, allocator<W>>,
            >,
        >,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: New,
    MapImpl<U, V, T, W, X, vector<T, allocator<T>>>: Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct(&self, inner: Ptr<MapImpl<U, V, T, W, X, vector<T, allocator<T>>>>) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
                list<W, allocator<W>>,
            >,
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            list<W, allocator<W>>,
        >>::construct_with_inner(self, inner)
    }
}

rt::forward!(ContainerOfImplBaseU8InRangeImpl as Construct<AggregateOfImplU8InRangeImplSourceModuleSpec>: construct(&self, inner: Ptr<AggregateOfImplU8InRangeImplSourceModuleSpec>) = Self::construct_with_inner);
rt::forward!(ContainerOfImplBaseOpKind as Construct<AggregateOfImplOpKind>: construct(&self, inner: Ptr<AggregateOfImplOpKind>) = Self::construct_with_inner);
rt::forward!(ContainerOfImplBaseRecursionGroup as Construct<OneOfImplRecursionGroup>: construct(&self, inner: Ptr<OneOfImplRecursionGroup>) = Self::construct_with_inner);
rt::forward!(ContainerOfImplBaseSubType as Construct<MapImplBoolArbitraryImpl>: construct(&self, inner: Ptr<MapImplBoolArbitraryImpl>) = Self::construct_with_inner);

pub trait Init<T>: Sized {
    unsafe fn init(&self, prng: BitGenRef) -> T;
}

pub trait MutateElementWithVal<T>: Sized {
    unsafe fn mutate_element(
        &self,
        val: Ptr<list<T, allocator<T>>>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        it: __list_iterator<T>,
    );
}

pub trait GrowOne<T>: Sized {
    unsafe fn grow_one(&self, val: Ptr<list<T, allocator<T>>>, prng: BitGenRef);
}

pub trait MutateElement<T, U, V>: Sized {
    unsafe fn mutate_element(
        &self,
        p1: Ptr<list<T, allocator<T>>>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        it: __list_iterator<T>,
    );
}

impl<U: Copy, T: Copy, InnerDomainT: Copy, const N: bool>
    aggregate_of_impl::Mutate<list<U, allocator<U>>, (), (), (), N, 0>
    for ContainerOfImplBase<AssociativeContainerOfImpl<T, InnerDomainT, U>, T, InnerDomainT, list<U, allocator<U>>>
where
    __list_imp<U, allocator<U>>: DeleteNode<U, ()>,
    AssociativeContainerOfImpl<T, InnerDomainT, U>: Grow<U> + MutateElementWithVal<U>,
{
    #[inline(always)]
    unsafe fn mutate(
        &self,
        val: Ptr<list<U, allocator<U>>>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) {
        <ContainerOfImplBase<AssociativeContainerOfImpl<T, InnerDomainT, U>, T, InnerDomainT, list<U, allocator<U>>>>::mutate::<N>(self, val, prng, metadata, only_shrink)
    }
}

rt::forward!(ContainerOfImplBaseI8CharTraits as aggregate_of_impl::Mutate<string, (), (), (), false, 0>: mutate(&self, val: Ptr<string>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);
rt::forward!(ContainerOfImplBaseI8Allocator as aggregate_of_impl::Mutate<string, (), (), (), false, 0>: mutate(&self, val: Ptr<string>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);

impl<U: Copy, T: Copy, InnerDomainT: Copy, V: Copy, W: Copy, X: Copy>
    aggregate_of_impl::Mutate<list<U, allocator<U>>, V, W, X, false, 0>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomainT, list<U, allocator<U>>>,
        vector<T, allocator<T>>,
        InnerDomainT,
        list<U, allocator<U>>,
    >
where
    __list_imp<U, allocator<U>>: DeleteNode<U, V>,
    SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomainT, list<U, allocator<U>>>:
        GrowOne<U> + MutateElement<U, W, X>,
{
    #[inline(always)]
    unsafe fn mutate(
        &self,
        val: Ptr<list<U, allocator<U>>>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomainT, list<U, allocator<U>>>,
            vector<T, allocator<T>>,
            InnerDomainT,
            list<U, allocator<U>>,
        >>::mutate::<V, W, X>(self, val, prng, metadata, only_shrink)
    }
}

rt::forward!(ContainerOfImplBaseI32 as aggregate_of_impl::Mutate<vector<i32, allocator<i32>>, (), (), (), false, 0>: mutate(&self, val: Ptr<vector<i32, allocator<i32>>>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool) = Self::mutate);

impl<T: Copy, const N: bool, const M: usize> aggregate_of_impl::Mutate<vector<T, allocator<T>>, (), (), (), N, M>
    for ContainerOfImplBase<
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
    >
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    DictionaryEntry<vector<T, allocator<T>>>: rt::Destroy,
    optional<
        DictionaryEntry<vector<T, allocator<T>>>,
        __optional_move_base<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
        >,
    >: rt::Destroy
        + table_of_recent_compares::Assign<vector<T, allocator<T>>, Ptr<DictionaryEntry<vector<T, allocator<T>>>>>,
    vector<DictionaryEntry<vector<T, allocator<T>>>, allocator<DictionaryEntry<vector<T, allocator<T>>>>>: rt::Destroy,
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
    __split_buffer<DictionaryEntry<vector<T, allocator<T>>>>: rt::Destroy,
    vector<T, allocator<T>>: rt::Destroy + Emplace<T, Ptr<T>>,
    ArbitraryImpl<T>: Init<T> + MutateI8<T>,
    BitGenRef: RunOne<
            vector<T, allocator<T>>,
            ApplyDictionaryMutationAndSavePermanentCandidateClosure<vector<T, allocator<T>>>,
            ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<vector<T, allocator<T>>>,
        > + RunOneMemoryDictionaryMutationClosure<
            vector<T, allocator<T>>,
            MemoryDictionaryMutationClosure<vector<T, allocator<T>>>,
            MemoryDictionaryMutationClosure_2<vector<T, allocator<T>>>,
        >,
    TableOfRecentlyComparedBuffers:
        GetMatchingContainerDictionaryEntries<vector<T, allocator<T>>> + MakeContainer<vector<T, allocator<T>>, T>,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: functional::Destroy,
{
    #[inline(always)]
    unsafe fn mutate(
        &self,
        val: Ptr<vector<T, allocator<T>>>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
    ) {
        ContainerOfImplBase::<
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
        >::mutate::<N, M>(self, val, prng, metadata, only_shrink)
    }
}

impl<U: Copy, Derived: Copy, T: Copy, InnerDomainT: Copy> UpdateMemoryDictionaryString<list<U, allocator<U>>>
    for ContainerOfImplBase<Derived, T, InnerDomainT, list<U, allocator<U>>>
{
    #[inline(always)]
    unsafe fn update_memory_dictionary(
        &self,
        val: Ptr<list<U, allocator<U>>>,
        cmp_tables: Ptr<TablesOfRecentCompares>,
    ) {
        <ContainerOfImplBase<Derived, T, InnerDomainT, list<U, allocator<U>>>>::update_memory_dictionary(
            self, val, cmp_tables,
        )
    }
}

impl<T: Copy, InnerDomainT: Copy> UpdateMemoryDictionaryString<T>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            T,
            InnerDomainT,
            T,
            ContainerDictionary<T>,
            optional<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
        InnerDomainT,
        T,
        ContainerDictionary<T>,
        optional<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
where
    VectorConstructTransaction<
        DictionaryEntry<T>,
        allocator<DictionaryEntry<T>>,
        vector<DictionaryEntry<T>, allocator<DictionaryEntry<T>>>,
    >: rt::Destroy,
    flat_hash_set<
        DictionaryEntry<T>,
        Hash<DictionaryEntry<T>>,
        equal_to<DictionaryEntry<T>>,
        allocator<DictionaryEntry<T>>,
        raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<T>>>,
    >: rt::Destroy,
    vector<DictionaryEntry<T>, allocator<DictionaryEntry<T>>>: rt::Destroy,
    __split_buffer<DictionaryEntry<T>>: rt::Destroy,
    TableOfRecentlyComparedBuffers: GetMatchingContainerDictionaryEntries<T>,
    raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<T>>>: FindOrPrepareInsertSmallString<T>,
    MixingHashState: HashWithSeedWithValue<Ptr<DictionaryEntry<T>>, DictionaryEntry<T>>,
    FlatHashSetPolicy<DictionaryEntry<T>>: raw_hash_set::Value,
    Ptr<DictionaryEntry<T>>: Eq<T>,
    DictionaryEntry<T>: NewWithZone<Ptr<DictionaryEntry<T>>, false, (), (), (), false> + memory::Destroy_2,
    ContainerDictionary<T>: AddMatchingIntegerDictionaryEntriesFromTorc<T>,
    FunctionRef<unsafe fn(usize, usize) -> usize>: function_ref::New<
            HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, Ptr<DictionaryEntry<T>>>,
            HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, Ptr<DictionaryEntry<T>>>,
        >,
    T: NewWithZone<Ptr<T>, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn update_memory_dictionary(&self, val: Ptr<T>, cmp_tables: Ptr<TablesOfRecentCompares>) {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                T,
                InnerDomainT,
                T,
                ContainerDictionary<T>,
                optional<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            InnerDomainT,
            T,
            ContainerDictionary<T>,
            optional<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >::update_memory_dictionary(self, val, cmp_tables)
    }
}

impl<InnerDomainT: Copy> WithDictionary<string, InnerDomainT>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            string,
            InnerDomainT,
            string,
            ContainerDictionary<string>,
            optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >,
        string,
        InnerDomainT,
        string,
        ContainerDictionary<string>,
        optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
    >
{
    #[inline(always)]
    unsafe fn with_dictionary(
        &self,
        manual_dict: Span<string>,
    ) -> Ptr<
        SequenceContainerOfImpl<
            string,
            InnerDomainT,
            string,
            ContainerDictionary<string>,
            optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >,
    > {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                string,
                InnerDomainT,
                string,
                ContainerDictionary<string>,
                optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
            >,
            string,
            InnerDomainT,
            string,
            ContainerDictionary<string>,
            optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >::with_dictionary(self, manual_dict)
    }
}

impl<T: Copy, InnerDomainT: Copy> WithDictionary<vector<T, allocator<T>>, InnerDomainT>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            InnerDomainT,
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
        InnerDomainT,
        vector<T, allocator<T>>,
        ContainerDictionary<vector<T, allocator<T>>>,
        optional<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >,
    >
where
    __split_buffer<DictionaryEntry<vector<T, allocator<T>>>>: rt::Destroy,
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    DictionaryEntry<vector<T, allocator<T>>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn with_dictionary(
        &self,
        manual_dict: Span<vector<T, allocator<T>>>,
    ) -> Ptr<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            InnerDomainT,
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
    > {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                InnerDomainT,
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
            InnerDomainT,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >::with_dictionary(self, manual_dict)
    }
}

pub trait GetValue<T>: Sized {
    unsafe fn get_value(&self, ret: Ptr<T>, corpus_value: Ptr<CopyableAny>);
}

rt::forward!(ContainerOfImplBaseString as domain_base::GetValue<MapValueString, list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>: get_value(&self, ret: Ptr<MapValueString>, value: Ptr<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>) = Self::get_value);
rt::forward!(ContainerOfImplBaseI32Allocator as domain_base::GetValue<SetI32AllocatorI32, list<i32, allocator<i32>>>: get_value(&self, ret: Ptr<SetI32AllocatorI32>, value: Ptr<list<i32, allocator<i32>>>) = Self::get_value);
rt::forward!(ContainerOfImplBaseI8CharTraits as domain_base::GetValue<string, string>: get_value(&self, ret: Ptr<string>, value: Ptr<string>) = Self::get_value);
rt::forward!(ContainerOfImplBaseI8Allocator as domain_base::GetValue<string, string>: get_value(&self, ret: Ptr<string>, value: Ptr<string>) = Self::get_value);
rt::forward!(ContainerOfImplBaseValue as domain_base::GetValue<vector<Value, allocator<Value>>, list<CopyableAny, allocator<CopyableAny>>>: get_value(&self, ret: Ptr<vector<Value, allocator<Value>>>, value: Ptr<list<CopyableAny, allocator<CopyableAny>>>) = Self::get_value);
rt::forward!(ContainerOfImplBaseModule as domain_base::GetValue<vector<Module, allocator<Module>>, list<CopyableAny, allocator<CopyableAny>>>: get_value(&self, ret: Ptr<vector<Module, allocator<Module>>>, value: Ptr<list<CopyableAny, allocator<CopyableAny>>>) = Self::get_value);
rt::forward!(ContainerOfImplBaseI32 as domain_base::GetValue<vector<i32, allocator<i32>>, vector<i32, allocator<i32>>>: get_value(&self, ret: Ptr<vector<i32, allocator<i32>>>, value: Ptr<vector<i32, allocator<i32>>>) = Self::get_value);

impl<T: Copy> domain_base::GetValue<vector<T, allocator<T>>, vector<T, allocator<T>>>
    for ContainerOfImplBase<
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
    >
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn get_value(&self, ret: Ptr<vector<T, allocator<T>>>, value: Ptr<vector<T, allocator<T>>>) {
        ContainerOfImplBase::<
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
        >::get_value(self, ret, value)
    }
}

impl<T: Copy, W: Copy, U: Copy, V: Copy, X: Copy> domain_base::GetValue<vector<T, allocator<T>>, list<W, allocator<W>>>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            list<W, allocator<W>>,
        >,
        vector<T, allocator<T>>,
        MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
        list<W, allocator<W>>,
    >
where
    vector<T, allocator<T>>: rt::Destroy + Emplace<T, T>,
    MapImplGetValueClosure<MapImpl<U, V, T, W, X, vector<T, allocator<T>>>, W>: Call_4<T>,
{
    #[inline(always)]
    unsafe fn get_value(&self, ret: Ptr<vector<T, allocator<T>>>, value: Ptr<list<W, allocator<W>>>) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
                list<W, allocator<W>>,
            >,
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            list<W, allocator<W>>,
        >>::get_value(self, ret, value)
    }
}

impl<T: Copy, W: Copy, U: Copy, V: Copy, X: Copy> domain_base::GetValue<vector<T, allocator<T>>, list<W, allocator<W>>>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list<W, allocator<W>>,
        >,
        vector<T, allocator<T>>,
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
        list<W, allocator<W>>,
    >
where
    vector<T, allocator<T>>: rt::Destroy + Emplace<T, T>,
    AggregateOfImplGetValueClosure<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>, W>:
        CallWithUsize_2<T>,
{
    #[inline(always)]
    unsafe fn get_value(&self, ret: Ptr<vector<T, allocator<T>>>, value: Ptr<list<W, allocator<W>>>) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                list<W, allocator<W>>,
            >,
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list<W, allocator<W>>,
        >>::get_value(self, ret, value)
    }
}

rt::forward!(ContainerOfImplBaseU8InRangeImpl as domain_base::GetValue<vector<SourceModuleSpec, allocator<SourceModuleSpec>>, list<TupleU8ListU8, allocator<TupleU8ListU8>>>: get_value(&self, ret: Ptr<vector<SourceModuleSpec, allocator<SourceModuleSpec>>>, value: Ptr<list<TupleU8ListU8, allocator<TupleU8ListU8>>>) = Self::get_value);
rt::forward!(ContainerOfImplBaseOpKind as domain_base::GetValue<vector<StmtSpec, allocator<StmtSpec>>, ListElementOfImplCorpusType>: get_value(&self, ret: Ptr<vector<StmtSpec, allocator<StmtSpec>>>, value: Ptr<ListElementOfImplCorpusType>) = Self::get_value);
rt::forward!(ContainerOfImplBaseSyntheticModuleKind as domain_base::GetValue<vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>, list<ElementOfImplCorpusType, allocator<usize>>>: get_value(&self, ret: Ptr<vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>>, value: Ptr<list<ElementOfImplCorpusType, allocator<usize>>>) = Self::get_value);
rt::forward!(ContainerOfImplBaseFuzzBinopOp as domain_base::GetValue<vector<FuzzBinopOp, allocator<FuzzBinopOp>>, list<CopyableAny, allocator<CopyableAny>>>: get_value(&self, ret: Ptr<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>, value: Ptr<list<CopyableAny, allocator<CopyableAny>>>) = Self::get_value_fuzz_binop_op);
rt::forward!(ContainerOfImplBaseRecursionGroup as domain_base::GetValue<vector<RecursionGroup, allocator<RecursionGroup>>, list<VariantVariant, allocator<VariantVariant>>>: get_value(&self, ret: Ptr<vector<RecursionGroup, allocator<RecursionGroup>>>, value: Ptr<list<VariantVariant, allocator<VariantVariant>>>) = Self::get_value);
rt::forward!(ContainerOfImplBaseSubType as domain_base::GetValue<vector<SubType, allocator<SubType>>, list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>: get_value(&self, ret: Ptr<vector<SubType, allocator<SubType>>>, value: Ptr<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>) = Self::get_value);

pub trait FromValue<T, U, V, W, X, Y>: Sized {
    unsafe fn from_value(&self, ret: Ptr<OptionalCopyableAny>, user_value: Ptr<T>);
}

pub trait Deref<_Tp>: Sized {
    unsafe fn deref(&self) -> Ptr<_Tp>;
}

rt::forward!(ContainerOfImplBaseString as aggregate_of_impl::FromValue<TupleStringBasicStringCopyableAny, MapValueString>: from_value(&self, ret: Ptr<OptionalStringList>, value: Ptr<MapValueString>) = Self::from_value);
rt::forward!(ContainerOfImplBaseI32Allocator as aggregate_of_impl::FromValue<i32, SetI32AllocatorI32>: from_value(&self, ret: Ptr<OptionalI32List>, value: Ptr<SetI32AllocatorI32>) = Self::from_value);

impl<InnerDomainT: Copy> domain_base::FromValue<string>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            string,
            InnerDomainT,
            string,
            ContainerDictionary<string>,
            optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >,
        string,
        InnerDomainT,
        string,
        ContainerDictionary<string>,
        optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
    >
{
    #[inline(always)]
    unsafe fn from_value(&self, ret: Ptr<OptionalStringBasicString>, value: Ptr<string>) {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                string,
                InnerDomainT,
                string,
                ContainerDictionary<string>,
                optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
            >,
            string,
            InnerDomainT,
            string,
            ContainerDictionary<string>,
            optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >::from_value(self, ret, value)
    }
}

impl<T: Copy> aggregate_of_impl::FromValue<CopyableAny, vector<T, allocator<T>>>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        vector<T, allocator<T>>,
        Domain<T>,
        list<CopyableAny, allocator<CopyableAny>>,
    >
where
    Domain<T>: FromValue<T, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn from_value(&self, ret: Ptr<OptionalCopyableAnyList>, value: Ptr<vector<T, allocator<T>>>) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            vector<T, allocator<T>>,
            Domain<T>,
            list<CopyableAny, allocator<CopyableAny>>,
        >>::from_value(self, ret, value)
    }
}

impl<T: Copy, InnerDomainT: Copy> domain_base::FromValue<vector<T, allocator<T>>>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            InnerDomainT,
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
        InnerDomainT,
        vector<T, allocator<T>>,
        ContainerDictionary<vector<T, allocator<T>>>,
        optional<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >,
    >
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn from_value(
        &self,
        ret: Ptr<
            optional<
                vector<T, allocator<T>>,
                __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
            >,
        >,
        value: Ptr<vector<T, allocator<T>>>,
    ) {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                InnerDomainT,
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
            InnerDomainT,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >::from_value(self, ret, value)
    }
}

impl<W: Copy, T: Copy, U: Copy, V: Copy, X: Copy> aggregate_of_impl::FromValue<W, vector<T, allocator<T>>>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            list<W, allocator<W>>,
        >,
        vector<T, allocator<T>>,
        MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
        list<W, allocator<W>>,
    >
where
    list<W, allocator<W>>: rt::Destroy,
    optional<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>>: ToBool + Deref<W>,
    __list_imp<W, allocator<W>>: CreateNode<W, W, W>,
{
    #[inline(always)]
    unsafe fn from_value(
        &self,
        ret: Ptr<
            optional<
                list<W, allocator<W>>,
                __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
            >,
        >,
        value: Ptr<vector<T, allocator<T>>>,
    ) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
                list<W, allocator<W>>,
            >,
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            list<W, allocator<W>>,
        >>::from_value(self, ret, value)
    }
}

impl<W: Copy, T: Copy, U: Copy, V: Copy, X: Copy> aggregate_of_impl::FromValue<W, vector<T, allocator<T>>>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list<W, allocator<W>>,
        >,
        vector<T, allocator<T>>,
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
        list<W, allocator<W>>,
    >
where
    list<W, allocator<W>>: rt::Destroy,
    optional<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>>: ToBool + Deref<W>,
    __list_imp<W, allocator<W>>: CreateNode<W, W, W>,
    AggregateOfImplFromValueClosure<T, AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>>:
        CallWithUsize_3<W>,
{
    #[inline(always)]
    unsafe fn from_value(
        &self,
        ret: Ptr<
            optional<
                list<W, allocator<W>>,
                __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
            >,
        >,
        value: Ptr<vector<T, allocator<T>>>,
    ) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                list<W, allocator<W>>,
            >,
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list<W, allocator<W>>,
        >>::from_value(self, ret, value)
    }
}

rt::forward!(ContainerOfImplBaseU8InRangeImpl as aggregate_of_impl::FromValue<TupleU8ListU8, vector<SourceModuleSpec, allocator<SourceModuleSpec>>>: from_value(&self, ret: Ptr<OptionalU8ListTuple>, value: Ptr<vector<SourceModuleSpec, allocator<SourceModuleSpec>>>) = Self::from_value);
rt::forward!(ContainerOfImplBaseOpKind as aggregate_of_impl::FromValue<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, vector<StmtSpec, allocator<StmtSpec>>>: from_value(&self, ret: Ptr<OptionalElementOfImplCorpusTypeListElementOfImplCorpusType>, value: Ptr<vector<StmtSpec, allocator<StmtSpec>>>) = Self::from_value);
rt::forward!(ContainerOfImplBaseRecursionGroup as aggregate_of_impl::FromValue<VariantVariant, vector<RecursionGroup, allocator<RecursionGroup>>>: from_value(&self, ret: Ptr<OptionalTupleVariantList>, value: Ptr<vector<RecursionGroup, allocator<RecursionGroup>>>) = Self::from_value);
rt::forward!(ContainerOfImplBaseSubType as aggregate_of_impl::FromValue<TupleElementOfImplCorpusTypeVariantList, vector<SubType, allocator<SubType>>>: from_value(&self, ret: Ptr<OptionalVariantTuple>, value: Ptr<vector<SubType, allocator<SubType>>>) = Self::from_value);

pub trait ParseCorpus: Sized {
    unsafe fn parse_corpus(&self, ret: Ptr<OptionalCopyableAny>, obj: Ptr<IRObject>);
}

pub trait ToCorpus<T>: Sized {
    unsafe fn to_corpus(&self, ret: Ptr<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>);
}

rt::forward!(ContainerOfImplBaseString as ParseCorpus_2<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>: parse_corpus(&self, ret: Ptr<OptionalStringList>, obj: Ptr<IRObject>) = Self::parse_corpus);
rt::forward!(ContainerOfImplBaseI32Allocator as ParseCorpus_3<i32>: parse_corpus(&self, ret: Ptr<OptionalI32List>, obj: Ptr<IRObject>) = Self::parse_corpus);

impl<T: Copy, InnerDomainT: Copy> ParseCorpus_2<T>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            T,
            InnerDomainT,
            T,
            ContainerDictionary<T>,
            optional<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
        InnerDomainT,
        T,
        ContainerDictionary<T>,
        optional<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
where
    IRObject: ToCorpus<T>,
{
    #[inline(always)]
    unsafe fn parse_corpus(
        &self,
        ret: Ptr<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>,
        obj: Ptr<IRObject>,
    ) {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                T,
                InnerDomainT,
                T,
                ContainerDictionary<T>,
                optional<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            InnerDomainT,
            T,
            ContainerDictionary<T>,
            optional<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >::parse_corpus(self, ret, obj)
    }
}

impl<T: Copy> ParseCorpus_2<list<CopyableAny, allocator<CopyableAny>>>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        vector<T, allocator<T>>,
        Domain<T>,
        list<CopyableAny, allocator<CopyableAny>>,
    >
where
    Domain<T>: ParseCorpus,
{
    #[inline(always)]
    unsafe fn parse_corpus(&self, ret: Ptr<OptionalCopyableAnyList>, obj: Ptr<IRObject>) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            vector<T, allocator<T>>,
            Domain<T>,
            list<CopyableAny, allocator<CopyableAny>>,
        >>::parse_corpus(self, ret, obj)
    }
}

impl<W: Copy, T: Copy, U: Copy, V: Copy, X: Copy> ParseCorpus_3<W>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            list<W, allocator<W>>,
        >,
        vector<T, allocator<T>>,
        MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
        list<W, allocator<W>>,
    >
where
    list<W, allocator<W>>: rt::Destroy,
    ParseWithDomainTupleClosure<X>: Call_2<W>,
    optional<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>>: ToBool + aggregate_of_impl::Deref<W>,
    __list_imp<W, allocator<W>>: CreateNode<W, W, W>,
{
    #[inline(always)]
    unsafe fn parse_corpus(
        &self,
        ret: Ptr<
            optional<
                list<W, allocator<W>>,
                __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
            >,
        >,
        obj: Ptr<IRObject>,
    ) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
                list<W, allocator<W>>,
            >,
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            list<W, allocator<W>>,
        >>::parse_corpus(self, ret, obj)
    }
}

impl<W: Copy, T: Copy, U: Copy, V: Copy, X: Copy> ParseCorpus_2<list<W, allocator<W>>>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list<W, allocator<W>>,
        >,
        vector<T, allocator<T>>,
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
        list<W, allocator<W>>,
    >
where
    list<W, allocator<W>>: rt::Destroy,
    optional<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>>: ToBool + aggregate_of_impl::Deref<W>,
    __list_imp<W, allocator<W>>: CreateNode<W, W, W>,
    ParseWithDomainTupleClosure<X>: CallWithUsize_8<W>,
{
    #[inline(always)]
    unsafe fn parse_corpus(
        &self,
        ret: Ptr<
            optional<
                list<W, allocator<W>>,
                __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
            >,
        >,
        obj: Ptr<IRObject>,
    ) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                list<W, allocator<W>>,
            >,
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list<W, allocator<W>>,
        >>::parse_corpus(self, ret, obj)
    }
}

rt::forward!(ContainerOfImplBaseRecursionGroup as ParseCorpus_2<list<VariantVariant, allocator<VariantVariant>>>: parse_corpus(&self, ret: Ptr<OptionalTupleVariantList>, obj: Ptr<IRObject>) = Self::parse_corpus_recursion_group);

pub trait SerializeCorpus: Sized {
    unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, corpus_value: Ptr<CopyableAny>);
}

pub trait FromCorpus<T>: Sized {
    unsafe fn from_corpus(ret: Ptr<IRObject>, value: Ptr<T>);
}

impl<X: Copy, Derived: Copy, T: Copy, U: Copy, const N: i32, V: Copy, W: Copy, Y: Copy>
    domain_type_erasure::SerializeCorpus<list<X, allocator<X>>>
    for ContainerOfImplBase<Derived, T, AggregateOfImpl<U, N, V, W, X, Y>, list<X, allocator<X>>>
where
    Ptr<IRObject>: SerializeWithDomainTuple<Y, X>,
{
    #[inline(always)]
    unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<list<X, allocator<X>>>) {
        <ContainerOfImplBase<Derived, T, AggregateOfImpl<U, N, V, W, X, Y>, list<X, allocator<X>>>>::serialize_corpus(
            self, ret, v,
        )
    }
}

rt::forward!(ContainerOfImplBaseI32Allocator as domain_type_erasure::SerializeCorpus<list<i32, allocator<i32>>>: serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<list<i32, allocator<i32>>>) = Self::serialize_corpus);

impl<T: Copy, InnerDomainT: Copy> domain_type_erasure::SerializeCorpus<T>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            T,
            InnerDomainT,
            T,
            ContainerDictionary<T>,
            optional<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
        InnerDomainT,
        T,
        ContainerDictionary<T>,
        optional<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
where
    IRObject: FromCorpus<T>,
{
    #[inline(always)]
    unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<T>) {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                T,
                InnerDomainT,
                T,
                ContainerDictionary<T>,
                optional<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            InnerDomainT,
            T,
            ContainerDictionary<T>,
            optional<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >::serialize_corpus(self, ret, v)
    }
}

impl<T: Copy> domain_type_erasure::SerializeCorpus<list<CopyableAny, allocator<CopyableAny>>>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        vector<T, allocator<T>>,
        Domain<T>,
        list<CopyableAny, allocator<CopyableAny>>,
    >
where
    Domain<T>: SerializeCorpus,
{
    #[inline(always)]
    unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<list<CopyableAny, allocator<CopyableAny>>>) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            vector<T, allocator<T>>,
            Domain<T>,
            list<CopyableAny, allocator<CopyableAny>>,
        >>::serialize_corpus(self, ret, v)
    }
}

impl<W: Copy, T: Copy, U: Copy, V: Copy, X: Copy> domain_type_erasure::SerializeCorpus<list<W, allocator<W>>>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            list<W, allocator<W>>,
        >,
        vector<T, allocator<T>>,
        MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
        list<W, allocator<W>>,
    >
where
    Ptr<IRObject>: map_impl::SerializeWithDomainTuple<X, W>,
{
    #[inline(always)]
    unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<list<W, allocator<W>>>) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
                list<W, allocator<W>>,
            >,
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            list<W, allocator<W>>,
        >>::serialize_corpus(self, ret, v)
    }
}

rt::forward!(ContainerOfImplBaseU8InRangeImpl as domain_type_erasure::SerializeCorpus<list<TupleU8ListU8, allocator<TupleU8ListU8>>>: serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<list<TupleU8ListU8, allocator<TupleU8ListU8>>>) = Self::serialize_corpus_source_module_spec);
rt::forward!(ContainerOfImplBaseOpKind as domain_type_erasure::SerializeCorpus<ListElementOfImplCorpusType>: serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<ListElementOfImplCorpusType>) = Self::serialize_corpus_stmt_spec);
rt::forward!(ContainerOfImplBaseSyntheticModuleKind as domain_type_erasure::SerializeCorpus<list<ElementOfImplCorpusType, allocator<usize>>>: serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<list<ElementOfImplCorpusType, allocator<usize>>>) = Self::serialize_corpus_synthetic_module_kind);
rt::forward!(ContainerOfImplBaseRecursionGroup as domain_type_erasure::SerializeCorpus<list<VariantVariant, allocator<VariantVariant>>>: serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<list<VariantVariant, allocator<VariantVariant>>>) = Self::serialize_corpus_recursion_group);
rt::forward!(ContainerOfImplBaseSubType as domain_type_erasure::SerializeCorpus<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>: serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>) = Self::serialize_corpus_sub_type);

pub trait ValidateCorpusValueCopyableAny<T>: Sized {
    unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<T>);
}

pub trait ValidateCorpusValueCopyableAnyCopyableAny<T, U, V, W, X>: Sized {
    unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<CopyableAny>);
}

pub trait ValidateCorpusValue<T>: Sized {
    unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<T>);
}

impl<X: Copy, Derived: Copy, T: Copy, U: Copy, const N: i32, V: Copy, W: Copy, Y: Copy>
    aggregate_of_impl::ValidateCorpusValue<list<X, allocator<X>>>
    for ContainerOfImplBase<Derived, T, AggregateOfImpl<U, N, V, W, X, Y>, list<X, allocator<X>>>
where
    AggregateOfImpl<U, N, V, W, X, Y>: ValidateCorpusValueCopyableAny<X>,
{
    #[inline(always)]
    unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<list<X, allocator<X>>>) {
        <ContainerOfImplBase<Derived, T, AggregateOfImpl<U, N, V, W, X, Y>, list<X, allocator<X>>>>::validate_corpus_value(self, ret, corpus_value)
    }
}

rt::forward!(ContainerOfImplBaseI32Allocator as aggregate_of_impl::ValidateCorpusValue<list<i32, allocator<i32>>>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<list<i32, allocator<i32>>>) = Self::validate_corpus_value);
rt::forward!(ContainerOfImplBaseI8CharTraits as aggregate_of_impl::ValidateCorpusValue<string>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<string>) = Self::validate_corpus_value);
rt::forward!(ContainerOfImplBaseI8Allocator as aggregate_of_impl::ValidateCorpusValue<string>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<string>) = Self::validate_corpus_value);

impl<T: Copy> aggregate_of_impl::ValidateCorpusValue<list<CopyableAny, allocator<CopyableAny>>>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        vector<T, allocator<T>>,
        Domain<T>,
        list<CopyableAny, allocator<CopyableAny>>,
    >
where
    Domain<T>: ValidateCorpusValueCopyableAnyCopyableAny<(), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn validate_corpus_value(
        &self,
        ret: Ptr<Status>,
        corpus_value: Ptr<list<CopyableAny, allocator<CopyableAny>>>,
    ) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            vector<T, allocator<T>>,
            Domain<T>,
            list<CopyableAny, allocator<CopyableAny>>,
        >>::validate_corpus_value(self, ret, corpus_value)
    }
}

rt::forward!(ContainerOfImplBaseI32 as aggregate_of_impl::ValidateCorpusValue<vector<i32, allocator<i32>>>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<vector<i32, allocator<i32>>>) = Self::validate_corpus_value);

impl<T: Copy> aggregate_of_impl::ValidateCorpusValue<vector<T, allocator<T>>>
    for ContainerOfImplBase<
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
    >
{
    #[inline(always)]
    unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<vector<T, allocator<T>>>) {
        ContainerOfImplBase::<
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
        >::validate_corpus_value(self, ret, corpus_value)
    }
}

impl<W: Copy, T: Copy, U: Copy, V: Copy, X: Copy> aggregate_of_impl::ValidateCorpusValue<list<W, allocator<W>>>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            list<W, allocator<W>>,
        >,
        vector<T, allocator<T>>,
        MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
        list<W, allocator<W>>,
    >
where
    MapImpl<U, V, T, W, X, vector<T, allocator<T>>>: ValidateCorpusValue<W>,
{
    #[inline(always)]
    unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<list<W, allocator<W>>>) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
                list<W, allocator<W>>,
            >,
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            list<W, allocator<W>>,
        >>::validate_corpus_value(self, ret, corpus_value)
    }
}

rt::forward!(ContainerOfImplBaseU8InRangeImpl as aggregate_of_impl::ValidateCorpusValue<list<TupleU8ListU8, allocator<TupleU8ListU8>>>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<list<TupleU8ListU8, allocator<TupleU8ListU8>>>) = Self::validate_corpus_value);
rt::forward!(ContainerOfImplBaseOpKind as aggregate_of_impl::ValidateCorpusValue<ListElementOfImplCorpusType>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<ListElementOfImplCorpusType>) = Self::validate_corpus_value);
rt::forward!(ContainerOfImplBaseSyntheticModuleKind as aggregate_of_impl::ValidateCorpusValue<list<ElementOfImplCorpusType, allocator<usize>>>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<list<ElementOfImplCorpusType, allocator<usize>>>) = Self::validate_corpus_value);
rt::forward!(ContainerOfImplBaseRecursionGroup as aggregate_of_impl::ValidateCorpusValue<list<VariantVariant, allocator<VariantVariant>>>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<list<VariantVariant, allocator<VariantVariant>>>) = Self::validate_corpus_value);
rt::forward!(ContainerOfImplBaseSubType as aggregate_of_impl::ValidateCorpusValue<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>: validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>) = Self::validate_corpus_value);

pub trait WithDictionary<T, InnerDomainT>: Sized {
    unsafe fn with_dictionary(
        &self,
        manual_dict: Span<T>,
    ) -> Ptr<
        SequenceContainerOfImpl<
            T,
            InnerDomainT,
            T,
            ContainerDictionary<T>,
            optional<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
    >;
}

pub trait ConstructMove: Sized {
    unsafe fn construct_move(&self, other: Ptr<Self>);
}

pub trait ConstructCopy: Sized {
    unsafe fn construct_copy(&self, other: Ptr<Self>);
}

pub trait Destroy_2: Sized {
    unsafe fn destroy(&self);
}

/// Base class for associative container domains, such as Domain<std::set> and
/// Domain<absl::flat_hash_map>; these container have a key_type, used for
/// element access by key.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssociativeContainerOfImpl<T, InnerDomain, U = TupleStringBasicStringCopyableAny> {
    pub base: ContainerOfImplBase<AssociativeContainerOfImpl<T, InnerDomain, U>, T, InnerDomain, list<U, allocator<U>>>,
    pub _of: PhantomData<U>,
}

rt::derives!([T: Copy, InnerDomain: Copy, U: Copy] AssociativeContainerOfImpl<T, InnerDomain, U>, base: ContainerOfImplBase<AssociativeContainerOfImpl<T, InnerDomain, U>, T, InnerDomain, list<U, allocator<U>>>);

impl<T: Copy, InnerDomain: Copy, U: Copy> AssociativeContainerOfImpl<T, InnerDomain, U> {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        ContainerOfImplBase<Self, T, InnerDomain, list<U, allocator<U>>>: ConstructMove,
    {
        <ContainerOfImplBase<Self, T, InnerDomain, list<U, allocator<U>>> as ConstructMove>::construct_move(
            self,
            other.cast(),
        );
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        ContainerOfImplBase<Self, T, InnerDomain, list<U, allocator<U>>>: ConstructCopy,
    {
        <ContainerOfImplBase<Self, T, InnerDomain, list<U, allocator<U>>> as ConstructCopy>::construct_copy(
            self,
            other.cast(),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        ContainerOfImplBase<Self, T, InnerDomain, list<U, allocator<U>>>: Destroy_2,
    {
        <ContainerOfImplBase<Self, T, InnerDomain, list<U, allocator<U>>> as Destroy_2>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, inner: Ptr<InnerDomain>)
    where
        InnerDomain: rt::Destroy + Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>,
        ContainerOfImplBase<Self, T, InnerDomain, list<U, allocator<U>>>: Construct<InnerDomain>,
    {
        rt::object!(
            InnerDomain,
            t = <InnerDomain as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>>::ctor(inner)
        );
        <ContainerOfImplBase<Self, T, InnerDomain, list<U, allocator<U>>> as Construct<InnerDomain>>::construct(
            self, t,
        );
    }

    #[inline]
    pub unsafe fn init(&self, ret: Ptr<list<U, allocator<U>>>, prng: BitGenRef)
    where
        optional<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >: rt::Destroy,
        list<U, allocator<U>>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        __split_buffer<list<U, allocator<U>>>: rt::Destroy,
        __list_imp<U, allocator<U>>: CreateNode<U, U, Ptr<U>> + DeleteNode<U, ()>,
        Self: Grow<U> + HasProbabilityToReturnSeed<T, list<U, allocator<U>>>,
        ContainerOfImplBase<Self, T, InnerDomain, list<U, allocator<U>>>:
            aggregate_of_impl::FromValue<U, T> + aggregate_of_impl::ValidateCorpusValue<list<U, allocator<U>>>,
        DomainBase<Self, T, list<U, allocator<U>>>: ReportBadSeedAndExit<T>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Assign,
    {
        {
            rt::object!(optional<list<U, allocator<U>>, __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>>, mut seed = self.maybe_get_random_seed(prng));
            if seed.to_bool() {
                ret.construct_copy(seed.deref_mut());
                return;
            }
        }
        let size = self.choose_random_initial_size(prng);
        ret.construct();
        let _val = rt::guard(ret);
        <Self as Grow<U>>::grow(self, ret, prng, size, 10000);
        if ret.size() < self.min_size() {
            // We tried to make a container with the minimum specified size and we
            // could not after a lot of attempts. This could be caused by an
            // unsatisfiable domain, such as one where the minimum desired size is
            // greater than the number of unique `value_type` values that exist; for
            // example, a uint8_t has only 256 possible values, so we can't create
            // a std::set<uint8_t> whose size is greater than 256, as requested here:
            //
            //    set_of(Arbitrary<uint8_t>()).with_min_size(300)
            //
            // Abort the test and inform the user.
            {
                let mut t = FormatSpecTemplate2::<655355, 655355>::new(c"\n\n[!] Ineffective use of WithSize()/WithMinSize() detected!\n\nThe domain failed trying to find enough values that satisfy the constraints.\nThe minimum size requested is %u and we could only find %u elements.\n\nPlease verify that the inner domain can provide enough values.\n".p());
                let mut t_2 = self.min_size();
                let mut t_3 = ret.size();
                rt::object!(
                    string,
                    t_4 = str_format_with_2_args::<usize, usize, 655355, 655355>(t.p(), t_2.p(), t_3.p())
                );
                abort_in_test(t_4)
            }
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn grow_one(&self, val: Ptr<list<U, allocator<U>>>, prng: BitGenRef)
    where
        Self: Grow<U>,
    {
        let failures_allowed: usize = 100;
        <Self as Grow<U>>::grow(self, val, prng, 1, failures_allowed);
    }
}

impl<T: Copy, InnerDomain: Copy, U: Copy> Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>
    for AssociativeContainerOfImpl<T, InnerDomain, U>
where
    ContainerOfImplBase<Self, T, InnerDomain, list<U, allocator<U>>>: ConstructMove,
{
    #[inline(always)]
    unsafe fn ctor(&self, other: Ptr<AssociativeContainerOfImpl<T, InnerDomain, U>>) {
        AssociativeContainerOfImpl::<T, InnerDomain, U>::construct_move(self, other)
    }
}

impl AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue> {
    /// Try to grow `val` by `n` elements.
    #[inline]
    pub unsafe fn grow(
        &self,
        val: Ptr<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
        prng: BitGenRef,
        n: usize,
        mut failures_allowed: usize,
    ) {
        // Try a few times to insert a new element (correctly assuming the
        // initialization yields a random element if possible). We might get
        // duplicates. But don't try forever because we might be at the limit of the
        // container. Eg a set<char> with 256 elements can't grow anymore.
        //
        // Use the real value to make sure we are not adding invalid elements to the
        // list. The insertion in `real_value` will do the deduping for us.
        rt::object!(MapValueString, mut real_value = self.get_value(val));
        let final_size = real_value.size().wrapping_add(n);
        while real_value.size() < final_size {
            rt::object!(TupleStringBasicStringCopyableAny, mut new_element = self.inner.init(prng));
            if {
                rt::object!(pair<string, Value>, t = self.inner.get_value(new_element.p()));
                real_value.insert_pair(t).second
            } {
                val.push_back(new_element.p());
            } else {
                // Just stop if we reached the allowed failures.
                // Let the caller decide what to do.
                let is = failures_allowed == 0;
                failures_allowed = failures_allowed.wrapping_sub(1);
                if is {
                    return;
                }
            }
        }
    }

    /// Try to mutate the element in `it`.
    #[inline]
    pub unsafe fn mutate_element(
        &self,
        val: Ptr<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        it: __list_iterator<TupleStringBasicStringCopyableAny>,
    ) {
        let mut failures_allowed: usize = 100;
        // Try a few times to mutate the element.
        // If the mutation reduces the number of elements in the container it means
        // we made the key collide with an existing element. Don't try forever as
        // there might not be any other value that we can mutate to.
        // Eg a set<char> with 256 elements can't mutate any of its elements.
        //
        // Use the real value to make sure we are not adding invalid elements to the
        // list. The insertion in `real_value` will do the deduping for us.
        rt::object!(
            original_element_list =
                list::<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>::construct()
        );
        original_element_list.splice_with___list_const_iterator(
            __list_const_iterator::from___list_iterator(original_element_list.end_mut()),
            val,
            __list_const_iterator::from___list_iterator(it),
        );
        rt::object!(MapValueString, mut real_value = self.get_value(val));
        while failures_allowed > 0 {
            rt::scoped!(
                TupleStringBasicStringCopyableAny,
                new_element = TupleStringBasicStringCopyableAny::new_copy(original_element_list.front_mut())
            );
            self.inner.mutate::<string, CopyableAny>(new_element.p(), prng, metadata, only_shrink);
            if {
                rt::object!(pair<string, Value>, t = self.inner.get_value(new_element.p()));
                real_value.insert_pair(t).second
            } {
                val.push_back(new_element.p());
                return;
            } else {
                failures_allowed -= 1;
            }
        }
        // Give up and put the element back.
        val.splice(__list_const_iterator::from___list_iterator(val.end_mut()), original_element_list);
    }
}

impl AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32> {
    #[inline]
    pub unsafe fn grow(
        &self,
        val: Ptr<list<i32, allocator<i32>>>,
        prng: BitGenRef,
        n: usize,
        mut failures_allowed: usize,
    ) {
        // Try a few times to insert a new element (correctly assuming the
        // initialization yields a random element if possible). We might get
        // duplicates. But don't try forever because we might be at the limit of the
        // container. Eg a set<char> with 256 elements can't grow anymore.
        //
        // Use the real value to make sure we are not adding invalid elements to the
        // list. The insertion in `real_value` will do the deduping for us.
        rt::object!(SetI32AllocatorI32, mut real_value = self.get_value(val));
        let final_size = real_value.size().wrapping_add(n);
        while real_value.size() < final_size {
            let mut new_element = self.inner.init(prng);
            if real_value.insert(Ptr::to(&mut self.inner.get_value(new_element))).second {
                val.push_back(new_element.p());
            } else {
                // Just stop if we reached the allowed failures.
                // Let the caller decide what to do.
                let is = failures_allowed == 0;
                failures_allowed = failures_allowed.wrapping_sub(1);
                if is {
                    return;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn mutate_element(
        &self,
        val: Ptr<list<i32, allocator<i32>>>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        it: __list_iterator<i32>,
    ) {
        let mut failures_allowed: usize = 100;
        // Try a few times to mutate the element.
        // If the mutation reduces the number of elements in the container it means
        // we made the key collide with an existing element. Don't try forever as
        // there might not be any other value that we can mutate to.
        // Eg a set<char> with 256 elements can't mutate any of its elements.
        //
        // Use the real value to make sure we are not adding invalid elements to the
        // list. The insertion in `real_value` will do the deduping for us.
        rt::object!(original_element_list = list::<i32, allocator<i32>>::construct());
        original_element_list.splice_with___list_const_iterator(
            __list_const_iterator::from___list_iterator(original_element_list.end_mut()),
            val,
            __list_const_iterator::from___list_iterator(it),
        );
        rt::object!(SetI32AllocatorI32, mut real_value = self.get_value(val));
        while failures_allowed > 0 {
            let mut new_element = *original_element_list.front_mut();
            self.inner.mutate(new_element.p(), prng, metadata, only_shrink);
            if real_value.insert(Ptr::to(&mut self.inner.get_value(new_element))).second {
                val.push_back(new_element.p());
                return;
            } else {
                failures_allowed -= 1;
            }
        }
        // Give up and put the element back.
        val.splice(__list_const_iterator::from___list_iterator(val.end_mut()), original_element_list);
    }
}

impl<T: Copy, InnerDomain: Copy, U: Copy> rt::Destroy for AssociativeContainerOfImpl<T, InnerDomain, U>
where
    ContainerOfImplBase<AssociativeContainerOfImpl<T, InnerDomain, U>, T, InnerDomain, list<U, allocator<U>>>:
        Destroy_2,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut AssociativeContainerOfImpl<T, InnerDomain, U>) {
        AssociativeContainerOfImpl::<T, InnerDomain, U>::destroy(&*this)
    }
}

pub trait Construct<InnerDomainT>: Sized {
    unsafe fn construct(&self, inner: Ptr<InnerDomainT>);
}

pub trait Grow<T>: Sized {
    unsafe fn grow(&self, val: Ptr<list<T, allocator<T>>>, prng: BitGenRef, n: usize, failures_allowed: usize);
}

rt::forward!(AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue> as Grow<TupleStringBasicStringCopyableAny>: grow(&self, val: Ptr<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>, prng: BitGenRef, n: usize, failures_allowed: usize) = Self::grow);
rt::forward!(AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32> as Grow<i32>: grow(&self, val: Ptr<list<i32, allocator<i32>>>, prng: BitGenRef, n: usize, failures_allowed: usize) = Self::grow);
rt::forward!(AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue> as MutateElementWithVal<TupleStringBasicStringCopyableAny>: mutate_element(&self, val: Ptr<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool, it: __list_iterator<TupleStringBasicStringCopyableAny>) = Self::mutate_element);
rt::forward!(AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32> as MutateElementWithVal<i32>: mutate_element(&self, val: Ptr<list<i32, allocator<i32>>>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool, it: __list_iterator<i32>) = Self::mutate_element);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImplBase<T, InnerDomain, U, V = bool, W = optional_2<V>> {
    pub base: ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>,
}

rt::derives!([T: Copy, InnerDomain: Copy, U: Copy, V: Copy, W: Copy] SequenceContainerOfImplBase<T, InnerDomain, U, V, W>, base: ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>);

pub type SequenceContainerOfImplBaseI8CharTraits = SequenceContainerOfImplBase<
    string,
    ArbitraryImpl<i8>,
    string,
    ContainerDictionary<string>,
    optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
>;

impl<T: Copy, InnerDomain: Copy, U: Copy, V: Copy, W: Copy> SequenceContainerOfImplBase<T, InnerDomain, U, V, W> {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>: ConstructCopy,
    {
        <ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W> as ConstructCopy>::construct_copy(self, other.cast());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>: ConstructMove,
    {
        <ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W> as ConstructMove>::construct_move(self, other.cast());
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>: Destroy_2,
    {
        <ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W> as Destroy_2>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_with_inner(&self, inner: Ptr<InnerDomain>)
    where
        InnerDomain: rt::Destroy + Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>,
        ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>:
            Construct<InnerDomain>,
    {
        rt::object!(
            InnerDomain,
            t = <InnerDomain as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>>::ctor(inner)
        );
        <ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W> as Construct<
            InnerDomain,
        >>::construct(self, t);
    }
}

pub type SequenceContainerOfImplBaseI8Allocator = SequenceContainerOfImplBase<
    string,
    InRangeImpl<i8>,
    string,
    ContainerDictionary<string>,
    optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
>;

pub type SequenceContainerOfImplBaseValue = SequenceContainerOfImplBase<
    vector<Value, allocator<Value>>,
    Domain<Value>,
    list<CopyableAny, allocator<CopyableAny>>,
>;

pub type SequenceContainerOfImplBaseI32 = SequenceContainerOfImplBase<
    vector<i32, allocator<i32>>,
    InRangeImpl<i32>,
    vector<i32, allocator<i32>>,
    ContainerDictionary<vector<i32, allocator<i32>>>,
    OptionalI32VectorDictionaryEntry,
>;

pub type SequenceContainerOfImplBaseU8 = SequenceContainerOfImplBase<
    vector<u8, allocator<u8>>,
    ArbitraryImpl<u8>,
    vector<u8, allocator<u8>>,
    ContainerDictionary<vector<u8, allocator<u8>>>,
    OptionalU8DictionaryEntry,
>;

pub type SequenceContainerOfImplBaseArbitraryBytesClosureU8 =
    SequenceContainerOfImplBase<vector<u8, allocator<u8>>, MapImplI8, list<TupleI8, allocator<TupleI8>>>;

pub type SequenceContainerOfImplBaseArbitraryBytesClosureI8U8 = SequenceContainerOfImplBase<
    vector<u8, allocator<u8>>,
    MapImplI8InRangeImpl,
    list<TupleI8Variant, allocator<TupleI8Variant>>,
>;

pub type SequenceContainerOfImplBaseU16 = SequenceContainerOfImplBase<
    vector<u16, allocator<u16>>,
    ArbitraryImpl<u16>,
    vector<u16, allocator<u16>>,
    ContainerDictionary<vector<u16, allocator<u16>>>,
    OptionalU16DictionaryEntry,
>;

pub type SequenceContainerOfImplBaseArbitraryBytesClosureU16 =
    SequenceContainerOfImplBase<vector<u16, allocator<u16>>, MapImplI8_2, list<TupleI8, allocator<TupleI8>>>;

pub type SequenceContainerOfImplBaseArbitraryBytesClosureI8U16 = SequenceContainerOfImplBase<
    vector<u16, allocator<u16>>,
    MapImplI8InRangeImpl_2,
    list<TupleI8Variant, allocator<TupleI8Variant>>,
>;

pub type SequenceContainerOfImplBaseDriverActionSpec = SequenceContainerOfImplBase<
    vector<DriverActionSpec, allocator<DriverActionSpec>>,
    AggregateOfImplDriverActionKind,
    list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
>;

pub type SequenceContainerOfImplBaseEdgeSpec = SequenceContainerOfImplBase<
    vector<EdgeSpec, allocator<EdgeSpec>>,
    AggregateOfImplU8,
    list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
>;

pub type SequenceContainerOfImplBaseU8InRangeImpl = SequenceContainerOfImplBase<
    vector<SourceModuleSpec, allocator<SourceModuleSpec>>,
    AggregateOfImplU8InRangeImplSourceModuleSpec,
    list<TupleU8ListU8, allocator<TupleU8ListU8>>,
>;

pub type SequenceContainerOfImplBaseOpKind = SequenceContainerOfImplBase<
    vector<StmtSpec, allocator<StmtSpec>>,
    AggregateOfImplOpKind,
    ListElementOfImplCorpusType,
>;

pub type SequenceContainerOfImplBaseSyntheticModuleKind = SequenceContainerOfImplBase<
    vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
    ElementOfImpl<SyntheticModuleKind>,
    list<ElementOfImplCorpusType, allocator<usize>>,
>;

pub type SequenceContainerOfImplBaseFuzzBinopOp = SequenceContainerOfImplBase<
    vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
    Domain<FuzzBinopOp>,
    list<CopyableAny, allocator<CopyableAny>>,
>;

pub type SequenceContainerOfImplBaseFieldType = SequenceContainerOfImplBase<
    vector<FieldType, allocator<FieldType>>,
    AggregateOfImplConstructorOfClosure,
    list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
>;

pub type SequenceContainerOfImplBaseModule = SequenceContainerOfImplBase<
    vector<Module, allocator<Module>>,
    Domain<Module>,
    list<CopyableAny, allocator<CopyableAny>>,
>;

pub type SequenceContainerOfImplBaseRecursionGroup = SequenceContainerOfImplBase<
    vector<RecursionGroup, allocator<RecursionGroup>>,
    OneOfImplRecursionGroup,
    list<VariantVariant, allocator<VariantVariant>>,
>;

pub type SequenceContainerOfImplBaseSubType = SequenceContainerOfImplBase<
    vector<SubType, allocator<SubType>>,
    MapImplBoolArbitraryImpl,
    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
>;

pub type SequenceContainerOfImplBaseConstructorOfClosure = SequenceContainerOfImplBase<
    vector<ValType, allocator<ValType>>,
    MapImplNumTypeVariant,
    list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
>;

impl SequenceContainerOfImplBaseI8CharTraits {
    #[inline]
    pub unsafe fn construct(&self) { ContainerOfImplBaseI8CharTraits::construct(self); }

    #[inline]
    pub unsafe fn init(&self, ret: Ptr<string>, prng: BitGenRef) {
        {
            rt::object!(OptionalStringBasicString, mut seed => DomainBaseStringSequenceContainerOfImplArbitraryImpl::maybe_get_random_seed_bit_gen_ref_6(self, seed.p(), prng));
            if seed.to_bool() {
                *ret.m() = string::new_copy(seed.deref_mut());
                return;
            }
        }
        let size = ContainerOfImplBaseI8CharTraits::choose_random_initial_size(self, prng);
        *ret.m() = string::new();
        let _val = rt::guard(ret);
        while ret.size() < size {
            ret.insert_wrap_iter(__wrap_iter::from_ptr(ret.end_mut()), self.inner.init_2(prng));
        }
        core::mem::forget(_val);
    }
}

impl<T: Copy>
    SequenceContainerOfImplBase<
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
    >
{
    #[inline]
    pub unsafe fn construct_with_inner_arbitrary_impl(&self, inner: Ptr<ArbitraryImpl<T>>)
    where
        DomainModel<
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
        >: rt::Destroy
            + domain_base::Construct<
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
        ArbitraryImpl<T>: rt::Destroy,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: New,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    {
        ContainerOfImplBase::<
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
        >::construct_with_inner(self, Ptr::to(&mut rt::scoped(ArbitraryImpl::<T>::new_move(inner)).0));
    }

    #[inline]
    pub unsafe fn init(&self, ret: Ptr<vector<T, allocator<T>>>, prng: BitGenRef)
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        __split_buffer<vector<T, allocator<T>>>: rt::Destroy,
        optional<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy + Emplace<T, T>,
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
        >: functional::Assign,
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
        {
            rt::object!(optional<vector<T, allocator<T>>, __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>>, mut seed = self.maybe_get_random_seed_bit_gen_ref_6(prng));
            if seed.to_bool() {
                *ret.m() = vector::new_copy(seed.deref_mut());
                return;
            }
        }
        let size = self.choose_random_initial_size(prng);
        *ret.m() = vector::new();
        let _val = rt::guard(ret);
        while ret.size() < size {
            ret.insert(
                __wrap_iter::from_ptr(ret.end_mut()),
                Ptr::to(&mut <ArbitraryImpl<T> as Init<T>>::init(&self.inner, prng)),
            );
        }
        core::mem::forget(_val);
    }
}

impl SequenceContainerOfImplBaseSyntheticModuleKind {
    #[inline]
    pub unsafe fn construct_with_inner_synthetic_module_kind(&self, inner: Ptr<ElementOfImpl<SyntheticModuleKind>>) {
        ContainerOfImplBaseSyntheticModuleKind::construct_with_inner(
            self,
            Ptr::to(&mut rt::scoped(ElementOfImpl::new_move(inner)).0),
        );
    }

    #[inline]
    pub unsafe fn init(&self, ret: Ptr<list<ElementOfImplCorpusType, allocator<usize>>>, prng: BitGenRef) {
        {
            rt::object!(OptionalElementOfImplCorpusTypeList, mut seed => DomainBaseSyntheticModuleKind::maybe_get_random_seed(self, seed.p(), prng));
            if seed.to_bool() {
                ret.construct_copy(seed.deref_mut());
                return;
            }
        }
        let size = ContainerOfImplBaseSyntheticModuleKind::choose_random_initial_size(self, prng);
        ret.construct();
        let _val = rt::guard(ret);
        while ret.size() < size {
            ret.insert(__list_const_iterator::from___list_iterator(ret.end_mut()), Ptr::to(&mut self.inner.init(prng)));
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn grow_one(&self, val: Ptr<list<ElementOfImplCorpusType, allocator<usize>>>, prng: BitGenRef) {
        val.insert(
            __list_const_iterator::from___list_iterator(choose_position_list(val, IncludeEnd::Yes, prng)),
            Ptr::to(&mut self.inner.init(prng)),
        );
    }

    #[inline]
    pub unsafe fn mutate_element(
        &self,
        p1: Ptr<list<ElementOfImplCorpusType, allocator<usize>>>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        it: __list_iterator<ElementOfImplCorpusType>,
    ) {
        self.inner.mutate(it.deref(), prng, metadata, only_shrink);
    }
}

impl SequenceContainerOfImplBaseI8Allocator {
    #[inline]
    pub unsafe fn init(&self, ret: Ptr<string>, prng: BitGenRef) {
        {
            rt::object!(OptionalStringBasicString, mut seed => DomainBaseStringSequenceContainerOfImplInRangeImpl::maybe_get_random_seed_bit_gen_ref_6(self, seed.p(), prng));
            if seed.to_bool() {
                *ret.m() = string::new_copy(seed.deref_mut());
                return;
            }
        }
        let size = ContainerOfImplBaseI8Allocator::choose_random_initial_size(self, prng);
        *ret.m() = string::new();
        let _val = rt::guard(ret);
        while ret.size() < size {
            ret.insert_wrap_iter(__wrap_iter::from_ptr(ret.end_mut()), self.inner.init(prng));
        }
        core::mem::forget(_val);
    }
}

impl<T: Copy>
    SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>
{
    #[inline]
    pub unsafe fn init(&self, ret: Ptr<list<CopyableAny, allocator<CopyableAny>>>, prng: BitGenRef)
    where
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        Domain<T>:
            Init_2 + FromValue<T, (), (), (), (), ()> + ValidateCorpusValueCopyableAnyCopyableAny<(), (), (), (), ()>,
        DomainBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            vector<T, allocator<T>>,
            list<CopyableAny, allocator<CopyableAny>>,
        >: ReportBadSeedAndExit<vector<T, allocator<T>>>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: functional::Assign,
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>:
            HasProbabilityToReturnSeed<vector<T, allocator<T>>, list<CopyableAny, allocator<CopyableAny>>>,
    {
        {
            rt::object!(OptionalCopyableAnyList, mut seed = self.maybe_get_random_seed(prng));
            if seed.to_bool() {
                ret.construct_copy(seed.deref_mut());
                return;
            }
        }
        let size = self.choose_random_initial_size(prng);
        ret.construct();
        let _val = rt::guard(ret);
        while ret.size() < size {
            let a = __list_const_iterator::from___list_iterator(ret.end_mut());
            rt::object!(CopyableAny, t => <Domain<T> as Init_2>::init(&self.inner, t, prng));
            ret.insert(a, t);
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx_bit_gen_ref(
        &self,
        ret: Ptr<StatusOr<list<CopyableAny, allocator<CopyableAny>>>>,
        prng: BitGenRef,
        ctx: Ptr<
            InitTraversalContext<
                SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            >,
        >,
    ) where
        InitTraversalContext<Domain<T>>: rt::Destroy,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        TraversalContext<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        >: FailWithBudgetExceeded_2,
        Domain<T>: InitWithTraversalCtxDomain
            + FromValue<T, (), (), (), (), ()>
            + ValidateCorpusValueCopyableAnyCopyableAny<(), (), (), (), ()>,
        DomainBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            vector<T, allocator<T>>,
            list<CopyableAny, allocator<CopyableAny>>,
        >: ReportBadSeedAndExit<vector<T, allocator<T>>>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: functional::Assign,
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>:
            HasProbabilityToReturnSeed<vector<T, allocator<T>>, list<CopyableAny, allocator<CopyableAny>>>,
    {
        fuzztest_return_if_not_ok!(ctx, ret);
        if ctx.is_resource_exhausted() {
            if self.min_size() > 0 {
                <TraversalContext<
                    SequenceContainerOfImpl<
                        vector<T, allocator<T>>,
                        Domain<T>,
                        list<CopyableAny, allocator<CopyableAny>>,
                    >,
                > as FailWithBudgetExceeded_2>::fail_with_budget_exceeded(&ctx);
                {
                    rt::object!(Status, t = ctx.status());
                    ret.construct_from_status(t);
                }
                return;
            }
            {
                rt::object!(t = list::<CopyableAny, allocator<CopyableAny>>::construct());
                ret.construct_from_value_2(t);
            }
            return;
        }
        {
            rt::object!(OptionalCopyableAnyList, mut seed = self.maybe_get_random_seed(prng));
            if seed.to_bool() {
                ret.construct_from_value_2(seed.deref_move());
                return;
            }
        }
        let size = self.choose_random_initial_size(prng);
        rt::object!(val = list::<CopyableAny, allocator<CopyableAny>>::construct());
        while val.size() < size {
            rt::object!(StatusOr<CopyableAny>, mut elem => <Domain<T> as InitWithTraversalCtxDomain>::init_with_traversal_ctx(&self.inner, elem.p(), prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<Domain<T>>::new(ctx)).0)));
            if !elem.ok() {
                if val.size() >= self.min_size() {
                    ret.construct_from_value_2(val);
                    return;
                }
                {
                    rt::object!(Status, t = elem.status_move());
                    ret.construct_from_status(t);
                }
                return;
            }
            val.insert(
                __list_const_iterator::from___list_iterator(val.end_mut()),
                (*elem.p().cast::<OperatorBase<CopyableAny>>()).deref_move(),
            );
        }
        ret.construct_from_value_2(val);
    }

    #[inline]
    pub unsafe fn count_number_of_fields_copyable_any(
        &self,
        val: Ptr<list<CopyableAny, allocator<CopyableAny>>>,
    ) -> usize
    where
        Domain<T>: CountNumberOfFields,
    {
        let mut total_weight: usize = 0;
        let begin = val.begin_mut();
        let end = val.end_mut();
        while ne(begin, end) {
            let i = begin.deref();
            total_weight =
                total_weight.wrapping_add(<Domain<T> as CountNumberOfFields>::count_number_of_fields(&self.inner, i));
            begin.inc();
        }
        total_weight
    }

    #[inline]
    pub unsafe fn mutate_selected_field_copyable_any(
        &self,
        val: Ptr<list<CopyableAny, allocator<CopyableAny>>>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize
    where
        Domain<T>: MutateSelectedField,
    {
        let mut field_counter: usize = 0;
        let begin = val.begin_mut();
        let end = val.end_mut();
        while ne(begin, end) {
            let i = begin.deref();
            field_counter = field_counter.wrapping_add(<Domain<T> as MutateSelectedField>::mutate_selected_field(
                &self.inner,
                i,
                prng,
                metadata,
                only_shrink,
                selected_field_index.wrapping_sub(field_counter),
            ));
            if field_counter >= selected_field_index {
                break;
            }
            begin.inc();
        }
        field_counter
    }

    #[inline]
    pub unsafe fn grow_one(&self, val: Ptr<list<CopyableAny, allocator<CopyableAny>>>, prng: BitGenRef)
    where
        Domain<T>: Init_2,
    {
        let a = __list_const_iterator::from___list_iterator(choose_position_list(val, IncludeEnd::Yes, prng));
        rt::object!(CopyableAny, t => <Domain<T> as Init_2>::init(&self.inner, t, prng));
        val.insert(a, t);
    }

    #[inline]
    pub unsafe fn mutate_element(
        &self,
        p1: Ptr<list<CopyableAny, allocator<CopyableAny>>>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        it: __list_iterator<CopyableAny>,
    ) where
        Domain<T>: MutateMut,
    {
        <Domain<T> as MutateMut>::mutate(&self.inner, it.deref(), prng, metadata, only_shrink);
    }
}

impl SequenceContainerOfImplBaseI32 {
    #[inline]
    pub unsafe fn init(&self, ret: Ptr<vector<i32, allocator<i32>>>, prng: BitGenRef) {
        {
            rt::object!(OptionalI32Vector, mut seed => DomainBaseI32VectorSequenceContainerOfImpl::maybe_get_random_seed_bit_gen_ref_6(self, seed.p(), prng));
            if seed.to_bool() {
                *ret.m() = vector::new_copy(seed.deref_mut());
                return;
            }
        }
        let size = ContainerOfImplBaseI32::choose_random_initial_size(self, prng);
        *ret.m() = vector::new();
        let _val = rt::guard(ret);
        while ret.size() < size {
            ret.insert(__wrap_iter::from_ptr(ret.end_mut()), Ptr::to(&mut self.inner.init(prng)));
        }
        core::mem::forget(_val);
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    SequenceContainerOfImplBase<
        vector<T, allocator<T>>,
        MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
        list<W, allocator<W>>,
    >
{
    #[inline]
    pub unsafe fn init(&self, ret: Ptr<list<W, allocator<W>>>, prng: BitGenRef)
    where
        optional<
            list<W, allocator<W>>,
            __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
        >: rt::Destroy,
        list<W, allocator<W>>: rt::Destroy,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        __split_buffer<list<W, allocator<W>>>: rt::Destroy,
        __list_imp<W, allocator<W>>: CreateNode<W, W, Ptr<W>> + CreateNode<W, W, W> + DeleteNode<W, ()>,
        DomainBase<
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            T,
            W,
            vector<W, allocator<W>>,
            vector<T, allocator<T>>,
        >: MaybeGetRandomSeed<W>,
        optional<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>>: ToBool + aggregate_of_impl::Deref<W> + Deref<W>,
        DomainBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
                list<W, allocator<W>>,
            >,
            vector<T, allocator<T>>,
            list<W, allocator<W>>,
        >: ReportBadSeedAndExit<vector<T, allocator<T>>>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: functional::Assign,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            list<W, allocator<W>>,
        >: HasProbabilityToReturnSeed<vector<T, allocator<T>>, list<W, allocator<W>>>,
        MapImpl<U, V, T, W, X, vector<T, allocator<T>>>: ValidateCorpusValue<W>,
        MapImplInitClosure<U, V>: CallWithInner<V, W>,
        Ptr<X>: Get<V, V>,
    {
        {
            rt::object!(optional<list<W, allocator<W>>, __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>>, mut seed = self.maybe_get_random_seed(prng));
            if seed.to_bool() {
                ret.construct_copy(seed.deref_mut());
                return;
            }
        }
        let size = self.choose_random_initial_size(prng);
        ret.construct();
        let _val = rt::guard(ret);
        while ret.size() < size {
            ret.insert(__list_const_iterator::from___list_iterator(ret.end_mut()), Ptr::to(&mut self.inner.init(prng)));
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn grow_one(&self, val: Ptr<list<W, allocator<W>>>, prng: BitGenRef)
    where
        __list_imp<W, allocator<W>>: CreateNode<W, W, W>,
        DomainBase<
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            T,
            W,
            vector<W, allocator<W>>,
            vector<T, allocator<T>>,
        >: MaybeGetRandomSeed<W>,
        optional<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>>: ToBool + aggregate_of_impl::Deref<W>,
        MapImplInitClosure<U, V>: CallWithInner<V, W>,
        Ptr<X>: Get<V, V>,
    {
        val.insert(
            __list_const_iterator::from___list_iterator(choose_position_list(val, IncludeEnd::Yes, prng)),
            Ptr::to(&mut self.inner.init(prng)),
        );
    }

    #[inline]
    pub unsafe fn mutate_element(
        &self,
        p1: Ptr<list<W, allocator<W>>>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        it: __list_iterator<W>,
    ) where
        MapImpl<U, V, T, W, X, vector<T, allocator<T>>>: Mutate<W>,
    {
        <MapImpl<U, V, T, W, X, vector<T, allocator<T>>> as Mutate<W>>::mutate(
            &self.inner,
            it.deref(),
            prng,
            metadata,
            only_shrink,
        );
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    SequenceContainerOfImplBase<
        vector<T, allocator<T>>,
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
        list<W, allocator<W>>,
    >
{
    #[inline]
    pub unsafe fn init(&self, ret: Ptr<list<W, allocator<W>>>, prng: BitGenRef)
    where
        optional<
            list<W, allocator<W>>,
            __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
        >: rt::Destroy,
        list<W, allocator<W>>: rt::Destroy,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        __split_buffer<list<W, allocator<W>>>: rt::Destroy,
        __list_imp<W, allocator<W>>: CreateNode<W, W, Ptr<W>> + CreateNode<W, W, W> + DeleteNode<W, ()>,
        DomainBase<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>, T, W>:
            MaybeGetRandomSeed<W>,
        optional<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>>: ToBool + aggregate_of_impl::Deref<W> + Deref<W>,
        AggregateOfImplInitClosure_2<T, { RequireCustomCorpusType::Yes as i32 }, U, V>:
            CallWith2InnerDriverActionKind<U, V, W>,
        Ptr<X>: aggregate_of_impl::Get<U, 0, U, V> + aggregate_of_impl::Get<V, 1, U, V>,
        DomainBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                list<W, allocator<W>>,
            >,
            vector<T, allocator<T>>,
            list<W, allocator<W>>,
        >: ReportBadSeedAndExit<vector<T, allocator<T>>>,
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>: ValidateCorpusValueCopyableAny<W>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: functional::Assign,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list<W, allocator<W>>,
        >: HasProbabilityToReturnSeed<vector<T, allocator<T>>, list<W, allocator<W>>>,
        AggregateOfImplFromValueClosure<T, AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>>:
            CallWithUsize_3<W>,
    {
        {
            rt::object!(optional<list<W, allocator<W>>, __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>>, mut seed = self.maybe_get_random_seed(prng));
            if seed.to_bool() {
                ret.construct_copy(seed.deref_mut());
                return;
            }
        }
        let size = self.choose_random_initial_size(prng);
        ret.construct();
        let _val = rt::guard(ret);
        while ret.size() < size {
            ret.insert(
                __list_const_iterator::from___list_iterator(ret.end_mut()),
                Ptr::to(&mut self.inner.init_bit_gen_ref(prng)),
            );
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx_bit_gen_ref(
        &self,
        ret: Ptr<StatusOr<list<W, allocator<W>>>>,
        prng: BitGenRef,
        ctx: Ptr<
            InitTraversalContext<
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                    list<W, allocator<W>>,
                >,
            >,
        >,
    ) where
        list<W, allocator<W>>: rt::Destroy,
        optional<
            list<W, allocator<W>>,
            __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
        >: rt::Destroy,
        StatusOr<W>: rt::Destroy,
        InitTraversalContext<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>>: rt::Destroy,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        __split_buffer<list<W, allocator<W>>>: rt::Destroy,
        TraversalContext<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                list<W, allocator<W>>,
            >,
        >: FailWithBudgetExceeded_4,
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>:
            InitWithTraversalCtx<W> + ValidateCorpusValueCopyableAny<W>,
        __list_imp<W, allocator<W>>: CreateNode<W, W, W> + DeleteNode<W, ()> + CreateNode<W, W, Ptr<W>>,
        optional<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>>: ToBool + Deref<W>,
        DomainBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                list<W, allocator<W>>,
            >,
            vector<T, allocator<T>>,
            list<W, allocator<W>>,
        >: ReportBadSeedAndExit<vector<T, allocator<T>>>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: functional::Assign,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list<W, allocator<W>>,
        >: HasProbabilityToReturnSeed<vector<T, allocator<T>>, list<W, allocator<W>>>,
        AggregateOfImplFromValueClosure<T, AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>>:
            CallWithUsize_3<W>,
    {
        fuzztest_return_if_not_ok!(ctx, ret);
        if ctx.is_resource_exhausted() {
            if self.min_size() > 0 {
                <TraversalContext<
                    SequenceContainerOfImpl<
                        vector<T, allocator<T>>,
                        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                        list<W, allocator<W>>,
                    >,
                > as FailWithBudgetExceeded_4>::fail_with_budget_exceeded(&ctx);
                {
                    rt::object!(Status, t = ctx.status());
                    ret.construct_from_status(t);
                }
                return;
            }
            {
                rt::object!(t = list::<W, allocator<W>>::construct());
                ret.construct_from_value_2(t);
            }
            return;
        }
        {
            rt::object!(optional<list<W, allocator<W>>, __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>>, mut seed = self.maybe_get_random_seed(prng));
            if seed.to_bool() {
                ret.construct_from_value_2(seed.deref_move());
                return;
            }
        }
        let size = self.choose_random_initial_size(prng);
        rt::object!(val = list::<W, allocator<W>>::construct());
        while val.size() < size {
            rt::object!(StatusOr<W>, mut elem => <AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X> as InitWithTraversalCtx<W>>::init_with_traversal_ctx(&self.inner, elem.p(), prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>>::new(ctx)).0)));
            if !elem.ok() {
                if val.size() >= self.min_size() {
                    ret.construct_from_value_2(val);
                    return;
                }
                {
                    rt::object!(Status, t = elem.status_move());
                    ret.construct_from_status(t);
                }
                return;
            }
            val.insert(
                __list_const_iterator::from___list_iterator(val.end_mut()),
                (*elem.p().cast::<OperatorBase<W>>()).deref_move(),
            );
        }
        ret.construct_from_value_2(val);
    }

    #[inline]
    pub unsafe fn grow_one(&self, val: Ptr<list<W, allocator<W>>>, prng: BitGenRef)
    where
        __list_imp<W, allocator<W>>: CreateNode<W, W, W>,
        DomainBase<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>, T, W>:
            MaybeGetRandomSeed<W>,
        optional<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>>: ToBool + aggregate_of_impl::Deref<W>,
        AggregateOfImplInitClosure_2<T, { RequireCustomCorpusType::Yes as i32 }, U, V>:
            CallWith2InnerDriverActionKind<U, V, W>,
        Ptr<X>: aggregate_of_impl::Get<U, 0, U, V> + aggregate_of_impl::Get<V, 1, U, V>,
    {
        val.insert(
            __list_const_iterator::from___list_iterator(choose_position_list(val, IncludeEnd::Yes, prng)),
            Ptr::to(&mut self.inner.init_bit_gen_ref(prng)),
        );
    }

    #[inline]
    pub unsafe fn mutate_element<Y: Copy, Z: Copy>(
        &self,
        p1: Ptr<list<W, allocator<W>>>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        it: __list_iterator<W>,
    ) where
        Ptr<W>: BindAggregate<tuple_2<Ptr<Y>, Ptr<Z>>>,
        SwitchClosure<
            2,
            AggregateOfImplMutateClosure<
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                tuple_2<Ptr<Y>, Ptr<Z>>,
            >,
        >: CallWithUsize<
            unsafe fn(
                *mut AggregateOfImplMutateClosure<
                    AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                    tuple_2<Ptr<Y>, Ptr<Z>>,
                >,
            ),
        >,
    {
        self.inner.mutate::<Y, Z>(it.deref(), prng, metadata, only_shrink);
    }
}

impl SequenceContainerOfImplBaseU8InRangeImpl {
    #[inline]
    pub unsafe fn init(&self, ret: Ptr<list<TupleU8ListU8, allocator<TupleU8ListU8>>>, prng: BitGenRef) {
        {
            rt::object!(OptionalU8ListTuple, mut seed => DomainBaseSourceModuleSpec::maybe_get_random_seed(self, seed.p(), prng));
            if seed.to_bool() {
                ret.construct_copy(seed.deref_mut());
                return;
            }
        }
        let size = ContainerOfImplBaseU8InRangeImpl::choose_random_initial_size(self, prng);
        ret.construct();
        let _val = rt::guard(ret);
        while ret.size() < size {
            let a = __list_const_iterator::from___list_iterator(ret.end_mut());
            rt::object!(TupleU8ListU8, t = self.inner.init(prng));
            ret.insert(a, t);
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx_source_module_spec(
        &self,
        ret: Ptr<StatusOr<list<TupleU8ListU8, allocator<TupleU8ListU8>>>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<SequenceContainerOfImplSourceModuleSpec>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        if ctx.is_resource_exhausted() {
            if ContainerOfImplBaseU8InRangeImpl::min_size(self) > 0 {
                ctx.fail_with_budget_exceeded();
                {
                    rt::object!(Status, t = ctx.status());
                    ret.construct_from_status(t);
                }
                return;
            }
            {
                rt::object!(t = list::<TupleU8ListU8, allocator<TupleU8ListU8>>::construct());
                ret.construct_from_value_2(t);
            }
            return;
        }
        {
            rt::object!(OptionalU8ListTuple, mut seed => DomainBaseSourceModuleSpec::maybe_get_random_seed(self, seed.p(), prng));
            if seed.to_bool() {
                ret.construct_from_value_2(seed.deref_move());
                return;
            }
        }
        let size = ContainerOfImplBaseU8InRangeImpl::choose_random_initial_size(self, prng);
        rt::object!(val = list::<TupleU8ListU8, allocator<TupleU8ListU8>>::construct());
        while val.size() < size {
            rt::object!(StatusOr<TupleU8ListU8>, mut elem = self.inner.init_with_traversal_ctx(prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<AggregateOfImplU8InRangeImplSourceModuleSpec>::new(ctx)).0)));
            if !elem.ok() {
                if val.size() >= ContainerOfImplBaseU8InRangeImpl::min_size(self) {
                    ret.construct_from_value_2(val);
                    return;
                }
                {
                    rt::object!(Status, t = elem.status_move());
                    ret.construct_from_status(t);
                }
                return;
            }
            val.insert(
                __list_const_iterator::from___list_iterator(val.end_mut()),
                (*elem.p().cast::<OperatorBase<TupleU8ListU8>>()).deref_move(),
            );
        }
        ret.construct_from_value_2(val);
    }

    #[inline]
    pub unsafe fn grow_one(&self, val: Ptr<list<TupleU8ListU8, allocator<TupleU8ListU8>>>, prng: BitGenRef) {
        let a = __list_const_iterator::from___list_iterator(choose_position_list(val, IncludeEnd::Yes, prng));
        rt::object!(TupleU8ListU8, t = self.inner.init(prng));
        val.insert(a, t);
    }

    #[inline]
    pub unsafe fn mutate_element(
        &self,
        p1: Ptr<list<TupleU8ListU8, allocator<TupleU8ListU8>>>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        it: __list_iterator<TupleU8ListU8>,
    ) {
        self.inner.mutate(it.deref(), prng, metadata, only_shrink);
    }
}

impl SequenceContainerOfImplBaseOpKind {
    #[inline]
    pub unsafe fn init(&self, ret: Ptr<ListElementOfImplCorpusType>, prng: BitGenRef) {
        {
            rt::object!(OptionalElementOfImplCorpusTypeListElementOfImplCorpusType, mut seed => DomainBaseStmtSpecVector::maybe_get_random_seed(self, seed.p(), prng));
            if seed.to_bool() {
                ret.construct_copy(seed.deref_mut());
                return;
            }
        }
        let size = ContainerOfImplBaseOpKind::choose_random_initial_size(self, prng);
        ret.construct();
        let _val = rt::guard(ret);
        while ret.size() < size {
            ret.insert(
                ListConstIteratorElementOfImplCorpusType::from___list_iterator(ret.end_mut()),
                Ptr::to(&mut self.inner.init_stmt_spec(prng)),
            );
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx_stmt_spec(
        &self,
        ret: Ptr<StatusOr<ListElementOfImplCorpusType>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<SequenceContainerOfImplStmtSpec>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        if ctx.is_resource_exhausted() {
            if ContainerOfImplBaseOpKind::min_size(self) > 0 {
                ctx.fail_with_budget_exceeded();
                {
                    rt::object!(Status, t = ctx.status());
                    ret.construct_from_status(t);
                }
                return;
            }
            {
                rt::object!(t = ListElementOfImplCorpusType::construct());
                ret.construct_from_value_2(t);
            }
            return;
        }
        {
            rt::object!(OptionalElementOfImplCorpusTypeListElementOfImplCorpusType, mut seed => DomainBaseStmtSpecVector::maybe_get_random_seed(self, seed.p(), prng));
            if seed.to_bool() {
                ret.construct_from_value_2(seed.deref_move());
                return;
            }
        }
        let size = ContainerOfImplBaseOpKind::choose_random_initial_size(self, prng);
        rt::object!(val = ListElementOfImplCorpusType::construct());
        while val.size() < size {
            rt::object!(StatusOrElementOfImplCorpusTypeTupleElementOfImplCorpusType, mut elem = self.inner.init_with_traversal_ctx_stmt_spec(prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<AggregateOfImplOpKind>::new(ctx)).0)));
            if !elem.ok() {
                if val.size() >= ContainerOfImplBaseOpKind::min_size(self) {
                    ret.construct_from_value_2(val);
                    return;
                }
                {
                    rt::object!(Status, t = elem.status_move());
                    ret.construct_from_status(t);
                }
                return;
            }
            val.insert(
                ListConstIteratorElementOfImplCorpusType::from___list_iterator(val.end_mut()),
                (*elem.p().cast::<OperatorBaseElementOfImplCorpusTypeTupleElementOfImplCorpusType>()).deref_move(),
            );
        }
        ret.construct_from_value_2(val);
    }

    #[inline]
    pub unsafe fn grow_one(&self, val: Ptr<ListElementOfImplCorpusType>, prng: BitGenRef) {
        val.insert(
            ListConstIteratorElementOfImplCorpusType::from___list_iterator(choose_position_list(
                val,
                IncludeEnd::Yes,
                prng,
            )),
            Ptr::to(&mut self.inner.init_stmt_spec(prng)),
        );
    }

    #[inline]
    pub unsafe fn mutate_element(
        &self,
        p1: Ptr<ListElementOfImplCorpusType>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        it: ListIteratorElementOfImplCorpusType,
    ) {
        self.inner.mutate::<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>(
            it.deref(),
            prng,
            metadata,
            only_shrink,
        );
    }
}

impl SequenceContainerOfImplBaseRecursionGroup {
    #[inline]
    pub unsafe fn init(&self, ret: Ptr<list<VariantVariant, allocator<VariantVariant>>>, prng: BitGenRef) {
        {
            rt::object!(OptionalTupleVariantList, mut seed => DomainBaseRecursionGroup::maybe_get_random_seed(self, seed.p(), prng));
            if seed.to_bool() {
                ret.construct_copy(seed.deref_mut());
                return;
            }
        }
        let size = ContainerOfImplBaseRecursionGroup::choose_random_initial_size(self, prng);
        ret.construct();
        let _val = rt::guard(ret);
        while ret.size() < size {
            let a = __list_const_iterator::from___list_iterator(ret.end_mut());
            rt::object!(VariantVariant, t = self.inner.init(prng));
            ret.insert(a, t);
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn grow_one(&self, val: Ptr<list<VariantVariant, allocator<VariantVariant>>>, prng: BitGenRef) {
        let a = __list_const_iterator::from___list_iterator(choose_position_list(val, IncludeEnd::Yes, prng));
        rt::object!(VariantVariant, t = self.inner.init(prng));
        val.insert(a, t);
    }

    #[inline]
    pub unsafe fn mutate_element(
        &self,
        p1: Ptr<list<VariantVariant, allocator<VariantVariant>>>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        it: __list_iterator<VariantVariant>,
    ) {
        self.inner.mutate(it.deref(), prng, metadata, only_shrink);
    }
}

impl SequenceContainerOfImplBaseSubType {
    #[inline]
    pub unsafe fn init(
        &self,
        ret: Ptr<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>,
        prng: BitGenRef,
    ) {
        {
            rt::object!(OptionalVariantTuple, mut seed => DomainBaseSubType::maybe_get_random_seed(self, seed.p(), prng));
            if seed.to_bool() {
                ret.construct_copy(seed.deref_mut());
                return;
            }
        }
        let size = ContainerOfImplBaseSubType::choose_random_initial_size(self, prng);
        ret.construct();
        let _val = rt::guard(ret);
        while ret.size() < size {
            let a = __list_const_iterator::from___list_iterator(ret.end_mut());
            rt::object!(TupleElementOfImplCorpusTypeVariantList, t = self.inner.init_constructor_of_closure(prng));
            ret.insert(a, t);
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx_sub_type(
        &self,
        ret: Ptr<
            StatusOr<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>,
        >,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<SequenceContainerOfImplConstructorOfClosureSubType>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        if ctx.is_resource_exhausted() {
            if ContainerOfImplBaseSubType::min_size(self) > 0 {
                ctx.fail_with_budget_exceeded();
                {
                    rt::object!(Status, t = ctx.status());
                    ret.construct_from_status(t);
                }
                return;
            }
            {
                rt::object!(
                    t = list::<
                        TupleElementOfImplCorpusTypeVariantList,
                        allocator<TupleElementOfImplCorpusTypeVariantList>,
                    >::construct()
                );
                ret.construct_from_value_2(t);
            }
            return;
        }
        {
            rt::object!(OptionalVariantTuple, mut seed => DomainBaseSubType::maybe_get_random_seed(self, seed.p(), prng));
            if seed.to_bool() {
                ret.construct_from_value_2(seed.deref_move());
                return;
            }
        }
        let size = ContainerOfImplBaseSubType::choose_random_initial_size(self, prng);
        rt::object!(val = list::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::construct());
        while val.size() < size {
            rt::object!(StatusOr<TupleElementOfImplCorpusTypeVariantList>, elem => <DomainBase<MapImplBoolArbitraryImpl, SubType, TupleElementOfImplCorpusTypeVariantList>>::init_with_traversal_ctx(&self.inner, elem, prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<MapImplBoolArbitraryImpl>::new(ctx)).0)));
            if !elem.ok() {
                if val.size() >= ContainerOfImplBaseSubType::min_size(self) {
                    ret.construct_from_value_2(val);
                    return;
                }
                {
                    rt::object!(Status, t = elem.status_move());
                    ret.construct_from_status(t);
                }
                return;
            }
            val.insert(
                __list_const_iterator::from___list_iterator(val.end_mut()),
                (*elem.cast::<OperatorBase<TupleElementOfImplCorpusTypeVariantList>>()).deref_move(),
            );
        }
        ret.construct_from_value_2(val);
    }

    #[inline]
    pub unsafe fn grow_one(
        &self,
        val: Ptr<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>,
        prng: BitGenRef,
    ) {
        let a = __list_const_iterator::from___list_iterator(choose_position_list(val, IncludeEnd::Yes, prng));
        rt::object!(TupleElementOfImplCorpusTypeVariantList, t = self.inner.init_constructor_of_closure(prng));
        val.insert(a, t);
    }

    #[inline]
    pub unsafe fn mutate_element(
        &self,
        p1: Ptr<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        it: __list_iterator<TupleElementOfImplCorpusTypeVariantList>,
    ) {
        self.inner.mutate(it.deref(), prng, metadata, only_shrink);
    }
}

impl<InnerDomain: Copy>
    SequenceContainerOfImplBase<
        string,
        InnerDomain,
        string,
        ContainerDictionary<string>,
        optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
    >
{
    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<string>>,
        prng: BitGenRef,
        ctx: Ptr<
            InitTraversalContext<
                SequenceContainerOfImpl<
                    string,
                    InnerDomain,
                    string,
                    ContainerDictionary<string>,
                    optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                >,
            >,
        >,
    ) where
        InitTraversalContext<InnerDomain>: rt::Destroy,
        TraversalContext<
            SequenceContainerOfImpl<
                string,
                InnerDomain,
                string,
                ContainerDictionary<string>,
                optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
            >,
        >: FailWithBudgetExceeded_5,
        ContainerOfImplBase<
            SequenceContainerOfImpl<
                string,
                InnerDomain,
                string,
                ContainerDictionary<string>,
                optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
            >,
            string,
            InnerDomain,
            string,
            ContainerDictionary<string>,
            optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >: aggregate_of_impl::ValidateCorpusValue<string>,
        SequenceContainerOfImpl<
            string,
            InnerDomain,
            string,
            ContainerDictionary<string>,
            optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >: HasProbabilityToReturnSeed_12,
        DomainBase<InnerDomain, i8, i8, vector<i8, allocator<i8>>, vector<i8, allocator<i8>>>:
            aggregate_of_impl::InitWithTraversalCtx<i8, StatusOrData_2<i8>, InitTraversalContext<InnerDomain>>,
    {
        fuzztest_return_if_not_ok!(ctx, ret);
        if ctx.is_resource_exhausted() {
            if self.min_size() > 0 {
                <TraversalContext<
                    SequenceContainerOfImpl<
                        string,
                        InnerDomain,
                        string,
                        ContainerDictionary<string>,
                        optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                    >,
                > as FailWithBudgetExceeded_5>::fail_with_budget_exceeded(&ctx);
                {
                    rt::object!(Status, t = ctx.status());
                    ret.construct_from_status(t);
                }
                return;
            }
            ret.construct_from_value(Ptr::to(&mut rt::scoped(string::new()).0));
            return;
        }
        {
            rt::object!(OptionalStringBasicString, mut seed = self.maybe_get_random_seed_bit_gen_ref_6(prng));
            if seed.to_bool() {
                ret.construct_from_value(seed.deref_move());
                return;
            }
        }
        let size = self.choose_random_initial_size(prng);
        rt::scoped!(string, val = string::new());
        while val.size() < size {
            rt::object!(StatusOr<i8, StatusOrData_2<i8>>, mut elem => <DomainBase<InnerDomain, i8, i8, vector<i8, allocator<i8>>, vector<i8, allocator<i8>>> as aggregate_of_impl::InitWithTraversalCtx<i8, StatusOrData_2<i8>, InitTraversalContext<InnerDomain>>>::init_with_traversal_ctx(&self.inner.p().cast::<DomainBase<InnerDomain, i8, i8, vector<i8, allocator<i8>>, vector<i8, allocator<i8>>>>(), elem.p(), prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<InnerDomain>::new(ctx)).0)));
            if !elem.ok() {
                if val.size() >= self.min_size() {
                    ret.construct_from_value(val.p());
                    return;
                }
                {
                    rt::object!(Status, t = elem.status_move());
                    ret.construct_from_status(t);
                }
                return;
            }
            val.insert_wrap_iter(
                __wrap_iter::from_ptr(val.end_mut()),
                *(*elem.p().cast::<OperatorBase<i8>>()).deref_move_2(),
            );
        }
        ret.construct_from_value(val.p());
    }

    #[inline]
    pub unsafe fn count_number_of_fields(&self, val: Ptr<string>) -> usize {
        let mut total_weight: usize = 0;
        for i in rt::each(val.begin_mut().__i, val.end_mut().__i) {
            total_weight = total_weight.wrapping_add(
                self.inner
                    .p()
                    .cast::<DomainBase<InnerDomain, i8, i8, vector<i8, allocator<i8>>, vector<i8, allocator<i8>>>>()
                    .count_number_of_fields(i),
            );
        }
        total_weight
    }

    #[inline]
    pub unsafe fn mutate_selected_field(
        &self,
        val: Ptr<string>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        for i in rt::each(val.begin_mut().__i, val.end_mut().__i) {
            field_counter = field_counter.wrapping_add(
                self.inner
                    .p()
                    .cast::<DomainBase<InnerDomain, i8, i8, vector<i8, allocator<i8>>, vector<i8, allocator<i8>>>>()
                    .mutate_selected_field(
                        i,
                        prng,
                        metadata,
                        only_shrink,
                        selected_field_index.wrapping_sub(field_counter),
                    ),
            );
            if field_counter >= selected_field_index {
                break;
            }
        }
        field_counter
    }
}

impl<T: Copy, InnerDomain: Copy>
    SequenceContainerOfImplBase<
        vector<T, allocator<T>>,
        InnerDomain,
        vector<T, allocator<T>>,
        ContainerDictionary<vector<T, allocator<T>>>,
        optional<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn init_with_traversal_ctx<U: Copy>(
        &self,
        ret: Ptr<StatusOr<vector<T, allocator<T>>>>,
        prng: BitGenRef,
        ctx: Ptr<
            InitTraversalContext<
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    InnerDomain,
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
        >,
    ) where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        __split_buffer<vector<T, allocator<T>>>: rt::Destroy,
        optional<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy + Emplace<T, T>,
        StatusOr<T, U>: rt::Destroy + Ok + aggregate_of_impl::Status,
        InitTraversalContext<InnerDomain>: rt::Destroy,
        TraversalContext<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                InnerDomain,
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
        >: FailWithBudgetExceeded_3,
        DomainBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                InnerDomain,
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
        ContainerOfImplBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                InnerDomain,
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
            InnerDomain,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >: aggregate_of_impl::ValidateCorpusValue<vector<T, allocator<T>>>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: functional::Assign,
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            InnerDomain,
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
        DomainBase<InnerDomain, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>:
            aggregate_of_impl::InitWithTraversalCtx<T, U, InitTraversalContext<InnerDomain>>,
        OperatorBase<T>: Deref_3<T>,
    {
        fuzztest_return_if_not_ok!(ctx, ret);
        if ctx.is_resource_exhausted() {
            if self.min_size() > 0 {
                <TraversalContext<
                    SequenceContainerOfImpl<
                        vector<T, allocator<T>>,
                        InnerDomain,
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
                > as FailWithBudgetExceeded_3>::fail_with_budget_exceeded(&ctx);
                {
                    rt::object!(Status, t = ctx.status());
                    ret.construct_from_status(t);
                }
                return;
            }
            ret.construct_from_value(Ptr::to(&mut rt::scoped(vector::<T, allocator<T>>::new()).0));
            return;
        }
        {
            rt::object!(optional<vector<T, allocator<T>>, __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>>, mut seed = self.maybe_get_random_seed_bit_gen_ref_6(prng));
            if seed.to_bool() {
                ret.construct_from_value(seed.deref_move());
                return;
            }
        }
        let size = self.choose_random_initial_size(prng);
        rt::scoped!(vector<T, allocator<T>>, val = vector::<T, allocator<T>>::new());
        while val.size() < size {
            rt::object!(StatusOr<T, U>, mut elem => <DomainBase<InnerDomain, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>> as aggregate_of_impl::InitWithTraversalCtx<T, U, InitTraversalContext<InnerDomain>>>::init_with_traversal_ctx(&self.inner.p().cast::<DomainBase<InnerDomain, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>>(), elem.p(), prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<InnerDomain>::new(ctx)).0)));
            if !<StatusOr<T, U> as Ok>::ok(&elem) {
                if val.size() >= self.min_size() {
                    ret.construct_from_value(val.p());
                    return;
                }
                {
                    rt::object!(Status, t => <StatusOr<T, U> as aggregate_of_impl::Status>::status(&elem, t));
                    ret.construct_from_status(t);
                }
                return;
            }
            val.insert(
                __wrap_iter::from_ptr(val.end_mut()),
                <OperatorBase<T> as Deref_3<T>>::deref(&(*elem.p().cast::<OperatorBase<T>>())),
            );
        }
        ret.construct_from_value(val.p());
    }

    #[inline]
    pub unsafe fn count_number_of_fields(&self, val: Ptr<vector<T, allocator<T>>>) -> usize {
        let mut total_weight: usize = 0;
        for i in rt::each(val.begin_mut().__i, val.end_mut().__i) {
            total_weight = total_weight.wrapping_add(
                self.inner
                    .p()
                    .cast::<DomainBase<InnerDomain, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>>()
                    .count_number_of_fields(i),
            );
        }
        total_weight
    }

    #[inline]
    pub unsafe fn mutate_selected_field(
        &self,
        val: Ptr<vector<T, allocator<T>>>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        for i in rt::each(val.begin_mut().__i, val.end_mut().__i) {
            field_counter = field_counter.wrapping_add(
                self.inner
                    .p()
                    .cast::<DomainBase<InnerDomain, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>>()
                    .mutate_selected_field(
                        i,
                        prng,
                        metadata,
                        only_shrink,
                        selected_field_index.wrapping_sub(field_counter),
                    ),
            );
            if field_counter >= selected_field_index {
                break;
            }
        }
        field_counter
    }
}

impl<T: Copy, InnerDomain: Copy, U: Copy>
    SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>
{
    #[inline]
    pub unsafe fn init_with_traversal_ctx<V: Copy>(
        &self,
        ret: Ptr<StatusOr<list<U, allocator<U>>>>,
        prng: BitGenRef,
        ctx: Ptr<
            InitTraversalContext<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>>,
        >,
    ) where
        list<U, allocator<U>>: rt::Destroy,
        optional<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >: rt::Destroy,
        StatusOr<U, V>: rt::Destroy + Ok + aggregate_of_impl::Status,
        InitTraversalContext<InnerDomain>: rt::Destroy,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        TraversalContext<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>>:
            FailWithBudgetExceeded,
        DomainBase<InnerDomain, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>:
            aggregate_of_impl::InitWithTraversalCtx<U, V, InitTraversalContext<InnerDomain>>,
        __list_imp<U, allocator<U>>: CreateNode<U, U, U> + CreateNode<U, U, Ptr<U>>,
        OperatorBase<U>: Deref_3<U>,
        DomainBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
            vector<T, allocator<T>>,
            list<U, allocator<U>>,
        >: WithSeeds<
                vector<T, allocator<T>>,
                SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
            >,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: functional::Assign,
        SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>:
            HasProbabilityToReturnSeed<vector<T, allocator<T>>, list<U, allocator<U>>>,
    {
        fuzztest_return_if_not_ok!(ctx, ret);
        if ctx.is_resource_exhausted() {
            if self.min_size() > 0 {
                <TraversalContext<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>> as FailWithBudgetExceeded>::fail_with_budget_exceeded(&ctx, );
                {
                    rt::object!(Status, t = ctx.status());
                    ret.construct_from_status(t);
                }
                return;
            }
            {
                rt::object!(t = list::<U, allocator<U>>::construct());
                ret.construct_from_value_2(t);
            }
            return;
        }
        {
            rt::object!(optional<list<U, allocator<U>>, __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>>, mut seed = self.maybe_get_random_seed(prng));
            if seed.to_bool() {
                ret.construct_from_value_2(seed.deref_move());
                return;
            }
        }
        let size = self.choose_random_initial_size(prng);
        rt::object!(val = list::<U, allocator<U>>::construct());
        while val.size() < size {
            rt::object!(StatusOr<U, V>, mut elem => <DomainBase<InnerDomain, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>> as aggregate_of_impl::InitWithTraversalCtx<U, V, InitTraversalContext<InnerDomain>>>::init_with_traversal_ctx(&self.inner.p().cast::<DomainBase<InnerDomain, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>>(), elem.p(), prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<InnerDomain>::new(ctx)).0)));
            if !<StatusOr<U, V> as Ok>::ok(&elem) {
                if val.size() >= self.min_size() {
                    ret.construct_from_value_2(val);
                    return;
                }
                {
                    rt::object!(Status, t => <StatusOr<U, V> as aggregate_of_impl::Status>::status(&elem, t));
                    ret.construct_from_status(t);
                }
                return;
            }
            val.insert(
                __list_const_iterator::from___list_iterator(val.end_mut()),
                <OperatorBase<U> as Deref_3<U>>::deref(&(*elem.p().cast::<OperatorBase<U>>())),
            );
        }
        ret.construct_from_value_2(val);
    }

    #[inline]
    pub unsafe fn count_number_of_fields(&self, val: Ptr<list<U, allocator<U>>>) -> usize {
        let mut total_weight: usize = 0;
        let begin = val.begin_mut();
        let end = val.end_mut();
        while ne(begin, end) {
            let i = begin.deref();
            total_weight = total_weight.wrapping_add(
                self.inner
                    .p()
                    .cast::<DomainBase<InnerDomain, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>>()
                    .count_number_of_fields(i),
            );
            begin.inc();
        }
        total_weight
    }

    #[inline]
    pub unsafe fn mutate_selected_field(
        &self,
        val: Ptr<list<U, allocator<U>>>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        let begin = val.begin_mut();
        let end = val.end_mut();
        while ne(begin, end) {
            let i = begin.deref();
            field_counter = field_counter.wrapping_add(
                self.inner
                    .p()
                    .cast::<DomainBase<InnerDomain, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>>()
                    .mutate_selected_field(
                        i,
                        prng,
                        metadata,
                        only_shrink,
                        selected_field_index.wrapping_sub(field_counter),
                    ),
            );
            if field_counter >= selected_field_index {
                break;
            }
            begin.inc();
        }
        field_counter
    }
}

impl<T: Copy, U: Copy>
    SequenceContainerOfImplBase<
        T,
        ArbitraryImpl<U>,
        T,
        ContainerDictionary<T>,
        optional<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn mutate_element(
        &self,
        p1: Ptr<T>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        it: __wrap_iter<Ptr<U>>,
    ) where
        ArbitraryImpl<U>: MutateI8<U>,
    {
        <ArbitraryImpl<U> as MutateI8<U>>::mutate(&self.inner, it.deref(), prng, metadata, only_shrink);
    }
}

impl<T: Copy, U: Copy>
    SequenceContainerOfImplBase<
        T,
        InRangeImpl<U>,
        T,
        ContainerDictionary<T>,
        optional<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn mutate_element(
        &self,
        p1: Ptr<T>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        it: __wrap_iter<Ptr<U>>,
    ) where
        InRangeImpl<U>: MutateI8_2<U>,
    {
        <InRangeImpl<U> as MutateI8_2<U>>::mutate(&self.inner, it.deref(), prng, metadata, only_shrink);
    }
}

pub trait Init_2: Sized {
    unsafe fn init(&self, ret: Ptr<CopyableAny>, prng: BitGenRef);
}

rt::forward!(SequenceContainerOfImplBaseI8CharTraits as aggregate_of_impl::Init<string>: init(&self, ret: Ptr<string>, prng: BitGenRef) = Self::init);
rt::forward!(SequenceContainerOfImplBaseI8Allocator as aggregate_of_impl::Init<string>: init(&self, ret: Ptr<string>, prng: BitGenRef) = Self::init);

impl<T: Copy> aggregate_of_impl::Init<list<CopyableAny, allocator<CopyableAny>>>
    for SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>
where
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
    Domain<T>:
        Init_2 + FromValue<T, (), (), (), (), ()> + ValidateCorpusValueCopyableAnyCopyableAny<(), (), (), (), ()>,
    DomainBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        vector<T, allocator<T>>,
        list<CopyableAny, allocator<CopyableAny>>,
    >: ReportBadSeedAndExit<vector<T, allocator<T>>>,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: functional::Assign,
    SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>:
        HasProbabilityToReturnSeed<vector<T, allocator<T>>, list<CopyableAny, allocator<CopyableAny>>>,
{
    #[inline(always)]
    unsafe fn init(&self, ret: Ptr<list<CopyableAny, allocator<CopyableAny>>>, prng: BitGenRef) {
        <SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>>::init(self, ret, prng)
    }
}

rt::forward!(SequenceContainerOfImplBaseI32 as aggregate_of_impl::Init<vector<i32, allocator<i32>>>: init(&self, ret: Ptr<vector<i32, allocator<i32>>>, prng: BitGenRef) = Self::init);

impl<T: Copy> aggregate_of_impl::Init<vector<T, allocator<T>>>
    for SequenceContainerOfImplBase<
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
    >
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
    __split_buffer<vector<T, allocator<T>>>: rt::Destroy,
    optional<
        vector<T, allocator<T>>,
        __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
    >: rt::Destroy,
    vector<T, allocator<T>>: rt::Destroy + Emplace<T, T>,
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
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: functional::Assign,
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
    #[inline(always)]
    unsafe fn init(&self, ret: Ptr<vector<T, allocator<T>>>, prng: BitGenRef) {
        SequenceContainerOfImplBase::<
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
        >::init(self, ret, prng)
    }
}

impl<W: Copy, T: Copy, U: Copy, V: Copy, X: Copy> aggregate_of_impl::Init<list<W, allocator<W>>>
    for SequenceContainerOfImplBase<
        vector<T, allocator<T>>,
        MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
        list<W, allocator<W>>,
    >
where
    optional<
        list<W, allocator<W>>,
        __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
    >: rt::Destroy,
    list<W, allocator<W>>: rt::Destroy,
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
    __split_buffer<list<W, allocator<W>>>: rt::Destroy,
    __list_imp<W, allocator<W>>: CreateNode<W, W, Ptr<W>> + CreateNode<W, W, W> + DeleteNode<W, ()>,
    DomainBase<MapImpl<U, V, T, W, X, vector<T, allocator<T>>>, T, W, vector<W, allocator<W>>, vector<T, allocator<T>>>:
        MaybeGetRandomSeed<W>,
    optional<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>>: ToBool + aggregate_of_impl::Deref<W> + Deref<W>,
    DomainBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            list<W, allocator<W>>,
        >,
        vector<T, allocator<T>>,
        list<W, allocator<W>>,
    >: ReportBadSeedAndExit<vector<T, allocator<T>>>,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: functional::Assign,
    SequenceContainerOfImpl<
        vector<T, allocator<T>>,
        MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
        list<W, allocator<W>>,
    >: HasProbabilityToReturnSeed<vector<T, allocator<T>>, list<W, allocator<W>>>,
    MapImpl<U, V, T, W, X, vector<T, allocator<T>>>: ValidateCorpusValue<W>,
    MapImplInitClosure<U, V>: CallWithInner<V, W>,
    Ptr<X>: Get<V, V>,
{
    #[inline(always)]
    unsafe fn init(&self, ret: Ptr<list<W, allocator<W>>>, prng: BitGenRef) {
        <SequenceContainerOfImplBase<
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            list<W, allocator<W>>,
        >>::init(self, ret, prng)
    }
}

impl<W: Copy, T: Copy, U: Copy, V: Copy, X: Copy> aggregate_of_impl::Init<list<W, allocator<W>>>
    for SequenceContainerOfImplBase<
        vector<T, allocator<T>>,
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
        list<W, allocator<W>>,
    >
where
    optional<
        list<W, allocator<W>>,
        __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
    >: rt::Destroy,
    list<W, allocator<W>>: rt::Destroy,
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
    __split_buffer<list<W, allocator<W>>>: rt::Destroy,
    __list_imp<W, allocator<W>>: CreateNode<W, W, Ptr<W>> + CreateNode<W, W, W> + DeleteNode<W, ()>,
    DomainBase<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>, T, W>: MaybeGetRandomSeed<W>,
    optional<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>>: ToBool + aggregate_of_impl::Deref<W> + Deref<W>,
    AggregateOfImplInitClosure_2<T, { RequireCustomCorpusType::Yes as i32 }, U, V>:
        CallWith2InnerDriverActionKind<U, V, W>,
    Ptr<X>: aggregate_of_impl::Get<U, 0, U, V> + aggregate_of_impl::Get<V, 1, U, V>,
    DomainBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list<W, allocator<W>>,
        >,
        vector<T, allocator<T>>,
        list<W, allocator<W>>,
    >: ReportBadSeedAndExit<vector<T, allocator<T>>>,
    AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>: ValidateCorpusValueCopyableAny<W>,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: functional::Assign,
    SequenceContainerOfImpl<
        vector<T, allocator<T>>,
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
        list<W, allocator<W>>,
    >: HasProbabilityToReturnSeed<vector<T, allocator<T>>, list<W, allocator<W>>>,
    AggregateOfImplFromValueClosure<T, AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>>:
        CallWithUsize_3<W>,
{
    #[inline(always)]
    unsafe fn init(&self, ret: Ptr<list<W, allocator<W>>>, prng: BitGenRef) {
        <SequenceContainerOfImplBase<
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list<W, allocator<W>>,
        >>::init(self, ret, prng)
    }
}

rt::forward!(SequenceContainerOfImplBaseU8InRangeImpl as aggregate_of_impl::Init<list<TupleU8ListU8, allocator<TupleU8ListU8>>>: init(&self, ret: Ptr<list<TupleU8ListU8, allocator<TupleU8ListU8>>>, prng: BitGenRef) = Self::init);
rt::forward!(SequenceContainerOfImplBaseOpKind as aggregate_of_impl::Init<ListElementOfImplCorpusType>: init(&self, ret: Ptr<ListElementOfImplCorpusType>, prng: BitGenRef) = Self::init);
rt::forward!(SequenceContainerOfImplBaseSyntheticModuleKind as aggregate_of_impl::Init<list<ElementOfImplCorpusType, allocator<usize>>>: init(&self, ret: Ptr<list<ElementOfImplCorpusType, allocator<usize>>>, prng: BitGenRef) = Self::init);
rt::forward!(SequenceContainerOfImplBaseRecursionGroup as aggregate_of_impl::Init<list<VariantVariant, allocator<VariantVariant>>>: init(&self, ret: Ptr<list<VariantVariant, allocator<VariantVariant>>>, prng: BitGenRef) = Self::init);
rt::forward!(SequenceContainerOfImplBaseSubType as aggregate_of_impl::Init<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>: init(&self, ret: Ptr<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>, prng: BitGenRef) = Self::init);

pub trait InitWithTraversalCtx<T>: Sized {
    unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<T>>,
        prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<Self>>,
    );
}

pub trait FailWithBudgetExceeded_5: Sized {
    unsafe fn fail_with_budget_exceeded(&self);
}

pub trait FailWithBudgetExceeded_2: Sized {
    unsafe fn fail_with_budget_exceeded(&self);
}

pub trait FailWithBudgetExceeded_3: Sized {
    unsafe fn fail_with_budget_exceeded(&self);
}

pub trait FailWithBudgetExceeded: Sized {
    unsafe fn fail_with_budget_exceeded(&self);
}

pub trait FailWithBudgetExceeded_4: Sized {
    unsafe fn fail_with_budget_exceeded(&self);
}

rt::forward!(SequenceContainerOfImplBaseI8CharTraits as InitWithTraversalCtxU8<string, string, ArbitraryImpl<i8>, ContainerDictionary<string>, optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>, ()>: init_with_traversal_ctx(&self, ret: Ptr<StatusOr<string>>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<SequenceContainerOfImplI8ArbitraryImpl>>) = Self::init_with_traversal_ctx);
rt::forward!(SequenceContainerOfImplBaseI8Allocator as InitWithTraversalCtxU8<string, string, InRangeImpl<i8>, ContainerDictionary<string>, optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>, ()>: init_with_traversal_ctx(&self, ret: Ptr<StatusOr<string>>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<SequenceContainerOfImplI8InRangeImpl>>) = Self::init_with_traversal_ctx);

impl<T: Copy>
    InitWithTraversalCtxU8<
        list<CopyableAny, allocator<CopyableAny>>,
        vector<T, allocator<T>>,
        Domain<T>,
        bool,
        optional_2<bool>,
        (),
    > for SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>
where
    InitTraversalContext<Domain<T>>: rt::Destroy,
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
    TraversalContext<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
    >: FailWithBudgetExceeded_2,
    Domain<T>: InitWithTraversalCtxDomain
        + FromValue<T, (), (), (), (), ()>
        + ValidateCorpusValueCopyableAnyCopyableAny<(), (), (), (), ()>,
    DomainBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        vector<T, allocator<T>>,
        list<CopyableAny, allocator<CopyableAny>>,
    >: ReportBadSeedAndExit<vector<T, allocator<T>>>,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: functional::Assign,
    SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>:
        HasProbabilityToReturnSeed<vector<T, allocator<T>>, list<CopyableAny, allocator<CopyableAny>>>,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<list<CopyableAny, allocator<CopyableAny>>>>,
        prng: BitGenRef,
        ctx: Ptr<
            InitTraversalContext<
                SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            >,
        >,
    ) {
        <SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>>::init_with_traversal_ctx_bit_gen_ref(self, ret, prng, ctx)
    }
}

rt::forward!(SequenceContainerOfImplBaseI32 as InitWithTraversalCtxU8<vector<i32, allocator<i32>>, vector<i32, allocator<i32>>, InRangeImpl<i32>, ContainerDictionary<vector<i32, allocator<i32>>>, OptionalI32VectorDictionaryEntry, ()>: init_with_traversal_ctx(&self, ret: Ptr<StatusOr<vector<i32, allocator<i32>>>>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<SequenceContainerOfImplI32>>) = Self::init_with_traversal_ctx::<StatusOrData<i32>>);

impl<T: Copy, U: Copy>
    InitWithTraversalCtxU8<
        vector<T, allocator<T>>,
        vector<T, allocator<T>>,
        ArbitraryImpl<T>,
        ContainerDictionary<vector<T, allocator<T>>>,
        optional<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >,
        U,
    >
    for SequenceContainerOfImplBase<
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
    >
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
    __split_buffer<vector<T, allocator<T>>>: rt::Destroy,
    optional<
        vector<T, allocator<T>>,
        __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
    >: rt::Destroy,
    vector<T, allocator<T>>: rt::Destroy + Emplace<T, T>,
    StatusOr<T, U>: rt::Destroy + ConstructWithValue + ConstructInPlaceTDuration<T, T> + Ok + aggregate_of_impl::Status,
    InitTraversalContext<ArbitraryImpl<T>>: rt::Destroy,
    TraversalContext<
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
    >: FailWithBudgetExceeded_3,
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
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: functional::Assign,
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
    OperatorBase<T>: Deref_3<T>,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<vector<T, allocator<T>>>>,
        prng: BitGenRef,
        ctx: Ptr<
            InitTraversalContext<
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
        >,
    ) {
        SequenceContainerOfImplBase::<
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
        >::init_with_traversal_ctx::<U>(self, ret, prng, ctx)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    InitWithTraversalCtxU8<
        list<T, allocator<T>>,
        vector<U, allocator<U>>,
        MapImpl<V, W, U, T, X, vector<U, allocator<U>>>,
        bool,
        optional_2<bool>,
        Y,
    >
    for SequenceContainerOfImplBase<
        vector<U, allocator<U>>,
        MapImpl<V, W, U, T, X, vector<U, allocator<U>>>,
        list<T, allocator<T>>,
    >
where
    list<T, allocator<T>>: rt::Destroy,
    optional<
        list<T, allocator<T>>,
        __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
    >: rt::Destroy,
    StatusOr<T, Y>: rt::Destroy + Ok + aggregate_of_impl::Status,
    InitTraversalContext<MapImpl<V, W, U, T, X, vector<U, allocator<U>>>>: rt::Destroy,
    vector<vector<U, allocator<U>>, allocator<vector<U, allocator<U>>>>: rt::Destroy,
    __split_buffer<list<T, allocator<T>>>: rt::Destroy,
    TraversalContext<
        SequenceContainerOfImpl<
            vector<U, allocator<U>>,
            MapImpl<V, W, U, T, X, vector<U, allocator<U>>>,
            list<T, allocator<T>>,
        >,
    >: FailWithBudgetExceeded,
    DomainBase<MapImpl<V, W, U, T, X, vector<U, allocator<U>>>, U, T, vector<T, allocator<T>>, vector<U, allocator<U>>>:
        aggregate_of_impl::InitWithTraversalCtx<
                T,
                Y,
                InitTraversalContext<MapImpl<V, W, U, T, X, vector<U, allocator<U>>>>,
            >,
    __list_imp<T, allocator<T>>: CreateNode<T, T, T> + DeleteNode<T, ()> + CreateNode<T, T, Ptr<T>>,
    OperatorBase<T>: Deref_3<T>,
    optional<T, OptionalMoveBaseTrue<T, __optional_copy_base<T>>>: ToBool + Deref<T>,
    DomainBase<
        SequenceContainerOfImpl<
            vector<U, allocator<U>>,
            MapImpl<V, W, U, T, X, vector<U, allocator<U>>>,
            list<T, allocator<T>>,
        >,
        vector<U, allocator<U>>,
        list<T, allocator<T>>,
    >: ReportBadSeedAndExit<vector<U, allocator<U>>>,
    __policy_func<
        unsafe fn(*mut vector<vector<U, allocator<U>>, allocator<vector<U, allocator<U>>>>, *const __policy_storage),
    >: functional::Assign,
    SequenceContainerOfImpl<
        vector<U, allocator<U>>,
        MapImpl<V, W, U, T, X, vector<U, allocator<U>>>,
        list<T, allocator<T>>,
    >: HasProbabilityToReturnSeed<vector<U, allocator<U>>, list<T, allocator<T>>>,
    MapImpl<V, W, U, T, X, vector<U, allocator<U>>>: ValidateCorpusValue<T>,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<list<T, allocator<T>>>>,
        prng: BitGenRef,
        ctx: Ptr<
            InitTraversalContext<
                SequenceContainerOfImpl<
                    vector<U, allocator<U>>,
                    MapImpl<V, W, U, T, X, vector<U, allocator<U>>>,
                    list<T, allocator<T>>,
                >,
            >,
        >,
    ) {
        <SequenceContainerOfImplBase<
            vector<U, allocator<U>>,
            MapImpl<V, W, U, T, X, vector<U, allocator<U>>>,
            list<T, allocator<T>>,
        >>::init_with_traversal_ctx::<Y>(self, ret, prng, ctx)
    }
}

rt::forward!(SequenceContainerOfImplBaseSyntheticModuleKind as InitWithTraversalCtxU8<list<ElementOfImplCorpusType, allocator<usize>>, vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>, ElementOfImpl<SyntheticModuleKind>, bool, optional_2<bool>, ()>: init_with_traversal_ctx(&self, ret: Ptr<StatusOr<list<ElementOfImplCorpusType, allocator<usize>>>>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<SequenceContainerOfImplSyntheticModuleKind>>) = Self::init_with_traversal_ctx::<StatusOrData<usize>>);
rt::forward!(SequenceContainerOfImplBaseRecursionGroup as InitWithTraversalCtxU8<list<VariantVariant, allocator<VariantVariant>>, vector<RecursionGroup, allocator<RecursionGroup>>, OneOfImplRecursionGroup, bool, optional_2<bool>, ()>: init_with_traversal_ctx(&self, ret: Ptr<StatusOr<list<VariantVariant, allocator<VariantVariant>>>>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<SequenceContainerOfImplRecursionGroup>>) = Self::init_with_traversal_ctx::<StatusOrData<VariantVariant>>);

impl<W: Copy, T: Copy, U: Copy, V: Copy, X: Copy>
    InitWithTraversalCtxU8<
        list<W, allocator<W>>,
        vector<T, allocator<T>>,
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
        bool,
        optional_2<bool>,
        (),
    >
    for SequenceContainerOfImplBase<
        vector<T, allocator<T>>,
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
        list<W, allocator<W>>,
    >
where
    list<W, allocator<W>>: rt::Destroy,
    optional<
        list<W, allocator<W>>,
        __optional_move_base<list<W, allocator<W>>, __optional_destruct_base<list<W, allocator<W>>>>,
    >: rt::Destroy,
    StatusOr<W>: rt::Destroy,
    InitTraversalContext<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>>: rt::Destroy,
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
    __split_buffer<list<W, allocator<W>>>: rt::Destroy,
    TraversalContext<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list<W, allocator<W>>,
        >,
    >: FailWithBudgetExceeded_4,
    AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>:
        InitWithTraversalCtx<W> + ValidateCorpusValueCopyableAny<W>,
    __list_imp<W, allocator<W>>: CreateNode<W, W, W> + DeleteNode<W, ()> + CreateNode<W, W, Ptr<W>>,
    optional<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>>: ToBool + Deref<W>,
    DomainBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list<W, allocator<W>>,
        >,
        vector<T, allocator<T>>,
        list<W, allocator<W>>,
    >: ReportBadSeedAndExit<vector<T, allocator<T>>>,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: functional::Assign,
    SequenceContainerOfImpl<
        vector<T, allocator<T>>,
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
        list<W, allocator<W>>,
    >: HasProbabilityToReturnSeed<vector<T, allocator<T>>, list<W, allocator<W>>>,
    AggregateOfImplFromValueClosure<T, AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>>:
        CallWithUsize_3<W>,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<list<W, allocator<W>>>>,
        prng: BitGenRef,
        ctx: Ptr<
            InitTraversalContext<
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                    list<W, allocator<W>>,
                >,
            >,
        >,
    ) {
        <SequenceContainerOfImplBase<
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list<W, allocator<W>>,
        >>::init_with_traversal_ctx_bit_gen_ref(self, ret, prng, ctx)
    }
}

rt::forward!(SequenceContainerOfImplBaseOpKind as InitWithTraversalCtxU8<ListElementOfImplCorpusType, vector<StmtSpec, allocator<StmtSpec>>, AggregateOfImplOpKind, bool, optional_2<bool>, ()>: init_with_traversal_ctx(&self, ret: Ptr<StatusOr<ListElementOfImplCorpusType>>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<SequenceContainerOfImplStmtSpec>>) = Self::init_with_traversal_ctx_stmt_spec);
rt::forward!(SequenceContainerOfImplBaseSubType as InitWithTraversalCtxU8<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>, vector<SubType, allocator<SubType>>, MapImplBoolArbitraryImpl, bool, optional_2<bool>, ()>: init_with_traversal_ctx(&self, ret: Ptr<StatusOr<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>>, prng: BitGenRef, ctx: Ptr<InitTraversalContext<SequenceContainerOfImplConstructorOfClosureSubType>>) = Self::init_with_traversal_ctx_sub_type);

pub trait CountNumberOfFields: Sized {
    unsafe fn count_number_of_fields(&self, corpus_value: Ptr<CopyableAny>) -> usize;
}

impl<InnerDomain: Copy> domain_type_erasure::CountNumberOfFields<string>
    for SequenceContainerOfImplBase<
        string,
        InnerDomain,
        string,
        ContainerDictionary<string>,
        optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
    >
{
    #[inline(always)]
    unsafe fn count_number_of_fields(&self, val: Ptr<string>) -> usize {
        SequenceContainerOfImplBase::<
            string,
            InnerDomain,
            string,
            ContainerDictionary<string>,
            optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >::count_number_of_fields(self, val)
    }
}

impl<T: Copy, InnerDomain: Copy> domain_type_erasure::CountNumberOfFields<vector<T, allocator<T>>>
    for SequenceContainerOfImplBase<
        vector<T, allocator<T>>,
        InnerDomain,
        vector<T, allocator<T>>,
        ContainerDictionary<vector<T, allocator<T>>>,
        optional<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >,
    >
{
    #[inline(always)]
    unsafe fn count_number_of_fields(&self, val: Ptr<vector<T, allocator<T>>>) -> usize {
        SequenceContainerOfImplBase::<
            vector<T, allocator<T>>,
            InnerDomain,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >::count_number_of_fields(self, val)
    }
}

impl<U: Copy, T: Copy, InnerDomain: Copy> domain_type_erasure::CountNumberOfFields<list<U, allocator<U>>>
    for SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>
{
    #[inline(always)]
    unsafe fn count_number_of_fields(&self, val: Ptr<list<U, allocator<U>>>) -> usize {
        <SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>>::count_number_of_fields(self, val)
    }
}

pub trait MutateSelectedField: Sized {
    unsafe fn mutate_selected_field(
        &self,
        corpus_value: Ptr<CopyableAny>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize;
}

impl<InnerDomain: Copy> domain_type_erasure::MutateSelectedField<string>
    for SequenceContainerOfImplBase<
        string,
        InnerDomain,
        string,
        ContainerDictionary<string>,
        optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
    >
{
    #[inline(always)]
    unsafe fn mutate_selected_field(
        &self,
        val: Ptr<string>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        SequenceContainerOfImplBase::<
            string,
            InnerDomain,
            string,
            ContainerDictionary<string>,
            optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >::mutate_selected_field(self, val, prng, metadata, only_shrink, selected_field_index)
    }
}

impl<T: Copy, InnerDomain: Copy> domain_type_erasure::MutateSelectedField<vector<T, allocator<T>>>
    for SequenceContainerOfImplBase<
        vector<T, allocator<T>>,
        InnerDomain,
        vector<T, allocator<T>>,
        ContainerDictionary<vector<T, allocator<T>>>,
        optional<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >,
    >
{
    #[inline(always)]
    unsafe fn mutate_selected_field(
        &self,
        val: Ptr<vector<T, allocator<T>>>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        SequenceContainerOfImplBase::<
            vector<T, allocator<T>>,
            InnerDomain,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >::mutate_selected_field(self, val, prng, metadata, only_shrink, selected_field_index)
    }
}

impl<U: Copy, T: Copy, InnerDomain: Copy> domain_type_erasure::MutateSelectedField<list<U, allocator<U>>>
    for SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>
{
    #[inline(always)]
    unsafe fn mutate_selected_field(
        &self,
        val: Ptr<list<U, allocator<U>>>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        <SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>>::mutate_selected_field(self, val, prng, metadata, only_shrink, selected_field_index)
    }
}

impl<T: Copy> GrowOne<CopyableAny>
    for SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>
where
    Domain<T>: Init_2,
{
    #[inline(always)]
    unsafe fn grow_one(&self, val: Ptr<list<CopyableAny, allocator<CopyableAny>>>, prng: BitGenRef) {
        <SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>>::grow_one(self, val, prng)
    }
}

impl<W: Copy, T: Copy, U: Copy, V: Copy, X: Copy> GrowOne<W>
    for SequenceContainerOfImplBase<
        vector<T, allocator<T>>,
        MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
        list<W, allocator<W>>,
    >
where
    __list_imp<W, allocator<W>>: CreateNode<W, W, W>,
    DomainBase<MapImpl<U, V, T, W, X, vector<T, allocator<T>>>, T, W, vector<W, allocator<W>>, vector<T, allocator<T>>>:
        MaybeGetRandomSeed<W>,
    optional<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>>: ToBool + aggregate_of_impl::Deref<W>,
    MapImplInitClosure<U, V>: CallWithInner<V, W>,
    Ptr<X>: Get<V, V>,
{
    #[inline(always)]
    unsafe fn grow_one(&self, val: Ptr<list<W, allocator<W>>>, prng: BitGenRef) {
        <SequenceContainerOfImplBase<
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            list<W, allocator<W>>,
        >>::grow_one(self, val, prng)
    }
}

impl<W: Copy, T: Copy, U: Copy, V: Copy, X: Copy> GrowOne<W>
    for SequenceContainerOfImplBase<
        vector<T, allocator<T>>,
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
        list<W, allocator<W>>,
    >
where
    __list_imp<W, allocator<W>>: CreateNode<W, W, W>,
    DomainBase<AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>, T, W>: MaybeGetRandomSeed<W>,
    optional<W, OptionalMoveBaseTrue<W, __optional_copy_base<W>>>: ToBool + aggregate_of_impl::Deref<W>,
    AggregateOfImplInitClosure_2<T, { RequireCustomCorpusType::Yes as i32 }, U, V>:
        CallWith2InnerDriverActionKind<U, V, W>,
    Ptr<X>: aggregate_of_impl::Get<U, 0, U, V> + aggregate_of_impl::Get<V, 1, U, V>,
{
    #[inline(always)]
    unsafe fn grow_one(&self, val: Ptr<list<W, allocator<W>>>, prng: BitGenRef) {
        <SequenceContainerOfImplBase<
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list<W, allocator<W>>,
        >>::grow_one(self, val, prng)
    }
}

rt::forward!(SequenceContainerOfImplBaseU8InRangeImpl as GrowOne<TupleU8ListU8>: grow_one(&self, val: Ptr<list<TupleU8ListU8, allocator<TupleU8ListU8>>>, prng: BitGenRef) = Self::grow_one);
rt::forward!(SequenceContainerOfImplBaseOpKind as GrowOne<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>: grow_one(&self, val: Ptr<ListElementOfImplCorpusType>, prng: BitGenRef) = Self::grow_one);
rt::forward!(SequenceContainerOfImplBaseSyntheticModuleKind as GrowOne<ElementOfImplCorpusType>: grow_one(&self, val: Ptr<list<ElementOfImplCorpusType, allocator<usize>>>, prng: BitGenRef) = Self::grow_one);
rt::forward!(SequenceContainerOfImplBaseRecursionGroup as GrowOne<VariantVariant>: grow_one(&self, val: Ptr<list<VariantVariant, allocator<VariantVariant>>>, prng: BitGenRef) = Self::grow_one);
rt::forward!(SequenceContainerOfImplBaseSubType as GrowOne<TupleElementOfImplCorpusTypeVariantList>: grow_one(&self, val: Ptr<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>, prng: BitGenRef) = Self::grow_one);

pub trait Mutate<T>: Sized {
    unsafe fn mutate(&self, val: Ptr<T>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool);
}

impl<T: Copy> MutateElement<CopyableAny, (), ()>
    for SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>
where
    Domain<T>: MutateMut,
{
    #[inline(always)]
    unsafe fn mutate_element(
        &self,
        p1: Ptr<list<CopyableAny, allocator<CopyableAny>>>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        it: __list_iterator<CopyableAny>,
    ) {
        <SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>>::mutate_element(self, p1, prng, metadata, only_shrink, it)
    }
}

impl<W: Copy, T: Copy, U: Copy, V: Copy, X: Copy> MutateElement<W, (), ()>
    for SequenceContainerOfImplBase<
        vector<T, allocator<T>>,
        MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
        list<W, allocator<W>>,
    >
where
    MapImpl<U, V, T, W, X, vector<T, allocator<T>>>: Mutate<W>,
{
    #[inline(always)]
    unsafe fn mutate_element(
        &self,
        p1: Ptr<list<W, allocator<W>>>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        it: __list_iterator<W>,
    ) {
        <SequenceContainerOfImplBase<
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, X, vector<T, allocator<T>>>,
            list<W, allocator<W>>,
        >>::mutate_element(self, p1, prng, metadata, only_shrink, it)
    }
}

impl<W: Copy, T: Copy, U: Copy, V: Copy, X: Copy, Y: Copy, Z: Copy> MutateElement<W, Y, Z>
    for SequenceContainerOfImplBase<
        vector<T, allocator<T>>,
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
        list<W, allocator<W>>,
    >
where
    Ptr<W>: BindAggregate<tuple_2<Ptr<Y>, Ptr<Z>>>,
    SwitchClosure<
        2,
        AggregateOfImplMutateClosure<
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            tuple_2<Ptr<Y>, Ptr<Z>>,
        >,
    >: CallWithUsize<
        unsafe fn(
            *mut AggregateOfImplMutateClosure<
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                tuple_2<Ptr<Y>, Ptr<Z>>,
            >,
        ),
    >,
{
    #[inline(always)]
    unsafe fn mutate_element(
        &self,
        p1: Ptr<list<W, allocator<W>>>,
        prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        only_shrink: bool,
        it: __list_iterator<W>,
    ) {
        <SequenceContainerOfImplBase<
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list<W, allocator<W>>,
        >>::mutate_element::<Y, Z>(self, p1, prng, metadata, only_shrink, it)
    }
}

rt::forward!(SequenceContainerOfImplBaseU8InRangeImpl as MutateElement<TupleU8ListU8, (), ()>: mutate_element(&self, p1: Ptr<list<TupleU8ListU8, allocator<TupleU8ListU8>>>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool, it: __list_iterator<TupleU8ListU8>) = Self::mutate_element);
rt::forward!(SequenceContainerOfImplBaseOpKind as MutateElement<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, (), ()>: mutate_element(&self, p1: Ptr<ListElementOfImplCorpusType>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool, it: ListIteratorElementOfImplCorpusType) = Self::mutate_element);
rt::forward!(SequenceContainerOfImplBaseSyntheticModuleKind as MutateElement<ElementOfImplCorpusType, (), ()>: mutate_element(&self, p1: Ptr<list<ElementOfImplCorpusType, allocator<usize>>>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool, it: __list_iterator<ElementOfImplCorpusType>) = Self::mutate_element);
rt::forward!(SequenceContainerOfImplBaseRecursionGroup as MutateElement<VariantVariant, (), ()>: mutate_element(&self, p1: Ptr<list<VariantVariant, allocator<VariantVariant>>>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool, it: __list_iterator<VariantVariant>) = Self::mutate_element);
rt::forward!(SequenceContainerOfImplBaseSubType as MutateElement<TupleElementOfImplCorpusTypeVariantList, (), ()>: mutate_element(&self, p1: Ptr<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>, prng: BitGenRef, metadata: Ptr<MutationMetadata>, only_shrink: bool, it: __list_iterator<TupleElementOfImplCorpusTypeVariantList>) = Self::mutate_element);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImpl<T, InnerDomain, U, V = bool, W = optional_2<V>> {
    pub base: SequenceContainerOfImplBase<T, InnerDomain, U, V, W>,
}

rt::derives!([T: Copy, InnerDomain: Copy, U: Copy, V: Copy, W: Copy] SequenceContainerOfImpl<T, InnerDomain, U, V, W>, base: SequenceContainerOfImplBase<T, InnerDomain, U, V, W>);

pub type SequenceContainerOfImplI8ArbitraryImpl = SequenceContainerOfImpl<
    string,
    ArbitraryImpl<i8>,
    string,
    ContainerDictionary<string>,
    optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
>;

impl SequenceContainerOfImplI8ArbitraryImpl {
    #[inline]
    pub unsafe fn construct(&self) { SequenceContainerOfImplBaseI8CharTraits::construct(self); }
}

impl<T: Copy, InnerDomain: Copy, U: Copy, V: Copy, W: Copy> SequenceContainerOfImpl<T, InnerDomain, U, V, W> {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        ContainerOfImplBase<Self, T, InnerDomain, U, V, W>: ConstructMove,
    {
        SequenceContainerOfImplBase::<T, InnerDomain, U, V, W>::construct_move(self, other.cast());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>)
    where
        ContainerOfImplBase<Self, T, InnerDomain, U, V, W>: ConstructCopy,
    {
        SequenceContainerOfImplBase::<T, InnerDomain, U, V, W>::construct_copy(self, other.cast());
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        ContainerOfImplBase<Self, T, InnerDomain, U, V, W>: Destroy_2,
    {
        SequenceContainerOfImplBase::<T, InnerDomain, U, V, W>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_with_(&self, p1: Ptr<InnerDomain>)
    where
        InnerDomain: rt::Destroy + Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>,
        ContainerOfImplBase<Self, T, InnerDomain, U, V, W>: Construct<InnerDomain>,
    {
        SequenceContainerOfImplBase::<T, InnerDomain, U, V, W>::construct_with_inner(self, p1);
    }
}

pub type SequenceContainerOfImplI8InRangeImpl = SequenceContainerOfImpl<
    string,
    InRangeImpl<i8>,
    string,
    ContainerDictionary<string>,
    optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
>;

pub type SequenceContainerOfImplValue =
    SequenceContainerOfImpl<vector<Value, allocator<Value>>, Domain<Value>, list<CopyableAny, allocator<CopyableAny>>>;

pub type SequenceContainerOfImplI32 = SequenceContainerOfImpl<
    vector<i32, allocator<i32>>,
    InRangeImpl<i32>,
    vector<i32, allocator<i32>>,
    ContainerDictionary<vector<i32, allocator<i32>>>,
    OptionalI32VectorDictionaryEntry,
>;

pub type SequenceContainerOfImplU8 = SequenceContainerOfImpl<
    vector<u8, allocator<u8>>,
    ArbitraryImpl<u8>,
    vector<u8, allocator<u8>>,
    ContainerDictionary<vector<u8, allocator<u8>>>,
    OptionalU8DictionaryEntry,
>;

impl<T: Copy>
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
    >
{
    #[inline]
    pub unsafe fn construct_with_arbitrary_impl(&self, p1: Ptr<ArbitraryImpl<T>>)
    where
        DomainModel<Self, vector<T, allocator<T>>>: rt::Destroy + domain_base::Construct<Self>,
        ArbitraryImpl<T>: rt::Destroy,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: New,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    {
        SequenceContainerOfImplBase::<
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
        >::construct_with_inner_arbitrary_impl(self, p1);
    }
}

pub type SequenceContainerOfImplArbitraryBytesClosureU8 =
    SequenceContainerOfImpl<vector<u8, allocator<u8>>, MapImplI8, list<TupleI8, allocator<TupleI8>>>;

pub type SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl = SequenceContainerOfImpl<
    vector<u8, allocator<u8>>,
    MapImplI8InRangeImpl,
    list<TupleI8Variant, allocator<TupleI8Variant>>,
>;

pub type SequenceContainerOfImplU16 = SequenceContainerOfImpl<
    vector<u16, allocator<u16>>,
    ArbitraryImpl<u16>,
    vector<u16, allocator<u16>>,
    ContainerDictionary<vector<u16, allocator<u16>>>,
    OptionalU16DictionaryEntry,
>;

pub type SequenceContainerOfImplArbitraryBytesClosureU16 =
    SequenceContainerOfImpl<vector<u16, allocator<u16>>, MapImplI8_2, list<TupleI8, allocator<TupleI8>>>;

pub type SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl = SequenceContainerOfImpl<
    vector<u16, allocator<u16>>,
    MapImplI8InRangeImpl_2,
    list<TupleI8Variant, allocator<TupleI8Variant>>,
>;

pub type SequenceContainerOfImplDriverActionSpec = SequenceContainerOfImpl<
    vector<DriverActionSpec, allocator<DriverActionSpec>>,
    AggregateOfImplDriverActionKind,
    list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
>;

pub type SequenceContainerOfImplEdgeSpec = SequenceContainerOfImpl<
    vector<EdgeSpec, allocator<EdgeSpec>>,
    AggregateOfImplU8,
    list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
>;

pub type SequenceContainerOfImplSourceModuleSpec = SequenceContainerOfImpl<
    vector<SourceModuleSpec, allocator<SourceModuleSpec>>,
    AggregateOfImplU8InRangeImplSourceModuleSpec,
    list<TupleU8ListU8, allocator<TupleU8ListU8>>,
>;

pub type SequenceContainerOfImplStmtSpec =
    SequenceContainerOfImpl<vector<StmtSpec, allocator<StmtSpec>>, AggregateOfImplOpKind, ListElementOfImplCorpusType>;

pub type SequenceContainerOfImplSyntheticModuleKind = SequenceContainerOfImpl<
    vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
    ElementOfImpl<SyntheticModuleKind>,
    list<ElementOfImplCorpusType, allocator<usize>>,
>;

impl SequenceContainerOfImplSyntheticModuleKind {
    #[inline]
    pub unsafe fn construct_with_synthetic_module_kind(&self, p1: Ptr<ElementOfImpl<SyntheticModuleKind>>) {
        SequenceContainerOfImplBaseSyntheticModuleKind::construct_with_inner_synthetic_module_kind(self, p1);
    }
}

pub type SequenceContainerOfImplFuzzBinopOp = SequenceContainerOfImpl<
    vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
    Domain<FuzzBinopOp>,
    list<CopyableAny, allocator<CopyableAny>>,
>;

pub type SequenceContainerOfImplFieldType = SequenceContainerOfImpl<
    vector<FieldType, allocator<FieldType>>,
    AggregateOfImplConstructorOfClosure,
    list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
>;

pub type SequenceContainerOfImplModule = SequenceContainerOfImpl<
    vector<Module, allocator<Module>>,
    Domain<Module>,
    list<CopyableAny, allocator<CopyableAny>>,
>;

pub type SequenceContainerOfImplRecursionGroup = SequenceContainerOfImpl<
    vector<RecursionGroup, allocator<RecursionGroup>>,
    OneOfImplRecursionGroup,
    list<VariantVariant, allocator<VariantVariant>>,
>;

pub type SequenceContainerOfImplConstructorOfClosureSubType = SequenceContainerOfImpl<
    vector<SubType, allocator<SubType>>,
    MapImplBoolArbitraryImpl,
    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
>;

pub type SequenceContainerOfImplConstructorOfClosureValType = SequenceContainerOfImpl<
    vector<ValType, allocator<ValType>>,
    MapImplNumTypeVariant,
    list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
>;

impl<T: Copy, InnerDomain: Copy, U: Copy, V: Copy, W: Copy> Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>
    for SequenceContainerOfImpl<T, InnerDomain, U, V, W>
where
    ContainerOfImplBase<Self, T, InnerDomain, U, V, W>: ConstructMove,
{
    #[inline(always)]
    unsafe fn ctor(&self, other: Ptr<SequenceContainerOfImpl<T, InnerDomain, U, V, W>>) {
        SequenceContainerOfImpl::<T, InnerDomain, U, V, W>::construct_move(self, other)
    }
}

impl<T: Copy, InnerDomain: Copy, U: Copy, V: Copy, W: Copy> rt::Destroy
    for SequenceContainerOfImpl<T, InnerDomain, U, V, W>
where
    ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>: Destroy_2,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImpl<T, InnerDomain, U, V, W>) {
        SequenceContainerOfImpl::<T, InnerDomain, U, V, W>::destroy(&*this)
    }
}
