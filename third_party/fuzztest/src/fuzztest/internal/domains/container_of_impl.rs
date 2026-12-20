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

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::{AssignMove, SyntheticModuleKind};
use crate::experimental::redline::base::json_parser;
use crate::imports::{construct_with_file_and_failure_msg, str_cat, str_cat_with_c_and_d};
use crate::include::cppgc::cross_thread_persistent::ToBool;
use crate::include::v8_local_handle::Size;
use crate::lib::{functional, list, map};
use crate::lib::absl::functional::function_ref;
use crate::lib::absl::functional::function_ref::FunctionRef_4;
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::{uniform_bit_gen_ref, zipf};
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate_2;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::strings::str_format::str_format_3;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::absl::types::span::Span;
use crate::lib::algorithm::max;
use crate::lib::functional::{Assign, New, NewCopy, NewMove, __policy_func, __policy_storage, eq, equal_to, function};
use crate::lib::iterator::{Advance, __wrap_iter, eq_wrap_iter, next};
use crate::lib::json::value;
use crate::lib::list::{
    CreateNode, End, End_2, Erase, Insert, ListConstIteratorElementOfImplCorpusTypeTupleVariantTupleVariantTuple,
    ListCopyableAny, ListElementOfImplCorpusTypeAllocator,
    ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType, ListElementOfImplCorpusTypeTupleAllocatorU8,
    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator, ListI32Allocator, ListI8TupleAllocator,
    ListI8VariantTupleAllocator, ListString, ListU8TupleAllocator, ListU8TupleListTupleAllocator, ListVariant,
    PushBack, __list_const_iterator, __list_imp, __list_iterator, __list_node, ne, ne_list_const_iterator,
};
use crate::lib::map::{MapValueString, __map_const_iterator};
use crate::lib::memory::{__allocation_guard, allocator};
use crate::lib::optional::{
    AssignFrom, Deref, Deref_2, NULLOPT, OptionalElementOfImplCorpusTypeTupleVariantTupleVariantTuple, OptionalFn_12,
    OptionalFn_13, OptionalFn_17, OptionalFn_3, OptionalI32VectorDictionaryEntry, OptionalI8Tuple,
    OptionalMoveAssignBaseFalse, OptionalMoveBaseCopyableAny, OptionalMoveBaseCopyableAnyList,
    OptionalMoveBaseElementOfImplCorpusTypeList,
    OptionalMoveBaseElementOfImplCorpusTypeTupleListElementOfImplCorpusType,
    OptionalMoveBaseElementOfImplCorpusTypeTupleListU8, OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleList,
    OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariant,
    OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTupleList, OptionalMoveBaseI32List,
    OptionalMoveBaseI8TupleList, OptionalMoveBaseI8VariantTupleList, OptionalMoveBaseStringTupleCopyableAny,
    OptionalMoveBaseStringTupleList, OptionalMoveBaseTrue, OptionalMoveBaseTupleVariantTupleListTupleVariantList,
    OptionalMoveBaseTupleVariantTupleListTupleVariantTuple, OptionalMoveBaseU8TupleList,
    OptionalMoveBaseU8TupleListTuple, OptionalMoveBaseU8TupleListTupleList,
    OptionalMoveBaseVariantTupleListTupleVariantTupleList, OptionalStringBasicString, OptionalStringDictionaryEntry,
    OptionalU16VectorDictionaryEntry, OptionalU8VectorDictionaryEntry, __optional_copy_base, __optional_destruct_base,
    __optional_move_base, __optional_storage_base, optional, optional_2,
};
use crate::lib::set::SetI32Allocator;
use crate::lib::split_buffer::__split_buffer;
use crate::lib::string::{BasicStringShortI8, CharTraitsI8, basic_string};
use crate::lib::tree::{
    TreeConstIteratorI32, TreeConstIteratorStringValueTypeValue, __tree_node, __tree_node_2, ne_tree_const_iterator,
};
use crate::lib::tuple::{
    TupleBoolElementOfImplCorpusType, TupleCopyableAnyStringBasicString,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
    TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2, tuple, tuple_2,
};
use crate::lib::utility::PairStringBasicStringConstValue;
use crate::lib::variant::{VariantElementOfImplCorpusTypeI8, VariantTupleListTupleVariantTupleListTuple};
use crate::lib::vector::{
    Insert_2, Insert_4, VectorConstructTransaction, VectorDriverActionSpecAllocator, VectorEdgeSpecAllocator,
    VectorElementOfImplCorpusTypeAllocator, VectorFieldTypeAllocator, VectorFuzzBinopOpAllocator, VectorI32Allocator,
    VectorI8Allocator, VectorIRObject, VectorModuleAllocator, VectorRecursionGroupAllocator,
    VectorSourceModuleSpecAllocator, VectorStmtSpecAllocator, VectorStringAllocator, VectorSubTypeAllocator,
    VectorSyntheticModuleKindAllocator, VectorU16Allocator, VectorValTypeAllocator, VectorValueAllocator,
    VectorWasmType, vector,
};
use crate::opaque::ValueTypeValue;
use crate::src::base::small_vector;
use crate::src::base::small_vector::Begin;
use crate::src::copies::lib::vector::VectorBoolAllocator;
use crate::test_::unittests::copies::lib::list::ListTuple;
use crate::test_::unittests::copies::lib::optional::OptionalMoveBaseList;
use crate::test_::unittests::copies::lib::variant::{
    VariantElementOfImplCorpusTypeTupleTuple, VariantElementOfImplCorpusTypeVariantTuple,
};
use crate::test_::unittests::copies::lib::vector::VectorTupleVariantTupleListTupleVariantAllocatorList;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::invalid_argument_error;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::statusor::StatusOrList;
use crate::test_::unittests::regexp::regexp_fuzzer::ArbitraryBytesClosure;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzBinopOp;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, Module, ValType};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, flat_hash_set};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{Call, HashElement, HashKey};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    EqualTo, FindOrPrepareInsertSmall_2, Value, raw_hash_set,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
use crate::third_party::abseil_cpp::absl::status::statusor;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::{OperatorBase, StatusOrData};
use crate::third_party::abseil_cpp::absl::status::status::{Status, ok_status};
use crate::third_party::abseil_cpp::absl::status::statusor::{Ok, StatusOr, StatusOrI8};
use crate::third_party::fuzztest::src::fuzztest::domain_core;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{aggregate_of_impl, domain_type_erasure};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl, AggregateOfImplConstructorOfClosure, AggregateOfImplDriverActionKind, AggregateOfImplEdgeSpec,
    AggregateOfImplMutateClosure, AggregateOfImplRecursionGroup, AggregateOfImplStringArbitraryImplStringPair,
    AggregateOfImplU8ArbitraryImpl, AggregateOfImplWrapperKind, Call_5, FromValue_2, RequireCustomCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::{
    ApplyDictionaryMutationAndSavePermanentCandidateClosure, ApplyDictionaryMutationAndSavePermanentCandidateClosure_2,
    EraseRandomChunk, InsertRandomChunk, MemoryDictionaryMutationClosure, MemoryDictionaryMutationClosure_2,
    memory_dictionary_mutation,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{
    CountNumberOfFields, Domain, MutateSelectedField,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseConstructorOfClosureMapImplTuple, DomainBaseFuzzBinopOpVectorSequenceContainerOfImpl,
    DomainBaseI32InRangeImpl, DomainBaseI32SetAssociativeContainerOfImpl,
    DomainBaseStringSequenceContainerOfImplI8ArbitraryImpl, DomainBaseSubType,
    DomainBaseSyntheticModuleKindVectorSequenceContainerOfImpl, HAS_CUSTOM_CORPUS_TYPE, ReportBadSeedAndExit,
    WithSeeds,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{DomainModel, UntypedMutate};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl, MapImplArbitraryBinopStructureClosure, MapImplGetValueClosure, MapImplI8, MapImplI8InRangeImpl,
    MapImplI8InRangeImpl_2, MapImplI8_2, MapImplMutateClosure, MapImplNumTypeVariant, MapImplU32,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{OneOfImplI8, OneOfImplRecursionGroup};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::{
    FailWithBudgetExceeded, FailWithBudgetExceeded_2, FailWithBudgetExceeded_3, FailWithBudgetExceeded_4,
    InitTraversalContext, TraversalContext,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::value_mutation_helpers::{RunOne, RunOne_2};
use crate::third_party::fuzztest::src::fuzztest::internal::logging::abort_in_test;
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{ApplyIndex_4, IS_VECTOR_V, IS_VECTOR_V_2, SwitchClosure};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::{FromCorpus, IRObject, ToCorpus_2};
use crate::third_party::fuzztest::src::fuzztest::internal::status::prefix;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    AddEntry, ContainerDictionary, DictionaryEntry, GetMatchingContainerDictionaryEntries, GetRandomSide_2,
    TableOfRecentlyComparedBuffers, TablesOfRecentCompares, choose_offset,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{ContainerPrinter, StringPrinter};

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
pub unsafe fn choose_position<Container: Copy, T: Copy>(
    val: *mut Container,
    include_end: IncludeEnd,
    mut prng: BitGenRef,
) -> T
where
    Container: Size + Begin<*mut Container, T>,
    *mut T: Advance,
{
    let i = uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(
        &raw mut prng,
        0,
        if matches!(include_end, IncludeEnd::Yes) {
            <Container as Size>::size(val).wrapping_add(1)
        } else {
            <Container as Size>::size(val)
        },
    );
    next::<T>(<Container as Begin<*mut Container, T>>::begin(val), i as isize)
}

/// Common base for container domains. Provides common APIs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerOfImplBase<Derived, T, InnerDomainT, U, V = bool, W = optional<V>> {
    pub base: DomainBase<Derived, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>,
    pub inner: InnerDomainT,
    /// DO NOT use directly. Use min_size() and max_size() instead.
    pub min_size: usize,
    pub max_size: optional<usize>,
    pub validate_max_size: bool,
    /// Temporary memory dictionary. Collected from tracing the program
    /// execution. It will always be empty if no execution_coverage is found,
    /// for example when running with other fuzzer engines.
    pub temporary_dict: V,
    /// Dictionary provided by the user. It has the same type requirements as
    /// memory dictionaries, but it could be made more general.
    /// TODO(JunyangShao): make it more general.
    pub manual_dict: V,
    pub manual_dict_provider: optional_2<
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
    pub _of: std::marker::PhantomData<Derived>,
}

pub type ContainerOfImplBaseString = ContainerOfImplBase<
    AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
    MapValueString,
    AggregateOfImplStringArbitraryImplStringPair,
    ListString,
>;

impl<Derived: Copy, T: Copy, InnerDomainT: Copy, U: Copy> ContainerOfImplBase<Derived, T, InnerDomainT, U> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        vector<U, allocator<U>>:
            json_parser::ConstructCopy<*const vector<U, allocator<U>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
        InnerDomainT: json_parser::ConstructCopy<*const InnerDomainT, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <DomainBase<Derived, T, U>>::construct_copy(
            this as *mut DomainBase<Derived, T, U>,
            p1 as *const DomainBase<Derived, T, U>,
        );
        <InnerDomainT as json_parser::ConstructCopy<
            *const InnerDomainT,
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
        >>::construct_copy(&raw mut (*this).inner, &raw const (*p1).inner);
        (*this).min_size = (*p1).min_size;
        (*this).max_size = (*p1).max_size;
        (*this).validate_max_size = (*p1).validate_max_size;
        (*this).temporary_dict = (*p1).temporary_dict;
        (*this).manual_dict = (*p1).manual_dict;
        optional_2::<
            function<*mut vector<T, allocator<T>>>,
            __optional_move_base<
                function<*mut vector<T, allocator<T>>>,
                __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
            >,
        >::construct_copy_optional(&raw mut (*this).manual_dict_provider, &raw const (*p1).manual_dict_provider);
        (*this).permanent_dict = (*p1).permanent_dict;
        (*this).permanent_dict_candidate = (*p1).permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        InnerDomainT: json_parser::ConstructCopy<*mut InnerDomainT, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        *(this as *mut DomainBase<Derived, T, U>) =
            <DomainBase<Derived, T, U>>::new_move(p1 as *mut DomainBase<Derived, T, U>);
        <InnerDomainT as json_parser::ConstructCopy<*mut InnerDomainT, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(&raw mut (*this).inner, &raw mut (*p1).inner);
        (*this).min_size = (*p1).min_size;
        (*this).max_size = (*p1).max_size;
        (*this).validate_max_size = (*p1).validate_max_size;
        (*this).temporary_dict = (*p1).temporary_dict;
        (*this).manual_dict = (*p1).manual_dict;
        optional_2::<
            function<*mut vector<T, allocator<T>>>,
            __optional_move_base<
                function<*mut vector<T, allocator<T>>>,
                __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
            >,
        >::construct_move_optional_move_2(
            &raw mut (*this).manual_dict_provider, &raw mut (*p1).manual_dict_provider
        );
        (*this).permanent_dict = (*p1).permanent_dict;
        (*this).permanent_dict_candidate = (*p1).permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
        InnerDomainT: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
        U: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        optional_2::<
            function<*mut vector<T, allocator<T>>>,
            __optional_move_base<
                function<*mut vector<T, allocator<T>>>,
                __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
            >,
        >::destroy(&raw mut (*this).manual_dict_provider);
        <InnerDomainT as modules_fuzztest::Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).inner);
        <DomainBase<Derived, T, U>>::destroy_2(this as *mut DomainBase<Derived, T, U>);
    }

    #[inline]
    pub unsafe fn construct_with_inner(this: *mut Self, inner: *mut InnerDomainT)
    where
        DomainModel<Derived, T>: rt::Destroy + domain_type_erasure::Construct<Derived>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: New,
        InnerDomainT: json_parser::ConstructCopy<*mut InnerDomainT, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        *(this as *mut DomainBase<Derived, T, U>) = <DomainBase<Derived, T, U>>::new();
        <InnerDomainT as json_parser::ConstructCopy<*mut InnerDomainT, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(&raw mut (*this).inner, inner);
        (*this).min_size = 0;
        (*this).max_size = optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
        (*this).validate_max_size = true;
        (*this).temporary_dict = false;
        (*this).manual_dict = false;
        (*this).manual_dict_provider = optional_2::<
            function<*mut vector<T, allocator<T>>>,
            __optional_move_base<
                function<*mut vector<T, allocator<T>>>,
                __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
            >,
        >::new();
        (*this).permanent_dict = false;
        (*this).permanent_dict_candidate = optional::<bool>::from_nullopt_t_bool(NULLOPT);
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(this: *mut Self, val: *const U, cmp_tables: *const TablesOfRecentCompares) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
    }

    #[inline]
    pub unsafe fn parse_corpus_ir_object<V: Copy, W: Copy>(
        ret: *mut optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
        this: *const Self,
        obj: *const IRObject,
    ) where
        U: rt::Destroy
            + json_parser::Construct
            + Insert<V>
            + End<V>
            + json_parser::ConstructCopy<*mut U, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        optional_2<V, W>: rt::Destroy + ToBool + Deref<V>,
        InnerDomainT: aggregate_of_impl::ParseCorpus<V, W, (), ()>,
    {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        let mut subs = IRObject::subs(obj);
        if !optional::<Span<IRObject>>::to_bool_2(&raw const subs) {
            *ret = optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(U, res = <U as json_parser::Construct>::construct());
        let range = optional::<Span<IRObject>>::deref_mut_2(&raw mut subs);
        for elem in rt::each((*range).begin(), (*range).end()) {
            {
                let mut parsed_elem = rt::room::<optional_2<V, W>>();
                <InnerDomainT as aggregate_of_impl::ParseCorpus<V, W, (), ()>>::parse_corpus(
                    &raw mut parsed_elem,
                    &raw const (*this).inner,
                    elem,
                );
                let _parsed_elem = rt::guard(&raw mut parsed_elem);
                if <optional_2<V, W> as ToBool>::to_bool(&raw const parsed_elem) {
                    <U as Insert<V>>::insert(
                        res,
                        __list_const_iterator::<V>::from___list_iterator(<U as End<V>>::end(res)),
                        <optional_2<V, W> as Deref<V>>::deref(&raw mut parsed_elem),
                    );
                } else {
                    *ret =
                        optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::from_nullopt_t(NULLOPT);
                    return;
                }
            }
        }
        optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::construct_from_v(ret, res);
    }

    #[inline]
    pub unsafe fn serialize_corpus<V: Copy>(ret: *mut IRObject, this: *const Self, v: *const U)
    where
        U: list::Begin<V> + End_2<V>,
        InnerDomainT: aggregate_of_impl::SerializeCorpus<V, ()>,
    {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = IRObject::mutable_subs(ret);
        let mut begin = <U as list::Begin<V>>::begin(v);
        let end = <U as End_2<V>>::end(v);
        while ne_list_const_iterator::<V>(begin, end) {
            let elem = begin.deref();
            {
                rt::temp!(t, IRObject);
                <InnerDomainT as aggregate_of_impl::SerializeCorpus<V, ()>>::serialize_corpus(
                    t.p(),
                    &raw const (*this).inner,
                    elem,
                );
                VectorIRObject::push_back_move_move_3(subs, t.live());
            }
            __list_const_iterator::<V>::inc(&raw mut begin);
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn validate_corpus_value<V: Copy>(ret: *mut Status, this: *const Self, corpus_value: *const U)
    where
        U: Size + list::Begin<V> + End_2<V>,
        InnerDomainT: aggregate_of_impl::ValidateCorpusValue<V, (), (), (), (), ()>,
    {
        // Check size.
        if <U as Size>::size(corpus_value) < Self::min_size(this) {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = rt::room!(AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                rt::temp!(t_5, basic_string<i8>);
                str_cat_with_c_and_d(
                    t_5.p(),
                    {
                        t_3 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_3
                    },
                    {
                        AlphaNum::construct_from_usize(t, <U as Size>::size(corpus_value));
                        t
                    },
                    {
                        t_4 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::construct_from_usize(t_2, Self::min_size(this));
                        t_2
                    },
                );
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && <U as Size>::size(corpus_value) > Self::max_size(this) {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = rt::room!(AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                rt::temp!(t_5, basic_string<i8>);
                str_cat_with_c_and_d(
                    t_5.p(),
                    {
                        t_3 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_3
                    },
                    {
                        AlphaNum::construct_from_usize(t, <U as Size>::size(corpus_value));
                        t
                    },
                    {
                        t_4 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::construct_from_usize(t_2, Self::max_size(this));
                        t_2
                    },
                );
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin = <U as list::Begin<V>>::begin(corpus_value);
        let end = <U as End_2<V>>::end(corpus_value);
        while ne_list_const_iterator::<V>(begin, end) {
            {
                let elem = begin.deref();
                let mut s = rt::room!(Status);
                <InnerDomainT as aggregate_of_impl::ValidateCorpusValue<V, (), (), (), (), ()>>::validate_corpus_value(
                    &raw mut s,
                    &raw const (*this).inner,
                    elem,
                );
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::local!(t, AlphaNum);
                        let mut t_2 = rt::room!(AlphaNum);
                        rt::temp!(t_3, basic_string<i8>);
                        str_cat(
                            t_3.p(),
                            {
                                t_2 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_2
                            },
                            {
                                AlphaNum::construct(t, i);
                                t
                            },
                        );
                        prefix(ret, &raw const s, <basic_string<i8>>::to_string_view(t_3.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator::<V>::inc(&raw mut begin);
        }
        ok_status(ret);
    }
}

pub trait ConstructCopy: Sized {
    unsafe fn construct_copy(this: *mut Self, p1: *const Self);
}

pub trait ConstructMove: Sized {
    unsafe fn construct_move(this: *mut Self, p1: *mut Self);
}

pub type ContainerOfImplBaseI32Allocator =
    ContainerOfImplBase<AssociativeContainerOfImplI32, SetI32Allocator, InRangeImpl<i32>, ListI32Allocator>;

impl<Derived: Copy, T: Copy, InnerDomainT: Copy, U: Copy>
    ContainerOfImplBase<Derived, T, InnerDomainT, list::list<U, allocator<U>>>
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
        InnerDomainT: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        optional_2::<
            function<*mut vector<T, allocator<T>>>,
            __optional_move_base<
                function<*mut vector<T, allocator<T>>>,
                __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
            >,
        >::destroy(&raw mut (*this).manual_dict_provider);
        <InnerDomainT as modules_fuzztest::Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).inner);
        <DomainBase<Derived, T, list::list<U, allocator<U>>>>::destroy_5(
            this as *mut DomainBase<Derived, T, list::list<U, allocator<U>>>,
        );
    }
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

pub type ContainerOfImplBaseI8CharTraits = ContainerOfImplBase<
    SequenceContainerOfImplI8ArbitraryImpl,
    basic_string<i8>,
    ArbitraryImpl<i8>,
    basic_string<i8>,
    ContainerDictionary<basic_string<i8>>,
    OptionalStringDictionaryEntry,
>;

impl<T: Copy, InnerDomainT: Copy>
    ContainerOfImplBase<
        SequenceContainerOfImpl<
            T,
            InnerDomainT,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
        InnerDomainT,
        T,
        ContainerDictionary<T>,
        optional_2<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn construct_copy_sequence_container_of_impl_container_of_impl_base(this: *mut Self, p1: *const Self)
    where
        VectorConstructTransaction<
            DictionaryEntry<T>,
            allocator<DictionaryEntry<T>>,
            vector<DictionaryEntry<T>, allocator<DictionaryEntry<T>>>,
        >: rt::Destroy,
        vector<T, allocator<T>>:
            json_parser::ConstructCopy<*const vector<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
        InnerDomainT: json_parser::ConstructCopy<*const InnerDomainT, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        T: json_parser::ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        DomainBase::<
            SequenceContainerOfImpl<
                T,
                InnerDomainT,
                T,
                ContainerDictionary<T>,
                optional_2<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            T,
            vector<T, allocator<T>>,
            vector<T, allocator<T>>,
        >::construct_copy(
            this as *mut DomainBase<
                SequenceContainerOfImpl<
                    T,
                    InnerDomainT,
                    T,
                    ContainerDictionary<T>,
                    optional_2<
                        DictionaryEntry<T>,
                        __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                    >,
                >,
                T,
                T,
                vector<T, allocator<T>>,
                vector<T, allocator<T>>,
            >,
            p1 as *const DomainBase<
                SequenceContainerOfImpl<
                    T,
                    InnerDomainT,
                    T,
                    ContainerDictionary<T>,
                    optional_2<
                        DictionaryEntry<T>,
                        __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                    >,
                >,
                T,
                T,
                vector<T, allocator<T>>,
                vector<T, allocator<T>>,
            >,
        );
        <InnerDomainT as json_parser::ConstructCopy<
            *const InnerDomainT,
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
        >>::construct_copy(&raw mut (*this).inner, &raw const (*p1).inner);
        (*this).min_size = (*p1).min_size;
        (*this).max_size = (*p1).max_size;
        (*this).validate_max_size = (*p1).validate_max_size;
        ContainerDictionary::<T>::construct_copy(&raw mut (*this).temporary_dict, &raw const (*p1).temporary_dict);
        ContainerDictionary::<T>::construct_copy(&raw mut (*this).manual_dict, &raw const (*p1).manual_dict);
        optional_2::<
            function<*mut vector<T, allocator<T>>>,
            __optional_move_base<
                function<*mut vector<T, allocator<T>>>,
                __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
            >,
        >::construct_copy_optional(&raw mut (*this).manual_dict_provider, &raw const (*p1).manual_dict_provider);
        ContainerDictionary::<T>::construct_copy(&raw mut (*this).permanent_dict, &raw const (*p1).permanent_dict);
        optional_2::<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >::construct_copy_optional(
            &raw mut (*this).permanent_dict_candidate,
            &raw const (*p1).permanent_dict_candidate,
        );
    }

    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
        InnerDomainT: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        optional_2::<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >::destroy(&raw mut (*this).permanent_dict_candidate);
        ContainerDictionary::<T>::destroy(&raw mut (*this).permanent_dict);
        optional_2::<
            function<*mut vector<T, allocator<T>>>,
            __optional_move_base<
                function<*mut vector<T, allocator<T>>>,
                __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
            >,
        >::destroy(&raw mut (*this).manual_dict_provider);
        ContainerDictionary::<T>::destroy(&raw mut (*this).manual_dict);
        ContainerDictionary::<T>::destroy(&raw mut (*this).temporary_dict);
        <InnerDomainT as modules_fuzztest::Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).inner);
        DomainBase::<
            SequenceContainerOfImpl<
                T,
                InnerDomainT,
                T,
                ContainerDictionary<T>,
                optional_2<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            T,
            vector<T, allocator<T>>,
            vector<T, allocator<T>>,
        >::destroy_2(
            this as *mut DomainBase<
                SequenceContainerOfImpl<
                    T,
                    InnerDomainT,
                    T,
                    ContainerDictionary<T>,
                    optional_2<
                        DictionaryEntry<T>,
                        __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                    >,
                >,
                T,
                T,
                vector<T, allocator<T>>,
                vector<T, allocator<T>>,
            >,
        );
    }

    #[inline]
    pub unsafe fn mutate_ref<const N: bool, U: Copy, const M: usize>(
        this: *mut Self,
        val: *mut T,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) where
        optional_2<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >: rt::Destroy,
        vector<DictionaryEntry<T>, allocator<DictionaryEntry<T>>>: rt::Destroy,
        DictionaryEntry<T>: rt::Destroy + AssignMove<*const DictionaryEntry<T>, (), ()>,
        vector<T, allocator<T>>: rt::Destroy,
        T: rt::Destroy
            + modules_fuzztest::Destroy<(), (), (), 0, 0, 0>
            + Size
            + Begin<*mut T, __wrap_iter<*mut U>>
            + json_parser::ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + Begin<*const T, __wrap_iter<*const U>>
            + small_vector::End<*const T, __wrap_iter<*const U>>
            + AssignMove<*mut T, (), ()>,
        *mut T: EraseRandomChunk + InsertRandomChunk<U>,
        InnerDomainT: aggregate_of_impl::Init<U>
            + domain_core::Mutate<U, (), (), (), ()>
            + aggregate_of_impl::ValidateCorpusValue<U, (), (), (), (), ()>,
        BitGenRef: RunOne<
                T,
                ApplyDictionaryMutationAndSavePermanentCandidateClosure<T>,
                ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<T>,
            > + RunOne_2<T, MemoryDictionaryMutationClosure<T>, MemoryDictionaryMutationClosure_2<T>>,
        TableOfRecentlyComparedBuffers: GetMatchingContainerDictionaryEntries<T> + GetRandomSide_2<T, M>,
        __optional_storage_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>: AssignFrom<
                DictionaryEntry<T>,
                OptionalMoveAssignBaseFalse<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
        ContainerDictionary<T>: AddEntry<T>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    {
        optional_2::<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >::assign(&raw mut (*this).permanent_dict_candidate, NULLOPT);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t, LogMessageFatal);
                if !(Self::min_size(this) <= <T as Size>::size(val)) {
                    construct_with_file_and_failure_msg(
                        t.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_usize(
                        LogMessage::shl_i8::<27>(
                            LogMessage::shl_usize(
                                LogMessage::shl_i8::<6>(
                                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                                    rt::literal(b"Size \0"),
                                ),
                                <T as Size>::size(val),
                            ),
                            rt::literal(b" is smaller than min size \0"),
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t, LogMessageFatal);
                if !(Self::min_size(this) <= <T as Size>::size(val) && <T as Size>::size(val) <= Self::max_size(this)) {
                    construct_with_file_and_failure_msg(
                        t.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_usize(
                        LogMessage::shl_i8::<6>(
                            LogMessage::shl_usize(
                                LogMessage::shl_i8::<17>(
                                    LogMessage::shl_usize(
                                        LogMessage::shl_i8::<6>(
                                            LogMessage::internal_stream(t.live() as *mut LogMessage),
                                            rt::literal(b"Size \0"),
                                        ),
                                        <T as Size>::size(val),
                                    ),
                                    rt::literal(b" is not between \0"),
                                ),
                                Self::min_size(this),
                            ),
                            rt::literal(b" and \0"),
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink = <T as Size>::size(val) > Self::min_size(this);
        let can_grow = !only_shrink && <T as Size>::size(val) < Self::max_size(this);
        let can_change = <T as Size>::size(val) != 0;
        let can_use_memory_dict = !only_shrink && N && can_change && !(*metadata).cmp_tables.is_null();
        let action_count = can_shrink as i32 + can_grow as i32 + can_change as i32 + can_use_memory_dict as i32;
        if action_count == 0 {
            return;
        }
        let mut action = uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(&raw mut prng, 0, action_count);
        if can_shrink {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                <*mut T as EraseRandomChunk>::erase_random_chunk(val, prng, Self::min_size(this));
                return;
            }
        }
        if can_grow {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                let element_val = <InnerDomainT as aggregate_of_impl::Init<U>>::init(&raw mut (*this).inner, prng);
                <*mut T as InsertRandomChunk<U>>::insert_random_chunk(val, prng, Self::max_size(this), element_val);
                return;
            }
        }
        if can_change {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                // If possible, mutate a consecutive chunk.
                let changes: usize = if <T as Size>::size(val) == 1 {
                    1
                } else {
                    1usize.wrapping_add(zipf::<usize>(&raw mut prng, <T as Size>::size(val).wrapping_sub(1), 2.0, 1.0))
                };
                let change_offset = choose_offset(<T as Size>::size(val).wrapping_sub(changes).wrapping_add(1), prng);
                let mut it_start = next::<__wrap_iter<*mut U>>(
                    <T as Begin<*mut T, __wrap_iter<*mut U>>>::begin(val),
                    change_offset as isize,
                );
                let it_end = next::<__wrap_iter<*mut U>>(it_start, changes as isize);
                while !eq_wrap_iter::<U>(it_start, it_end) {
                    SequenceContainerOfImplBase::<
                        T,
                        InnerDomainT,
                        T,
                        ContainerDictionary<T>,
                        optional_2<
                            DictionaryEntry<T>,
                            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                        >,
                    >::mutate_element_ref::<U>(
                        Self::self_(this)
                            as *mut SequenceContainerOfImplBase<
                                T,
                                InnerDomainT,
                                T,
                                ContainerDictionary<T>,
                                optional_2<
                                    DictionaryEntry<T>,
                                    __optional_move_base<
                                        DictionaryEntry<T>,
                                        __optional_destruct_base<DictionaryEntry<T>>,
                                    >,
                                >,
                            >,
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        it_start,
                    );
                    it_start = next::<__wrap_iter<*mut U>>(it_start, 1);
                }
                return;
            }
        }
        if can_use_memory_dict {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                rt::object!(
                    T,
                    old_val = <T as json_parser::ConstructCopy<
                        *const T,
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
                    >>::construct_copy(val)
                );
                let mut mutated = memory_dictionary_mutation::<T, M>(
                    val,
                    prng,
                    (*metadata).cmp_tables,
                    &raw mut (*this).temporary_dict,
                    Self::get_manual_dict(this),
                    &raw mut (*this).permanent_dict,
                    &raw mut (*this).permanent_dict_candidate,
                    Self::max_size(this),
                );
                // Applying memory dictionary may violate the inner domain - fail the
                // mutation if so.
                if {
                    rt::temp!(t, Status);
                    mutated
                        && !Status::ok({
                            Self::validate_corpus_value_2::<U>(t.p(), this, val);
                            t.live()
                        })
                } {
                    <T as AssignMove<*mut T, (), ()>>::assign_move(val, old_val);
                    mutated = false;
                }
                // If dict failed, fall back to changing an element.
                if !mutated {
                    SequenceContainerOfImplBase::<
                        T,
                        InnerDomainT,
                        T,
                        ContainerDictionary<T>,
                        optional_2<
                            DictionaryEntry<T>,
                            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                        >,
                    >::mutate_element_ref::<U>(
                        Self::self_(this)
                            as *mut SequenceContainerOfImplBase<
                                T,
                                InnerDomainT,
                                T,
                                ContainerDictionary<T>,
                                optional_2<
                                    DictionaryEntry<T>,
                                    __optional_move_base<
                                        DictionaryEntry<T>,
                                        __optional_destruct_base<DictionaryEntry<T>>,
                                    >,
                                >,
                            >,
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        choose_position::<T, __wrap_iter<*mut U>>(val, IncludeEnd::No, prng),
                    );
                }
            }
        }
    }

    #[inline]
    pub unsafe fn update_memory_dictionary_2(this: *mut Self, val: *const T, cmp_tables: *const TablesOfRecentCompares)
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
            raw_hash_set<FlatHashSetPolicy<DictionaryEntry<T>>>,
        >: rt::Destroy,
        vector<DictionaryEntry<T>, allocator<DictionaryEntry<T>>>:
            rt::Destroy + Insert_2<T, __wrap_iter<*const DictionaryEntry<T>>>,
        TableOfRecentlyComparedBuffers: GetMatchingContainerDictionaryEntries<T>,
        raw_hash_set<FlatHashSetPolicy<DictionaryEntry<T>>>: FindOrPrepareInsertSmall_2<T>
            + EqualTo<*const DictionaryEntry<T>, DictionaryEntry<T>, DictionaryEntry<T>, (), ()>,
        T: Size
            + json_parser::ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
        ContainerDictionary<T>: AddEntry<T>,
        HashElement<Hash<DictionaryEntry<T>>, true, 0>: Call<*const DictionaryEntry<T>, DictionaryEntry<T>>,
        FlatHashSetPolicy<DictionaryEntry<T>>: Value,
        FunctionRef_4: function_ref::New<
                *mut HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, *const DictionaryEntry<T>>,
                HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, *const DictionaryEntry<T>>,
            >,
    {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
        if !cmp_tables.is_null() {
            ContainerDictionary::<T>::match_entries_from_table_of_recent_compares(
                &raw mut (*this).temporary_dict,
                val,
                cmp_tables,
            );
            if __optional_storage_base::<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>::has_value_2(
                &raw const (*this).permanent_dict_candidate.base.base.base.base.base,
            ) && ContainerDictionary::<T>::size(&raw const (*this).permanent_dict) < PERMANENT_DICT_MAX_SIZE
            {
                <ContainerDictionary<T> as AddEntry<T>>::add_entry(
                    &raw mut (*this).permanent_dict,
                    optional_2::<
                        DictionaryEntry<T>,
                        __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                    >::deref_mut(&raw mut (*this).permanent_dict_candidate),
                );
                optional_2::<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >::assign(&raw mut (*this).permanent_dict_candidate, NULLOPT);
            }
        }
    }

    #[inline]
    pub unsafe fn with_dictionary(
        this: *mut Self,
        manual_dict: Span<T>,
    ) -> *mut SequenceContainerOfImpl<
        T,
        InnerDomainT,
        T,
        ContainerDictionary<T>,
        optional_2<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
    where
        DictionaryEntry<T>: rt::Destroy,
        T: Size + json_parser::ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        ContainerDictionary<T>: AddEntry<T>,
    {
        for entry in rt::each(manual_dict.begin(), manual_dict.end()) {
            {
                rt::temp!(t, LogMessageFatal);
                if !(<T as Size>::size(entry) <= Self::max_size(this)) {
                    construct_with_file_and_failure_msg(
                        t.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        260,
                        c"entry.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_i8::<65>(
                        LogMessage::internal_stream(t.live() as *mut LogMessage),
                        rt::literal(b"At least one dictionary entry is larger than max container size.\0"),
                    ));
                }
            }
            {
                rt::temp!(t, DictionaryEntry<T>);
                let v = t.p();
                (*v).position_hint = optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
                <T as json_parser::ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(&raw mut (*v).value, entry);
                <ContainerDictionary<T> as AddEntry<T>>::add_entry(&raw mut (*this).manual_dict, t.live());
            }
        }
        Self::self_(this)
    }

    #[inline]
    pub unsafe fn get_value_2(ret: *mut T, this: *const Self, value: *const T)
    where
        T: json_parser::ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <T as json_parser::ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            ret, value,
        );
    }

    #[inline]
    pub unsafe fn from_value_2(
        ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        this: *const Self,
        value: *const T,
    ) where
        T: json_parser::ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        optional_2::<T, __optional_move_base<T, __optional_destruct_base<T>>>::construct_from_v_3(ret, value);
    }

    #[inline]
    pub unsafe fn parse_corpus_ir_object_2(
        ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        this: *const Self,
        obj: *const IRObject,
    ) where
        IRObject: ToCorpus_2<T>,
    {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        <IRObject as ToCorpus_2<T>>::to_corpus(ret, obj);
    }

    #[inline]
    pub unsafe fn serialize_corpus_2(ret: *mut IRObject, this: *const Self, v: *const T)
    where
        IRObject: FromCorpus<T>,
    {
        <IRObject as FromCorpus<T>>::from_corpus(ret, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value_2<U: Copy>(ret: *mut Status, this: *const Self, corpus_value: *const T)
    where
        T: Size + Begin<*const T, __wrap_iter<*const U>> + small_vector::End<*const T, __wrap_iter<*const U>>,
        InnerDomainT: aggregate_of_impl::ValidateCorpusValue<U, (), (), (), (), ()>,
    {
        // Check size.
        if <T as Size>::size(corpus_value) < Self::min_size(this) {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = rt::room!(AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                rt::temp!(t_5, basic_string<i8>);
                str_cat_with_c_and_d(
                    t_5.p(),
                    {
                        t_3 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_3
                    },
                    {
                        AlphaNum::construct_from_usize(t, <T as Size>::size(corpus_value));
                        t
                    },
                    {
                        t_4 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::construct_from_usize(t_2, Self::min_size(this));
                        t_2
                    },
                );
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this) && <T as Size>::size(corpus_value) > Self::max_size(this) {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = rt::room!(AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                rt::temp!(t_5, basic_string<i8>);
                str_cat_with_c_and_d(
                    t_5.p(),
                    {
                        t_3 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_3
                    },
                    {
                        AlphaNum::construct_from_usize(t, <T as Size>::size(corpus_value));
                        t
                    },
                    {
                        t_4 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::construct_from_usize(t_2, Self::max_size(this));
                        t_2
                    },
                );
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        for elem in rt::each(
            <T as Begin<*const T, __wrap_iter<*const U>>>::begin(corpus_value).__i,
            <T as small_vector::End<*const T, __wrap_iter<*const U>>>::end(corpus_value).__i,
        ) {
            let mut s = rt::room!(Status);
            <InnerDomainT as aggregate_of_impl::ValidateCorpusValue<U, (), (), (), (), ()>>::validate_corpus_value(
                &raw mut s,
                &raw const (*this).inner,
                elem,
            );
            let _s = rt::guard(&raw mut s);
            if !Status::ok(&raw const s) {
                {
                    rt::local!(t, AlphaNum);
                    let mut t_2 = rt::room!(AlphaNum);
                    rt::temp!(t_3, basic_string<i8>);
                    str_cat(
                        t_3.p(),
                        {
                            t_2 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                            &raw const t_2
                        },
                        {
                            AlphaNum::construct(t, i);
                            t
                        },
                    );
                    prefix(ret, &raw const s, <basic_string<i8>>::to_string_view(t_3.live()));
                }
                return;
            }
            i = i.wrapping_add(1);
        }
        ok_status(ret);
    }

    #[inline]
    pub unsafe fn get_manual_dict(this: *mut Self) -> *mut ContainerDictionary<T>
    where
        DictionaryEntry<T>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        T: Size + json_parser::ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        ContainerDictionary<T>: AddEntry<T>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    {
        if __optional_storage_base::<
            function<*mut vector<T, allocator<T>>>,
            __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
        >::has_value_2(&raw const (*this).manual_dict_provider.base.base.base.base.base)
            && !eq::<function<*mut vector<T, allocator<T>>>>(
                optional_2::<
                    function<*mut vector<T, allocator<T>>>,
                    __optional_move_base<
                        function<*mut vector<T, allocator<T>>>,
                        __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
                    >,
                >::deref_mut(&raw mut (*this).manual_dict_provider),
                std::ptr::null_mut::<rt::c_void>(),
            )
        {
            let mut manual_dict = rt::room::<vector<T, allocator<T>>>();
            <function<*mut vector<T, allocator<T>>>>::call_2(
                &raw mut manual_dict,
                optional_2::<
                    function<*mut vector<T, allocator<T>>>,
                    __optional_move_base<
                        function<*mut vector<T, allocator<T>>>,
                        __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
                    >,
                >::deref_mut(&raw mut (*this).manual_dict_provider),
            );
            let _manual_dict = rt::guard(&raw mut manual_dict);
            Self::with_dictionary(
                this,
                <Span<T>>::with_array(
                    vector::<T, allocator<T>>::data(&raw mut manual_dict),
                    vector::<T, allocator<T>>::size(&raw const manual_dict),
                ),
            );
            optional_2::<
                function<*mut vector<T, allocator<T>>>,
                __optional_move_base<
                    function<*mut vector<T, allocator<T>>>,
                    __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
                >,
            >::assign(&raw mut (*this).manual_dict_provider, NULLOPT);
        }
        &raw mut (*this).manual_dict
    }
}

impl<T: Copy, U: Copy>
    ContainerOfImplBase<
        SequenceContainerOfImpl<
            T,
            ArbitraryImpl<U>,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
        ArbitraryImpl<U>,
        T,
        ContainerDictionary<T>,
        optional_2<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn construct_move_sequence_container_of_impl_container_of_impl_base_move(this: *mut Self, p1: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: NewMove,
        optional_2<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >: json_parser::ConstructCopy<
                *mut optional_2<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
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
    {
        *(this as *mut DomainBase<
            SequenceContainerOfImpl<
                T,
                ArbitraryImpl<U>,
                T,
                ContainerDictionary<T>,
                optional_2<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            T,
            vector<T, allocator<T>>,
            vector<T, allocator<T>>,
        >) = DomainBase::<
            SequenceContainerOfImpl<
                T,
                ArbitraryImpl<U>,
                T,
                ContainerDictionary<T>,
                optional_2<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            T,
            vector<T, allocator<T>>,
            vector<T, allocator<T>>,
        >::new_move(
            p1 as *mut DomainBase<
                SequenceContainerOfImpl<
                    T,
                    ArbitraryImpl<U>,
                    T,
                    ContainerDictionary<T>,
                    optional_2<
                        DictionaryEntry<T>,
                        __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                    >,
                >,
                T,
                T,
                vector<T, allocator<T>>,
                vector<T, allocator<T>>,
            >,
        );
        (*this).inner = ArbitraryImpl::<U>::new_move(&raw mut (*p1).inner);
        (*this).min_size = (*p1).min_size;
        (*this).max_size = (*p1).max_size;
        (*this).validate_max_size = (*p1).validate_max_size;
        (*this).temporary_dict = ContainerDictionary::<T>::new_move(&raw mut (*p1).temporary_dict);
        (*this).manual_dict = ContainerDictionary::<T>::new_move(&raw mut (*p1).manual_dict);
        optional_2::<
            function<*mut vector<T, allocator<T>>>,
            __optional_move_base<
                function<*mut vector<T, allocator<T>>>,
                __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
            >,
        >::construct_move_optional_move_2(
            &raw mut (*this).manual_dict_provider, &raw mut (*p1).manual_dict_provider
        );
        (*this).permanent_dict = ContainerDictionary::<T>::new_move(&raw mut (*p1).permanent_dict);
        <optional_2<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        > as json_parser::ConstructCopy<
            *mut optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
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
        >>::construct_copy(&raw mut (*this).permanent_dict_candidate, &raw mut (*p1).permanent_dict_candidate);
    }
}

pub type ContainerOfImplBaseI8Allocator = ContainerOfImplBase<
    SequenceContainerOfImplI8InRangeImpl,
    basic_string<i8>,
    InRangeImpl<i8>,
    basic_string<i8>,
    ContainerDictionary<basic_string<i8>>,
    OptionalStringDictionaryEntry,
>;

impl<T: Copy, U: Copy>
    ContainerOfImplBase<
        SequenceContainerOfImpl<
            T,
            InRangeImpl<U>,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
        InRangeImpl<U>,
        T,
        ContainerDictionary<T>,
        optional_2<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn construct_move_sequence_container_of_impl_container_of_impl_base_move_2(
        this: *mut Self,
        p1: *mut Self,
    ) where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: NewMove,
        optional_2<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >: json_parser::ConstructCopy<
                *mut optional_2<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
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
    {
        *(this as *mut DomainBase<
            SequenceContainerOfImpl<
                T,
                InRangeImpl<U>,
                T,
                ContainerDictionary<T>,
                optional_2<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            T,
            vector<T, allocator<T>>,
            vector<T, allocator<T>>,
        >) = DomainBase::<
            SequenceContainerOfImpl<
                T,
                InRangeImpl<U>,
                T,
                ContainerDictionary<T>,
                optional_2<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            T,
            vector<T, allocator<T>>,
            vector<T, allocator<T>>,
        >::new_move(
            p1 as *mut DomainBase<
                SequenceContainerOfImpl<
                    T,
                    InRangeImpl<U>,
                    T,
                    ContainerDictionary<T>,
                    optional_2<
                        DictionaryEntry<T>,
                        __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                    >,
                >,
                T,
                T,
                vector<T, allocator<T>>,
                vector<T, allocator<T>>,
            >,
        );
        InRangeImpl::<U>::construct_move(&raw mut (*this).inner, &raw mut (*p1).inner);
        (*this).min_size = (*p1).min_size;
        (*this).max_size = (*p1).max_size;
        (*this).validate_max_size = (*p1).validate_max_size;
        (*this).temporary_dict = ContainerDictionary::<T>::new_move(&raw mut (*p1).temporary_dict);
        (*this).manual_dict = ContainerDictionary::<T>::new_move(&raw mut (*p1).manual_dict);
        optional_2::<
            function<*mut vector<T, allocator<T>>>,
            __optional_move_base<
                function<*mut vector<T, allocator<T>>>,
                __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
            >,
        >::construct_move_optional_move_2(
            &raw mut (*this).manual_dict_provider, &raw mut (*p1).manual_dict_provider
        );
        (*this).permanent_dict = ContainerDictionary::<T>::new_move(&raw mut (*p1).permanent_dict);
        <optional_2<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        > as json_parser::ConstructCopy<
            *mut optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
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
        >>::construct_copy(&raw mut (*this).permanent_dict_candidate, &raw mut (*p1).permanent_dict_candidate);
    }

    #[inline]
    pub unsafe fn construct_with_inner_in_range_impl(this: *mut Self, inner: *mut InRangeImpl<U>)
    where
        DomainModel<
            SequenceContainerOfImpl<
                T,
                InRangeImpl<U>,
                T,
                ContainerDictionary<T>,
                optional_2<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
        >: rt::Destroy
            + domain_type_erasure::Construct<
                SequenceContainerOfImpl<
                    T,
                    InRangeImpl<U>,
                    T,
                    ContainerDictionary<T>,
                    optional_2<
                        DictionaryEntry<T>,
                        __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                    >,
                >,
            >,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: New,
        __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: NewMove,
    {
        *(this as *mut DomainBase<
            SequenceContainerOfImpl<
                T,
                InRangeImpl<U>,
                T,
                ContainerDictionary<T>,
                optional_2<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            T,
            vector<T, allocator<T>>,
            vector<T, allocator<T>>,
        >) = DomainBase::<
            SequenceContainerOfImpl<
                T,
                InRangeImpl<U>,
                T,
                ContainerDictionary<T>,
                optional_2<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            T,
            vector<T, allocator<T>>,
            vector<T, allocator<T>>,
        >::new();
        InRangeImpl::<U>::construct_move(&raw mut (*this).inner, inner);
        (*this).min_size = 0;
        (*this).max_size = optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
        (*this).validate_max_size = true;
        (*this).temporary_dict = ContainerDictionary::<T>::new();
        (*this).manual_dict = ContainerDictionary::<T>::new();
        (*this).manual_dict_provider = optional_2::<
            function<*mut vector<T, allocator<T>>>,
            __optional_move_base<
                function<*mut vector<T, allocator<T>>>,
                __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
            >,
        >::new();
        (*this).permanent_dict = ContainerDictionary::<T>::new();
        (*this).permanent_dict_candidate = optional_2::<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >::from_nullopt_t(NULLOPT);
    }
}

pub type ContainerOfImplBaseValue =
    ContainerOfImplBase<SequenceContainerOfImplValue, VectorValueAllocator, Domain<value::Value>, ListCopyableAny>;

impl<T: Copy>
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>,
        vector<T, allocator<T>>,
        Domain<T>,
        ListCopyableAny,
    >
{
    #[inline]
    pub unsafe fn construct_move_vector_sequence_container_of_impl_container_of_impl_base_move(
        this: *mut Self,
        p1: *mut Self,
    ) where
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: NewMove,
        Domain<T>: json_parser::ConstructCopy<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        *(this as *mut DomainBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>,
            vector<T, allocator<T>>,
            ListCopyableAny,
        >) = <DomainBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>,
            vector<T, allocator<T>>,
            ListCopyableAny,
        >>::new_move(
            p1 as *mut DomainBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>,
                vector<T, allocator<T>>,
                ListCopyableAny,
            >,
        );
        <Domain<T> as json_parser::ConstructCopy<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(&raw mut (*this).inner, &raw const (*p1).inner);
        (*this).min_size = (*p1).min_size;
        (*this).max_size = (*p1).max_size;
        (*this).validate_max_size = (*p1).validate_max_size;
        (*this).temporary_dict = (*p1).temporary_dict;
        (*this).manual_dict = (*p1).manual_dict;
        optional_2::<
            function<*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
            __optional_move_base<
                function<*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
                __optional_destruct_base<
                    function<*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
                >,
            >,
        >::construct_move_optional_move_2(
            &raw mut (*this).manual_dict_provider, &raw mut (*p1).manual_dict_provider
        );
        (*this).permanent_dict = (*p1).permanent_dict;
        (*this).permanent_dict_candidate = (*p1).permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn construct_with_inner_domain(this: *mut Self, inner: *mut Domain<T>)
    where
        DomainModel<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>,
            vector<T, allocator<T>>,
        >: rt::Destroy
            + domain_type_erasure::Construct<SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: New,
        Domain<T>: json_parser::ConstructCopy<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        *(this as *mut DomainBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>,
            vector<T, allocator<T>>,
            ListCopyableAny,
        >) = <DomainBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>,
            vector<T, allocator<T>>,
            ListCopyableAny,
        >>::new();
        <Domain<T> as json_parser::ConstructCopy<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(&raw mut (*this).inner, inner);
        (*this).min_size = 0;
        (*this).max_size = optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
        (*this).validate_max_size = true;
        (*this).temporary_dict = false;
        (*this).manual_dict = false;
        (*this).manual_dict_provider = optional_2::<
            function<*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
            __optional_move_base<
                function<*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
                __optional_destruct_base<
                    function<*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
                >,
            >,
        >::new();
        (*this).permanent_dict = false;
        (*this).permanent_dict_candidate = optional::<bool>::from_nullopt_t_bool(NULLOPT);
    }
}

pub type ContainerOfImplBaseI32 = ContainerOfImplBase<
    SequenceContainerOfImplI32,
    VectorI32Allocator,
    InRangeImpl<i32>,
    VectorI32Allocator,
    ContainerDictionary<VectorI32Allocator>,
    OptionalI32VectorDictionaryEntry,
>;

pub type ContainerOfImplBaseU8 = ContainerOfImplBase<
    SequenceContainerOfImplU8,
    VectorWasmType,
    ArbitraryImpl<u8>,
    VectorWasmType,
    ContainerDictionary<VectorWasmType>,
    OptionalU8VectorDictionaryEntry,
>;

pub type ContainerOfImplBaseArbitraryBytesClosureU8 = ContainerOfImplBase<
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl,
    VectorWasmType,
    MapImplI8,
    ListI8TupleAllocator,
>;

pub type ContainerOfImplBaseArbitraryBytesClosureI8U8 = ContainerOfImplBase<
    SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl,
    VectorWasmType,
    MapImplI8InRangeImpl,
    ListI8VariantTupleAllocator,
>;

pub type ContainerOfImplBaseU16 = ContainerOfImplBase<
    SequenceContainerOfImplU16,
    VectorU16Allocator,
    ArbitraryImpl<u16>,
    VectorU16Allocator,
    ContainerDictionary<VectorU16Allocator>,
    OptionalU16VectorDictionaryEntry,
>;

pub type ContainerOfImplBaseArbitraryBytesClosureU16 = ContainerOfImplBase<
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl,
    VectorU16Allocator,
    MapImplI8_2,
    ListI8TupleAllocator,
>;

pub type ContainerOfImplBaseArbitraryBytesClosureI8U16 = ContainerOfImplBase<
    SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl,
    VectorU16Allocator,
    MapImplI8InRangeImpl_2,
    ListI8VariantTupleAllocator,
>;

pub type ContainerOfImplBaseDriverActionSpec = ContainerOfImplBase<
    SequenceContainerOfImplDriverActionSpec,
    VectorDriverActionSpecAllocator,
    AggregateOfImplDriverActionKind,
    ListElementOfImplCorpusTypeTupleAllocatorU8,
>;

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list::list<tuple_2<W, X>, allocator<tuple_2<W, X>>>,
        >,
        vector<T, allocator<T>>,
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
        list::list<tuple_2<W, X>, allocator<tuple_2<W, X>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self)
    where
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: functional::Destroy,
        V: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
        U: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    {
        optional_2::<
            function<*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
            __optional_move_base<
                function<*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
                __optional_destruct_base<
                    function<*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
                >,
            >,
        >::destroy(&raw mut (*this).manual_dict_provider);
        AggregateOfImpl::<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>::destroy(&raw mut (*this).inner);
        <DomainBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                list::list<tuple_2<W, X>, allocator<tuple_2<W, X>>>,
            >,
            vector<T, allocator<T>>,
            list::list<tuple_2<W, X>, allocator<tuple_2<W, X>>>,
        >>::destroy_5(
            this as *mut DomainBase<
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                    list::list<tuple_2<W, X>, allocator<tuple_2<W, X>>>,
                >,
                vector<T, allocator<T>>,
                list::list<tuple_2<W, X>, allocator<tuple_2<W, X>>>,
            >,
        );
    }
}

pub type ContainerOfImplBaseEdgeSpec = ContainerOfImplBase<
    SequenceContainerOfImplEdgeSpec,
    VectorEdgeSpecAllocator,
    AggregateOfImplU8ArbitraryImpl,
    ListU8TupleAllocator,
>;

pub type ContainerOfImplBaseU8InRangeImpl = ContainerOfImplBase<
    SequenceContainerOfImplSourceModuleSpec,
    VectorSourceModuleSpecAllocator,
    AggregateOfImplEdgeSpec,
    ListU8TupleListTupleAllocator,
>;

pub type ContainerOfImplBaseOpKind = ContainerOfImplBase<
    SequenceContainerOfImplStmtSpec,
    VectorStmtSpecAllocator,
    AggregateOfImplWrapperKind,
    ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
>;

pub type ContainerOfImplBaseSyntheticModuleKind = ContainerOfImplBase<
    SequenceContainerOfImplSyntheticModuleKind,
    VectorSyntheticModuleKindAllocator,
    ElementOfImpl<SyntheticModuleKind>,
    ListElementOfImplCorpusTypeAllocator,
>;

impl ContainerOfImplBaseSyntheticModuleKind {
    #[inline]
    pub unsafe fn construct_move_synthetic_module_kind(this: *mut Self, p1: *mut Self) {
        *(this as *mut DomainBaseSyntheticModuleKindVectorSequenceContainerOfImpl) =
            DomainBaseSyntheticModuleKindVectorSequenceContainerOfImpl::new_move(
                p1 as *mut DomainBaseSyntheticModuleKindVectorSequenceContainerOfImpl,
            );
        (*this).inner = <ElementOfImpl<SyntheticModuleKind>>::new_move(&raw mut (*p1).inner);
        (*this).min_size = (*p1).min_size;
        (*this).max_size = (*p1).max_size;
        (*this).validate_max_size = (*p1).validate_max_size;
        (*this).temporary_dict = (*p1).temporary_dict;
        (*this).manual_dict = (*p1).manual_dict;
        OptionalFn_12::construct_move_optional_move_2(
            &raw mut (*this).manual_dict_provider,
            &raw mut (*p1).manual_dict_provider,
        );
        (*this).permanent_dict = (*p1).permanent_dict;
        (*this).permanent_dict_candidate = (*p1).permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn construct_with_inner_synthetic_module_kind(
        this: *mut Self,
        inner: *mut ElementOfImpl<SyntheticModuleKind>,
    ) {
        *(this as *mut DomainBaseSyntheticModuleKindVectorSequenceContainerOfImpl) =
            DomainBaseSyntheticModuleKindVectorSequenceContainerOfImpl::new();
        (*this).inner = <ElementOfImpl<SyntheticModuleKind>>::new_move(inner);
        (*this).min_size = 0;
        (*this).max_size = optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
        (*this).validate_max_size = true;
        (*this).temporary_dict = false;
        (*this).manual_dict = false;
        (*this).manual_dict_provider = OptionalFn_12::new();
        (*this).permanent_dict = false;
        (*this).permanent_dict_candidate = optional::<bool>::from_nullopt_t_bool(NULLOPT);
    }

    #[inline]
    pub unsafe fn get_value_synthetic_module_kind(
        ret: *mut VectorSyntheticModuleKindAllocator,
        this: *const Self,
        value: *const ListElementOfImplCorpusTypeAllocator,
    ) {
        *ret = VectorSyntheticModuleKindAllocator::new();
        let _result = rt::guard(ret);
        let mut begin = ListElementOfImplCorpusTypeAllocator::begin_const(value);
        let end = ListElementOfImplCorpusTypeAllocator::end_const(value);
        while ne_list_const_iterator::<ElementOfImplCorpusType>(begin, end) {
            let v = begin.deref();
            VectorSyntheticModuleKindAllocator::insert_move_wrap_iter(
                ret,
                __wrap_iter::<*const SyntheticModuleKind>::from_ptr(VectorSyntheticModuleKindAllocator::end(ret)),
                &mut <ElementOfImpl<SyntheticModuleKind>>::get_value(&raw const (*this).inner, *v),
            );
            __list_const_iterator::<ElementOfImplCorpusType>::inc(&raw mut begin);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_value_synthetic_module_kind(
        ret: *mut optional_2<ListElementOfImplCorpusTypeAllocator, OptionalMoveBaseElementOfImplCorpusTypeList>,
        this: *const Self,
        value: *const VectorSyntheticModuleKindAllocator,
    ) {
        rt::object!(copus_value = ListElementOfImplCorpusTypeAllocator::construct());
        for elem in rt::each(
            VectorSyntheticModuleKindAllocator::begin_const(value).__i,
            VectorSyntheticModuleKindAllocator::end_const(value).__i,
        ) {
            let mut inner_value = <ElementOfImpl<SyntheticModuleKind>>::from_value(&raw const (*this).inner, *elem);
            if !inner_value.to_bool() {
                *ret = optional_2::<ListElementOfImplCorpusTypeAllocator, OptionalMoveBaseElementOfImplCorpusTypeList>::from_nullopt_t(NULLOPT);
                return;
            }
            ListElementOfImplCorpusTypeAllocator::push_back_move_element_of_impl_corpus_type(
                copus_value,
                optional::<usize>::deref_mut_3(&raw mut inner_value),
            );
        }
        optional_2::<ListElementOfImplCorpusTypeAllocator, OptionalMoveBaseElementOfImplCorpusTypeList>::construct_from_v(ret, copus_value);
    }

    #[inline]
    pub unsafe fn parse_corpus_synthetic_module_kind(
        ret: *mut optional_2<ListElementOfImplCorpusTypeAllocator, OptionalMoveBaseElementOfImplCorpusTypeList>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        let mut subs = IRObject::subs(obj);
        if !optional::<Span<IRObject>>::to_bool_2(&raw const subs) {
            *ret = optional_2::<ListElementOfImplCorpusTypeAllocator, OptionalMoveBaseElementOfImplCorpusTypeList>::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(res = ListElementOfImplCorpusTypeAllocator::construct());
        let range = optional::<Span<IRObject>>::deref_mut_2(&raw mut subs);
        for elem in rt::each((*range).begin(), (*range).end()) {
            let mut parsed_elem = <ElementOfImpl<SyntheticModuleKind>>::parse_corpus(&raw const (*this).inner, elem);
            if parsed_elem.to_bool() {
                ListElementOfImplCorpusTypeAllocator::insert_element_of_impl_corpus_type(
                    res,
                    __list_const_iterator::<ElementOfImplCorpusType>::from___list_iterator(
                        ListElementOfImplCorpusTypeAllocator::end(res),
                    ),
                    optional::<usize>::deref_mut(&raw mut parsed_elem),
                );
            } else {
                *ret = optional_2::<ListElementOfImplCorpusTypeAllocator, OptionalMoveBaseElementOfImplCorpusTypeList>::from_nullopt_t(NULLOPT);
                return;
            }
        }
        optional_2::<ListElementOfImplCorpusTypeAllocator, OptionalMoveBaseElementOfImplCorpusTypeList>::construct_from_v(ret, res);
    }

    #[inline]
    pub unsafe fn serialize_corpus_synthetic_module_kind(
        ret: *mut IRObject,
        this: *const Self,
        v: *const ListElementOfImplCorpusTypeAllocator,
    ) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = IRObject::mutable_subs(ret);
        let mut begin = ListElementOfImplCorpusTypeAllocator::begin_const(v);
        let end = ListElementOfImplCorpusTypeAllocator::end_const(v);
        while ne_list_const_iterator::<ElementOfImplCorpusType>(begin, end) {
            let elem = begin.deref();
            {
                rt::temp!(t, IRObject);
                <ElementOfImpl<SyntheticModuleKind>>::serialize_corpus(t.p(), &raw const (*this).inner, *elem);
                VectorIRObject::push_back_move_move_3(subs, t.live());
            }
            __list_const_iterator::<ElementOfImplCorpusType>::inc(&raw mut begin);
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn validate_corpus_value_synthetic_module_kind(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const ListElementOfImplCorpusTypeAllocator,
    ) {
        // Check size.
        if ListElementOfImplCorpusTypeAllocator::size(corpus_value) < Self::min_size(this) {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = rt::room!(AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                rt::temp!(t_5, basic_string<i8>);
                str_cat_with_c_and_d(
                    t_5.p(),
                    {
                        t_3 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_3
                    },
                    {
                        AlphaNum::construct_from_usize(t, ListElementOfImplCorpusTypeAllocator::size(corpus_value));
                        t
                    },
                    {
                        t_4 = AlphaNum::new(c". Min size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::construct_from_usize(t_2, Self::min_size(this));
                        t_2
                    },
                );
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        345,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        if Self::validate_max_size(this)
            && ListElementOfImplCorpusTypeAllocator::size(corpus_value) > Self::max_size(this)
        {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = rt::room!(AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                rt::temp!(t_5, basic_string<i8>);
                str_cat_with_c_and_d(
                    t_5.p(),
                    {
                        t_3 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_3
                    },
                    {
                        AlphaNum::construct_from_usize(t, ListElementOfImplCorpusTypeAllocator::size(corpus_value));
                        t
                    },
                    {
                        t_4 = AlphaNum::new(c". Max size: ".as_ptr());
                        &raw const t_4
                    },
                    {
                        AlphaNum::construct_from_usize(t_2, Self::max_size(this));
                        t_2
                    },
                );
                invalid_argument_error(
                    ret,
                    t_5.live(),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        349,
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    ),
                );
            }
            return;
        }
        // Check elements.
        let mut i: i32 = 0;
        let mut begin = ListElementOfImplCorpusTypeAllocator::begin_const(corpus_value);
        let end = ListElementOfImplCorpusTypeAllocator::end_const(corpus_value);
        while ne_list_const_iterator::<ElementOfImplCorpusType>(begin, end) {
            {
                let elem = begin.deref();
                let mut s = rt::room!(Status);
                <ElementOfImpl<SyntheticModuleKind>>::validate_corpus_value(
                    &raw mut s,
                    &raw const (*this).inner,
                    *elem,
                );
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::local!(t, AlphaNum);
                        let mut t_2 = rt::room!(AlphaNum);
                        rt::temp!(t_3, basic_string<i8>);
                        str_cat(
                            t_3.p(),
                            {
                                t_2 = AlphaNum::new(c"Invalid value in container at index ".as_ptr());
                                &raw const t_2
                            },
                            {
                                AlphaNum::construct(t, i);
                                t
                            },
                        );
                        prefix(ret, &raw const s, <basic_string<i8>>::to_string_view(t_3.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator::<ElementOfImplCorpusType>::inc(&raw mut begin);
        }
        ok_status(ret);
    }
}

pub type ContainerOfImplBaseFuzzBinopOp = ContainerOfImplBase<
    SequenceContainerOfImplFuzzBinopOp,
    VectorFuzzBinopOpAllocator,
    Domain<FuzzBinopOp>,
    ListCopyableAny,
>;

impl ContainerOfImplBaseFuzzBinopOp {
    #[inline]
    pub unsafe fn destroy_fuzz_binop_op(this: *mut Self) {
        OptionalFn_13::destroy(&raw mut (*this).manual_dict_provider);
        Domain::<FuzzBinopOp>::destroy_2(&raw mut (*this).inner);
        DomainBaseFuzzBinopOpVectorSequenceContainerOfImpl::destroy_2(
            this as *mut DomainBaseFuzzBinopOpVectorSequenceContainerOfImpl,
        );
    }
}

pub type ContainerOfImplBaseFieldType = ContainerOfImplBase<
    SequenceContainerOfImplFieldType,
    VectorFieldTypeAllocator,
    AggregateOfImplConstructorOfClosure,
    ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
>;

pub type ContainerOfImplBaseModule =
    ContainerOfImplBase<SequenceContainerOfImplModule, VectorModuleAllocator, Domain<Module>, ListCopyableAny>;

pub type ContainerOfImplBaseRecursionGroup = ContainerOfImplBase<
    SequenceContainerOfImplRecursionGroup,
    VectorRecursionGroupAllocator,
    OneOfImplRecursionGroup,
    ListTuple,
>;

pub type ContainerOfImplBaseSubType = ContainerOfImplBase<
    SequenceContainerOfImplConstructorOfClosureSubType,
    VectorSubTypeAllocator,
    MapImplU32,
    ListVariant,
>;

impl ContainerOfImplBaseSubType {
    #[inline]
    pub unsafe fn destroy_sub_type(this: *mut Self) {
        OptionalFn_17::destroy(&raw mut (*this).manual_dict_provider);
        MapImplU32::destroy_constructor_of_closure(&raw mut (*this).inner);
        DomainBaseSubType::destroy_2(this as *mut DomainBaseSubType);
    }

    /// These are specific for containers only. They are not part of the common
    /// Domain API.
    #[inline]
    pub unsafe fn with_size(this: *mut Self, s: usize) -> *mut SequenceContainerOfImplConstructorOfClosureSubType {
        (*this).min_size = s;
        (*this).max_size = optional::<usize>::from_v_ref((*this).min_size);
        Self::self_(this)
    }

    #[inline]
    pub unsafe fn from_value_sub_type(
        ret: *mut optional_2<ListVariant, OptionalMoveBaseVariantTupleListTupleVariantTupleList>,
        this: *const Self,
        value: *const VectorSubTypeAllocator,
    ) {
        rt::object!(copus_value = ListVariant::construct());
        for elem in
            rt::each(VectorSubTypeAllocator::begin_const(value).__i, VectorSubTypeAllocator::end_const(value).__i)
        {
            rt::object!(optional_2<TupleBoolElementOfImplCorpusType, OptionalMoveBaseTupleVariantTupleListTupleVariantTuple>, inner_value = MapImplU32::from_value_constructor_of_closure(&raw const (*this).inner, elem));
            if !optional_2::<TupleBoolElementOfImplCorpusType, OptionalMoveBaseTupleVariantTupleListTupleVariantTuple>::to_bool_2(inner_value) {
                *ret = optional_2::<ListVariant, OptionalMoveBaseVariantTupleListTupleVariantTupleList>::from_nullopt_t(NULLOPT);
                return;
            }
            ListVariant::push_back_move(copus_value, optional_2::<TupleBoolElementOfImplCorpusType, OptionalMoveBaseTupleVariantTupleListTupleVariantTuple>::deref_mut_8(inner_value));
        }
        optional_2::<ListVariant, OptionalMoveBaseVariantTupleListTupleVariantTupleList>::construct_from_v(
            ret,
            copus_value,
        );
    }

    #[inline]
    pub unsafe fn parse_corpus_sub_type(
        ret: *mut optional_2<ListVariant, OptionalMoveBaseVariantTupleListTupleVariantTupleList>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        let mut subs = IRObject::subs(obj);
        if !optional::<Span<IRObject>>::to_bool_2(&raw const subs) {
            *ret = optional_2::<ListVariant, OptionalMoveBaseVariantTupleListTupleVariantTupleList>::from_nullopt_t(
                NULLOPT,
            );
            return;
        }
        rt::object!(res = ListVariant::construct());
        let range = optional::<Span<IRObject>>::deref_mut_2(&raw mut subs);
        for elem in rt::each((*range).begin(), (*range).end()) {
            {
                rt::object!(optional_2<TupleBoolElementOfImplCorpusType, OptionalMoveBaseTupleVariantTupleListTupleVariantTuple>, parsed_elem = MapImplU32::parse_corpus_constructor_of_closure(&raw const (*this).inner, elem));
                if optional_2::<TupleBoolElementOfImplCorpusType, OptionalMoveBaseTupleVariantTupleListTupleVariantTuple>::to_bool_2(parsed_elem) {
                    ListVariant::insert(res, __list_const_iterator::<TupleBoolElementOfImplCorpusType>::from___list_iterator(ListVariant::end(res)), optional_2::<TupleBoolElementOfImplCorpusType, OptionalMoveBaseTupleVariantTupleListTupleVariantTuple>::deref_mut_2(parsed_elem));
                } else {
                    *ret = optional_2::<ListVariant, OptionalMoveBaseVariantTupleListTupleVariantTupleList>::from_nullopt_t(NULLOPT);
                    return;
                }
            }
        }
        optional_2::<ListVariant, OptionalMoveBaseVariantTupleListTupleVariantTupleList>::construct_from_v(ret, res);
    }
}

pub type ContainerOfImplBaseConstructorOfClosure = ContainerOfImplBase<
    SequenceContainerOfImplConstructorOfClosureValType,
    VectorValTypeAllocator,
    MapImplNumTypeVariant,
    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
>;

impl<Derived: Copy, T: Copy, InnerDomainT: Copy, U: Copy> ConstructCopy
    for ContainerOfImplBase<Derived, T, InnerDomainT, U>
where
    vector<U, allocator<U>>:
        json_parser::ConstructCopy<*const vector<U, allocator<U>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    InnerDomainT: json_parser::ConstructCopy<*const InnerDomainT, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <ContainerOfImplBase<Derived, T, InnerDomainT, U>>::construct_copy(this, p1)
    }
}

impl<Derived: Copy, T: Copy, InnerDomainT: Copy, U: Copy> ConstructMove
    for ContainerOfImplBase<Derived, T, InnerDomainT, U>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    InnerDomainT: json_parser::ConstructCopy<*mut InnerDomainT, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <ContainerOfImplBase<Derived, T, InnerDomainT, U>>::construct_move(this, p1)
    }
}

impl<Derived: Copy, T: Copy, InnerDomainT: Copy, U: Copy> Destroy
    for ContainerOfImplBase<Derived, T, InnerDomainT, list::list<U, allocator<U>>>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    InnerDomainT: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        <ContainerOfImplBase<Derived, T, InnerDomainT, list::list<U, allocator<U>>>>::destroy(this)
    }
}

impl<T: Copy, InnerDomainT: Copy> ConstructCopy
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            T,
            InnerDomainT,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
        InnerDomainT,
        T,
        ContainerDictionary<T>,
        optional_2<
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
    vector<T, allocator<T>>:
        json_parser::ConstructCopy<*const vector<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    InnerDomainT: json_parser::ConstructCopy<*const InnerDomainT, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    T: json_parser::ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                T,
                InnerDomainT,
                T,
                ContainerDictionary<T>,
                optional_2<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            InnerDomainT,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >::construct_copy_sequence_container_of_impl_container_of_impl_base(this, p1)
    }
}

impl<T: Copy, U: Copy> ConstructMove
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            T,
            ArbitraryImpl<U>,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
        ArbitraryImpl<U>,
        T,
        ContainerDictionary<T>,
        optional_2<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: NewMove,
    optional_2<
        DictionaryEntry<T>,
        __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
    >: json_parser::ConstructCopy<
            *mut optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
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
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                T,
                ArbitraryImpl<U>,
                T,
                ContainerDictionary<T>,
                optional_2<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            ArbitraryImpl<U>,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >::construct_move_sequence_container_of_impl_container_of_impl_base_move(this, p1)
    }
}

impl<T: Copy, InnerDomainT: Copy> Destroy
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            T,
            InnerDomainT,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
        InnerDomainT,
        T,
        ContainerDictionary<T>,
        optional_2<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    InnerDomainT: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                T,
                InnerDomainT,
                T,
                ContainerDictionary<T>,
                optional_2<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            InnerDomainT,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >::destroy_3(this)
    }
}

impl<T: Copy, U: Copy> ConstructMove
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            T,
            InRangeImpl<U>,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
        InRangeImpl<U>,
        T,
        ContainerDictionary<T>,
        optional_2<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: NewMove,
    optional_2<
        DictionaryEntry<T>,
        __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
    >: json_parser::ConstructCopy<
            *mut optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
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
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                T,
                InRangeImpl<U>,
                T,
                ContainerDictionary<T>,
                optional_2<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            InRangeImpl<U>,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >::construct_move_sequence_container_of_impl_container_of_impl_base_move_2(this, p1)
    }
}

impl ContainerOfImplBaseI32Allocator {
    /// Some container mutation only applies to vector or string types which do
    /// not have a custom corpus type.
    pub const IS_VECTOR_OR_STRING: bool =
        !DomainBaseI32SetAssociativeContainerOfImpl::HAS_CUSTOM_CORPUS_TYPE && IS_VECTOR_V;

    /// The current implementation of container dictionary only supports
    /// vector or string container value_type, whose InnerDomain is
    /// an `ArbitraryImpl<T2>` where T2 is an integral type.
    pub const CONTAINER_HAS_MEMORY_DICT: bool = Self::IS_VECTOR_OR_STRING;

    #[inline]
    pub unsafe fn get_value_i32(ret: *mut SetI32Allocator, this: *const Self, value: *const ListI32Allocator) {
        SetI32Allocator::construct(ret);
        let _result = rt::guard(ret);
        let mut begin = ListI32Allocator::begin_const(value);
        let end = ListI32Allocator::end_const(value);
        while ne_list_const_iterator::<i32>(begin, end) {
            let v = begin.deref();
            SetI32Allocator::insert_tree_const_iterator_move::<__tree_node_2<i32>>(
                ret,
                SetI32Allocator::end_2(ret),
                &mut DomainBaseI32InRangeImpl::get_value(
                    &raw const (*this).inner as *const DomainBaseI32InRangeImpl,
                    *v,
                ),
            );
            __list_const_iterator::<i32>::inc(&raw mut begin);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_value_i32(
        ret: *mut optional_2<ListI32Allocator, OptionalMoveBaseI32List>,
        this: *const Self,
        value: *const SetI32Allocator,
    ) {
        rt::object!(copus_value = ListI32Allocator::construct());
        let mut begin = SetI32Allocator::begin_const_2(value);
        let end = SetI32Allocator::end_const_2(value);
        while ne_tree_const_iterator::<i32, __tree_node_2<i32>>(begin, end) {
            let elem = TreeConstIteratorI32::deref::<i32>(&raw const begin);
            let mut inner_value = DomainBaseI32InRangeImpl::from_value(
                &raw const (*this).inner as *const DomainBaseI32InRangeImpl,
                *elem,
            );
            if !inner_value.to_bool() {
                *ret = optional_2::<ListI32Allocator, OptionalMoveBaseI32List>::from_nullopt_t(NULLOPT);
                return;
            }
            ListI32Allocator::push_back_move_i32(copus_value, optional::<i32>::deref_mut_3(&raw mut inner_value));
            TreeConstIteratorI32::inc(&raw mut begin);
        }
        optional_2::<ListI32Allocator, OptionalMoveBaseI32List>::construct_from_v(ret, copus_value);
    }

    #[inline]
    pub unsafe fn parse_corpus_i32(
        ret: *mut optional_2<ListI32Allocator, OptionalMoveBaseI32List>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        let mut subs = IRObject::subs(obj);
        if !optional::<Span<IRObject>>::to_bool_2(&raw const subs) {
            *ret = optional_2::<ListI32Allocator, OptionalMoveBaseI32List>::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(res = ListI32Allocator::construct());
        let range = optional::<Span<IRObject>>::deref_mut_2(&raw mut subs);
        for elem in rt::each((*range).begin(), (*range).end()) {
            let mut parsed_elem = DomainBaseI32InRangeImpl::parse_corpus(
                &raw const (*this).inner as *const DomainBaseI32InRangeImpl,
                elem,
            );
            if parsed_elem.to_bool() {
                ListI32Allocator::insert_i32(
                    res,
                    __list_const_iterator::<i32>::from___list_iterator(ListI32Allocator::end(res)),
                    optional::<i32>::deref_mut(&raw mut parsed_elem),
                );
            } else {
                *ret = optional_2::<ListI32Allocator, OptionalMoveBaseI32List>::from_nullopt_t(NULLOPT);
                return;
            }
        }
        optional_2::<ListI32Allocator, OptionalMoveBaseI32List>::construct_from_v(ret, res);
    }

    #[inline]
    pub unsafe fn serialize_corpus_i32(ret: *mut IRObject, this: *const Self, v: *const ListI32Allocator) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = IRObject::mutable_subs(ret);
        let mut begin = ListI32Allocator::begin_const(v);
        let end = ListI32Allocator::end_const(v);
        while ne_list_const_iterator::<i32>(begin, end) {
            let elem = begin.deref();
            {
                rt::temp!(t, IRObject);
                DomainBaseI32InRangeImpl::serialize_corpus(
                    t.p(),
                    &raw const (*this).inner as *const DomainBaseI32InRangeImpl,
                    *elem,
                );
                VectorIRObject::push_back_move_move_3(subs, t.live());
            }
            __list_const_iterator::<i32>::inc(&raw mut begin);
        }
        core::mem::forget(_obj);
    }
}

impl ContainerOfImplBaseI8CharTraits {
    pub const IS_VECTOR_OR_STRING: bool = !HAS_CUSTOM_CORPUS_TYPE;

    pub const CONTAINER_HAS_MEMORY_DICT: bool = Self::IS_VECTOR_OR_STRING;

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut DomainBaseStringSequenceContainerOfImplI8ArbitraryImpl) =
            DomainBaseStringSequenceContainerOfImplI8ArbitraryImpl::new();
        (*this).inner = ArbitraryImpl::<i8>::new();
        (*this).min_size = 0;
        (*this).max_size = optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
        (*this).validate_max_size = true;
        (*this).temporary_dict = ContainerDictionary::<basic_string<i8>>::new();
        (*this).manual_dict = ContainerDictionary::<basic_string<i8>>::new();
        (*this).manual_dict_provider = OptionalFn_3::new();
        (*this).permanent_dict = ContainerDictionary::<basic_string<i8>>::new();
        (*this).permanent_dict_candidate = OptionalStringDictionaryEntry::from_nullopt_t(NULLOPT);
    }
}

impl ContainerOfImplBaseI8Allocator {
    pub const IS_VECTOR_OR_STRING: bool = !HAS_CUSTOM_CORPUS_TYPE;

    pub const CONTAINER_HAS_MEMORY_DICT: bool = Self::IS_VECTOR_OR_STRING;
}

impl ContainerOfImplBaseI32 {
    pub const IS_VECTOR_OR_STRING: bool = !HAS_CUSTOM_CORPUS_TYPE && IS_VECTOR_V_2;

    pub const CONTAINER_HAS_MEMORY_DICT: bool = Self::IS_VECTOR_OR_STRING;
}

impl ContainerOfImplBaseU8 {
    pub const IS_VECTOR_OR_STRING: bool = !HAS_CUSTOM_CORPUS_TYPE && IS_VECTOR_V_2;

    pub const CONTAINER_HAS_MEMORY_DICT: bool = Self::IS_VECTOR_OR_STRING;

    #[inline]
    pub unsafe fn serialize_corpus_u8(ret: *mut IRObject, this: *const Self, v: *const VectorWasmType) {
        IRObject::from_corpus_u8(ret, v);
    }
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
    >
{
    #[inline]
    pub unsafe fn construct_with_inner_arbitrary_impl(this: *mut Self, inner: *mut ArbitraryImpl<T>)
    where
        DomainModel<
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
        >: rt::Destroy
            + domain_type_erasure::Construct<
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
            >,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: New,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    {
        *(this as *mut DomainBase<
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
            vector<T, allocator<T>>,
            vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
            vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
        >) = DomainBase::<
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
            vector<T, allocator<T>>,
            vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
            vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
        >::new();
        (*this).inner = ArbitraryImpl::<T>::new_move(inner);
        (*this).min_size = 0;
        (*this).max_size = optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
        (*this).validate_max_size = true;
        (*this).temporary_dict = ContainerDictionary::<vector<T, allocator<T>>>::new();
        (*this).manual_dict = ContainerDictionary::<vector<T, allocator<T>>>::new();
        (*this).manual_dict_provider = optional_2::<
            function<*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
            __optional_move_base<
                function<*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
                __optional_destruct_base<
                    function<*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
                >,
            >,
        >::new();
        (*this).permanent_dict = ContainerDictionary::<vector<T, allocator<T>>>::new();
        (*this).permanent_dict_candidate = optional_2::<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >::from_nullopt_t(NULLOPT);
    }
}

impl<T: Copy, InnerDomainT: Copy, U: Copy>
    ContainerOfImplBase<AssociativeContainerOfImpl<T, InnerDomainT, U>, T, InnerDomainT, list::list<U, allocator<U>>>
{
    #[inline]
    pub unsafe fn mutate_list_ref<const N: bool>(
        this: *mut Self,
        val: *mut list::list<U, allocator<U>>,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) where
        list::list<U, allocator<U>>: Erase<U>,
        AssociativeContainerOfImpl<T, InnerDomainT, U>: Grow<U> + MutateElement_2<U>,
    {
        optional::<bool>::assign(&raw mut (*this).permanent_dict_candidate, NULLOPT);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t, LogMessageFatal);
                if !(Self::min_size(this) <= list::list::<U, allocator<U>>::size(val)) {
                    construct_with_file_and_failure_msg(
                        t.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_usize(
                        LogMessage::shl_i8::<27>(
                            LogMessage::shl_usize(
                                LogMessage::shl_i8::<6>(
                                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                                    rt::literal(b"Size \0"),
                                ),
                                list::list::<U, allocator<U>>::size(val),
                            ),
                            rt::literal(b" is smaller than min size \0"),
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t, LogMessageFatal);
                if !(Self::min_size(this) <= list::list::<U, allocator<U>>::size(val)
                    && list::list::<U, allocator<U>>::size(val) <= Self::max_size(this))
                {
                    construct_with_file_and_failure_msg(
                        t.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_usize(
                        LogMessage::shl_i8::<6>(
                            LogMessage::shl_usize(
                                LogMessage::shl_i8::<17>(
                                    LogMessage::shl_usize(
                                        LogMessage::shl_i8::<6>(
                                            LogMessage::internal_stream(t.live() as *mut LogMessage),
                                            rt::literal(b"Size \0"),
                                        ),
                                        list::list::<U, allocator<U>>::size(val),
                                    ),
                                    rt::literal(b" is not between \0"),
                                ),
                                Self::min_size(this),
                            ),
                            rt::literal(b" and \0"),
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink = list::list::<U, allocator<U>>::size(val) > Self::min_size(this);
        let can_grow = !only_shrink && list::list::<U, allocator<U>>::size(val) < Self::max_size(this);
        let can_change = list::list::<U, allocator<U>>::size(val) != 0;
        let can_use_memory_dict = !only_shrink && N && can_change && !(*metadata).cmp_tables.is_null();
        let action_count = can_shrink as i32 + can_grow as i32 + can_change as i32 + can_use_memory_dict as i32;
        if action_count == 0 {
            return;
        }
        let mut action = uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(&raw mut prng, 0, action_count);
        if can_shrink {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                <list::list<U, allocator<U>> as Erase<U>>::erase(
                    val,
                    __list_const_iterator::<U>::from___list_iterator(choose_position::<
                        list::list<U, allocator<U>>,
                        __list_iterator<U>,
                    >(val, IncludeEnd::No, prng)),
                );
                return;
            }
        }
        if can_grow {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                AssociativeContainerOfImpl::<T, InnerDomainT, U>::grow_one(Self::self_(this), val, prng);
                return;
            }
        }
        if can_change {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                // If possible, mutate a consecutive chunk.
                <AssociativeContainerOfImpl<T, InnerDomainT, U> as MutateElement_2<U>>::mutate_element(
                    Self::self_(this),
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    choose_position::<list::list<U, allocator<U>>, __list_iterator<U>>(val, IncludeEnd::No, prng),
                );
            }
        }
    }
}

impl<T: Copy, InnerDomainT: Copy, U: Copy>
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomainT, U>,
        vector<T, allocator<T>>,
        InnerDomainT,
        U,
    >
{
    #[inline]
    pub unsafe fn mutate<V: Copy>(
        this: *mut Self,
        val: *mut U,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) where
        U: Size + Erase<V> + Begin<*mut U, __list_iterator<V>>,
        SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomainT, U>: GrowOne<U> + MutateElement<U, V>,
    {
        optional::<bool>::assign(&raw mut (*this).permanent_dict_candidate, NULLOPT);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t, LogMessageFatal);
                if !(Self::min_size(this) <= <U as Size>::size(val)) {
                    construct_with_file_and_failure_msg(
                        t.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        121,
                        c"min_size() <= val.size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_usize(
                        LogMessage::shl_i8::<27>(
                            LogMessage::shl_usize(
                                LogMessage::shl_i8::<6>(
                                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                                    rt::literal(b"Size \0"),
                                ),
                                <U as Size>::size(val),
                            ),
                            rt::literal(b" is smaller than min size \0"),
                        ),
                        Self::min_size(this),
                    ));
                }
            }
        } else {
            {
                rt::temp!(t, LogMessageFatal);
                if !(Self::min_size(this) <= <U as Size>::size(val) && <U as Size>::size(val) <= Self::max_size(this)) {
                    construct_with_file_and_failure_msg(
                        t.p(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                        125,
                        c"min_size() <= val.size() && val.size() <= max_size()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).and(LogMessage::shl_usize(
                        LogMessage::shl_i8::<6>(
                            LogMessage::shl_usize(
                                LogMessage::shl_i8::<17>(
                                    LogMessage::shl_usize(
                                        LogMessage::shl_i8::<6>(
                                            LogMessage::internal_stream(t.live() as *mut LogMessage),
                                            rt::literal(b"Size \0"),
                                        ),
                                        <U as Size>::size(val),
                                    ),
                                    rt::literal(b" is not between \0"),
                                ),
                                Self::min_size(this),
                            ),
                            rt::literal(b" and \0"),
                        ),
                        Self::max_size(this),
                    ));
                }
            }
        }
        let can_shrink = <U as Size>::size(val) > Self::min_size(this);
        let can_grow = !only_shrink && <U as Size>::size(val) < Self::max_size(this);
        let can_change = <U as Size>::size(val) != 0;
        let can_use_memory_dict =
            !only_shrink && CONTAINER_HAS_MEMORY_DICT && can_change && !(*metadata).cmp_tables.is_null();
        let action_count = can_shrink as i32 + can_grow as i32 + can_change as i32 + can_use_memory_dict as i32;
        if action_count == 0 {
            return;
        }
        let mut action = uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(&raw mut prng, 0, action_count);
        if can_shrink {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                <U as Erase<V>>::erase(
                    val,
                    __list_const_iterator::<V>::from___list_iterator(choose_position::<U, __list_iterator<V>>(
                        val,
                        IncludeEnd::No,
                        prng,
                    )),
                );
                return;
            }
        }
        if can_grow {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                <SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomainT, U> as GrowOne<U>>::grow_one(
                    Self::self_(this) as *mut SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomainT, U>,
                    val,
                    prng,
                );
                return;
            }
        }
        if can_change {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                // If possible, mutate a consecutive chunk.
                <SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomainT, U> as MutateElement<U, V>>::mutate_element(Self::self_(this) as *mut SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomainT, U>, val, prng, metadata, only_shrink, choose_position::<U, __list_iterator<V>>(val, IncludeEnd::No, prng));
            }
        }
    }

    #[inline]
    pub unsafe fn get_value_list<V: Copy>(ret: *mut vector<T, allocator<T>>, this: *const Self, value: *const U)
    where
        vector<T, allocator<T>>: rt::Destroy + Insert_4<T>,
        T: rt::Destroy,
        U: list::Begin<V> + End_2<V>,
        InnerDomainT: domain_core::GetValue<T, V, ()>,
    {
        *ret = vector::<T, allocator<T>>::new();
        let _result = rt::guard(ret);
        let mut begin = <U as list::Begin<V>>::begin(value);
        let end = <U as End_2<V>>::end(value);
        while ne_list_const_iterator::<V>(begin, end) {
            let v = begin.deref();
            {
                rt::temp!(t, T);
                <vector<T, allocator<T>> as Insert_4<T>>::insert(
                    ret,
                    __wrap_iter::<*const T>::from_ptr(vector::<T, allocator<T>>::end(ret)),
                    {
                        <InnerDomainT as domain_core::GetValue<T, V, ()>>::get_value(
                            t.p(),
                            &raw const (*this).inner,
                            v,
                        );
                        t.live()
                    },
                );
            }
            __list_const_iterator::<V>::inc(&raw mut begin);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_value_vector<V: Copy, W: Copy>(
        ret: *mut optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>,
        this: *const Self,
        value: *const vector<T, allocator<T>>,
    ) where
        U: rt::Destroy
            + json_parser::Construct
            + PushBack<V>
            + json_parser::ConstructCopy<*mut U, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        optional_2<V, W>: rt::Destroy + ToBool + Deref_2<V>,
        InnerDomainT: aggregate_of_impl::FromValue<V, W, T, (), (), (), (), ()>,
    {
        rt::object!(U, copus_value = <U as json_parser::Construct>::construct());
        for elem in
            rt::each(vector::<T, allocator<T>>::begin_const(value).__i, vector::<T, allocator<T>>::end_const(value).__i)
        {
            let mut inner_value = rt::room::<optional_2<V, W>>();
            <InnerDomainT as aggregate_of_impl::FromValue<V, W, T, (), (), (), (), ()>>::from_value(
                &raw mut inner_value,
                &raw const (*this).inner,
                elem,
            );
            let _inner_value = rt::guard(&raw mut inner_value);
            if !<optional_2<V, W> as ToBool>::to_bool(&raw const inner_value) {
                *ret = optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::from_nullopt_t(NULLOPT);
                return;
            }
            <U as PushBack<V>>::push_back(copus_value, <optional_2<V, W> as Deref_2<V>>::deref(&raw mut inner_value));
        }
        optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::construct_from_v(ret, copus_value);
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
        this: *mut Self,
        s: usize,
    ) -> *mut SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomainT, U, V, W> {
        {
            rt::temp!(t, LogMessageFatal);
            if !(!(*this).max_size.base.base.base.base.base.has_value()
                || s <= *optional::<usize>::deref_mut(&raw mut (*this).max_size))
            {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    233,
                    c"!max_size_.has_value() || s <= *max_size_".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_usize(
                    LogMessage::shl_i8::<37>(
                        LogMessage::shl_usize(
                            LogMessage::shl_i8::<14>(
                                LogMessage::shl_i8::<40>(
                                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                                    rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                                ),
                                rt::literal(b"Minimal size \0"),
                            ),
                            s,
                        ),
                        rt::literal(b" cannot be larger than maximal size \0"),
                    ),
                    *optional::<usize>::deref_mut(&raw mut (*this).max_size),
                ));
            }
        }
        (*this).min_size = s;
        Self::self_(this)
    }

    #[inline]
    pub unsafe fn with_max_size(
        this: *mut Self,
        s: usize,
    ) -> *mut SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomainT, U, V, W> {
        {
            rt::temp!(t, LogMessageFatal);
            if !((*this).min_size <= s) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h".as_ptr(),
                    240,
                    c"min_size_ <= s".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_usize(
                    LogMessage::shl_i8::<38>(
                        LogMessage::shl_usize(
                            LogMessage::shl_i8::<14>(
                                LogMessage::shl_i8::<40>(
                                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                                    rt::literal(b"[Failed precondition] Incorrect usage: \0"),
                                ),
                                rt::literal(b"Maximal size \0"),
                            ),
                            s,
                        ),
                        rt::literal(b" cannot be smaller than minimal size \0"),
                    ),
                    (*this).min_size,
                ));
            }
        }
        (*this).max_size = optional::<usize>::from_v_ref(s);
        (*this).validate_max_size = true;
        Self::self_(this)
    }
}

impl<Derived: Copy, T: Copy, InnerDomainT: Copy, U: Copy, V: Copy, W: Copy>
    ContainerOfImplBase<Derived, T, InnerDomainT, U, V, W>
{
    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> ContainerPrinter<Derived, InnerDomainT> {
        ContainerPrinter::<Derived, InnerDomainT> {
            inner_domain: &raw const (*this).inner,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn choose_random_initial_size(this: *mut Self, mut prng: BitGenRef) -> usize {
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
        uniform_bit_gen_ref::<usize, uniform_int_distribution<usize>>(
            &raw mut prng,
            Self::min_size(this),
            Self::max_size(this).wrapping_add(1).min(Self::min_size(this).wrapping_add(2)),
        )
    }

    #[inline]
    pub unsafe fn min_size(this: *const Self) -> usize { (*this).min_size }

    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        optional::<usize>::value_or_usize_usize(
            &raw const (*this).max_size,
            max::<usize>(&raw const (*this).min_size, DEFAULT_CONTAINER_MAX_SIZE_STATIC.p()),
        )
    }

    #[inline]
    pub unsafe fn validate_max_size(this: *const Self) -> bool { (*this).validate_max_size }

    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut Derived { this as *mut Derived }
}

impl<T: Copy, InnerDomainT: Copy, U: Copy, V: Copy, W: Copy>
    ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomainT, U, V, W>, T, InnerDomainT, U, V, W>
{
    #[inline]
    pub unsafe fn get_printer_2(this: *const Self) -> StringPrinter {
        // std::string has special handling for better output
        StringPrinter { _empty: 0 }
    }
}

impl ContainerOfImplBaseString {
    #[inline]
    pub unsafe fn get_value_string(ret: *mut MapValueString, this: *const Self, value: *const ListString) {
        MapValueString::construct(ret);
        let _result = rt::guard(ret);
        let mut begin = ListString::begin_const(value);
        let end = ListString::end_const(value);
        while ne_list_const_iterator::<TupleCopyableAnyStringBasicString>(begin, end) {
            let v = begin.deref();
            {
                rt::temp!(t, PairStringBasicStringConstValue);
                MapValueString::insert_string(
                    ret,
                    __map_const_iterator::<TreeConstIteratorStringValueTypeValue>::from___value_type_tree_iterator(
                        MapValueString::end(ret),
                    ),
                    {
                        AggregateOfImplStringArbitraryImplStringPair::get_value(t.p(), &raw const (*this).inner, v);
                        t.live()
                    },
                );
            }
            __list_const_iterator::<TupleCopyableAnyStringBasicString>::inc(&raw mut begin);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_value_string(
        ret: *mut optional_2<ListString, OptionalMoveBaseStringTupleList>,
        this: *const Self,
        value: *const MapValueString,
    ) {
        rt::object!(copus_value = ListString::construct());
        let mut begin = MapValueString::begin_const(value);
        let end = MapValueString::end_const(value);
        while map::ne_tree_const_iterator::<
            basic_string<i8>,
            value::Value,
            __tree_node<ValueTypeValue, PairStringBasicStringConstValue>,
        >(begin, end)
        {
            {
                let elem = __map_const_iterator::<TreeConstIteratorStringValueTypeValue>::deref(&raw const begin);
                let mut inner_value =
                    rt::room!(optional_2<TupleCopyableAnyStringBasicString, OptionalMoveBaseStringTupleCopyableAny>);
                {
                    rt::temp!(t, PairStringBasicStringConstValue);
                    PairStringBasicStringConstValue::construct_from_string(t.p(), elem);
                    AggregateOfImplStringArbitraryImplStringPair::from_value::<(), ()>(
                        &raw mut inner_value,
                        &raw const (*this).inner,
                        t.live(),
                    );
                }
                let _inner_value = rt::guard(&raw mut inner_value);
                if !optional_2::<TupleCopyableAnyStringBasicString, OptionalMoveBaseStringTupleCopyableAny>::to_bool(
                    &raw const inner_value,
                ) {
                    *ret = optional_2::<ListString, OptionalMoveBaseStringTupleList>::from_nullopt_t(NULLOPT);
                    return;
                }
                ListString::push_back_move(copus_value, optional_2::<TupleCopyableAnyStringBasicString, OptionalMoveBaseStringTupleCopyableAny>::deref_mut_6(&raw mut inner_value));
            }
            __map_const_iterator::<TreeConstIteratorStringValueTypeValue>::inc(&raw mut begin);
        }
        optional_2::<ListString, OptionalMoveBaseStringTupleList>::construct_from_v(ret, copus_value);
    }
}

impl ContainerOfImplBaseValue {
    #[inline]
    pub unsafe fn get_value_value(ret: *mut VectorValueAllocator, this: *const Self, value: *const ListCopyableAny) {
        *ret = VectorValueAllocator::new();
        let _result = rt::guard(ret);
        let mut begin = ListCopyableAny::begin_const(value);
        let end = ListCopyableAny::end_const(value);
        while ne_list_const_iterator::<CopyableAny>(begin, end) {
            let v = begin.deref();
            {
                rt::temp!(t, value::Value);
                VectorValueAllocator::insert_move_value(
                    ret,
                    __wrap_iter::<*const value::Value>::from_ptr(VectorValueAllocator::end(ret)),
                    {
                        Domain::<value::Value>::get_value_copyable_any(t.p(), &raw const (*this).inner, v);
                        t.live()
                    },
                );
            }
            __list_const_iterator::<CopyableAny>::inc(&raw mut begin);
        }
        core::mem::forget(_result);
    }
}

impl<T: Copy, InnerDomainT: Copy, U: Copy>
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomainT, list::list<U, allocator<U>>>,
        vector<T, allocator<T>>,
        InnerDomainT,
        list::list<U, allocator<U>>,
    >
{
    #[inline]
    pub unsafe fn get_value<V: Copy>(
        ret: *mut vector<T, allocator<T>>,
        this: *const Self,
        value: *const list::list<U, allocator<U>>,
    ) where
        vector<T, allocator<T>>: rt::Destroy + crate::lib::vector::Insert<T>,
        InnerDomainT: aggregate_of_impl::GetValue<U, T, V>,
    {
        *ret = vector::<T, allocator<T>>::new();
        let _result = rt::guard(ret);
        let mut begin = list::list::<U, allocator<U>>::begin_const(value);
        let end = list::list::<U, allocator<U>>::end_const(value);
        while ne_list_const_iterator::<U>(begin, end) {
            let v = begin.deref();
            <vector<T, allocator<T>> as crate::lib::vector::Insert<T>>::insert(
                ret,
                __wrap_iter::<*const T>::from_ptr(vector::<T, allocator<T>>::end(ret)),
                &mut <InnerDomainT as aggregate_of_impl::GetValue<U, T, V>>::get_value(&raw const (*this).inner, v),
            );
            __list_const_iterator::<U>::inc(&raw mut begin);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_value(
        ret: *mut optional_2<
            list::list<U, allocator<U>>,
            __optional_move_base<list::list<U, allocator<U>>, __optional_destruct_base<list::list<U, allocator<U>>>>,
        >,
        this: *const Self,
        value: *const vector<T, allocator<T>>,
    ) where
        __allocation_guard<allocator<__list_node<U>>, __list_node<U>>: rt::Destroy,
        list::list<U, allocator<U>>: rt::Destroy,
        InnerDomainT: FromValue_2<T, optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>, (), ()>,
    {
        rt::object!(copus_value = list::list::<U, allocator<U>>::construct());
        for elem in
            rt::each(vector::<T, allocator<T>>::begin_const(value).__i, vector::<T, allocator<T>>::end_const(value).__i)
        {
            let mut inner_value = <InnerDomainT as FromValue_2<
                T,
                optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>,
                (),
                (),
            >>::from_value(&raw const (*this).inner, elem);
            if !optional_2::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::to_bool_4(&raw const inner_value) {
                *ret = optional_2::<
                    list::list<U, allocator<U>>,
                    __optional_move_base<
                        list::list<U, allocator<U>>,
                        __optional_destruct_base<list::list<U, allocator<U>>>,
                    >,
                >::from_nullopt_t(NULLOPT);
                return;
            }
            list::list::<U, allocator<U>>::push_back_move_move(
                copus_value,
                optional_2::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::deref_mut_9(&raw mut inner_value),
            );
        }
        optional_2::<
            list::list<U, allocator<U>>,
            __optional_move_base<list::list<U, allocator<U>>, __optional_destruct_base<list::list<U, allocator<U>>>>,
        >::construct_from_v(ret, copus_value);
    }

    #[inline]
    pub unsafe fn from_value_vector_3(
        ret: *mut optional_2<
            list::list<U, allocator<U>>,
            __optional_move_base<list::list<U, allocator<U>>, __optional_destruct_base<list::list<U, allocator<U>>>>,
        >,
        this: *const Self,
        value: *const vector<T, allocator<T>>,
    ) where
        list::list<U, allocator<U>>: rt::Destroy,
        InnerDomainT: FromValue_2<T, optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>, (), ()>,
        __list_imp<U, allocator<U>>: CreateNode<U, *mut U, U>,
    {
        rt::object!(copus_value = list::list::<U, allocator<U>>::construct());
        for elem in
            rt::each(vector::<T, allocator<T>>::begin_const(value).__i, vector::<T, allocator<T>>::end_const(value).__i)
        {
            let mut inner_value = <InnerDomainT as FromValue_2<
                T,
                optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>,
                (),
                (),
            >>::from_value(&raw const (*this).inner, elem);
            if !optional_2::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::to_bool_4(&raw const inner_value) {
                *ret = optional_2::<
                    list::list<U, allocator<U>>,
                    __optional_move_base<
                        list::list<U, allocator<U>>,
                        __optional_destruct_base<list::list<U, allocator<U>>>,
                    >,
                >::from_nullopt_t(NULLOPT);
                return;
            }
            list::list::<U, allocator<U>>::push_back_move(
                copus_value,
                optional_2::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::deref_mut_9(&raw mut inner_value),
            );
        }
        optional_2::<
            list::list<U, allocator<U>>,
            __optional_move_base<list::list<U, allocator<U>>, __optional_destruct_base<list::list<U, allocator<U>>>>,
        >::construct_from_v(ret, copus_value);
    }

    #[inline]
    pub unsafe fn parse_corpus(
        ret: *mut optional_2<
            list::list<U, allocator<U>>,
            __optional_move_base<list::list<U, allocator<U>>, __optional_destruct_base<list::list<U, allocator<U>>>>,
        >,
        this: *const Self,
        obj: *const IRObject,
    ) where
        list::list<U, allocator<U>>: rt::Destroy + Insert<U>,
        InnerDomainT: aggregate_of_impl::ParseCorpus_2<optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>>,
    {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        let mut subs = IRObject::subs(obj);
        if !optional::<Span<IRObject>>::to_bool_2(&raw const subs) {
            *ret = optional_2::<
                list::list<U, allocator<U>>,
                __optional_move_base<
                    list::list<U, allocator<U>>,
                    __optional_destruct_base<list::list<U, allocator<U>>>,
                >,
            >::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(res = list::list::<U, allocator<U>>::construct());
        let range = optional::<Span<IRObject>>::deref_mut_2(&raw mut subs);
        for elem in rt::each((*range).begin(), (*range).end()) {
            let mut parsed_elem = <InnerDomainT as aggregate_of_impl::ParseCorpus_2<
                optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>,
            >>::parse_corpus(&raw const (*this).inner, elem);
            if optional_2::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::to_bool_4(&raw const parsed_elem) {
                <list::list<U, allocator<U>> as Insert<U>>::insert(
                    res,
                    __list_const_iterator::<U>::from___list_iterator(list::list::<U, allocator<U>>::end(res)),
                    optional_2::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::deref_mut_4(
                        &raw mut parsed_elem,
                    ),
                );
            } else {
                *ret = optional_2::<
                    list::list<U, allocator<U>>,
                    __optional_move_base<
                        list::list<U, allocator<U>>,
                        __optional_destruct_base<list::list<U, allocator<U>>>,
                    >,
                >::from_nullopt_t(NULLOPT);
                return;
            }
        }
        optional_2::<
            list::list<U, allocator<U>>,
            __optional_move_base<list::list<U, allocator<U>>, __optional_destruct_base<list::list<U, allocator<U>>>>,
        >::construct_from_v(ret, res);
    }
}

impl ContainerOfImplBaseFieldType {
    #[inline]
    pub unsafe fn get_value_field_type(
        ret: *mut VectorFieldTypeAllocator,
        this: *const Self,
        value: *const ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
    ) {
        *ret = VectorFieldTypeAllocator::new();
        let _result = rt::guard(ret);
        let mut begin = ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator::begin_const(value);
        let end = ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator::end_const(value);
        while ne_list_const_iterator::<tuple_2<VariantElementOfImplCorpusTypeTupleTuple, bool>>(begin, end) {
            let v = begin.deref();
            VectorFieldTypeAllocator::insert_move_ptr___wrap_iter::<29>(
                ret,
                __wrap_iter::<*const FieldType>::from_ptr(VectorFieldTypeAllocator::end(ret)),
                &mut AggregateOfImplConstructorOfClosure::get_value_2(&raw const (*this).inner, v),
            );
            ListConstIteratorElementOfImplCorpusTypeTupleVariantTupleVariantTuple::inc(&raw mut begin);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_value_field_type(
        ret: *mut optional_2<
            ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTupleList,
        >,
        this: *const Self,
        value: *const VectorFieldTypeAllocator,
    ) {
        rt::object!(copus_value = ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator::construct());
        for elem in
            rt::each(VectorFieldTypeAllocator::begin_const(value).__i, VectorFieldTypeAllocator::end_const(value).__i)
        {
            let mut inner_value = AggregateOfImplConstructorOfClosure::from_value_2(&raw const (*this).inner, elem);
            if !OptionalElementOfImplCorpusTypeTupleVariantTupleVariantTuple::to_bool_5(&raw const inner_value) {
                *ret = optional_2::<
                    ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
                    OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTupleList,
                >::from_nullopt_t(NULLOPT);
                return;
            }
            ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator::push_back_move(
                copus_value,
                OptionalElementOfImplCorpusTypeTupleVariantTupleVariantTuple::deref_mut_10(&raw mut inner_value),
            );
        }
        optional_2::<
            ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTupleList,
        >::construct_from_v(ret, copus_value);
    }

    #[inline]
    pub unsafe fn parse_corpus_field_type(
        ret: *mut optional_2<
            ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTupleList,
        >,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        let mut subs = IRObject::subs(obj);
        if !optional::<Span<IRObject>>::to_bool_2(&raw const subs) {
            *ret = optional_2::<
                ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
                OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTupleList,
            >::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(res = ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator::construct());
        let range = optional::<Span<IRObject>>::deref_mut_2(&raw mut subs);
        for elem in rt::each((*range).begin(), (*range).end()) {
            let mut parsed_elem = AggregateOfImplConstructorOfClosure::parse_corpus_ir_object_2::<
                optional_2<
                    VariantElementOfImplCorpusTypeTupleTuple,
                    OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariant,
                >,
                VectorBoolAllocator,
            >(&raw const (*this).inner, elem);
            if OptionalElementOfImplCorpusTypeTupleVariantTupleVariantTuple::to_bool_5(&raw const parsed_elem) {
                ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator::insert(
                    res,
                    ListConstIteratorElementOfImplCorpusTypeTupleVariantTupleVariantTuple::from___list_iterator(
                        ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator::end(res),
                    ),
                    OptionalElementOfImplCorpusTypeTupleVariantTupleVariantTuple::deref_mut_5(&raw mut parsed_elem),
                );
            } else {
                *ret = optional_2::<
                    ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
                    OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTupleList,
                >::from_nullopt_t(NULLOPT);
                return;
            }
        }
        optional_2::<
            ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTupleList,
        >::construct_from_v(ret, res);
    }
}

impl ContainerOfImplBaseConstructorOfClosure {
    #[inline]
    pub unsafe fn get_value_val_type(
        ret: *mut VectorValTypeAllocator,
        this: *const Self,
        value: *const ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    ) {
        *ret = VectorValTypeAllocator::new();
        let _result = rt::guard(ret);
        let mut begin = ListElementOfImplCorpusTypeTupleVariantTupleAllocator::begin_const(value);
        let end = ListElementOfImplCorpusTypeTupleVariantTupleAllocator::end_const(value);
        while ne_list_const_iterator::<tuple<VariantElementOfImplCorpusTypeVariantTuple>>(begin, end) {
            let v = begin.deref();
            VectorValTypeAllocator::insert_move_val_type(
                ret,
                __wrap_iter::<*const ValType>::from_ptr(VectorValTypeAllocator::end(ret)),
                &mut MapImplNumTypeVariant::get_value(&raw const (*this).inner, v),
            );
            __list_const_iterator::<tuple<VariantElementOfImplCorpusTypeVariantTuple>>::inc(&raw mut begin);
        }
        core::mem::forget(_result);
    }
}

impl<T: Copy>
    ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
            ListI8TupleAllocator,
        >,
        vector<T, allocator<T>>,
        MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
        ListI8TupleAllocator,
    >
{
    #[inline]
    pub unsafe fn from_value_vector_2(
        ret: *mut optional_2<ListI8TupleAllocator, OptionalMoveBaseI8TupleList>,
        this: *const Self,
        value: *const vector<T, allocator<T>>,
    ) {
        rt::object!(copus_value = ListI8TupleAllocator::construct());
        for elem in
            rt::each(vector::<T, allocator<T>>::begin_const(value).__i, vector::<T, allocator<T>>::end_const(value).__i)
        {
            let mut inner_value =
                MapImpl::<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>::from_value(
                    &raw const (*this).inner,
                    elem,
                );
            if !inner_value.to_bool_3() {
                *ret = optional_2::<ListI8TupleAllocator, OptionalMoveBaseI8TupleList>::from_nullopt_t(NULLOPT);
                return;
            }
            ListI8TupleAllocator::push_back_move_move(copus_value, OptionalI8Tuple::deref_mut_7(&raw mut inner_value));
        }
        optional_2::<ListI8TupleAllocator, OptionalMoveBaseI8TupleList>::construct_from_v(ret, copus_value);
    }

    #[inline]
    pub unsafe fn parse_corpus_ir_object_3(
        ret: *mut optional_2<ListI8TupleAllocator, OptionalMoveBaseI8TupleList>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        let mut subs = IRObject::subs(obj);
        if !optional::<Span<IRObject>>::to_bool_2(&raw const subs) {
            *ret = optional_2::<ListI8TupleAllocator, OptionalMoveBaseI8TupleList>::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(res = ListI8TupleAllocator::construct());
        let range = optional::<Span<IRObject>>::deref_mut_2(&raw mut subs);
        for elem in rt::each((*range).begin(), (*range).end()) {
            let mut parsed_elem =
                MapImpl::<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>::parse_corpus::<
                    VectorI8Allocator,
                >(&raw const (*this).inner, elem);
            if parsed_elem.to_bool_3() {
                ListI8TupleAllocator::insert_tuple___list_const_iterator(
                    res,
                    __list_const_iterator::<tuple<i8>>::from___list_iterator(ListI8TupleAllocator::end(res)),
                    OptionalI8Tuple::deref_mut_3(&raw mut parsed_elem),
                );
            } else {
                *ret = optional_2::<ListI8TupleAllocator, OptionalMoveBaseI8TupleList>::from_nullopt_t(NULLOPT);
                return;
            }
        }
        optional_2::<ListI8TupleAllocator, OptionalMoveBaseI8TupleList>::construct_from_v(ret, res);
    }
}

impl ContainerOfImplBaseU8InRangeImpl {
    #[inline]
    pub unsafe fn from_value_source_module_spec(
        ret: *mut optional_2<ListU8TupleListTupleAllocator, OptionalMoveBaseU8TupleListTupleList>,
        this: *const Self,
        value: *const VectorSourceModuleSpecAllocator,
    ) {
        rt::object!(copus_value = ListU8TupleListTupleAllocator::construct());
        for elem in rt::each(
            VectorSourceModuleSpecAllocator::begin_const(value).__i,
            VectorSourceModuleSpecAllocator::end_const(value).__i,
        ) {
            let mut inner_value = rt::room!(optional_2<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8, OptionalMoveBaseU8TupleListTuple>);
            AggregateOfImplEdgeSpec::from_value(&raw mut inner_value, &raw const (*this).inner, elem);
            let _inner_value = rt::guard(&raw mut inner_value);
            if !optional_2::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8, OptionalMoveBaseU8TupleListTuple>::to_bool_2(&raw const inner_value) {
                *ret = optional_2::<ListU8TupleListTupleAllocator, OptionalMoveBaseU8TupleListTupleList>::from_nullopt_t(NULLOPT);
                return;
            }
            ListU8TupleListTupleAllocator::push_back_move(
                copus_value,
                optional_2::<
                    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
                    OptionalMoveBaseU8TupleListTuple,
                >::deref_mut_8(&raw mut inner_value),
            );
        }
        optional_2::<ListU8TupleListTupleAllocator, OptionalMoveBaseU8TupleListTupleList>::construct_from_v(
            ret,
            copus_value,
        );
    }

    #[inline]
    pub unsafe fn parse_corpus_source_module_spec(
        ret: *mut optional_2<ListU8TupleListTupleAllocator, OptionalMoveBaseU8TupleListTupleList>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        let mut subs = IRObject::subs(obj);
        if !optional::<Span<IRObject>>::to_bool_2(&raw const subs) {
            *ret = optional_2::<ListU8TupleListTupleAllocator, OptionalMoveBaseU8TupleListTupleList>::from_nullopt_t(
                NULLOPT,
            );
            return;
        }
        rt::object!(res = ListU8TupleListTupleAllocator::construct());
        let range = optional::<Span<IRObject>>::deref_mut_2(&raw mut subs);
        for elem in rt::each((*range).begin(), (*range).end()) {
            {
                let mut parsed_elem = rt::room!(optional_2<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8, OptionalMoveBaseU8TupleListTuple>);
                AggregateOfImplEdgeSpec::parse_corpus(&raw mut parsed_elem, &raw const (*this).inner, elem);
                let _parsed_elem = rt::guard(&raw mut parsed_elem);
                if optional_2::<
                    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
                    OptionalMoveBaseU8TupleListTuple,
                >::to_bool_2(&raw const parsed_elem)
                {
                    ListU8TupleListTupleAllocator::insert(res, __list_const_iterator::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8>::from___list_iterator(ListU8TupleListTupleAllocator::end(res)), optional_2::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8, OptionalMoveBaseU8TupleListTuple>::deref_mut_2(&raw mut parsed_elem));
                } else {
                    *ret = optional_2::<ListU8TupleListTupleAllocator, OptionalMoveBaseU8TupleListTupleList>::from_nullopt_t(NULLOPT);
                    return;
                }
            }
        }
        optional_2::<ListU8TupleListTupleAllocator, OptionalMoveBaseU8TupleListTupleList>::construct_from_v(ret, res);
    }
}

pub const PERMANENT_DICT_MAX_SIZE: usize = 512;

pub trait Construct<InnerDomainT>: Sized {
    unsafe fn construct(this: *mut Self, inner: *mut InnerDomainT);
}

pub trait Construct_2<InnerDomainT>: Sized {
    unsafe fn construct(this: *mut Self, inner: *mut InnerDomainT);
}

impl<InnerDomainT: Copy, Derived: Copy, T: Copy, U: Copy> Construct<InnerDomainT>
    for ContainerOfImplBase<Derived, T, InnerDomainT, U>
where
    DomainModel<Derived, T>: rt::Destroy + domain_type_erasure::Construct<Derived>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: New,
    InnerDomainT: json_parser::ConstructCopy<*mut InnerDomainT, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, inner: *mut InnerDomainT) {
        <ContainerOfImplBase<Derived, T, InnerDomainT, U>>::construct_with_inner(this, inner)
    }
}

impl<U: Copy, T: Copy> Construct<InRangeImpl<U>>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            T,
            InRangeImpl<U>,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
        InRangeImpl<U>,
        T,
        ContainerDictionary<T>,
        optional_2<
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
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
    >: rt::Destroy
        + domain_type_erasure::Construct<
            SequenceContainerOfImpl<
                T,
                InRangeImpl<U>,
                T,
                ContainerDictionary<T>,
                optional_2<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
        >,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: New,
    __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: NewMove,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, inner: *mut InRangeImpl<U>) {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                T,
                InRangeImpl<U>,
                T,
                ContainerDictionary<T>,
                optional_2<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            InRangeImpl<U>,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >::construct_with_inner_in_range_impl(this, inner)
    }
}

impl<T: Copy> Construct_2<ArbitraryImpl<T>>
    for ContainerOfImplBase<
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
    >
where
    DomainModel<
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
    >: rt::Destroy
        + domain_type_erasure::Construct<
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
        >,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: New,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, inner: *mut ArbitraryImpl<T>) {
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
        >::construct_with_inner_arbitrary_impl(this, inner)
    }
}

impl Construct_2<ElementOfImpl<SyntheticModuleKind>> for ContainerOfImplBaseSyntheticModuleKind {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, inner: *mut ElementOfImpl<SyntheticModuleKind>) {
        ContainerOfImplBaseSyntheticModuleKind::construct_with_inner_synthetic_module_kind(this, inner)
    }
}

pub trait Mutate<T, U, const N: bool, const M: usize>: Sized {
    unsafe fn mutate(
        this: *mut Self,
        val: *mut T,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    );
}

impl<U: Copy, T: Copy, InnerDomainT: Copy, const N: bool> Mutate<list::list<U, allocator<U>>, (), N, 0>
    for ContainerOfImplBase<
        AssociativeContainerOfImpl<T, InnerDomainT, U>,
        T,
        InnerDomainT,
        list::list<U, allocator<U>>,
    >
where
    list::list<U, allocator<U>>: Erase<U>,
    AssociativeContainerOfImpl<T, InnerDomainT, U>: Grow<U> + MutateElement_2<U>,
{
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut list::list<U, allocator<U>>,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        <ContainerOfImplBase<
            AssociativeContainerOfImpl<T, InnerDomainT, U>,
            T,
            InnerDomainT,
            list::list<U, allocator<U>>,
        >>::mutate_list_ref::<N>(this, val, prng, metadata, only_shrink)
    }
}

impl<T: Copy, InnerDomainT: Copy, const N: bool, U: Copy, const M: usize> Mutate<T, U, N, M>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            T,
            InnerDomainT,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
        InnerDomainT,
        T,
        ContainerDictionary<T>,
        optional_2<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
where
    optional_2<
        DictionaryEntry<T>,
        __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
    >: rt::Destroy,
    vector<DictionaryEntry<T>, allocator<DictionaryEntry<T>>>: rt::Destroy,
    DictionaryEntry<T>: rt::Destroy + AssignMove<*const DictionaryEntry<T>, (), ()>,
    vector<T, allocator<T>>: rt::Destroy,
    T: rt::Destroy
        + modules_fuzztest::Destroy<(), (), (), 0, 0, 0>
        + Size
        + Begin<*mut T, __wrap_iter<*mut U>>
        + json_parser::ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>
        + Begin<*const T, __wrap_iter<*const U>>
        + small_vector::End<*const T, __wrap_iter<*const U>>
        + AssignMove<*mut T, (), ()>,
    *mut T: EraseRandomChunk + InsertRandomChunk<U>,
    InnerDomainT: aggregate_of_impl::Init<U>
        + domain_core::Mutate<U, (), (), (), ()>
        + aggregate_of_impl::ValidateCorpusValue<U, (), (), (), (), ()>,
    BitGenRef: RunOne<
            T,
            ApplyDictionaryMutationAndSavePermanentCandidateClosure<T>,
            ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<T>,
        > + RunOne_2<T, MemoryDictionaryMutationClosure<T>, MemoryDictionaryMutationClosure_2<T>>,
    TableOfRecentlyComparedBuffers: GetMatchingContainerDictionaryEntries<T> + GetRandomSide_2<T, M>,
    __optional_storage_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>: AssignFrom<
            DictionaryEntry<T>,
            OptionalMoveAssignBaseFalse<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
    ContainerDictionary<T>: AddEntry<T>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
{
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut T,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                T,
                InnerDomainT,
                T,
                ContainerDictionary<T>,
                optional_2<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            InnerDomainT,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >::mutate_ref::<N, U, M>(this, val, prng, metadata, only_shrink)
    }
}

impl<U: Copy, T: Copy, InnerDomainT: Copy, V: Copy> Mutate<U, V, false, 0>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomainT, U>,
        vector<T, allocator<T>>,
        InnerDomainT,
        U,
    >
where
    U: Size + Erase<V> + Begin<*mut U, __list_iterator<V>>,
    SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomainT, U>: GrowOne<U> + MutateElement<U, V>,
{
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut U,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomainT, U>,
            vector<T, allocator<T>>,
            InnerDomainT,
            U,
        >>::mutate::<V>(this, val, prng, metadata, only_shrink)
    }
}

pub trait GetValue<T, U>: Sized {
    unsafe fn get_value(ret: *mut T, this: *const Self, value: *const U);
}

impl GetValue<MapValueString, ListString> for ContainerOfImplBaseString {
    #[inline(always)]
    unsafe fn get_value(ret: *mut MapValueString, this: *const Self, value: *const ListString) {
        ContainerOfImplBaseString::get_value_string(ret, this, value)
    }
}

impl GetValue<SetI32Allocator, ListI32Allocator> for ContainerOfImplBaseI32Allocator {
    #[inline(always)]
    unsafe fn get_value(ret: *mut SetI32Allocator, this: *const Self, value: *const ListI32Allocator) {
        ContainerOfImplBaseI32Allocator::get_value_i32(ret, this, value)
    }
}

impl<T: Copy, InnerDomainT: Copy> GetValue<T, T>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            T,
            InnerDomainT,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
        InnerDomainT,
        T,
        ContainerDictionary<T>,
        optional_2<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
where
    T: json_parser::ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn get_value(ret: *mut T, this: *const Self, value: *const T) {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                T,
                InnerDomainT,
                T,
                ContainerDictionary<T>,
                optional_2<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            InnerDomainT,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >::get_value_2(ret, this, value)
    }
}

impl GetValue<VectorValueAllocator, ListCopyableAny> for ContainerOfImplBaseValue {
    #[inline(always)]
    unsafe fn get_value(ret: *mut VectorValueAllocator, this: *const Self, value: *const ListCopyableAny) {
        ContainerOfImplBaseValue::get_value_value(ret, this, value)
    }
}

impl<T: Copy, U: Copy> GetValue<VectorWasmType, list::list<tuple<T>, allocator<tuple<T>>>>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            VectorWasmType,
            MapImpl<ArbitraryBytesClosure<u8>, U, u8, T, VectorWasmType>,
            list::list<tuple<T>, allocator<tuple<T>>>,
        >,
        VectorWasmType,
        MapImpl<ArbitraryBytesClosure<u8>, U, u8, T, VectorWasmType>,
        list::list<tuple<T>, allocator<tuple<T>>>,
    >
where
    MapImplGetValueClosure<ArbitraryBytesClosure<u8>, U, u8, T, VectorWasmType>: Call_5<u8, (), ()>,
{
    #[inline(always)]
    unsafe fn get_value(
        ret: *mut VectorWasmType,
        this: *const Self,
        value: *const list::list<tuple<T>, allocator<tuple<T>>>,
    ) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<
                VectorWasmType,
                MapImpl<ArbitraryBytesClosure<u8>, U, u8, T, VectorWasmType>,
                list::list<tuple<T>, allocator<tuple<T>>>,
            >,
            VectorWasmType,
            MapImpl<ArbitraryBytesClosure<u8>, U, u8, T, VectorWasmType>,
            list::list<tuple<T>, allocator<tuple<T>>>,
        >>::get_value::<()>(ret, this, value)
    }
}

impl<T: Copy, U: Copy> GetValue<VectorU16Allocator, list::list<tuple<T>, allocator<tuple<T>>>>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            VectorU16Allocator,
            MapImpl<ArbitraryBytesClosure<u16>, U, u16, T>,
            list::list<tuple<T>, allocator<tuple<T>>>,
        >,
        VectorU16Allocator,
        MapImpl<ArbitraryBytesClosure<u16>, U, u16, T>,
        list::list<tuple<T>, allocator<tuple<T>>>,
    >
where
    MapImplGetValueClosure<ArbitraryBytesClosure<u16>, U, u16, T>: Call_5<u16, (), ()>,
{
    #[inline(always)]
    unsafe fn get_value(
        ret: *mut VectorU16Allocator,
        this: *const Self,
        value: *const list::list<tuple<T>, allocator<tuple<T>>>,
    ) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<
                VectorU16Allocator,
                MapImpl<ArbitraryBytesClosure<u16>, U, u16, T>,
                list::list<tuple<T>, allocator<tuple<T>>>,
            >,
            VectorU16Allocator,
            MapImpl<ArbitraryBytesClosure<u16>, U, u16, T>,
            list::list<tuple<T>, allocator<tuple<T>>>,
        >>::get_value::<()>(ret, this, value)
    }
}

impl GetValue<VectorDriverActionSpecAllocator, ListElementOfImplCorpusTypeTupleAllocatorU8>
    for ContainerOfImplBaseDriverActionSpec
{
    #[inline(always)]
    unsafe fn get_value(
        ret: *mut VectorDriverActionSpecAllocator,
        this: *const Self,
        value: *const ListElementOfImplCorpusTypeTupleAllocatorU8,
    ) {
        ContainerOfImplBaseDriverActionSpec::get_value::<()>(ret, this, value)
    }
}

impl GetValue<VectorEdgeSpecAllocator, ListU8TupleAllocator> for ContainerOfImplBaseEdgeSpec {
    #[inline(always)]
    unsafe fn get_value(ret: *mut VectorEdgeSpecAllocator, this: *const Self, value: *const ListU8TupleAllocator) {
        ContainerOfImplBaseEdgeSpec::get_value::<()>(ret, this, value)
    }
}

impl GetValue<VectorStmtSpecAllocator, ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType>
    for ContainerOfImplBaseOpKind
{
    #[inline(always)]
    unsafe fn get_value(
        ret: *mut VectorStmtSpecAllocator,
        this: *const Self,
        value: *const ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
    ) {
        ContainerOfImplBaseOpKind::get_value::<()>(ret, this, value)
    }
}

impl GetValue<VectorFuzzBinopOpAllocator, ListCopyableAny> for ContainerOfImplBaseFuzzBinopOp {
    #[inline(always)]
    unsafe fn get_value(ret: *mut VectorFuzzBinopOpAllocator, this: *const Self, value: *const ListCopyableAny) {
        ContainerOfImplBaseFuzzBinopOp::get_value::<MapImplArbitraryBinopStructureClosure>(ret, this, value)
    }
}

impl GetValue<VectorSourceModuleSpecAllocator, ListU8TupleListTupleAllocator> for ContainerOfImplBaseU8InRangeImpl {
    #[inline(always)]
    unsafe fn get_value(
        ret: *mut VectorSourceModuleSpecAllocator,
        this: *const Self,
        value: *const ListU8TupleListTupleAllocator,
    ) {
        ContainerOfImplBaseU8InRangeImpl::get_value_list::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8>(
            ret, this, value,
        )
    }
}

impl GetValue<VectorModuleAllocator, ListCopyableAny> for ContainerOfImplBaseModule {
    #[inline(always)]
    unsafe fn get_value(ret: *mut VectorModuleAllocator, this: *const Self, value: *const ListCopyableAny) {
        ContainerOfImplBaseModule::get_value_list::<CopyableAny>(ret, this, value)
    }
}

impl GetValue<VectorRecursionGroupAllocator, ListTuple> for ContainerOfImplBaseRecursionGroup {
    #[inline(always)]
    unsafe fn get_value(ret: *mut VectorRecursionGroupAllocator, this: *const Self, value: *const ListTuple) {
        ContainerOfImplBaseRecursionGroup::get_value_list::<VariantTupleListTupleVariantTupleListTuple>(
            ret, this, value,
        )
    }
}

impl GetValue<VectorSubTypeAllocator, ListVariant> for ContainerOfImplBaseSubType {
    #[inline(always)]
    unsafe fn get_value(ret: *mut VectorSubTypeAllocator, this: *const Self, value: *const ListVariant) {
        ContainerOfImplBaseSubType::get_value_list::<TupleBoolElementOfImplCorpusType>(ret, this, value)
    }
}

impl GetValue<VectorSyntheticModuleKindAllocator, ListElementOfImplCorpusTypeAllocator>
    for ContainerOfImplBaseSyntheticModuleKind
{
    #[inline(always)]
    unsafe fn get_value(
        ret: *mut VectorSyntheticModuleKindAllocator,
        this: *const Self,
        value: *const ListElementOfImplCorpusTypeAllocator,
    ) {
        ContainerOfImplBaseSyntheticModuleKind::get_value_synthetic_module_kind(ret, this, value)
    }
}

impl GetValue<VectorFieldTypeAllocator, ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>
    for ContainerOfImplBaseFieldType
{
    #[inline(always)]
    unsafe fn get_value(
        ret: *mut VectorFieldTypeAllocator,
        this: *const Self,
        value: *const ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
    ) {
        ContainerOfImplBaseFieldType::get_value_field_type(ret, this, value)
    }
}

impl GetValue<VectorValTypeAllocator, ListElementOfImplCorpusTypeTupleVariantTupleAllocator>
    for ContainerOfImplBaseConstructorOfClosure
{
    #[inline(always)]
    unsafe fn get_value(
        ret: *mut VectorValTypeAllocator,
        this: *const Self,
        value: *const ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    ) {
        ContainerOfImplBaseConstructorOfClosure::get_value_val_type(ret, this, value)
    }
}

pub trait FromValue<T, T_2>: Sized {
    unsafe fn from_value(
        ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        this: *const Self,
        value: *const T_2,
    );
}

impl FromValue<ListString, MapValueString> for ContainerOfImplBaseString {
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<ListString, OptionalMoveBaseStringTupleList>,
        this: *const Self,
        value: *const MapValueString,
    ) {
        ContainerOfImplBaseString::from_value_string(ret, this, value)
    }
}

impl FromValue<ListI32Allocator, SetI32Allocator> for ContainerOfImplBaseI32Allocator {
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<ListI32Allocator, OptionalMoveBaseI32List>,
        this: *const Self,
        value: *const SetI32Allocator,
    ) {
        ContainerOfImplBaseI32Allocator::from_value_i32(ret, this, value)
    }
}

impl<T: Copy> FromValue<ListCopyableAny, vector<T, allocator<T>>>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>,
        vector<T, allocator<T>>,
        Domain<T>,
        ListCopyableAny,
    >
where
    Domain<T>: aggregate_of_impl::FromValue<CopyableAny, OptionalMoveBaseCopyableAny, T, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<ListCopyableAny, OptionalMoveBaseCopyableAnyList>,
        this: *const Self,
        value: *const vector<T, allocator<T>>,
    ) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>,
            vector<T, allocator<T>>,
            Domain<T>,
            ListCopyableAny,
        >>::from_value_vector::<CopyableAny, OptionalMoveBaseCopyableAny>(ret, this, value)
    }
}

impl FromValue<ListTuple, VectorRecursionGroupAllocator> for ContainerOfImplBaseRecursionGroup {
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<ListTuple, OptionalMoveBaseTupleVariantTupleListTupleVariantList>,
        this: *const Self,
        value: *const VectorRecursionGroupAllocator,
    ) {
        ContainerOfImplBaseRecursionGroup::from_value_vector::<
            VariantTupleListTupleVariantTupleListTuple,
            OptionalMoveBaseList,
        >(ret, this, value)
    }
}

impl<T: Copy> FromValue<ListI8TupleAllocator, vector<T, allocator<T>>>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
            ListI8TupleAllocator,
        >,
        vector<T, allocator<T>>,
        MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
        ListI8TupleAllocator,
    >
{
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<ListI8TupleAllocator, OptionalMoveBaseI8TupleList>,
        this: *const Self,
        value: *const vector<T, allocator<T>>,
    ) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
                ListI8TupleAllocator,
            >,
            vector<T, allocator<T>>,
            MapImpl<ArbitraryBytesClosure<T>, InRangeImpl<i8>, T, i8, vector<T, allocator<T>>>,
            ListI8TupleAllocator,
        >>::from_value_vector_2(ret, this, value)
    }
}

impl<T: Copy> FromValue<ListI8VariantTupleAllocator, vector<T, allocator<T>>>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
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
        vector<T, allocator<T>>,
        MapImpl<ArbitraryBytesClosure<T>, OneOfImplI8, T, VariantElementOfImplCorpusTypeI8, vector<T, allocator<T>>>,
        ListI8VariantTupleAllocator,
    >
{
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<ListI8VariantTupleAllocator, OptionalMoveBaseI8VariantTupleList>,
        this: *const Self,
        value: *const vector<T, allocator<T>>,
    ) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<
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
            vector<T, allocator<T>>,
            MapImpl<
                ArbitraryBytesClosure<T>,
                OneOfImplI8,
                T,
                VariantElementOfImplCorpusTypeI8,
                vector<T, allocator<T>>,
            >,
            ListI8VariantTupleAllocator,
        >>::from_value(ret, this, value)
    }
}

impl FromValue<ListElementOfImplCorpusTypeTupleAllocatorU8, VectorDriverActionSpecAllocator>
    for ContainerOfImplBaseDriverActionSpec
{
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<
            ListElementOfImplCorpusTypeTupleAllocatorU8,
            OptionalMoveBaseElementOfImplCorpusTypeTupleListU8,
        >,
        this: *const Self,
        value: *const VectorDriverActionSpecAllocator,
    ) {
        ContainerOfImplBaseDriverActionSpec::from_value(ret, this, value)
    }
}

impl FromValue<ListU8TupleAllocator, VectorEdgeSpecAllocator> for ContainerOfImplBaseEdgeSpec {
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<ListU8TupleAllocator, OptionalMoveBaseU8TupleList>,
        this: *const Self,
        value: *const VectorEdgeSpecAllocator,
    ) {
        ContainerOfImplBaseEdgeSpec::from_value(ret, this, value)
    }
}

impl FromValue<ListU8TupleListTupleAllocator, VectorSourceModuleSpecAllocator> for ContainerOfImplBaseU8InRangeImpl {
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<ListU8TupleListTupleAllocator, OptionalMoveBaseU8TupleListTupleList>,
        this: *const Self,
        value: *const VectorSourceModuleSpecAllocator,
    ) {
        ContainerOfImplBaseU8InRangeImpl::from_value_source_module_spec(ret, this, value)
    }
}

impl FromValue<ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType, VectorStmtSpecAllocator>
    for ContainerOfImplBaseOpKind
{
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<
            ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
            OptionalMoveBaseElementOfImplCorpusTypeTupleListElementOfImplCorpusType,
        >,
        this: *const Self,
        value: *const VectorStmtSpecAllocator,
    ) {
        ContainerOfImplBaseOpKind::from_value_vector_3(ret, this, value)
    }
}

impl FromValue<ListElementOfImplCorpusTypeTupleVariantTupleAllocator, VectorValTypeAllocator>
    for ContainerOfImplBaseConstructorOfClosure
{
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<
            ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleList,
        >,
        this: *const Self,
        value: *const VectorValTypeAllocator,
    ) {
        ContainerOfImplBaseConstructorOfClosure::from_value_vector_3(ret, this, value)
    }
}

impl FromValue<ListElementOfImplCorpusTypeAllocator, VectorSyntheticModuleKindAllocator>
    for ContainerOfImplBaseSyntheticModuleKind
{
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<ListElementOfImplCorpusTypeAllocator, OptionalMoveBaseElementOfImplCorpusTypeList>,
        this: *const Self,
        value: *const VectorSyntheticModuleKindAllocator,
    ) {
        ContainerOfImplBaseSyntheticModuleKind::from_value_synthetic_module_kind(ret, this, value)
    }
}

impl FromValue<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator, VectorFieldTypeAllocator>
    for ContainerOfImplBaseFieldType
{
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<
            ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTupleList,
        >,
        this: *const Self,
        value: *const VectorFieldTypeAllocator,
    ) {
        ContainerOfImplBaseFieldType::from_value_field_type(ret, this, value)
    }
}

impl FromValue<ListVariant, VectorSubTypeAllocator> for ContainerOfImplBaseSubType {
    #[inline(always)]
    unsafe fn from_value(
        ret: *mut optional_2<ListVariant, OptionalMoveBaseVariantTupleListTupleVariantTupleList>,
        this: *const Self,
        value: *const VectorSubTypeAllocator,
    ) {
        ContainerOfImplBaseSubType::from_value_sub_type(ret, this, value)
    }
}

pub trait ParseCorpus_2<T>: Sized {
    unsafe fn parse_corpus(
        ret: *mut optional_2<
            list::list<T, allocator<T>>,
            __optional_move_base<list::list<T, allocator<T>>, __optional_destruct_base<list::list<T, allocator<T>>>>,
        >,
        this: *const Self,
        obj: *const IRObject,
    );
}

pub trait ParseCorpus<T>: Sized {
    unsafe fn parse_corpus(
        ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        this: *const Self,
        obj: *const IRObject,
    );
}

impl ParseCorpus_2<i32> for ContainerOfImplBaseI32Allocator {
    #[inline(always)]
    unsafe fn parse_corpus(
        ret: *mut optional_2<ListI32Allocator, OptionalMoveBaseI32List>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        ContainerOfImplBaseI32Allocator::parse_corpus_i32(ret, this, obj)
    }
}

impl<T: Copy, InnerDomainT: Copy> ParseCorpus<T>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            T,
            InnerDomainT,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
        InnerDomainT,
        T,
        ContainerDictionary<T>,
        optional_2<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
where
    IRObject: ToCorpus_2<T>,
{
    #[inline(always)]
    unsafe fn parse_corpus(
        ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        this: *const Self,
        obj: *const IRObject,
    ) {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                T,
                InnerDomainT,
                T,
                ContainerDictionary<T>,
                optional_2<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            InnerDomainT,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >::parse_corpus_ir_object_2(ret, this, obj)
    }
}

impl<U: Copy, T: Copy, InnerDomainT: Copy> ParseCorpus_2<U>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomainT, list::list<U, allocator<U>>>,
        vector<T, allocator<T>>,
        InnerDomainT,
        list::list<U, allocator<U>>,
    >
where
    list::list<U, allocator<U>>: rt::Destroy + Insert<U>,
    InnerDomainT: aggregate_of_impl::ParseCorpus_2<optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>>,
{
    #[inline(always)]
    unsafe fn parse_corpus(
        ret: *mut optional_2<
            list::list<U, allocator<U>>,
            __optional_move_base<list::list<U, allocator<U>>, __optional_destruct_base<list::list<U, allocator<U>>>>,
        >,
        this: *const Self,
        obj: *const IRObject,
    ) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomainT, list::list<U, allocator<U>>>,
            vector<T, allocator<T>>,
            InnerDomainT,
            list::list<U, allocator<U>>,
        >>::parse_corpus(ret, this, obj)
    }
}

impl ParseCorpus<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator> for ContainerOfImplBaseFieldType {
    #[inline(always)]
    unsafe fn parse_corpus(
        ret: *mut optional_2<
            ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
            OptionalMoveBaseElementOfImplCorpusTypeTupleVariantTupleVariantTupleList,
        >,
        this: *const Self,
        obj: *const IRObject,
    ) {
        ContainerOfImplBaseFieldType::parse_corpus_field_type(ret, this, obj)
    }
}

pub trait SerializeCorpus<T, U>: Sized {
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const T);
}

impl<U: Copy, Derived: Copy, T: Copy, InnerDomainT: Copy, V: Copy> SerializeCorpus<U, V>
    for ContainerOfImplBase<Derived, T, InnerDomainT, U>
where
    U: list::Begin<V> + End_2<V>,
    InnerDomainT: aggregate_of_impl::SerializeCorpus<V, ()>,
{
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const U) {
        <ContainerOfImplBase<Derived, T, InnerDomainT, U>>::serialize_corpus::<V>(ret, this, v)
    }
}

impl<T: Copy, InnerDomainT: Copy> SerializeCorpus<T, ()>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            T,
            InnerDomainT,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
        InnerDomainT,
        T,
        ContainerDictionary<T>,
        optional_2<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
where
    IRObject: FromCorpus<T>,
{
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const T) {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                T,
                InnerDomainT,
                T,
                ContainerDictionary<T>,
                optional_2<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            InnerDomainT,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >::serialize_corpus_2(ret, this, v)
    }
}

pub trait ValidateCorpusValue<T>: Sized {
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const T);
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const N: i32, Y: Copy, Z: Copy>
    ValidateCorpusValue<list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>>
    for ContainerOfImplBase<
        V,
        W,
        AggregateOfImpl<X, N, Y, Z, T, U>,
        list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
    >
where
    AggregateOfImpl<X, N, Y, Z, T, U>: aggregate_of_impl::ValidateCorpusValue<tuple_2<T, U>, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
    ) {
        <ContainerOfImplBase<
            V,
            W,
            AggregateOfImpl<X, N, Y, Z, T, U>,
            list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
        >>::validate_corpus_value::<tuple_2<T, U>>(ret, this, corpus_value)
    }
}

impl ValidateCorpusValue<ListI32Allocator> for ContainerOfImplBaseI32Allocator {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const ListI32Allocator) {
        ContainerOfImplBaseI32Allocator::validate_corpus_value::<i32>(ret, this, corpus_value)
    }
}

impl<T: Copy> ValidateCorpusValue<ListCopyableAny>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>,
        vector<T, allocator<T>>,
        Domain<T>,
        ListCopyableAny,
    >
where
    Domain<T>: aggregate_of_impl::ValidateCorpusValue<CopyableAny, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const ListCopyableAny) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>,
            vector<T, allocator<T>>,
            Domain<T>,
            ListCopyableAny,
        >>::validate_corpus_value::<CopyableAny>(ret, this, corpus_value)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> ValidateCorpusValue<list::list<tuple<T>, allocator<tuple<T>>>>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<U, allocator<U>>,
            MapImpl<V, W, U, T, vector<U, allocator<U>>>,
            list::list<tuple<T>, allocator<tuple<T>>>,
        >,
        vector<U, allocator<U>>,
        MapImpl<V, W, U, T, vector<U, allocator<U>>>,
        list::list<tuple<T>, allocator<tuple<T>>>,
    >
where
    MapImpl<V, W, U, T, vector<U, allocator<U>>>: aggregate_of_impl::ValidateCorpusValue<tuple<T>, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const list::list<tuple<T>, allocator<tuple<T>>>,
    ) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<
                vector<U, allocator<U>>,
                MapImpl<V, W, U, T, vector<U, allocator<U>>>,
                list::list<tuple<T>, allocator<tuple<T>>>,
            >,
            vector<U, allocator<U>>,
            MapImpl<V, W, U, T, vector<U, allocator<U>>>,
            list::list<tuple<T>, allocator<tuple<T>>>,
        >>::validate_corpus_value::<tuple<T>>(ret, this, corpus_value)
    }
}

impl ValidateCorpusValue<ListU8TupleListTupleAllocator> for ContainerOfImplBaseU8InRangeImpl {
    #[inline(always)]
    unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const ListU8TupleListTupleAllocator,
    ) {
        ContainerOfImplBaseU8InRangeImpl::validate_corpus_value::<
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
        >(ret, this, corpus_value)
    }
}

impl ValidateCorpusValue<ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType>
    for ContainerOfImplBaseOpKind
{
    #[inline(always)]
    unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
    ) {
        ContainerOfImplBaseOpKind::validate_corpus_value::<TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2>(
            ret,
            this,
            corpus_value,
        )
    }
}

impl ValidateCorpusValue<ListTuple> for ContainerOfImplBaseRecursionGroup {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const ListTuple) {
        ContainerOfImplBaseRecursionGroup::validate_corpus_value::<VariantTupleListTupleVariantTupleListTuple>(
            ret,
            this,
            corpus_value,
        )
    }
}

impl ValidateCorpusValue<ListVariant> for ContainerOfImplBaseSubType {
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const ListVariant) {
        ContainerOfImplBaseSubType::validate_corpus_value::<TupleBoolElementOfImplCorpusType>(ret, this, corpus_value)
    }
}

impl<T: Copy, U: Copy> ValidateCorpusValue<T>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            T,
            ArbitraryImpl<U>,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
        ArbitraryImpl<U>,
        T,
        ContainerDictionary<T>,
        optional_2<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
where
    T: Size + Begin<*const T, __wrap_iter<*const U>> + small_vector::End<*const T, __wrap_iter<*const U>>,
{
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const T) {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                T,
                ArbitraryImpl<U>,
                T,
                ContainerDictionary<T>,
                optional_2<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            ArbitraryImpl<U>,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >::validate_corpus_value_2::<U>(ret, this, corpus_value)
    }
}

impl<T: Copy, U: Copy> ValidateCorpusValue<T>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            T,
            InRangeImpl<U>,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >,
        T,
        InRangeImpl<U>,
        T,
        ContainerDictionary<T>,
        optional_2<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
where
    T: Size + Begin<*const T, __wrap_iter<*const U>> + small_vector::End<*const T, __wrap_iter<*const U>>,
    InRangeImpl<U>: aggregate_of_impl::ValidateCorpusValue<U, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const T) {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                T,
                InRangeImpl<U>,
                T,
                ContainerDictionary<T>,
                optional_2<
                    DictionaryEntry<T>,
                    __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
                >,
            >,
            T,
            InRangeImpl<U>,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >::validate_corpus_value_2::<U>(ret, this, corpus_value)
    }
}

impl ValidateCorpusValue<ListElementOfImplCorpusTypeAllocator> for ContainerOfImplBaseSyntheticModuleKind {
    #[inline(always)]
    unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const ListElementOfImplCorpusTypeAllocator,
    ) {
        ContainerOfImplBaseSyntheticModuleKind::validate_corpus_value_synthetic_module_kind(ret, this, corpus_value)
    }
}

/// Base class for associative container domains, such as Domain<std::set> and
/// Domain<absl::flat_hash_map>; these container have a key_type, used for
/// element access by key.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssociativeContainerOfImpl<
    T,
    InnerDomain,
    U = tuple_2<basic_string<i8, CharTraitsI8, BasicStringShortI8>, CopyableAny>,
> {
    pub base:
        ContainerOfImplBase<AssociativeContainerOfImpl<T, InnerDomain, U>, T, InnerDomain, list::list<U, allocator<U>>>,
    pub _of: std::marker::PhantomData<U>,
}

impl<T: Copy, InnerDomain: Copy, U: Copy> AssociativeContainerOfImpl<T, InnerDomain, U> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        VectorConstructTransaction<
            list::list<U, allocator<U>>,
            allocator<list::list<U, allocator<U>>>,
            vector<list::list<U, allocator<U>>, allocator<list::list<U, allocator<U>>>>,
        >: rt::Destroy,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
        InnerDomain: json_parser::ConstructCopy<*const InnerDomain, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        list::list<U, allocator<U>>: json_parser::ConstructCopy<*const list::list<U, allocator<U>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <ContainerOfImplBase<AssociativeContainerOfImpl<T, InnerDomain, U>, T, InnerDomain, list::list<U, allocator<U>>>>::construct_copy(this as *mut ContainerOfImplBase<Self, T, InnerDomain, list::list<U, allocator<U>>>, p1 as *const ContainerOfImplBase<Self, T, InnerDomain, list::list<U, allocator<U>>>);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        InnerDomain: json_parser::ConstructCopy<*mut InnerDomain, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <ContainerOfImplBase<AssociativeContainerOfImpl<T, InnerDomain, U>, T, InnerDomain, list::list<U, allocator<U>>>>::construct_move(this as *mut ContainerOfImplBase<Self, T, InnerDomain, list::list<U, allocator<U>>>, p1 as *mut ContainerOfImplBase<Self, T, InnerDomain, list::list<U, allocator<U>>>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, inner: *mut InnerDomain)
    where
        DomainModel<Self, T>: rt::Destroy + domain_type_erasure::Construct<Self>,
        InnerDomain:
            rt::Destroy + json_parser::ConstructCopy<*mut InnerDomain, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: New,
    {
        {
            rt::temp!(t, InnerDomain);
            <InnerDomain as json_parser::ConstructCopy<
                *mut InnerDomain,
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
            >>::construct_copy(t.p(), inner);
            <ContainerOfImplBase<
                AssociativeContainerOfImpl<T, InnerDomain, U>,
                T,
                InnerDomain,
                list::list<U, allocator<U>>,
            >>::construct_with_inner(
                this as *mut ContainerOfImplBase<Self, T, InnerDomain, list::list<U, allocator<U>>>,
                t.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn init(ret: *mut list::list<U, allocator<U>>, this: *mut Self, prng: BitGenRef)
    where
        optional_2<
            list::list<U, allocator<U>>,
            __optional_move_base<list::list<U, allocator<U>>, __optional_destruct_base<list::list<U, allocator<U>>>>,
        >: rt::Destroy,
        list::list<U, allocator<U>>: rt::Destroy
            + json_parser::ConstructCopy<*const list::list<U, allocator<U>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        vector<T, allocator<T>>: rt::Destroy,
        Self: Grow<U>,
        DomainBase<Self, T, list::list<U, allocator<U>>>: WithSeeds<T, Self, (), ()>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
    {
        {
            let mut seed = rt::room::<
                optional_2<
                    list::list<U, allocator<U>>,
                    __optional_move_base<
                        list::list<U, allocator<U>>,
                        __optional_destruct_base<list::list<U, allocator<U>>>,
                    >,
                >,
            >();
            <DomainBase<AssociativeContainerOfImpl<T, InnerDomain, U>, T, list::list<U, allocator<U>>>>::maybe_get_random_seed::<(), (), ()>(&raw mut seed, this as *mut DomainBase<Self, T, list::list<U, allocator<U>>>, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<
                list::list<U, allocator<U>>,
                __optional_move_base<
                    list::list<U, allocator<U>>,
                    __optional_destruct_base<list::list<U, allocator<U>>>,
                >,
            >::to_bool(&raw const seed)
            {
                <list::list<U, allocator<U>> as json_parser::ConstructCopy<
                    *const list::list<U, allocator<U>>,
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
                >>::construct_copy(
                    ret,
                    optional_2::<
                        list::list<U, allocator<U>>,
                        __optional_move_base<
                            list::list<U, allocator<U>>,
                            __optional_destruct_base<list::list<U, allocator<U>>>,
                        >,
                    >::deref_mut(&raw mut seed),
                );
                return;
            }
        }
        let size = <ContainerOfImplBase<
            AssociativeContainerOfImpl<T, InnerDomain, U>,
            T,
            InnerDomain,
            list::list<U, allocator<U>>,
        >>::choose_random_initial_size(
            this as *mut ContainerOfImplBase<Self, T, InnerDomain, list::list<U, allocator<U>>>,
            prng,
        );
        list::list::<U, allocator<U>>::construct(ret);
        let _val = rt::guard(ret);
        <Self as Grow<U>>::grow(this, ret, prng, size, 10000);
        if list::list::<U, allocator<U>>::size(ret)
            < <ContainerOfImplBase<
                AssociativeContainerOfImpl<T, InnerDomain, U>,
                T,
                InnerDomain,
                list::list<U, allocator<U>>,
            >>::min_size(
                this as *const ContainerOfImplBase<Self, T, InnerDomain, list::list<U, allocator<U>>>
            )
        {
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
                let mut t = rt::room!(FormatSpecTemplate_2<655355, 655355>);
                let mut t_2 = rt::room!(usize);
                let mut t_3 = rt::room!(usize);
                rt::temp!(t_4, basic_string<i8>);
                str_format_3::<655355, 655355, usize, usize>(
                    t_4.p(),
                    {
                        t = FormatSpecTemplate_2::<655355, 655355>::new(c"\n\n[!] Ineffective use of WithSize()/WithMinSize() detected!\n\nThe domain failed trying to find enough values that satisfy the constraints.\nThe minimum size requested is %u and we could only find %u elements.\n\nPlease verify that the inner domain can provide enough values.\n".as_ptr());
                        &raw const t
                    },
                    {
                        t_2 = <ContainerOfImplBase<
                            AssociativeContainerOfImpl<T, InnerDomain, U>,
                            T,
                            InnerDomain,
                            list::list<U, allocator<U>>,
                        >>::min_size(
                            this as *const ContainerOfImplBase<Self, T, InnerDomain, list::list<U, allocator<U>>>,
                        );
                        &raw const t_2
                    },
                    {
                        t_3 = list::list::<U, allocator<U>>::size(ret);
                        &raw const t_3
                    },
                );
                abort_in_test(t_4.live())
            }
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn grow_one(this: *mut Self, val: *mut list::list<U, allocator<U>>, prng: BitGenRef)
    where
        Self: Grow<U>,
    {
        let failures_allowed: usize = 100;
        <Self as Grow<U>>::grow(this, val, prng, 1, failures_allowed);
    }
}

impl AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ContainerOfImplBaseString::destroy_2(this as *mut ContainerOfImplBaseString);
    }

    /// Try to grow `val` by `n` elements.
    #[inline]
    pub unsafe fn grow(this: *mut Self, val: *mut ListString, prng: BitGenRef, n: usize, mut failures_allowed: usize) {
        // Try a few times to insert a new element (correctly assuming the
        // initialization yields a random element if possible). We might get
        // duplicates. But don't try forever because we might be at the limit of the
        // container. Eg a set<char> with 256 elements can't grow anymore.
        //
        // Use the real value to make sure we are not adding invalid elements to the
        // list. The insertion in `real_value` will do the deduping for us.
        let mut real_value = rt::room!(MapValueString);
        ContainerOfImplBaseString::get_value_string(&raw mut real_value, this as *const ContainerOfImplBaseString, val);
        let _real_value = rt::guard(&raw mut real_value);
        let final_size = MapValueString::size(&raw const real_value).wrapping_add(n);
        while MapValueString::size(&raw const real_value) < final_size {
            let mut new_element = rt::room!(TupleCopyableAnyStringBasicString);
            AggregateOfImplStringArbitraryImplStringPair::init::<(), ()>(
                &raw mut new_element,
                &raw mut (*this).base.inner,
                prng,
            );
            let _new_element = rt::guard(&raw mut new_element);
            if {
                rt::temp!(t, PairStringBasicStringConstValue);
                AggregateOfImplStringArbitraryImplStringPair::get_value(
                    t.p(),
                    &raw const (*this).base.inner,
                    &raw const new_element,
                );
                MapValueString::insert(&raw mut real_value, t.live()).second
            } {
                ListString::push_back_move(val, &raw mut new_element);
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
        this: *mut Self,
        val: *mut ListString,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<TupleCopyableAnyStringBasicString>,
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
        rt::object!(original_element_list = ListString::construct());
        ListString::splice_with_i(
            original_element_list,
            __list_const_iterator::<TupleCopyableAnyStringBasicString>::from___list_iterator(ListString::end(
                original_element_list,
            )),
            val,
            __list_const_iterator::<TupleCopyableAnyStringBasicString>::from___list_iterator(it),
        );
        let mut real_value = rt::room!(MapValueString);
        ContainerOfImplBaseString::get_value_string(&raw mut real_value, this as *const ContainerOfImplBaseString, val);
        let _real_value = rt::guard(&raw mut real_value);
        while failures_allowed > 0 {
            rt::object!(
                new_element =
                    TupleCopyableAnyStringBasicString::construct_copy_string(ListString::front(original_element_list))
            );
            AggregateOfImplStringArbitraryImplStringPair::mutate(
                &raw mut (*this).base.inner,
                new_element,
                prng,
                metadata,
                only_shrink,
            );
            if {
                rt::temp!(t, PairStringBasicStringConstValue);
                AggregateOfImplStringArbitraryImplStringPair::get_value(
                    t.p(),
                    &raw const (*this).base.inner,
                    new_element,
                );
                MapValueString::insert(&raw mut real_value, t.live()).second
            } {
                ListString::push_back_move(val, new_element);
                return;
            } else {
                failures_allowed -= 1;
            }
        }
        // Give up and put the element back.
        ListString::splice(
            val,
            __list_const_iterator::<TupleCopyableAnyStringBasicString>::from___list_iterator(ListString::end(val)),
            original_element_list,
        );
    }
}

pub type AssociativeContainerOfImplI32 = AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>;

impl AssociativeContainerOfImplI32 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ContainerOfImplBaseI32Allocator::destroy(this as *mut ContainerOfImplBaseI32Allocator);
    }

    #[inline]
    pub unsafe fn grow(
        this: *mut Self,
        val: *mut ListI32Allocator,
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
        let mut real_value = rt::room!(SetI32Allocator);
        ContainerOfImplBaseI32Allocator::get_value_i32(
            &raw mut real_value,
            this as *const ContainerOfImplBaseI32Allocator,
            val,
        );
        let _real_value = rt::guard(&raw mut real_value);
        let final_size = SetI32Allocator::size(&raw const real_value).wrapping_add(n);
        while SetI32Allocator::size(&raw const real_value) < final_size {
            let mut new_element = InRangeImpl::<i32>::init(&raw mut (*this).base.inner, prng);
            if SetI32Allocator::insert_move_move(
                &raw mut real_value,
                &mut DomainBaseI32InRangeImpl::get_value(
                    &raw mut (*this).base.inner as *const DomainBaseI32InRangeImpl,
                    new_element,
                ),
            )
            .second
            {
                ListI32Allocator::push_back_move_i32(val, &raw mut new_element);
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
        this: *mut Self,
        val: *mut ListI32Allocator,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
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
        rt::object!(original_element_list = ListI32Allocator::construct());
        ListI32Allocator::splice_with_i(
            original_element_list,
            __list_const_iterator::<i32>::from___list_iterator(ListI32Allocator::end(original_element_list)),
            val,
            __list_const_iterator::<i32>::from___list_iterator(it),
        );
        let mut real_value = rt::room!(SetI32Allocator);
        ContainerOfImplBaseI32Allocator::get_value_i32(
            &raw mut real_value,
            this as *const ContainerOfImplBaseI32Allocator,
            val,
        );
        let _real_value = rt::guard(&raw mut real_value);
        while failures_allowed > 0 {
            let mut new_element = *ListI32Allocator::front(original_element_list);
            InRangeImpl::<i32>::mutate(&raw mut (*this).base.inner, &raw mut new_element, prng, metadata, only_shrink);
            if SetI32Allocator::insert_move_move(
                &raw mut real_value,
                &mut DomainBaseI32InRangeImpl::get_value(
                    &raw mut (*this).base.inner as *const DomainBaseI32InRangeImpl,
                    new_element,
                ),
            )
            .second
            {
                ListI32Allocator::push_back_move_i32(val, &raw mut new_element);
                return;
            } else {
                failures_allowed -= 1;
            }
        }
        // Give up and put the element back.
        ListI32Allocator::splice(
            val,
            __list_const_iterator::<i32>::from___list_iterator(ListI32Allocator::end(val)),
            original_element_list,
        );
    }
}

impl<T: Copy, InnerDomain: Copy, U: Copy>
    json_parser::ConstructCopy<
        *const AssociativeContainerOfImpl<T, InnerDomain, U>,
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
    > for AssociativeContainerOfImpl<T, InnerDomain, U>
where
    VectorConstructTransaction<
        list::list<U, allocator<U>>,
        allocator<list::list<U, allocator<U>>>,
        vector<list::list<U, allocator<U>>, allocator<list::list<U, allocator<U>>>>,
    >: rt::Destroy,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    InnerDomain: json_parser::ConstructCopy<*const InnerDomain, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    list::list<U, allocator<U>>:
        json_parser::ConstructCopy<*const list::list<U, allocator<U>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        AssociativeContainerOfImpl::<T, InnerDomain, U>::construct_copy(this, p1)
    }
}

impl<T: Copy, InnerDomain: Copy, U: Copy>
    json_parser::ConstructCopy<
        *mut AssociativeContainerOfImpl<T, InnerDomain, U>,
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
    > for AssociativeContainerOfImpl<T, InnerDomain, U>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    InnerDomain: json_parser::ConstructCopy<*mut InnerDomain, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        AssociativeContainerOfImpl::<T, InnerDomain, U>::construct_move(this, p1)
    }
}

impl modules_fuzztest::Destroy<(), (), (), 0, 0, 0>
    for AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        <AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>>::destroy(this)
    }
}

impl modules_fuzztest::Destroy<(), (), (), 0, 0, 0> for AssociativeContainerOfImplI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { AssociativeContainerOfImplI32::destroy(this) }
}

impl rt::Destroy for AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>,
    ) {
        <AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>>::destroy(this)
    }
}

impl rt::Destroy for AssociativeContainerOfImplI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssociativeContainerOfImplI32) { AssociativeContainerOfImplI32::destroy(this) }
}

pub trait Construct_3<InnerDomain>: Sized {
    unsafe fn construct(this: *mut Self, p1: *mut InnerDomain);
}

impl<InnerDomain: Copy, T: Copy, U: Copy> Construct_3<InnerDomain> for AssociativeContainerOfImpl<T, InnerDomain, U>
where
    DomainModel<Self, T>: rt::Destroy + domain_type_erasure::Construct<Self>,
    InnerDomain:
        rt::Destroy + json_parser::ConstructCopy<*mut InnerDomain, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: New,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, inner: *mut InnerDomain) {
        AssociativeContainerOfImpl::<T, InnerDomain, U>::construct(this, inner)
    }
}

impl<U: Copy, T: Copy, InnerDomain: Copy> domain_core::Init<list::list<U, allocator<U>>, (), ()>
    for AssociativeContainerOfImpl<T, InnerDomain, U>
where
    optional_2<
        list::list<U, allocator<U>>,
        __optional_move_base<list::list<U, allocator<U>>, __optional_destruct_base<list::list<U, allocator<U>>>>,
    >: rt::Destroy,
    list::list<U, allocator<U>>: rt::Destroy
        + json_parser::ConstructCopy<*const list::list<U, allocator<U>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    vector<T, allocator<T>>: rt::Destroy,
    Self: Grow<U>,
    DomainBase<Self, T, list::list<U, allocator<U>>>: WithSeeds<T, Self, (), ()>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: Assign,
{
    #[inline(always)]
    unsafe fn init(ret: *mut list::list<U, allocator<U>>, this: *mut Self, prng: BitGenRef) {
        AssociativeContainerOfImpl::<T, InnerDomain, U>::init(ret, this, prng)
    }
}

pub trait Grow<T>: Sized {
    unsafe fn grow(
        this: *mut Self,
        val: *mut list::list<T, allocator<T>>,
        prng: BitGenRef,
        n: usize,
        failures_allowed: usize,
    );
}

impl Grow<TupleCopyableAnyStringBasicString>
    for AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>
{
    #[inline(always)]
    unsafe fn grow(this: *mut Self, val: *mut ListString, prng: BitGenRef, n: usize, failures_allowed: usize) {
        <AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>>::grow(
            this,
            val,
            prng,
            n,
            failures_allowed,
        )
    }
}

impl Grow<i32> for AssociativeContainerOfImplI32 {
    #[inline(always)]
    unsafe fn grow(this: *mut Self, val: *mut ListI32Allocator, prng: BitGenRef, n: usize, failures_allowed: usize) {
        AssociativeContainerOfImplI32::grow(this, val, prng, n, failures_allowed)
    }
}

pub trait MutateElement_2<T>: Sized {
    unsafe fn mutate_element(
        this: *mut Self,
        val: *mut list::list<T, allocator<T>>,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<T>,
    );
}

impl MutateElement_2<TupleCopyableAnyStringBasicString>
    for AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>
{
    #[inline(always)]
    unsafe fn mutate_element(
        this: *mut Self,
        val: *mut ListString,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<TupleCopyableAnyStringBasicString>,
    ) {
        <AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringArbitraryImplStringPair>>::mutate_element(
            this,
            val,
            prng,
            metadata,
            only_shrink,
            it,
        )
    }
}

impl MutateElement_2<i32> for AssociativeContainerOfImplI32 {
    #[inline(always)]
    unsafe fn mutate_element(
        this: *mut Self,
        val: *mut ListI32Allocator,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<i32>,
    ) {
        AssociativeContainerOfImplI32::mutate_element(this, val, prng, metadata, only_shrink, it)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImplBase<T, InnerDomain, U, V = bool, W = optional<V>> {
    pub base: ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>,
}

pub type SequenceContainerOfImplBaseI8CharTraits = SequenceContainerOfImplBase<
    basic_string<i8>,
    ArbitraryImpl<i8>,
    basic_string<i8>,
    ContainerDictionary<basic_string<i8>>,
    OptionalStringDictionaryEntry,
>;

impl<T: Copy, InnerDomain: Copy, U: Copy, V: Copy, W: Copy> SequenceContainerOfImplBase<T, InnerDomain, U, V, W> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>: ConstructCopy,
    {
        <ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W> as ConstructCopy>::construct_copy(this as *mut ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>, p1 as *const ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self)
    where
        ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>: ConstructMove,
    {
        <ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W> as ConstructMove>::construct_move(this as *mut ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>, p1 as *mut ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>: Destroy,
    {
        <ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W> as Destroy>::destroy(this as *mut ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>);
    }

    #[inline]
    pub unsafe fn construct_with_inner(this: *mut Self, inner: *mut InnerDomain)
    where
        InnerDomain:
            rt::Destroy + json_parser::ConstructCopy<*mut InnerDomain, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>:
            Construct<InnerDomain>,
    {
        {
            rt::temp!(t, InnerDomain);
            <InnerDomain as json_parser::ConstructCopy<
                *mut InnerDomain,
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
            >>::construct_copy(t.p(), inner);
            <ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W> as Construct<InnerDomain>>::construct(this as *mut ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>, t.live());
        }
    }
}

pub type SequenceContainerOfImplBaseI8Allocator = SequenceContainerOfImplBase<
    basic_string<i8>,
    InRangeImpl<i8>,
    basic_string<i8>,
    ContainerDictionary<basic_string<i8>>,
    OptionalStringDictionaryEntry,
>;

pub type SequenceContainerOfImplBaseValue =
    SequenceContainerOfImplBase<VectorValueAllocator, Domain<value::Value>, ListCopyableAny>;

impl<T: Copy> SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, ListCopyableAny> {
    #[inline]
    pub unsafe fn construct_move_vector_sequence_container_of_impl_sequence_container_of_impl_base_move(
        this: *mut Self,
        p1: *mut Self,
    ) where
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: NewMove,
        Domain<T>: json_parser::ConstructCopy<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>,
            vector<T, allocator<T>>,
            Domain<T>,
            ListCopyableAny,
        >>::construct_move_vector_sequence_container_of_impl_container_of_impl_base_move(
            this as *mut ContainerOfImplBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>,
                vector<T, allocator<T>>,
                Domain<T>,
                ListCopyableAny,
            >,
            p1 as *mut ContainerOfImplBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>,
                vector<T, allocator<T>>,
                Domain<T>,
                ListCopyableAny,
            >,
        );
    }

    #[inline]
    pub unsafe fn construct_with_inner_domain(this: *mut Self, inner: *mut Domain<T>)
    where
        DomainModel<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>,
            vector<T, allocator<T>>,
        >: rt::Destroy
            + domain_type_erasure::Construct<SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>>,
        Domain<T>:
            rt::Destroy + json_parser::ConstructCopy<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: New,
    {
        {
            rt::temp!(t, Domain<T>);
            <Domain<T> as json_parser::ConstructCopy<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(t.p(), inner);
            <ContainerOfImplBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>,
                vector<T, allocator<T>>,
                Domain<T>,
                ListCopyableAny,
            >>::construct_with_inner_domain(
                this as *mut ContainerOfImplBase<
                    SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>,
                    vector<T, allocator<T>>,
                    Domain<T>,
                    ListCopyableAny,
                >,
                t.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn count_number_of_fields_copyable_any(this: *mut Self, val: *mut ListCopyableAny) -> usize
    where
        Domain<T>: CountNumberOfFields,
    {
        let mut total_weight: usize = 0;
        let mut begin = ListCopyableAny::begin(val);
        let end = ListCopyableAny::end(val);
        while ne::<CopyableAny>(begin, end) {
            let i = begin.deref();
            total_weight = total_weight.wrapping_add(<Domain<T> as CountNumberOfFields>::count_number_of_fields(
                &raw mut (*this).base.inner,
                i,
            ));
            __list_iterator::<CopyableAny>::inc(&raw mut begin);
        }
        total_weight
    }

    #[inline]
    pub unsafe fn mutate_selected_field_copyable_any(
        this: *mut Self,
        val: *mut ListCopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize
    where
        Domain<T>: MutateSelectedField,
    {
        let mut field_counter: usize = 0;
        let mut begin = ListCopyableAny::begin(val);
        let end = ListCopyableAny::end(val);
        while ne::<CopyableAny>(begin, end) {
            let i = begin.deref();
            field_counter = field_counter.wrapping_add(<Domain<T> as MutateSelectedField>::mutate_selected_field(
                &raw mut (*this).base.inner,
                i,
                prng,
                metadata,
                only_shrink,
                selected_field_index.wrapping_sub(field_counter),
            ));
            if field_counter >= selected_field_index {
                break;
            }
            __list_iterator::<CopyableAny>::inc(&raw mut begin);
        }
        field_counter
    }

    #[inline]
    pub unsafe fn mutate_element_copyable_any<U: Copy>(
        this: *mut Self,
        p1: *mut ListCopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<CopyableAny>,
    ) where
        DomainModel<U, T>: UntypedMutate,
    {
        Domain::<T>::mutate_2::<U>(&raw mut (*this).base.inner, it.deref(), prng, metadata, only_shrink);
    }
}

impl<T: Copy, InnerDomain: Copy, U: Copy> SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomain, U> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: functional::Destroy,
        InnerDomain: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
        U: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U>,
            vector<T, allocator<T>>,
            InnerDomain,
            U,
        >>::destroy_2(
            this as *mut ContainerOfImplBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U>,
                vector<T, allocator<T>>,
                InnerDomain,
                U,
            >,
        );
    }

    #[inline]
    pub unsafe fn init_3<V: Copy>(ret: *mut U, this: *mut Self, prng: BitGenRef)
    where
        optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>: rt::Destroy,
        U: rt::Destroy
            + json_parser::ConstructCopy<*const U, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + json_parser::Construct
            + Size
            + Insert<V>
            + End<V>,
        V: rt::Destroy,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        InnerDomain: domain_core::Init<V, (), ()>,
        DomainBase<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U>, vector<T, allocator<T>>, U>:
            WithSeeds<
                    vector<T, allocator<T>>,
                    SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U>,
                    (),
                    (),
                >,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: Assign,
    {
        {
            let mut seed = rt::room::<optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>>();
            <DomainBase<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U>, vector<T, allocator<T>>, U>>::maybe_get_random_seed::<(), (), ()>(&raw mut seed, this as *mut DomainBase<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U>, vector<T, allocator<T>>, U>, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::to_bool(&raw const seed) {
                <U as json_parser::ConstructCopy<*const U, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(ret, optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::deref_mut(&raw mut seed));
                return;
            }
        }
        let size = <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U>,
            vector<T, allocator<T>>,
            InnerDomain,
            U,
        >>::choose_random_initial_size(
            this as *mut ContainerOfImplBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U>,
                vector<T, allocator<T>>,
                InnerDomain,
                U,
            >,
            prng,
        );
        <U as json_parser::Construct>::construct(ret);
        let _val = rt::guard(ret);
        while <U as Size>::size(ret) < size {
            {
                rt::temp!(t, V);
                <U as Insert<V>>::insert(
                    ret,
                    __list_const_iterator::<V>::from___list_iterator(<U as End<V>>::end(ret)),
                    {
                        <InnerDomain as domain_core::Init<V, (), ()>>::init(t.p(), &raw mut (*this).base.inner, prng);
                        t.live()
                    },
                );
            }
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx_vector_sequence_container_of_impl_init_traversal_context_2<
        V: Copy,
        W: Copy,
        X: Copy,
    >(
        ret: *mut StatusOr<U>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U>>,
    ) where
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        U: rt::Destroy
            + json_parser::Construct
            + json_parser::ConstructCopy<*mut U, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + json_parser::ConstructCopy<*const U, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + Size
            + Insert<W>
            + End<W>,
        optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>: rt::Destroy,
        InitTraversalContext<InnerDomain>: rt::Destroy,
        V: rt::Destroy + Ok + statusor::Status,
        TraversalContext<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U>>: FailWithBudgetExceeded_2,
        DomainBase<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U>, vector<T, allocator<T>>, U>:
            WithSeeds<
                    vector<T, allocator<T>>,
                    SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U>,
                    (),
                    (),
                >,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: Assign,
        DomainBase<InnerDomain, T, W, X, vector<T, allocator<T>>>:
            InitWithTraversalCtx<V, InitTraversalContext<InnerDomain>, ()>,
        OperatorBase<W>: statusor_internal::Deref<W>,
    {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U>>::status(
                &raw mut status_value,
                ctx as *const TraversalContext<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U>>,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                <StatusOr<U>>::construct_from_status_status(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U>>::is_resource_exhausted(
            ctx as *const TraversalContext<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U>>,
        ) {
            if <ContainerOfImplBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U>,
                vector<T, allocator<T>>,
                InnerDomain,
                U,
            >>::min_size(
                this as *const ContainerOfImplBase<
                    SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U>,
                    vector<T, allocator<T>>,
                    InnerDomain,
                    U,
                >,
            ) > 0
            {
                <TraversalContext<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U>> as FailWithBudgetExceeded_2>::fail_with_budget_exceeded(ctx as *mut TraversalContext<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U>>);
                {
                    rt::temp!(t, Status);
                    TraversalContext::<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U>>::status(
                        t.p(),
                        ctx as *const TraversalContext<
                            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U>,
                        >,
                    );
                    <StatusOr<U>>::construct_from_status(ret, t.live());
                }
                return;
            }
            {
                rt::temp!(t, U);
                <U as json_parser::Construct>::construct(t.p());
                <StatusOr<U>>::construct_from_u_3::<*mut U, U>(ret, t.live());
            }
            return;
        }
        {
            let mut seed = rt::room::<optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>>();
            <DomainBase<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U>, vector<T, allocator<T>>, U>>::maybe_get_random_seed::<(), (), ()>(&raw mut seed, this as *mut DomainBase<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U>, vector<T, allocator<T>>, U>, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::to_bool(&raw const seed) {
                <StatusOr<U>>::construct_from_u_3::<*mut U, U>(
                    ret,
                    optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::deref_mut_6(&raw mut seed),
                );
                return;
            }
        }
        let size = <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U>,
            vector<T, allocator<T>>,
            InnerDomain,
            U,
        >>::choose_random_initial_size(
            this as *mut ContainerOfImplBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U>,
                vector<T, allocator<T>>,
                InnerDomain,
                U,
            >,
            prng,
        );
        rt::object!(U, val = <U as json_parser::Construct>::construct());
        while <U as Size>::size(val) < size {
            let mut elem = rt::room::<V>();
            <DomainBase<InnerDomain, T, W, X, vector<T, allocator<T>>> as InitWithTraversalCtx<
                V,
                InitTraversalContext<InnerDomain>,
                (),
            >>::init_with_traversal_ctx(
                &raw mut elem,
                &raw mut (*this).base.inner as *mut DomainBase<InnerDomain, T, W, X, vector<T, allocator<T>>>,
                prng,
                &mut rt::scoped(InitTraversalContext::<InnerDomain>::new::<
                    SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U>,
                >(ctx))
                .0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !<V as Ok>::ok(&raw const elem) {
                if <U as Size>::size(val)
                    >= <ContainerOfImplBase<
                        SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U>,
                        vector<T, allocator<T>>,
                        InnerDomain,
                        U,
                    >>::min_size(
                        this as *const ContainerOfImplBase<
                            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U>,
                            vector<T, allocator<T>>,
                            InnerDomain,
                            U,
                        >,
                    )
                {
                    <StatusOr<U>>::construct_from_u_3::<*mut U, U>(ret, val);
                    return;
                }
                {
                    rt::temp!(t, Status);
                    <V as statusor::Status>::status(t.p(), &raw mut elem);
                    <StatusOr<U>>::construct_from_status(ret, t.live());
                }
                return;
            }
            <U as Insert<W>>::insert(
                val,
                __list_const_iterator::<W>::from___list_iterator(<U as End<W>>::end(val)),
                <OperatorBase<W> as statusor_internal::Deref<W>>::deref(&raw mut elem as *mut OperatorBase<W>),
            );
        }
        <StatusOr<U>>::construct_from_u_3::<*mut U, U>(ret, val);
    }

    #[inline]
    pub unsafe fn count_number_of_fields<V: Copy, W: Copy>(this: *mut Self, val: *mut U) -> usize
    where
        U: Begin<*mut U, __list_iterator<V>> + End<V>,
    {
        let mut total_weight: usize = 0;
        let mut begin = <U as Begin<*mut U, __list_iterator<V>>>::begin(val);
        let end = <U as End<V>>::end(val);
        while ne::<V>(begin, end) {
            let i = begin.deref();
            total_weight = total_weight.wrapping_add(
                DomainBase::<InnerDomain, T, V, W, vector<T, allocator<T>>>::count_number_of_fields(
                    &raw mut (*this).base.inner as *mut DomainBase<InnerDomain, T, V, W, vector<T, allocator<T>>>,
                    i,
                ),
            );
            __list_iterator::<V>::inc(&raw mut begin);
        }
        total_weight
    }

    #[inline]
    pub unsafe fn mutate_selected_field<V: Copy, W: Copy>(
        this: *mut Self,
        val: *mut U,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize
    where
        U: Begin<*mut U, __list_iterator<V>> + End<V>,
    {
        let mut field_counter: usize = 0;
        let mut begin = <U as Begin<*mut U, __list_iterator<V>>>::begin(val);
        let end = <U as End<V>>::end(val);
        while ne::<V>(begin, end) {
            let i = begin.deref();
            field_counter = field_counter.wrapping_add(
                DomainBase::<InnerDomain, T, V, W, vector<T, allocator<T>>>::mutate_selected_field(
                    &raw mut (*this).base.inner as *mut DomainBase<InnerDomain, T, V, W, vector<T, allocator<T>>>,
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
            __list_iterator::<V>::inc(&raw mut begin);
        }
        field_counter
    }

    #[inline]
    pub unsafe fn grow_one_2<V: Copy>(this: *mut Self, val: *mut U, prng: BitGenRef)
    where
        V: rt::Destroy,
        U: Insert<V> + Size + Begin<*mut U, __list_iterator<V>>,
        InnerDomain: domain_core::Init<V, (), ()>,
    {
        {
            rt::temp!(t, V);
            <U as Insert<V>>::insert(
                val,
                __list_const_iterator::<V>::from___list_iterator(choose_position::<U, __list_iterator<V>>(
                    val,
                    IncludeEnd::Yes,
                    prng,
                )),
                {
                    <InnerDomain as domain_core::Init<V, (), ()>>::init(t.p(), &raw mut (*this).base.inner, prng);
                    t.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn mutate_element<V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        p1: *mut U,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<V>,
    ) where
        InnerDomain: domain_core::Mutate<V, W, W, W, X>,
    {
        <InnerDomain as domain_core::Mutate<V, W, W, W, X>>::mutate(
            &raw mut (*this).base.inner,
            it.deref(),
            prng,
            metadata,
            only_shrink,
        );
    }
}

pub type SequenceContainerOfImplBaseI32 = SequenceContainerOfImplBase<
    VectorI32Allocator,
    InRangeImpl<i32>,
    VectorI32Allocator,
    ContainerDictionary<VectorI32Allocator>,
    OptionalI32VectorDictionaryEntry,
>;

pub type SequenceContainerOfImplBaseU8 = SequenceContainerOfImplBase<
    VectorWasmType,
    ArbitraryImpl<u8>,
    VectorWasmType,
    ContainerDictionary<VectorWasmType>,
    OptionalU8VectorDictionaryEntry,
>;

pub type SequenceContainerOfImplBaseArbitraryBytesClosureU8 =
    SequenceContainerOfImplBase<VectorWasmType, MapImplI8, ListI8TupleAllocator>;

pub type SequenceContainerOfImplBaseArbitraryBytesClosureI8U8 =
    SequenceContainerOfImplBase<VectorWasmType, MapImplI8InRangeImpl, ListI8VariantTupleAllocator>;

pub type SequenceContainerOfImplBaseU16 = SequenceContainerOfImplBase<
    VectorU16Allocator,
    ArbitraryImpl<u16>,
    VectorU16Allocator,
    ContainerDictionary<VectorU16Allocator>,
    OptionalU16VectorDictionaryEntry,
>;

pub type SequenceContainerOfImplBaseArbitraryBytesClosureU16 =
    SequenceContainerOfImplBase<VectorU16Allocator, MapImplI8_2, ListI8TupleAllocator>;

pub type SequenceContainerOfImplBaseArbitraryBytesClosureI8U16 =
    SequenceContainerOfImplBase<VectorU16Allocator, MapImplI8InRangeImpl_2, ListI8VariantTupleAllocator>;

pub type SequenceContainerOfImplBaseDriverActionSpec = SequenceContainerOfImplBase<
    VectorDriverActionSpecAllocator,
    AggregateOfImplDriverActionKind,
    ListElementOfImplCorpusTypeTupleAllocatorU8,
>;

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    SequenceContainerOfImplBase<
        vector<T, allocator<T>>,
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
        list::list<tuple_2<W, X>, allocator<tuple_2<W, X>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: functional::Destroy,
        V: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
        U: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                list::list<tuple_2<W, X>, allocator<tuple_2<W, X>>>,
            >,
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list::list<tuple_2<W, X>, allocator<tuple_2<W, X>>>,
        >>::destroy_4(
            this as *mut ContainerOfImplBase<
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                    list::list<tuple_2<W, X>, allocator<tuple_2<W, X>>>,
                >,
                vector<T, allocator<T>>,
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                list::list<tuple_2<W, X>, allocator<tuple_2<W, X>>>,
            >,
        );
    }
}

pub type SequenceContainerOfImplBaseEdgeSpec =
    SequenceContainerOfImplBase<VectorEdgeSpecAllocator, AggregateOfImplU8ArbitraryImpl, ListU8TupleAllocator>;

pub type SequenceContainerOfImplBaseU8InRangeImpl = SequenceContainerOfImplBase<
    VectorSourceModuleSpecAllocator,
    AggregateOfImplEdgeSpec,
    ListU8TupleListTupleAllocator,
>;

pub type SequenceContainerOfImplBaseOpKind = SequenceContainerOfImplBase<
    VectorStmtSpecAllocator,
    AggregateOfImplWrapperKind,
    ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
>;

pub type SequenceContainerOfImplBaseSyntheticModuleKind = SequenceContainerOfImplBase<
    VectorSyntheticModuleKindAllocator,
    ElementOfImpl<SyntheticModuleKind>,
    ListElementOfImplCorpusTypeAllocator,
>;

impl SequenceContainerOfImplBaseSyntheticModuleKind {
    #[inline]
    pub unsafe fn construct_move_synthetic_module_kind(this: *mut Self, p1: *mut Self) {
        ContainerOfImplBaseSyntheticModuleKind::construct_move_synthetic_module_kind(
            this as *mut ContainerOfImplBaseSyntheticModuleKind,
            p1 as *mut ContainerOfImplBaseSyntheticModuleKind,
        );
    }
}

pub type SequenceContainerOfImplBaseFuzzBinopOp =
    SequenceContainerOfImplBase<VectorFuzzBinopOpAllocator, Domain<FuzzBinopOp>, ListCopyableAny>;

impl SequenceContainerOfImplBaseFuzzBinopOp {
    #[inline]
    pub unsafe fn destroy_fuzz_binop_op(this: *mut Self) {
        ContainerOfImplBaseFuzzBinopOp::destroy_fuzz_binop_op(this as *mut ContainerOfImplBaseFuzzBinopOp);
    }
}

pub type SequenceContainerOfImplBaseFieldType = SequenceContainerOfImplBase<
    VectorFieldTypeAllocator,
    AggregateOfImplConstructorOfClosure,
    ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
>;

pub type SequenceContainerOfImplBaseModule =
    SequenceContainerOfImplBase<VectorModuleAllocator, Domain<Module>, ListCopyableAny>;

pub type SequenceContainerOfImplBaseRecursionGroup =
    SequenceContainerOfImplBase<VectorRecursionGroupAllocator, OneOfImplRecursionGroup, ListTuple>;

pub type SequenceContainerOfImplBaseSubType =
    SequenceContainerOfImplBase<VectorSubTypeAllocator, MapImplU32, ListVariant>;

impl SequenceContainerOfImplBaseSubType {
    #[inline]
    pub unsafe fn destroy_sub_type(this: *mut Self) {
        ContainerOfImplBaseSubType::destroy_sub_type(this as *mut ContainerOfImplBaseSubType);
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx_sub_type(
        ret: *mut StatusOr<ListVariant>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImplConstructorOfClosureSubType>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<SequenceContainerOfImplConstructorOfClosureSubType>::status(
                &raw mut status_value,
                ctx as *const TraversalContext<SequenceContainerOfImplConstructorOfClosureSubType>,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                <StatusOr<ListVariant>>::construct_from_status_status(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::<SequenceContainerOfImplConstructorOfClosureSubType>::is_resource_exhausted(
            ctx as *const TraversalContext<SequenceContainerOfImplConstructorOfClosureSubType>,
        ) {
            if ContainerOfImplBaseSubType::min_size(this as *const ContainerOfImplBaseSubType) > 0 {
                TraversalContext::<SequenceContainerOfImplConstructorOfClosureSubType>::fail_with_budget_exceeded(
                    ctx as *mut TraversalContext<SequenceContainerOfImplConstructorOfClosureSubType>,
                );
                {
                    rt::temp!(t, Status);
                    TraversalContext::<SequenceContainerOfImplConstructorOfClosureSubType>::status(
                        t.p(),
                        ctx as *const TraversalContext<SequenceContainerOfImplConstructorOfClosureSubType>,
                    );
                    <StatusOr<ListVariant>>::construct_from_status(ret, t.live());
                }
                return;
            }
            {
                rt::temp!(t, ListVariant);
                ListVariant::construct(t.p());
                <StatusOr<ListVariant>>::construct_from_u_3::<*mut ListVariant, ListVariant>(ret, t.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(optional_2<ListVariant, OptionalMoveBaseVariantTupleListTupleVariantTupleList>);
            DomainBaseSubType::maybe_get_random_seed::<(), (), ()>(&raw mut seed, this as *mut DomainBaseSubType, prng);
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<ListVariant, OptionalMoveBaseVariantTupleListTupleVariantTupleList>::to_bool(
                &raw const seed,
            ) {
                <StatusOr<ListVariant>>::construct_from_u_3::<*mut ListVariant, ListVariant>(
                    ret,
                    optional_2::<ListVariant, OptionalMoveBaseVariantTupleListTupleVariantTupleList>::deref_mut_6(
                        &raw mut seed,
                    ),
                );
                return;
            }
        }
        let size =
            ContainerOfImplBaseSubType::choose_random_initial_size(this as *mut ContainerOfImplBaseSubType, prng);
        rt::object!(val = ListVariant::construct());
        while ListVariant::size(val) < size {
            rt::object!(
                StatusOr<TupleBoolElementOfImplCorpusType>,
                elem = DomainBaseConstructorOfClosureMapImplTuple::init_with_traversal_ctx_3::<
                    StatusOr<TupleBoolElementOfImplCorpusType>,
                    (),
                >(
                    &raw mut (*this).base.inner as *mut DomainBaseConstructorOfClosureMapImplTuple,
                    prng,
                    &mut rt::scoped(InitTraversalContext::<MapImplU32>::new::<
                        SequenceContainerOfImplConstructorOfClosureSubType,
                    >(ctx))
                    .0
                )
            );
            if !<StatusOr<TupleBoolElementOfImplCorpusType>>::ok(elem) {
                if ListVariant::size(val)
                    >= ContainerOfImplBaseSubType::min_size(this as *const ContainerOfImplBaseSubType)
                {
                    <StatusOr<ListVariant>>::construct_from_u_3::<*mut ListVariant, ListVariant>(ret, val);
                    return;
                }
                {
                    rt::temp!(t, Status);
                    <StatusOr<TupleBoolElementOfImplCorpusType>>::status_mut(t.p(), elem);
                    <StatusOr<ListVariant>>::construct_from_status(ret, t.live());
                }
                return;
            }
            ListVariant::insert(
                val,
                __list_const_iterator::<TupleBoolElementOfImplCorpusType>::from___list_iterator(ListVariant::end(val)),
                OperatorBase::<TupleBoolElementOfImplCorpusType>::deref_mut_2(
                    elem as *mut OperatorBase<TupleBoolElementOfImplCorpusType>,
                ),
            );
        }
        <StatusOr<ListVariant>>::construct_from_u_3::<*mut ListVariant, ListVariant>(ret, val);
    }
}

pub type SequenceContainerOfImplBaseConstructorOfClosure = SequenceContainerOfImplBase<
    VectorValTypeAllocator,
    MapImplNumTypeVariant,
    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
>;

impl SequenceContainerOfImplBaseI8CharTraits {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ContainerOfImplBaseI8CharTraits::construct(this as *mut ContainerOfImplBaseI8CharTraits);
    }
}

impl<T: Copy, InnerDomain: Copy, U: Copy, V: Copy, W: Copy>
    SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomain, U, V, W>
{
    #[inline]
    pub unsafe fn construct_with_inner_2(this: *mut Self, inner: *mut InnerDomain)
    where
        InnerDomain: rt::Destroy + modules_fuzztest::New<*mut InnerDomain, false, (), (), (), false>,
        ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U, V, W>,
            vector<T, allocator<T>>,
            InnerDomain,
            U,
            V,
            W,
        >: Construct_2<InnerDomain>,
    {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U, V, W>,
            vector<T, allocator<T>>,
            InnerDomain,
            U,
            V,
            W,
        > as Construct_2<InnerDomain>>::construct(
            this as *mut ContainerOfImplBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U, V, W>,
                vector<T, allocator<T>>,
                InnerDomain,
                U,
                V,
                W,
            >,
            &mut rt::scoped(<InnerDomain as modules_fuzztest::New<*mut InnerDomain, false, (), (), (), false>>::new(
                inner,
            ))
            .0,
        );
    }
}

impl<InnerDomain: Copy>
    SequenceContainerOfImplBase<
        basic_string<i8>,
        InnerDomain,
        basic_string<i8>,
        ContainerDictionary<basic_string<i8>>,
        OptionalStringDictionaryEntry,
    >
{
    #[inline]
    pub unsafe fn init_2(ret: *mut basic_string<i8>, this: *mut Self, prng: BitGenRef)
    where
        InnerDomain: aggregate_of_impl::Init<i8> + aggregate_of_impl::ValidateCorpusValue<i8, (), (), (), (), ()>,
    {
        {
            let mut seed = rt::room!(OptionalStringBasicString);
            DomainBase::<
                SequenceContainerOfImpl<
                    basic_string<i8>,
                    InnerDomain,
                    basic_string<i8>,
                    ContainerDictionary<basic_string<i8>>,
                    OptionalStringDictionaryEntry,
                >,
                basic_string<i8>,
                basic_string<i8>,
                VectorStringAllocator,
                VectorStringAllocator,
            >::maybe_get_random_seed::<(), (), ()>(
                &raw mut seed,
                this as *mut DomainBase<
                    SequenceContainerOfImpl<
                        basic_string<i8>,
                        InnerDomain,
                        basic_string<i8>,
                        ContainerDictionary<basic_string<i8>>,
                        OptionalStringDictionaryEntry,
                    >,
                    basic_string<i8>,
                    basic_string<i8>,
                    VectorStringAllocator,
                    VectorStringAllocator,
                >,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if OptionalStringBasicString::to_bool(&raw const seed) {
                <basic_string<i8>>::construct_copy(ret, OptionalStringBasicString::deref_mut(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase::<
            SequenceContainerOfImpl<
                basic_string<i8>,
                InnerDomain,
                basic_string<i8>,
                ContainerDictionary<basic_string<i8>>,
                OptionalStringDictionaryEntry,
            >,
            basic_string<i8>,
            InnerDomain,
            basic_string<i8>,
            ContainerDictionary<basic_string<i8>>,
            OptionalStringDictionaryEntry,
        >::choose_random_initial_size(
            this as *mut ContainerOfImplBase<
                SequenceContainerOfImpl<
                    basic_string<i8>,
                    InnerDomain,
                    basic_string<i8>,
                    ContainerDictionary<basic_string<i8>>,
                    OptionalStringDictionaryEntry,
                >,
                basic_string<i8>,
                InnerDomain,
                basic_string<i8>,
                ContainerDictionary<basic_string<i8>>,
                OptionalStringDictionaryEntry,
            >,
            prng,
        );
        <basic_string<i8>>::construct(ret);
        let _val = rt::guard(ret);
        while <basic_string<i8>>::size(ret) < size {
            <basic_string<i8>>::insert_wrap_iter(
                ret,
                __wrap_iter::<*const i8>::from_ptr(<basic_string<i8>>::end(ret)),
                <InnerDomain as aggregate_of_impl::Init<i8>>::init(&raw mut (*this).base.inner, prng),
            );
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx_string(
        ret: *mut StatusOr<basic_string<i8>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<
            SequenceContainerOfImpl<
                basic_string<i8>,
                InnerDomain,
                basic_string<i8>,
                ContainerDictionary<basic_string<i8>>,
                OptionalStringDictionaryEntry,
            >,
        >,
    ) where
        InitTraversalContext<InnerDomain>: rt::Destroy,
        TraversalContext<
            SequenceContainerOfImpl<
                basic_string<i8>,
                InnerDomain,
                basic_string<i8>,
                ContainerDictionary<basic_string<i8>>,
                OptionalStringDictionaryEntry,
            >,
        >: FailWithBudgetExceeded_4,
        InnerDomain: aggregate_of_impl::Init<i8> + aggregate_of_impl::ValidateCorpusValue<i8, (), (), (), (), ()>,
    {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<
                SequenceContainerOfImpl<
                    basic_string<i8>,
                    InnerDomain,
                    basic_string<i8>,
                    ContainerDictionary<basic_string<i8>>,
                    OptionalStringDictionaryEntry,
                >,
            >::status(
                &raw mut status_value,
                ctx as *const TraversalContext<
                    SequenceContainerOfImpl<
                        basic_string<i8>,
                        InnerDomain,
                        basic_string<i8>,
                        ContainerDictionary<basic_string<i8>>,
                        OptionalStringDictionaryEntry,
                    >,
                >,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                <StatusOr<basic_string<i8>>>::construct_from_status_status(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::<
            SequenceContainerOfImpl<
                basic_string<i8>,
                InnerDomain,
                basic_string<i8>,
                ContainerDictionary<basic_string<i8>>,
                OptionalStringDictionaryEntry,
            >,
        >::is_resource_exhausted(
            ctx as *const TraversalContext<
                SequenceContainerOfImpl<
                    basic_string<i8>,
                    InnerDomain,
                    basic_string<i8>,
                    ContainerDictionary<basic_string<i8>>,
                    OptionalStringDictionaryEntry,
                >,
            >,
        ) {
            if ContainerOfImplBase::<
                SequenceContainerOfImpl<
                    basic_string<i8>,
                    InnerDomain,
                    basic_string<i8>,
                    ContainerDictionary<basic_string<i8>>,
                    OptionalStringDictionaryEntry,
                >,
                basic_string<i8>,
                InnerDomain,
                basic_string<i8>,
                ContainerDictionary<basic_string<i8>>,
                OptionalStringDictionaryEntry,
            >::min_size(
                this as *const ContainerOfImplBase<
                    SequenceContainerOfImpl<
                        basic_string<i8>,
                        InnerDomain,
                        basic_string<i8>,
                        ContainerDictionary<basic_string<i8>>,
                        OptionalStringDictionaryEntry,
                    >,
                    basic_string<i8>,
                    InnerDomain,
                    basic_string<i8>,
                    ContainerDictionary<basic_string<i8>>,
                    OptionalStringDictionaryEntry,
                >,
            ) > 0
            {
                <TraversalContext<
                    SequenceContainerOfImpl<
                        basic_string<i8>,
                        InnerDomain,
                        basic_string<i8>,
                        ContainerDictionary<basic_string<i8>>,
                        OptionalStringDictionaryEntry,
                    >,
                > as FailWithBudgetExceeded_4>::fail_with_budget_exceeded(
                    ctx as *mut TraversalContext<
                        SequenceContainerOfImpl<
                            basic_string<i8>,
                            InnerDomain,
                            basic_string<i8>,
                            ContainerDictionary<basic_string<i8>>,
                            OptionalStringDictionaryEntry,
                        >,
                    >,
                );
                {
                    rt::temp!(t, Status);
                    TraversalContext::<
                        SequenceContainerOfImpl<
                            basic_string<i8>,
                            InnerDomain,
                            basic_string<i8>,
                            ContainerDictionary<basic_string<i8>>,
                            OptionalStringDictionaryEntry,
                        >,
                    >::status(
                        t.p(),
                        ctx as *const TraversalContext<
                            SequenceContainerOfImpl<
                                basic_string<i8>,
                                InnerDomain,
                                basic_string<i8>,
                                ContainerDictionary<basic_string<i8>>,
                                OptionalStringDictionaryEntry,
                            >,
                        >,
                    );
                    <StatusOr<basic_string<i8>>>::construct_from_status(ret, t.live());
                }
                return;
            }
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct(t.p());
                <StatusOr<basic_string<i8>>>::construct_from_u_3::<*mut basic_string<i8>, basic_string<i8>>(
                    ret,
                    t.live(),
                );
            }
            return;
        }
        {
            let mut seed = rt::room!(OptionalStringBasicString);
            DomainBase::<
                SequenceContainerOfImpl<
                    basic_string<i8>,
                    InnerDomain,
                    basic_string<i8>,
                    ContainerDictionary<basic_string<i8>>,
                    OptionalStringDictionaryEntry,
                >,
                basic_string<i8>,
                basic_string<i8>,
                VectorStringAllocator,
                VectorStringAllocator,
            >::maybe_get_random_seed::<(), (), ()>(
                &raw mut seed,
                this as *mut DomainBase<
                    SequenceContainerOfImpl<
                        basic_string<i8>,
                        InnerDomain,
                        basic_string<i8>,
                        ContainerDictionary<basic_string<i8>>,
                        OptionalStringDictionaryEntry,
                    >,
                    basic_string<i8>,
                    basic_string<i8>,
                    VectorStringAllocator,
                    VectorStringAllocator,
                >,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if OptionalStringBasicString::to_bool(&raw const seed) {
                <StatusOr<basic_string<i8>>>::construct_from_u_3::<*mut basic_string<i8>, basic_string<i8>>(
                    ret,
                    OptionalStringBasicString::deref_mut_6(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase::<
            SequenceContainerOfImpl<
                basic_string<i8>,
                InnerDomain,
                basic_string<i8>,
                ContainerDictionary<basic_string<i8>>,
                OptionalStringDictionaryEntry,
            >,
            basic_string<i8>,
            InnerDomain,
            basic_string<i8>,
            ContainerDictionary<basic_string<i8>>,
            OptionalStringDictionaryEntry,
        >::choose_random_initial_size(
            this as *mut ContainerOfImplBase<
                SequenceContainerOfImpl<
                    basic_string<i8>,
                    InnerDomain,
                    basic_string<i8>,
                    ContainerDictionary<basic_string<i8>>,
                    OptionalStringDictionaryEntry,
                >,
                basic_string<i8>,
                InnerDomain,
                basic_string<i8>,
                ContainerDictionary<basic_string<i8>>,
                OptionalStringDictionaryEntry,
            >,
            prng,
        );
        rt::object!(basic_string<i8>, val = <basic_string<i8>>::construct());
        while <basic_string<i8>>::size(val) < size {
            let mut elem = rt::room!(StatusOrI8);
            DomainBase::<InnerDomain, i8, i8, VectorI8Allocator, VectorI8Allocator>::init_with_traversal_ctx_2(
                &raw mut elem,
                &raw mut (*this).base.inner
                    as *mut DomainBase<InnerDomain, i8, i8, VectorI8Allocator, VectorI8Allocator>,
                prng,
                &mut rt::scoped(InitTraversalContext::<InnerDomain>::new::<
                    SequenceContainerOfImpl<
                        basic_string<i8>,
                        InnerDomain,
                        basic_string<i8>,
                        ContainerDictionary<basic_string<i8>>,
                        OptionalStringDictionaryEntry,
                    >,
                >(ctx))
                .0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !StatusOrI8::ok_2(&raw const elem) {
                if <basic_string<i8>>::size(val)
                    >= ContainerOfImplBase::<
                        SequenceContainerOfImpl<
                            basic_string<i8>,
                            InnerDomain,
                            basic_string<i8>,
                            ContainerDictionary<basic_string<i8>>,
                            OptionalStringDictionaryEntry,
                        >,
                        basic_string<i8>,
                        InnerDomain,
                        basic_string<i8>,
                        ContainerDictionary<basic_string<i8>>,
                        OptionalStringDictionaryEntry,
                    >::min_size(
                        this as *const ContainerOfImplBase<
                            SequenceContainerOfImpl<
                                basic_string<i8>,
                                InnerDomain,
                                basic_string<i8>,
                                ContainerDictionary<basic_string<i8>>,
                                OptionalStringDictionaryEntry,
                            >,
                            basic_string<i8>,
                            InnerDomain,
                            basic_string<i8>,
                            ContainerDictionary<basic_string<i8>>,
                            OptionalStringDictionaryEntry,
                        >,
                    )
                {
                    <StatusOr<basic_string<i8>>>::construct_from_u_3::<*mut basic_string<i8>, basic_string<i8>>(
                        ret, val,
                    );
                    return;
                }
                {
                    rt::temp!(t, Status);
                    StatusOrI8::status_mut_2(t.p(), &raw mut elem);
                    <StatusOr<basic_string<i8>>>::construct_from_status(ret, t.live());
                }
                return;
            }
            <basic_string<i8>>::insert_wrap_iter(
                val,
                __wrap_iter::<*const i8>::from_ptr(<basic_string<i8>>::end(val)),
                *OperatorBase::<i8>::deref_mut_3(&raw mut elem as *mut OperatorBase<i8>),
            );
        }
        <StatusOr<basic_string<i8>>>::construct_from_u_3::<*mut basic_string<i8>, basic_string<i8>>(ret, val);
    }
}

impl<T: Copy, InnerDomain: Copy>
    SequenceContainerOfImplBase<
        vector<T, allocator<T>>,
        InnerDomain,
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
{
    #[inline]
    pub unsafe fn init_4(ret: *mut vector<T, allocator<T>>, this: *mut Self, prng: BitGenRef)
    where
        optional_2<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy
            + json_parser::ConstructCopy<*const vector<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + crate::lib::vector::Insert<T>,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        __split_buffer<vector<T, allocator<T>>>: rt::Destroy,
        InnerDomain: aggregate_of_impl::Init<T> + aggregate_of_impl::ValidateCorpusValue<T, (), (), (), (), ()>,
        DomainBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                InnerDomain,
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
    {
        {
            let mut seed = rt::room::<
                optional_2<
                    vector<T, allocator<T>>,
                    __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
                >,
            >();
            DomainBase::<
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    InnerDomain,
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
                vector<T, allocator<T>>,
                vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
            >::maybe_get_random_seed::<(), (), ()>(
                &raw mut seed,
                this as *mut DomainBase<
                    SequenceContainerOfImpl<
                        vector<T, allocator<T>>,
                        InnerDomain,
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
                    vector<T, allocator<T>>,
                    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                >,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<
                vector<T, allocator<T>>,
                __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
            >::to_bool(&raw const seed)
            {
                <vector<T, allocator<T>> as json_parser::ConstructCopy<
                    *const vector<T, allocator<T>>,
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
                >>::construct_copy(
                    ret,
                    optional_2::<
                        vector<T, allocator<T>>,
                        __optional_move_base<
                            vector<T, allocator<T>>,
                            __optional_destruct_base<vector<T, allocator<T>>>,
                        >,
                    >::deref_mut(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase::<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                InnerDomain,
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
            InnerDomain,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional_2<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >::choose_random_initial_size(
            this as *mut ContainerOfImplBase<
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    InnerDomain,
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
                InnerDomain,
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
            prng,
        );
        *ret = vector::<T, allocator<T>>::new();
        let _val = rt::guard(ret);
        while vector::<T, allocator<T>>::size(ret) < size {
            <vector<T, allocator<T>> as crate::lib::vector::Insert<T>>::insert(
                ret,
                __wrap_iter::<*const T>::from_ptr(vector::<T, allocator<T>>::end(ret)),
                &mut <InnerDomain as aggregate_of_impl::Init<T>>::init(&raw mut (*this).base.inner, prng),
            );
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx_vector_sequence_container_of_impl_init_traversal_context<U: Copy>(
        ret: *mut StatusOr<vector<T, allocator<T>>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                InnerDomain,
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
        >,
    ) where
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        __split_buffer<vector<T, allocator<T>>>: rt::Destroy,
        optional_2<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy
            + json_parser::ConstructCopy<*const vector<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + crate::lib::vector::Insert<T>,
        InitTraversalContext<InnerDomain>: rt::Destroy,
        StatusOr<T, U>: rt::Destroy + Ok + statusor::Status,
        TraversalContext<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                InnerDomain,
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
        >: FailWithBudgetExceeded_3,
        DomainBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                InnerDomain,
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
            vector<T, allocator<T>>,
            vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
            vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
        >: ReportBadSeedAndExit<vector<T, allocator<T>>>,
        InnerDomain: aggregate_of_impl::ValidateCorpusValue<T, (), (), (), (), ()>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: Assign,
        DomainBase<InnerDomain, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>:
            InitWithTraversalCtx<StatusOr<T, U>, InitTraversalContext<InnerDomain>, ()>,
        OperatorBase<T>: statusor_internal::Deref<T>,
    {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    InnerDomain,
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
            >::status(
                &raw mut status_value,
                ctx as *const TraversalContext<
                    SequenceContainerOfImpl<
                        vector<T, allocator<T>>,
                        InnerDomain,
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
                >,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                <StatusOr<vector<T, allocator<T>>>>::construct_from_status_status(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                InnerDomain,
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
        >::is_resource_exhausted(
            ctx as *const TraversalContext<
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    InnerDomain,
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
            >,
        ) {
            if ContainerOfImplBase::<
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    InnerDomain,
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
                InnerDomain,
                vector<T, allocator<T>>,
                ContainerDictionary<vector<T, allocator<T>>>,
                optional_2<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_move_base<
                        DictionaryEntry<vector<T, allocator<T>>>,
                        __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                    >,
                >,
            >::min_size(
                this as *const ContainerOfImplBase<
                    SequenceContainerOfImpl<
                        vector<T, allocator<T>>,
                        InnerDomain,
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
                    InnerDomain,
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
            ) > 0
            {
                <TraversalContext<
                    SequenceContainerOfImpl<
                        vector<T, allocator<T>>,
                        InnerDomain,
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
                > as FailWithBudgetExceeded_3>::fail_with_budget_exceeded(
                    ctx as *mut TraversalContext<
                        SequenceContainerOfImpl<
                            vector<T, allocator<T>>,
                            InnerDomain,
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
                    >,
                );
                {
                    rt::temp!(t, Status);
                    TraversalContext::<
                        SequenceContainerOfImpl<
                            vector<T, allocator<T>>,
                            InnerDomain,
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
                    >::status(
                        t.p(),
                        ctx as *const TraversalContext<
                            SequenceContainerOfImpl<
                                vector<T, allocator<T>>,
                                InnerDomain,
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
                        >,
                    );
                    <StatusOr<vector<T, allocator<T>>>>::construct_from_status(ret, t.live());
                }
                return;
            }
            <StatusOr<vector<T, allocator<T>>>>::construct_from_u(
                ret,
                &mut rt::scoped(vector::<T, allocator<T>>::new()).0,
            );
            return;
        }
        {
            let mut seed = rt::room::<
                optional_2<
                    vector<T, allocator<T>>,
                    __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
                >,
            >();
            DomainBase::<
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    InnerDomain,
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
                vector<T, allocator<T>>,
                vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
            >::maybe_get_random_seed::<(), (), ()>(
                &raw mut seed,
                this as *mut DomainBase<
                    SequenceContainerOfImpl<
                        vector<T, allocator<T>>,
                        InnerDomain,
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
                    vector<T, allocator<T>>,
                    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                >,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<
                vector<T, allocator<T>>,
                __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
            >::to_bool(&raw const seed)
            {
                <StatusOr<vector<T, allocator<T>>>>::construct_from_u(
                    ret,
                    optional_2::<
                        vector<T, allocator<T>>,
                        __optional_move_base<
                            vector<T, allocator<T>>,
                            __optional_destruct_base<vector<T, allocator<T>>>,
                        >,
                    >::deref_mut_6(&raw mut seed),
                );
                return;
            }
        }
        let size = ContainerOfImplBase::<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                InnerDomain,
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
            InnerDomain,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional_2<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >::choose_random_initial_size(
            this as *mut ContainerOfImplBase<
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    InnerDomain,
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
                InnerDomain,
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
            prng,
        );
        rt::scoped!(vector<T, allocator<T>>, val = vector::<T, allocator<T>>::new());
        while vector::<T, allocator<T>>::size(&raw const val) < size {
            let mut elem = rt::room::<StatusOr<T, U>>();
            <DomainBase<InnerDomain, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>> as InitWithTraversalCtx<
                StatusOr<T, U>,
                InitTraversalContext<InnerDomain>,
                (),
            >>::init_with_traversal_ctx(
                &raw mut elem,
                &raw mut (*this).base.inner
                    as *mut DomainBase<InnerDomain, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>,
                prng,
                &mut rt::scoped(InitTraversalContext::<InnerDomain>::new::<
                    SequenceContainerOfImpl<
                        vector<T, allocator<T>>,
                        InnerDomain,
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
                >(ctx))
                .0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !<StatusOr<T, U> as Ok>::ok(&raw const elem) {
                if vector::<T, allocator<T>>::size(&raw const val)
                    >= ContainerOfImplBase::<
                        SequenceContainerOfImpl<
                            vector<T, allocator<T>>,
                            InnerDomain,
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
                        InnerDomain,
                        vector<T, allocator<T>>,
                        ContainerDictionary<vector<T, allocator<T>>>,
                        optional_2<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_move_base<
                                DictionaryEntry<vector<T, allocator<T>>>,
                                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                            >,
                        >,
                    >::min_size(
                        this as *const ContainerOfImplBase<
                            SequenceContainerOfImpl<
                                vector<T, allocator<T>>,
                                InnerDomain,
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
                            InnerDomain,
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
                    )
                {
                    <StatusOr<vector<T, allocator<T>>>>::construct_from_u(ret, &raw mut val);
                    return;
                }
                {
                    rt::temp!(t, Status);
                    <StatusOr<T, U> as statusor::Status>::status(t.p(), &raw mut elem);
                    <StatusOr<vector<T, allocator<T>>>>::construct_from_status(ret, t.live());
                }
                return;
            }
            <vector<T, allocator<T>> as crate::lib::vector::Insert<T>>::insert(
                &raw mut val,
                __wrap_iter::<*const T>::from_ptr(vector::<T, allocator<T>>::end(&raw mut val)),
                <OperatorBase<T> as statusor_internal::Deref<T>>::deref(&raw mut elem as *mut OperatorBase<T>),
            );
        }
        <StatusOr<vector<T, allocator<T>>>>::construct_from_u(ret, &raw mut val);
    }
}

impl<T: Copy, InnerDomain: Copy, U: Copy>
    SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>
{
    #[inline]
    pub unsafe fn init(ret: *mut list::list<U, allocator<U>>, this: *mut Self, prng: BitGenRef)
    where
        optional_2<
            list::list<U, allocator<U>>,
            __optional_move_base<list::list<U, allocator<U>>, __optional_destruct_base<list::list<U, allocator<U>>>>,
        >: rt::Destroy,
        list::list<U, allocator<U>>: rt::Destroy
            + json_parser::ConstructCopy<*const list::list<U, allocator<U>>, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + Insert<U>,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        InnerDomain: aggregate_of_impl::Init<U>,
        DomainBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>,
            vector<T, allocator<T>>,
            list::list<U, allocator<U>>,
        >: WithSeeds<
                vector<T, allocator<T>>,
                SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>,
                (),
                (),
            >,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: Assign,
    {
        {
            let mut seed = rt::room::<
                optional_2<
                    list::list<U, allocator<U>>,
                    __optional_move_base<
                        list::list<U, allocator<U>>,
                        __optional_destruct_base<list::list<U, allocator<U>>>,
                    >,
                >,
            >();
            <DomainBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>,
                vector<T, allocator<T>>,
                list::list<U, allocator<U>>,
            >>::maybe_get_random_seed::<(), (), ()>(
                &raw mut seed,
                this as *mut DomainBase<
                    SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>,
                    vector<T, allocator<T>>,
                    list::list<U, allocator<U>>,
                >,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<
                list::list<U, allocator<U>>,
                __optional_move_base<
                    list::list<U, allocator<U>>,
                    __optional_destruct_base<list::list<U, allocator<U>>>,
                >,
            >::to_bool(&raw const seed)
            {
                <list::list<U, allocator<U>> as json_parser::ConstructCopy<
                    *const list::list<U, allocator<U>>,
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
                >>::construct_copy(
                    ret,
                    optional_2::<
                        list::list<U, allocator<U>>,
                        __optional_move_base<
                            list::list<U, allocator<U>>,
                            __optional_destruct_base<list::list<U, allocator<U>>>,
                        >,
                    >::deref_mut(&raw mut seed),
                );
                return;
            }
        }
        let size = <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>,
            vector<T, allocator<T>>,
            InnerDomain,
            list::list<U, allocator<U>>,
        >>::choose_random_initial_size(
            this as *mut ContainerOfImplBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>,
                vector<T, allocator<T>>,
                InnerDomain,
                list::list<U, allocator<U>>,
            >,
            prng,
        );
        list::list::<U, allocator<U>>::construct(ret);
        let _val = rt::guard(ret);
        while list::list::<U, allocator<U>>::size(ret) < size {
            <list::list<U, allocator<U>> as Insert<U>>::insert(
                ret,
                __list_const_iterator::<U>::from___list_iterator(list::list::<U, allocator<U>>::end(ret)),
                &mut <InnerDomain as aggregate_of_impl::Init<U>>::init(&raw mut (*this).base.inner, prng),
            );
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<list::list<U, allocator<U>>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>,
        >,
    ) where
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        list::list<U, allocator<U>>: rt::Destroy
            + json_parser::ConstructCopy<*const list::list<U, allocator<U>>, 0, (), (), (), (), (), (), (), (), (), (), 0>
            + Insert<U>,
        optional_2<
            list::list<U, allocator<U>>,
            __optional_move_base<list::list<U, allocator<U>>, __optional_destruct_base<list::list<U, allocator<U>>>>,
        >: rt::Destroy,
        InitTraversalContext<InnerDomain>: rt::Destroy,
        StatusOr<U>: rt::Destroy,
        TraversalContext<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>>:
            FailWithBudgetExceeded,
        DomainBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>,
            vector<T, allocator<T>>,
            list::list<U, allocator<U>>,
        >: WithSeeds<
                vector<T, allocator<T>>,
                SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>,
                (),
                (),
            >,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: Assign,
        InnerDomain: aggregate_of_impl::InitWithTraversalCtx<U, (), ()>,
    {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<
                SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>,
            >::status(
                &raw mut status_value,
                ctx as *const TraversalContext<
                    SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>,
                >,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                <StatusOr<list::list<U, allocator<U>>>>::construct_from_status_status(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>>::is_resource_exhausted(ctx as *const TraversalContext<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>>) {
            if <ContainerOfImplBase<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>, vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>>::min_size(this as *const ContainerOfImplBase<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>, vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>) > 0 {
                <TraversalContext<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>> as FailWithBudgetExceeded>::fail_with_budget_exceeded(ctx as *mut TraversalContext<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>>);
                {
                    rt::temp!(t, Status);
                    TraversalContext::<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>>::status(t.p(), ctx as *const TraversalContext<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>>);
                    <StatusOr<list::list<U, allocator<U>>>>::construct_from_status(ret, t.live());
                }
                return;
            }
            {
                rt::temp!(t, list::list<U, allocator<U>>);
                list::list::<U, allocator<U>>::construct(t.p());
                <StatusOr<list::list<U, allocator<U>>>>::construct_from_u_3::<*mut list::list<U, allocator<U>>, list::list<U, allocator<U>>>(ret, t.live());
            }
            return;
        }
        {
            let mut seed = rt::room::<
                optional_2<
                    list::list<U, allocator<U>>,
                    __optional_move_base<
                        list::list<U, allocator<U>>,
                        __optional_destruct_base<list::list<U, allocator<U>>>,
                    >,
                >,
            >();
            <DomainBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>,
                vector<T, allocator<T>>,
                list::list<U, allocator<U>>,
            >>::maybe_get_random_seed::<(), (), ()>(
                &raw mut seed,
                this as *mut DomainBase<
                    SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>,
                    vector<T, allocator<T>>,
                    list::list<U, allocator<U>>,
                >,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<
                list::list<U, allocator<U>>,
                __optional_move_base<
                    list::list<U, allocator<U>>,
                    __optional_destruct_base<list::list<U, allocator<U>>>,
                >,
            >::to_bool(&raw const seed)
            {
                <StatusOr<list::list<U, allocator<U>>>>::construct_from_u_3::<
                    *mut list::list<U, allocator<U>>,
                    list::list<U, allocator<U>>,
                >(
                    ret,
                    optional_2::<
                        list::list<U, allocator<U>>,
                        __optional_move_base<
                            list::list<U, allocator<U>>,
                            __optional_destruct_base<list::list<U, allocator<U>>>,
                        >,
                    >::deref_mut_6(&raw mut seed),
                );
                return;
            }
        }
        let size = <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>,
            vector<T, allocator<T>>,
            InnerDomain,
            list::list<U, allocator<U>>,
        >>::choose_random_initial_size(
            this as *mut ContainerOfImplBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>,
                vector<T, allocator<T>>,
                InnerDomain,
                list::list<U, allocator<U>>,
            >,
            prng,
        );
        rt::object!(val = list::list::<U, allocator<U>>::construct());
        while list::list::<U, allocator<U>>::size(val) < size {
            let mut elem = rt::room::<StatusOr<U>>();
            <InnerDomain as aggregate_of_impl::InitWithTraversalCtx<U, (), ()>>::init_with_traversal_ctx(
                &raw mut elem,
                &raw mut (*this).base.inner,
                prng,
                &mut rt::scoped(InitTraversalContext::<InnerDomain>::new::<
                    SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>,
                >(ctx))
                .0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !<StatusOr<U>>::ok(&raw const elem) {
                if list::list::<U, allocator<U>>::size(val)
                    >= <ContainerOfImplBase<
                        SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>,
                        vector<T, allocator<T>>,
                        InnerDomain,
                        list::list<U, allocator<U>>,
                    >>::min_size(
                        this as *const ContainerOfImplBase<
                            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list::list<U, allocator<U>>>,
                            vector<T, allocator<T>>,
                            InnerDomain,
                            list::list<U, allocator<U>>,
                        >,
                    )
                {
                    <StatusOr<list::list<U, allocator<U>>>>::construct_from_u_3::<
                        *mut list::list<U, allocator<U>>,
                        list::list<U, allocator<U>>,
                    >(ret, val);
                    return;
                }
                {
                    rt::temp!(t, Status);
                    <StatusOr<U>>::status_mut(t.p(), &raw mut elem);
                    <StatusOr<list::list<U, allocator<U>>>>::construct_from_status(ret, t.live());
                }
                return;
            }
            <list::list<U, allocator<U>> as Insert<U>>::insert(
                val,
                __list_const_iterator::<U>::from___list_iterator(list::list::<U, allocator<U>>::end(val)),
                OperatorBase::<U>::deref_mut_2(&raw mut elem as *mut OperatorBase<U>),
            );
        }
        <StatusOr<list::list<U, allocator<U>>>>::construct_from_u_3::<
            *mut list::list<U, allocator<U>>,
            list::list<U, allocator<U>>,
        >(ret, val);
    }

    #[inline]
    pub unsafe fn grow_one(this: *mut Self, val: *mut list::list<U, allocator<U>>, prng: BitGenRef)
    where
        list::list<U, allocator<U>>: Insert<U>,
        InnerDomain: aggregate_of_impl::Init<U>,
    {
        <list::list<U, allocator<U>> as Insert<U>>::insert(
            val,
            __list_const_iterator::<U>::from___list_iterator(choose_position::<
                list::list<U, allocator<U>>,
                __list_iterator<U>,
            >(val, IncludeEnd::Yes, prng)),
            &mut <InnerDomain as aggregate_of_impl::Init<U>>::init(&raw mut (*this).base.inner, prng),
        );
    }
}

impl<T: Copy, InnerDomain: Copy>
    SequenceContainerOfImplBase<
        T,
        InnerDomain,
        T,
        ContainerDictionary<T>,
        optional_2<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn count_number_of_fields_ref<U: Copy>(this: *mut Self, val: *mut T) -> usize
    where
        T: Begin<*mut T, __wrap_iter<*mut U>> + small_vector::End<*mut T, __wrap_iter<*mut U>>,
    {
        let mut total_weight: usize = 0;
        for i in rt::each(
            <T as Begin<*mut T, __wrap_iter<*mut U>>>::begin(val).__i,
            <T as small_vector::End<*mut T, __wrap_iter<*mut U>>>::end(val).__i,
        ) {
            total_weight = total_weight.wrapping_add(DomainBase::<
                InnerDomain,
                U,
                U,
                vector<U, allocator<U>>,
                vector<U, allocator<U>>,
            >::count_number_of_fields(
                &raw mut (*this).base.inner
                    as *mut DomainBase<InnerDomain, U, U, vector<U, allocator<U>>, vector<U, allocator<U>>>,
                i,
            ));
        }
        total_weight
    }

    #[inline]
    pub unsafe fn mutate_selected_field_ref<U: Copy>(
        this: *mut Self,
        val: *mut T,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize
    where
        T: Begin<*mut T, __wrap_iter<*mut U>> + small_vector::End<*mut T, __wrap_iter<*mut U>>,
    {
        let mut field_counter: usize = 0;
        for i in rt::each(
            <T as Begin<*mut T, __wrap_iter<*mut U>>>::begin(val).__i,
            <T as small_vector::End<*mut T, __wrap_iter<*mut U>>>::end(val).__i,
        ) {
            field_counter = field_counter.wrapping_add(DomainBase::<
                InnerDomain,
                U,
                U,
                vector<U, allocator<U>>,
                vector<U, allocator<U>>,
            >::mutate_selected_field(
                &raw mut (*this).base.inner
                    as *mut DomainBase<InnerDomain, U, U, vector<U, allocator<U>>, vector<U, allocator<U>>>,
                i,
                prng,
                metadata,
                only_shrink,
                selected_field_index.wrapping_sub(field_counter),
            ));
            if field_counter >= selected_field_index {
                break;
            }
        }
        field_counter
    }

    #[inline]
    pub unsafe fn mutate_element_ref<U: Copy>(
        this: *mut Self,
        p1: *mut T,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __wrap_iter<*mut U>,
    ) where
        InnerDomain: domain_core::Mutate<U, (), (), (), ()>,
    {
        <InnerDomain as domain_core::Mutate<U, (), (), (), ()>>::mutate(
            &raw mut (*this).base.inner,
            it.deref(),
            prng,
            metadata,
            only_shrink,
        );
    }
}

pub trait Init<T>: Sized {
    unsafe fn init(ret: *mut T, this: *mut Self, prng: BitGenRef);
}

impl Init<basic_string<i8>> for SequenceContainerOfImplBaseI8CharTraits {
    #[inline(always)]
    unsafe fn init(ret: *mut basic_string<i8>, this: *mut Self, prng: BitGenRef) {
        SequenceContainerOfImplBaseI8CharTraits::init_2(ret, this, prng)
    }
}

impl Init<basic_string<i8>> for SequenceContainerOfImplBaseI8Allocator {
    #[inline(always)]
    unsafe fn init(ret: *mut basic_string<i8>, this: *mut Self, prng: BitGenRef) {
        SequenceContainerOfImplBaseI8Allocator::init_2(ret, this, prng)
    }
}

impl<T: Copy> Init<ListCopyableAny> for SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>
where
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
    Domain<T>: domain_core::Init<CopyableAny, (), ()>
        + aggregate_of_impl::FromValue<CopyableAny, OptionalMoveBaseCopyableAny, T, (), (), (), (), ()>
        + aggregate_of_impl::ValidateCorpusValue<CopyableAny, (), (), (), (), ()>,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: Assign,
{
    #[inline(always)]
    unsafe fn init(ret: *mut ListCopyableAny, this: *mut Self, prng: BitGenRef) {
        <SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>>::init_3::<CopyableAny>(
            ret, this, prng,
        )
    }
}

impl Init<ListU8TupleListTupleAllocator> for SequenceContainerOfImplBaseU8InRangeImpl {
    #[inline(always)]
    unsafe fn init(ret: *mut ListU8TupleListTupleAllocator, this: *mut Self, prng: BitGenRef) {
        SequenceContainerOfImplBaseU8InRangeImpl::init_3::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8>(
            ret, this, prng,
        )
    }
}

impl Init<ListTuple> for SequenceContainerOfImplBaseRecursionGroup {
    #[inline(always)]
    unsafe fn init(ret: *mut ListTuple, this: *mut Self, prng: BitGenRef) {
        SequenceContainerOfImplBaseRecursionGroup::init_3::<VariantTupleListTupleVariantTupleListTuple>(ret, this, prng)
    }
}

impl Init<ListVariant> for SequenceContainerOfImplBaseSubType {
    #[inline(always)]
    unsafe fn init(ret: *mut ListVariant, this: *mut Self, prng: BitGenRef) {
        SequenceContainerOfImplBaseSubType::init_3::<TupleBoolElementOfImplCorpusType>(ret, this, prng)
    }
}

impl Init<VectorI32Allocator> for SequenceContainerOfImplBaseI32 {
    #[inline(always)]
    unsafe fn init(ret: *mut VectorI32Allocator, this: *mut Self, prng: BitGenRef) {
        SequenceContainerOfImplBaseI32::init_4(ret, this, prng)
    }
}

impl<T: Copy> Init<vector<T, allocator<T>>>
    for SequenceContainerOfImplBase<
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
where
    optional_2<
        vector<T, allocator<T>>,
        __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
    >: rt::Destroy,
    vector<T, allocator<T>>: rt::Destroy
        + json_parser::ConstructCopy<*const vector<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>
        + crate::lib::vector::Insert<T>,
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
    __split_buffer<vector<T, allocator<T>>>: rt::Destroy,
    ArbitraryImpl<T>: aggregate_of_impl::Init<T>,
    DomainBase<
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
        vector<T, allocator<T>>,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
    >: ReportBadSeedAndExit<vector<T, allocator<T>>>,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: Assign,
{
    #[inline(always)]
    unsafe fn init(ret: *mut vector<T, allocator<T>>, this: *mut Self, prng: BitGenRef) {
        SequenceContainerOfImplBase::<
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
        >::init_4(ret, this, prng)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> Init<list::list<tuple<T>, allocator<tuple<T>>>>
    for SequenceContainerOfImplBase<
        vector<U, allocator<U>>,
        MapImpl<V, W, U, T, vector<U, allocator<U>>>,
        list::list<tuple<T>, allocator<tuple<T>>>,
    >
where
    optional_2<
        list::list<tuple<T>, allocator<tuple<T>>>,
        __optional_move_base<
            list::list<tuple<T>, allocator<tuple<T>>>,
            __optional_destruct_base<list::list<tuple<T>, allocator<tuple<T>>>>,
        >,
    >: rt::Destroy,
    list::list<tuple<T>, allocator<tuple<T>>>: rt::Destroy
        + json_parser::ConstructCopy<
            *const list::list<tuple<T>, allocator<tuple<T>>>,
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
        > + Insert<tuple<T>>,
    vector<vector<U, allocator<U>>, allocator<vector<U, allocator<U>>>>: rt::Destroy,
    __split_buffer<list::list<tuple<T>, allocator<tuple<T>>>>: rt::Destroy,
    MapImpl<V, W, U, T, vector<U, allocator<U>>>:
        aggregate_of_impl::Init<tuple<T>> + aggregate_of_impl::ValidateCorpusValue<tuple<T>, (), (), (), (), ()>,
    ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<U, allocator<U>>,
            MapImpl<V, W, U, T, vector<U, allocator<U>>>,
            list::list<tuple<T>, allocator<tuple<T>>>,
        >,
        vector<U, allocator<U>>,
        MapImpl<V, W, U, T, vector<U, allocator<U>>>,
        list::list<tuple<T>, allocator<tuple<T>>>,
    >: FromValue<list::list<tuple<T>, allocator<tuple<T>>>, vector<U, allocator<U>>>,
    DomainBase<
        SequenceContainerOfImpl<
            vector<U, allocator<U>>,
            MapImpl<V, W, U, T, vector<U, allocator<U>>>,
            list::list<tuple<T>, allocator<tuple<T>>>,
        >,
        vector<U, allocator<U>>,
        list::list<tuple<T>, allocator<tuple<T>>>,
    >: ReportBadSeedAndExit<vector<U, allocator<U>>>,
    __policy_func<
        unsafe fn(*mut vector<vector<U, allocator<U>>, allocator<vector<U, allocator<U>>>>, *const __policy_storage),
    >: Assign,
{
    #[inline(always)]
    unsafe fn init(ret: *mut list::list<tuple<T>, allocator<tuple<T>>>, this: *mut Self, prng: BitGenRef) {
        <SequenceContainerOfImplBase<
            vector<U, allocator<U>>,
            MapImpl<V, W, U, T, vector<U, allocator<U>>>,
            list::list<tuple<T>, allocator<tuple<T>>>,
        >>::init(ret, this, prng)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> Init<list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>>
    for SequenceContainerOfImplBase<
        vector<V, allocator<V>>,
        AggregateOfImpl<V, { RequireCustomCorpusType::Yes as i32 }, W, X, T, U>,
        list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
    >
where
    optional_2<
        list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
        __optional_move_base<
            list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
            __optional_destruct_base<list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>>,
        >,
    >: rt::Destroy,
    list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>: rt::Destroy
        + json_parser::ConstructCopy<
            *const list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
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
        > + Insert<tuple_2<T, U>>,
    vector<vector<V, allocator<V>>, allocator<vector<V, allocator<V>>>>: rt::Destroy,
    __split_buffer<list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>>: rt::Destroy,
    AggregateOfImpl<V, { RequireCustomCorpusType::Yes as i32 }, W, X, T, U>: aggregate_of_impl::Init<tuple_2<T, U>>
        + aggregate_of_impl::ValidateCorpusValue<tuple_2<T, U>, (), (), (), (), ()>,
    ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<V, allocator<V>>,
            AggregateOfImpl<V, { RequireCustomCorpusType::Yes as i32 }, W, X, T, U>,
            list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
        >,
        vector<V, allocator<V>>,
        AggregateOfImpl<V, { RequireCustomCorpusType::Yes as i32 }, W, X, T, U>,
        list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
    >: FromValue<list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>, vector<V, allocator<V>>>,
    DomainBase<
        SequenceContainerOfImpl<
            vector<V, allocator<V>>,
            AggregateOfImpl<V, { RequireCustomCorpusType::Yes as i32 }, W, X, T, U>,
            list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
        >,
        vector<V, allocator<V>>,
        list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
    >: ReportBadSeedAndExit<vector<V, allocator<V>>>,
    __policy_func<
        unsafe fn(*mut vector<vector<V, allocator<V>>, allocator<vector<V, allocator<V>>>>, *const __policy_storage),
    >: Assign,
{
    #[inline(always)]
    unsafe fn init(ret: *mut list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>, this: *mut Self, prng: BitGenRef) {
        <SequenceContainerOfImplBase<
            vector<V, allocator<V>>,
            AggregateOfImpl<V, { RequireCustomCorpusType::Yes as i32 }, W, X, T, U>,
            list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
        >>::init(ret, this, prng)
    }
}

impl Init<ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType> for SequenceContainerOfImplBaseOpKind {
    #[inline(always)]
    unsafe fn init(
        ret: *mut ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
        this: *mut Self,
        prng: BitGenRef,
    ) {
        SequenceContainerOfImplBaseOpKind::init(ret, this, prng)
    }
}

impl Init<ListElementOfImplCorpusTypeAllocator> for SequenceContainerOfImplBaseSyntheticModuleKind {
    #[inline(always)]
    unsafe fn init(ret: *mut ListElementOfImplCorpusTypeAllocator, this: *mut Self, prng: BitGenRef) {
        SequenceContainerOfImplBaseSyntheticModuleKind::init(ret, this, prng)
    }
}

pub trait InitWithTraversalCtx<T, U, V>: Sized {
    unsafe fn init_with_traversal_ctx(ret: *mut T, this: *mut Self, prng: BitGenRef, ctx: *mut U);
}

impl InitWithTraversalCtx<StatusOr<basic_string<i8>>, InitTraversalContext<SequenceContainerOfImplI8ArbitraryImpl>, ()>
    for SequenceContainerOfImplBaseI8CharTraits
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<basic_string<i8>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImplI8ArbitraryImpl>,
    ) {
        SequenceContainerOfImplBaseI8CharTraits::init_with_traversal_ctx_string(ret, this, prng, ctx)
    }
}

impl InitWithTraversalCtx<StatusOr<basic_string<i8>>, InitTraversalContext<SequenceContainerOfImplI8InRangeImpl>, ()>
    for SequenceContainerOfImplBaseI8Allocator
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<basic_string<i8>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImplI8InRangeImpl>,
    ) {
        SequenceContainerOfImplBaseI8Allocator::init_with_traversal_ctx_string(ret, this, prng, ctx)
    }
}

impl<T: Copy>
    InitWithTraversalCtx<
        StatusOr<ListCopyableAny>,
        InitTraversalContext<SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>>,
        (),
    > for SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>
where
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
    InitTraversalContext<Domain<T>>: rt::Destroy,
    TraversalContext<SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>>:
        FailWithBudgetExceeded,
    Domain<T>: aggregate_of_impl::FromValue<CopyableAny, OptionalMoveBaseCopyableAny, T, (), (), (), (), ()>
        + aggregate_of_impl::ValidateCorpusValue<CopyableAny, (), (), (), (), ()>
        + aggregate_of_impl::InitWithTraversalCtx<CopyableAny, (), ()>,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: Assign,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<ListCopyableAny>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>>,
    ) {
        <SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>>::init_with_traversal_ctx(
            ret, this, prng, ctx,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    InitWithTraversalCtx<
        StatusOr<list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>>,
        InitTraversalContext<
            SequenceContainerOfImpl<
                vector<V, allocator<V>>,
                AggregateOfImpl<V, { RequireCustomCorpusType::Yes as i32 }, W, X, T, U>,
                list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
            >,
        >,
        (),
    >
    for SequenceContainerOfImplBase<
        vector<V, allocator<V>>,
        AggregateOfImpl<V, { RequireCustomCorpusType::Yes as i32 }, W, X, T, U>,
        list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
    >
where
    vector<vector<V, allocator<V>>, allocator<vector<V, allocator<V>>>>: rt::Destroy,
    list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>: rt::Destroy
        + json_parser::ConstructCopy<
            *const list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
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
        > + Insert<tuple_2<T, U>>,
    optional_2<
        list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
        __optional_move_base<
            list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
            __optional_destruct_base<list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>>,
        >,
    >: rt::Destroy,
    InitTraversalContext<AggregateOfImpl<V, { RequireCustomCorpusType::Yes as i32 }, W, X, T, U>>: rt::Destroy,
    StatusOr<tuple_2<T, U>>: rt::Destroy,
    __split_buffer<list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>>: rt::Destroy,
    TraversalContext<
        SequenceContainerOfImpl<
            vector<V, allocator<V>>,
            AggregateOfImpl<V, { RequireCustomCorpusType::Yes as i32 }, W, X, T, U>,
            list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
        >,
    >: FailWithBudgetExceeded,
    ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<V, allocator<V>>,
            AggregateOfImpl<V, { RequireCustomCorpusType::Yes as i32 }, W, X, T, U>,
            list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
        >,
        vector<V, allocator<V>>,
        AggregateOfImpl<V, { RequireCustomCorpusType::Yes as i32 }, W, X, T, U>,
        list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
    >: FromValue<list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>, vector<V, allocator<V>>>,
    DomainBase<
        SequenceContainerOfImpl<
            vector<V, allocator<V>>,
            AggregateOfImpl<V, { RequireCustomCorpusType::Yes as i32 }, W, X, T, U>,
            list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
        >,
        vector<V, allocator<V>>,
        list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
    >: ReportBadSeedAndExit<vector<V, allocator<V>>>,
    AggregateOfImpl<V, { RequireCustomCorpusType::Yes as i32 }, W, X, T, U>: aggregate_of_impl::ValidateCorpusValue<tuple_2<T, U>, (), (), (), (), ()>
        + aggregate_of_impl::InitWithTraversalCtx<tuple_2<T, U>, (), ()>,
    __policy_func<
        unsafe fn(*mut vector<vector<V, allocator<V>>, allocator<vector<V, allocator<V>>>>, *const __policy_storage),
    >: Assign,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<
            SequenceContainerOfImpl<
                vector<V, allocator<V>>,
                AggregateOfImpl<V, { RequireCustomCorpusType::Yes as i32 }, W, X, T, U>,
                list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
            >,
        >,
    ) {
        <SequenceContainerOfImplBase<
            vector<V, allocator<V>>,
            AggregateOfImpl<V, { RequireCustomCorpusType::Yes as i32 }, W, X, T, U>,
            list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
        >>::init_with_traversal_ctx(ret, this, prng, ctx)
    }
}

impl
    InitWithTraversalCtx<
        StatusOr<ListU8TupleListTupleAllocator>,
        InitTraversalContext<SequenceContainerOfImplSourceModuleSpec>,
        (),
    > for SequenceContainerOfImplBaseU8InRangeImpl
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<ListU8TupleListTupleAllocator>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImplSourceModuleSpec>,
    ) {
        SequenceContainerOfImplBaseU8InRangeImpl::init_with_traversal_ctx(ret, this, prng, ctx)
    }
}

impl
    InitWithTraversalCtx<
        StatusOr<ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType>,
        InitTraversalContext<SequenceContainerOfImplStmtSpec>,
        (),
    > for SequenceContainerOfImplBaseOpKind
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImplStmtSpec>,
    ) {
        SequenceContainerOfImplBaseOpKind::init_with_traversal_ctx(ret, this, prng, ctx)
    }
}

impl InitWithTraversalCtx<StatusOr<VectorI32Allocator>, InitTraversalContext<SequenceContainerOfImplI32>, ()>
    for SequenceContainerOfImplBaseI32
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<VectorI32Allocator>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImplI32>,
    ) {
        SequenceContainerOfImplBaseI32::init_with_traversal_ctx_vector_sequence_container_of_impl_init_traversal_context::<
            StatusOrData<i32>,
        >(ret, this, prng, ctx)
    }
}

impl<T: Copy, U: Copy>
    InitWithTraversalCtx<
        StatusOr<vector<T, allocator<T>>>,
        InitTraversalContext<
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
        >,
        U,
    >
    for SequenceContainerOfImplBase<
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
where
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
    __split_buffer<vector<T, allocator<T>>>: rt::Destroy,
    optional_2<
        vector<T, allocator<T>>,
        __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
    >: rt::Destroy,
    vector<T, allocator<T>>: rt::Destroy
        + json_parser::ConstructCopy<*const vector<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>
        + crate::lib::vector::Insert<T>,
    InitTraversalContext<ArbitraryImpl<T>>: rt::Destroy,
    StatusOr<T, U>: rt::Destroy + Ok + statusor::Status,
    TraversalContext<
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
    >: FailWithBudgetExceeded_3,
    DomainBase<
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
        vector<T, allocator<T>>,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
    >: ReportBadSeedAndExit<vector<T, allocator<T>>>,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: Assign,
    DomainBase<ArbitraryImpl<T>, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>:
        InitWithTraversalCtx<StatusOr<T, U>, InitTraversalContext<ArbitraryImpl<T>>, ()>,
    OperatorBase<T>: statusor_internal::Deref<T>,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<vector<T, allocator<T>>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<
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
        >,
    ) {
        SequenceContainerOfImplBase::<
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
        >::init_with_traversal_ctx_vector_sequence_container_of_impl_init_traversal_context::<U>(
            ret, this, prng, ctx
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    InitWithTraversalCtx<
        StatusOr<list::list<tuple<T>, allocator<tuple<T>>>>,
        InitTraversalContext<
            SequenceContainerOfImpl<
                vector<U, allocator<U>>,
                MapImpl<V, W, U, T, vector<U, allocator<U>>>,
                list::list<tuple<T>, allocator<tuple<T>>>,
            >,
        >,
        X,
    >
    for SequenceContainerOfImplBase<
        vector<U, allocator<U>>,
        MapImpl<V, W, U, T, vector<U, allocator<U>>>,
        list::list<tuple<T>, allocator<tuple<T>>>,
    >
where
    vector<vector<U, allocator<U>>, allocator<vector<U, allocator<U>>>>: rt::Destroy,
    list::list<tuple<T>, allocator<tuple<T>>>: rt::Destroy
        + json_parser::ConstructCopy<
            *const list::list<tuple<T>, allocator<tuple<T>>>,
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
        > + Insert<tuple<T>>,
    optional_2<
        list::list<tuple<T>, allocator<tuple<T>>>,
        __optional_move_base<
            list::list<tuple<T>, allocator<tuple<T>>>,
            __optional_destruct_base<list::list<tuple<T>, allocator<tuple<T>>>>,
        >,
    >: rt::Destroy,
    InitTraversalContext<MapImpl<V, W, U, T, vector<U, allocator<U>>>>: rt::Destroy,
    StatusOr<tuple<T>, X>: rt::Destroy + Ok + statusor::Status,
    __split_buffer<list::list<tuple<T>, allocator<tuple<T>>>>: rt::Destroy,
    TraversalContext<
        SequenceContainerOfImpl<
            vector<U, allocator<U>>,
            MapImpl<V, W, U, T, vector<U, allocator<U>>>,
            list::list<tuple<T>, allocator<tuple<T>>>,
        >,
    >: FailWithBudgetExceeded_2,
    ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<U, allocator<U>>,
            MapImpl<V, W, U, T, vector<U, allocator<U>>>,
            list::list<tuple<T>, allocator<tuple<T>>>,
        >,
        vector<U, allocator<U>>,
        MapImpl<V, W, U, T, vector<U, allocator<U>>>,
        list::list<tuple<T>, allocator<tuple<T>>>,
    >: FromValue<list::list<tuple<T>, allocator<tuple<T>>>, vector<U, allocator<U>>>,
    DomainBase<
        SequenceContainerOfImpl<
            vector<U, allocator<U>>,
            MapImpl<V, W, U, T, vector<U, allocator<U>>>,
            list::list<tuple<T>, allocator<tuple<T>>>,
        >,
        vector<U, allocator<U>>,
        list::list<tuple<T>, allocator<tuple<T>>>,
    >: ReportBadSeedAndExit<vector<U, allocator<U>>>,
    MapImpl<V, W, U, T, vector<U, allocator<U>>>: aggregate_of_impl::ValidateCorpusValue<tuple<T>, (), (), (), (), ()>,
    __policy_func<
        unsafe fn(*mut vector<vector<U, allocator<U>>, allocator<vector<U, allocator<U>>>>, *const __policy_storage),
    >: Assign,
    DomainBase<
        MapImpl<V, W, U, T, vector<U, allocator<U>>>,
        U,
        tuple<T>,
        vector<tuple<T>, allocator<tuple<T>>>,
        vector<U, allocator<U>>,
    >: InitWithTraversalCtx<
            StatusOr<tuple<T>, X>,
            InitTraversalContext<MapImpl<V, W, U, T, vector<U, allocator<U>>>>,
            (),
        >,
    OperatorBase<tuple<T>>: statusor_internal::Deref<tuple<T>>,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<list::list<tuple<T>, allocator<tuple<T>>>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<
            SequenceContainerOfImpl<
                vector<U, allocator<U>>,
                MapImpl<V, W, U, T, vector<U, allocator<U>>>,
                list::list<tuple<T>, allocator<tuple<T>>>,
            >,
        >,
    ) {
        <SequenceContainerOfImplBase<
            vector<U, allocator<U>>,
            MapImpl<V, W, U, T, vector<U, allocator<U>>>,
            list::list<tuple<T>, allocator<tuple<T>>>,
        >>::init_with_traversal_ctx_vector_sequence_container_of_impl_init_traversal_context_2::<
            StatusOr<tuple<T>, X>,
            tuple<T>,
            vector<tuple<T>, allocator<tuple<T>>>,
        >(ret, this, prng, ctx)
    }
}

impl
    InitWithTraversalCtx<
        StatusOr<ListElementOfImplCorpusTypeAllocator>,
        InitTraversalContext<SequenceContainerOfImplSyntheticModuleKind>,
        (),
    > for SequenceContainerOfImplBaseSyntheticModuleKind
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<ListElementOfImplCorpusTypeAllocator>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImplSyntheticModuleKind>,
    ) {
        SequenceContainerOfImplBaseSyntheticModuleKind::init_with_traversal_ctx_vector_sequence_container_of_impl_init_traversal_context_2::<StatusOr<usize>, ElementOfImplCorpusType, VectorElementOfImplCorpusTypeAllocator>(ret, this, prng, ctx)
    }
}

impl InitWithTraversalCtx<StatusOr<ListTuple>, InitTraversalContext<SequenceContainerOfImplRecursionGroup>, ()>
    for SequenceContainerOfImplBaseRecursionGroup
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<ListTuple>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImplRecursionGroup>,
    ) {
        SequenceContainerOfImplBaseRecursionGroup::init_with_traversal_ctx_vector_sequence_container_of_impl_init_traversal_context_2::<StatusOrList, VariantTupleListTupleVariantTupleListTuple, VectorTupleVariantTupleListTupleVariantAllocatorList>(ret, this, prng, ctx)
    }
}

impl
    InitWithTraversalCtx<
        StatusOr<ListVariant>,
        InitTraversalContext<SequenceContainerOfImplConstructorOfClosureSubType>,
        (),
    > for SequenceContainerOfImplBaseSubType
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<ListVariant>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<SequenceContainerOfImplConstructorOfClosureSubType>,
    ) {
        SequenceContainerOfImplBaseSubType::init_with_traversal_ctx_sub_type(ret, this, prng, ctx)
    }
}

pub trait GrowOne<T>: Sized {
    unsafe fn grow_one(this: *mut Self, val: *mut T, prng: BitGenRef);
}

impl<T: Copy> GrowOne<ListCopyableAny>
    for SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>
where
    Domain<T>: domain_core::Init<CopyableAny, (), ()>,
{
    #[inline(always)]
    unsafe fn grow_one(this: *mut Self, val: *mut ListCopyableAny, prng: BitGenRef) {
        <SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>>::grow_one_2::<CopyableAny>(
            this, val, prng,
        )
    }
}

impl GrowOne<ListU8TupleListTupleAllocator> for SequenceContainerOfImplBaseU8InRangeImpl {
    #[inline(always)]
    unsafe fn grow_one(this: *mut Self, val: *mut ListU8TupleListTupleAllocator, prng: BitGenRef) {
        SequenceContainerOfImplBaseU8InRangeImpl::grow_one_2::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8>(
            this, val, prng,
        )
    }
}

impl GrowOne<ListTuple> for SequenceContainerOfImplBaseRecursionGroup {
    #[inline(always)]
    unsafe fn grow_one(this: *mut Self, val: *mut ListTuple, prng: BitGenRef) {
        SequenceContainerOfImplBaseRecursionGroup::grow_one_2::<VariantTupleListTupleVariantTupleListTuple>(
            this, val, prng,
        )
    }
}

impl GrowOne<ListVariant> for SequenceContainerOfImplBaseSubType {
    #[inline(always)]
    unsafe fn grow_one(this: *mut Self, val: *mut ListVariant, prng: BitGenRef) {
        SequenceContainerOfImplBaseSubType::grow_one_2::<TupleBoolElementOfImplCorpusType>(this, val, prng)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> GrowOne<list::list<tuple<T>, allocator<tuple<T>>>>
    for SequenceContainerOfImplBase<
        vector<U, allocator<U>>,
        MapImpl<V, W, U, T, vector<U, allocator<U>>>,
        list::list<tuple<T>, allocator<tuple<T>>>,
    >
where
    list::list<tuple<T>, allocator<tuple<T>>>: Insert<tuple<T>>,
    MapImpl<V, W, U, T, vector<U, allocator<U>>>: aggregate_of_impl::Init<tuple<T>>,
{
    #[inline(always)]
    unsafe fn grow_one(this: *mut Self, val: *mut list::list<tuple<T>, allocator<tuple<T>>>, prng: BitGenRef) {
        <SequenceContainerOfImplBase<
            vector<U, allocator<U>>,
            MapImpl<V, W, U, T, vector<U, allocator<U>>>,
            list::list<tuple<T>, allocator<tuple<T>>>,
        >>::grow_one(this, val, prng)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> GrowOne<list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>>
    for SequenceContainerOfImplBase<
        vector<V, allocator<V>>,
        AggregateOfImpl<V, { RequireCustomCorpusType::Yes as i32 }, W, X, T, U>,
        list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
    >
where
    list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>: Insert<tuple_2<T, U>>,
    AggregateOfImpl<V, { RequireCustomCorpusType::Yes as i32 }, W, X, T, U>: aggregate_of_impl::Init<tuple_2<T, U>>,
{
    #[inline(always)]
    unsafe fn grow_one(
        this: *mut Self,
        val: *mut list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
        prng: BitGenRef,
    ) {
        <SequenceContainerOfImplBase<
            vector<V, allocator<V>>,
            AggregateOfImpl<V, { RequireCustomCorpusType::Yes as i32 }, W, X, T, U>,
            list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
        >>::grow_one(this, val, prng)
    }
}

impl GrowOne<ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType> for SequenceContainerOfImplBaseOpKind {
    #[inline(always)]
    unsafe fn grow_one(
        this: *mut Self,
        val: *mut ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
        prng: BitGenRef,
    ) {
        SequenceContainerOfImplBaseOpKind::grow_one(this, val, prng)
    }
}

impl GrowOne<ListElementOfImplCorpusTypeAllocator> for SequenceContainerOfImplBaseSyntheticModuleKind {
    #[inline(always)]
    unsafe fn grow_one(this: *mut Self, val: *mut ListElementOfImplCorpusTypeAllocator, prng: BitGenRef) {
        SequenceContainerOfImplBaseSyntheticModuleKind::grow_one(this, val, prng)
    }
}

pub trait MutateElement<T, U>: Sized {
    unsafe fn mutate_element(
        this: *mut Self,
        p1: *mut T,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<U>,
    );
}

impl MutateElement<ListCopyableAny, CopyableAny> for SequenceContainerOfImplBaseValue {
    #[inline(always)]
    unsafe fn mutate_element(
        this: *mut Self,
        p1: *mut ListCopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<CopyableAny>,
    ) {
        SequenceContainerOfImplBaseValue::mutate_element::<CopyableAny, (), ()>(
            this,
            p1,
            prng,
            metadata,
            only_shrink,
            it,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> MutateElement<list::list<tuple<T>, allocator<tuple<T>>>, tuple<T>>
    for SequenceContainerOfImplBase<
        vector<U, allocator<U>>,
        MapImpl<V, W, U, T, vector<U, allocator<U>>>,
        list::list<tuple<T>, allocator<tuple<T>>>,
    >
where
    MapImplMutateClosure<V, W, U, T, vector<U, allocator<U>>>: ApplyIndex_4,
{
    #[inline(always)]
    unsafe fn mutate_element(
        this: *mut Self,
        p1: *mut list::list<tuple<T>, allocator<tuple<T>>>,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<tuple<T>>,
    ) {
        <SequenceContainerOfImplBase<
            vector<U, allocator<U>>,
            MapImpl<V, W, U, T, vector<U, allocator<U>>>,
            list::list<tuple<T>, allocator<tuple<T>>>,
        >>::mutate_element::<tuple<T>, (), ()>(this, p1, prng, metadata, only_shrink, it)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    MutateElement<list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>, tuple_2<T, U>>
    for SequenceContainerOfImplBase<
        vector<V, allocator<V>>,
        AggregateOfImpl<V, { RequireCustomCorpusType::Yes as i32 }, W, X, T, U>,
        list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
    >
where
    SwitchClosure<2, AggregateOfImplMutateClosure<V, { RequireCustomCorpusType::Yes as i32 }, W, X, T, U>>:
        aggregate_of_impl::Call<
                *const Option<
                    unsafe fn(
                        *mut AggregateOfImplMutateClosure<V, { RequireCustomCorpusType::Yes as i32 }, W, X, T, U>,
                    ),
                >,
                (),
                (),
            >,
{
    #[inline(always)]
    unsafe fn mutate_element(
        this: *mut Self,
        p1: *mut list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<tuple_2<T, U>>,
    ) {
        <SequenceContainerOfImplBase<
            vector<V, allocator<V>>,
            AggregateOfImpl<V, { RequireCustomCorpusType::Yes as i32 }, W, X, T, U>,
            list::list<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
        >>::mutate_element::<tuple_2<T, U>, (), ()>(this, p1, prng, metadata, only_shrink, it)
    }
}

impl MutateElement<ListU8TupleListTupleAllocator, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8>
    for SequenceContainerOfImplBaseU8InRangeImpl
{
    #[inline(always)]
    unsafe fn mutate_element(
        this: *mut Self,
        p1: *mut ListU8TupleListTupleAllocator,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8>,
    ) {
        SequenceContainerOfImplBaseU8InRangeImpl::mutate_element::<
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
            (),
            (),
        >(this, p1, prng, metadata, only_shrink, it)
    }
}

impl
    MutateElement<
        ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
        TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
    > for SequenceContainerOfImplBaseOpKind
{
    #[inline(always)]
    unsafe fn mutate_element(
        this: *mut Self,
        p1: *mut ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2>,
    ) {
        SequenceContainerOfImplBaseOpKind::mutate_element::<
            TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
            ElementOfImplCorpusType,
            u8,
        >(this, p1, prng, metadata, only_shrink, it)
    }
}

impl MutateElement<ListElementOfImplCorpusTypeAllocator, ElementOfImplCorpusType>
    for SequenceContainerOfImplBaseSyntheticModuleKind
{
    #[inline(always)]
    unsafe fn mutate_element(
        this: *mut Self,
        p1: *mut ListElementOfImplCorpusTypeAllocator,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<ElementOfImplCorpusType>,
    ) {
        SequenceContainerOfImplBaseSyntheticModuleKind::mutate_element::<ElementOfImplCorpusType, (), ()>(
            this,
            p1,
            prng,
            metadata,
            only_shrink,
            it,
        )
    }
}

impl MutateElement<ListTuple, VariantTupleListTupleVariantTupleListTuple>
    for SequenceContainerOfImplBaseRecursionGroup
{
    #[inline(always)]
    unsafe fn mutate_element(
        this: *mut Self,
        p1: *mut ListTuple,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<VariantTupleListTupleVariantTupleListTuple>,
    ) {
        SequenceContainerOfImplBaseRecursionGroup::mutate_element::<VariantTupleListTupleVariantTupleListTuple, (), ()>(
            this,
            p1,
            prng,
            metadata,
            only_shrink,
            it,
        )
    }
}

impl MutateElement<ListVariant, TupleBoolElementOfImplCorpusType> for SequenceContainerOfImplBaseSubType {
    #[inline(always)]
    unsafe fn mutate_element(
        this: *mut Self,
        p1: *mut ListVariant,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<TupleBoolElementOfImplCorpusType>,
    ) {
        SequenceContainerOfImplBaseSubType::mutate_element::<TupleBoolElementOfImplCorpusType, (), ()>(
            this,
            p1,
            prng,
            metadata,
            only_shrink,
            it,
        )
    }
}

impl MutateElement<ListCopyableAny, CopyableAny> for SequenceContainerOfImplBaseFuzzBinopOp {
    #[inline(always)]
    unsafe fn mutate_element(
        this: *mut Self,
        p1: *mut ListCopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<CopyableAny>,
    ) {
        SequenceContainerOfImplBaseFuzzBinopOp::mutate_element_copyable_any::<MapImplArbitraryBinopStructureClosure>(
            this,
            p1,
            prng,
            metadata,
            only_shrink,
            it,
        )
    }
}

impl MutateElement<ListCopyableAny, CopyableAny> for SequenceContainerOfImplBaseModule {
    #[inline(always)]
    unsafe fn mutate_element(
        this: *mut Self,
        p1: *mut ListCopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<CopyableAny>,
    ) {
        SequenceContainerOfImplBaseModule::mutate_element_copyable_any::<AggregateOfImplRecursionGroup>(
            this,
            p1,
            prng,
            metadata,
            only_shrink,
            it,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImpl<T, InnerDomain, U, V = bool, W = optional<V>> {
    pub base: SequenceContainerOfImplBase<T, InnerDomain, U, V, W>,
}

pub type SequenceContainerOfImplI8ArbitraryImpl = SequenceContainerOfImpl<
    basic_string<i8>,
    ArbitraryImpl<i8>,
    basic_string<i8>,
    ContainerDictionary<basic_string<i8>>,
    OptionalStringDictionaryEntry,
>;

impl SequenceContainerOfImplI8ArbitraryImpl {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SequenceContainerOfImplBaseI8CharTraits::construct(this as *mut SequenceContainerOfImplBaseI8CharTraits);
    }
}

impl<T: Copy, InnerDomain: Copy, U: Copy, V: Copy, W: Copy> SequenceContainerOfImpl<T, InnerDomain, U, V, W> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        ContainerOfImplBase<Self, T, InnerDomain, U, V, W>: ConstructCopy,
    {
        SequenceContainerOfImplBase::<T, InnerDomain, U, V, W>::construct_copy(
            this as *mut SequenceContainerOfImplBase<T, InnerDomain, U, V, W>,
            p1 as *const SequenceContainerOfImplBase<T, InnerDomain, U, V, W>,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self)
    where
        ContainerOfImplBase<Self, T, InnerDomain, U, V, W>: ConstructMove,
    {
        SequenceContainerOfImplBase::<T, InnerDomain, U, V, W>::construct_move(
            this as *mut SequenceContainerOfImplBase<T, InnerDomain, U, V, W>,
            p1 as *mut SequenceContainerOfImplBase<T, InnerDomain, U, V, W>,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        ContainerOfImplBase<Self, T, InnerDomain, U, V, W>: Destroy,
    {
        SequenceContainerOfImplBase::<T, InnerDomain, U, V, W>::destroy(
            this as *mut SequenceContainerOfImplBase<T, InnerDomain, U, V, W>,
        );
    }

    #[inline]
    pub unsafe fn construct_with_(this: *mut Self, p1: *mut InnerDomain)
    where
        InnerDomain:
            rt::Destroy + json_parser::ConstructCopy<*mut InnerDomain, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        ContainerOfImplBase<Self, T, InnerDomain, U, V, W>: Construct<InnerDomain>,
    {
        SequenceContainerOfImplBase::<T, InnerDomain, U, V, W>::construct_with_inner(
            this as *mut SequenceContainerOfImplBase<T, InnerDomain, U, V, W>,
            p1,
        );
    }
}

pub type SequenceContainerOfImplI8InRangeImpl = SequenceContainerOfImpl<
    basic_string<i8>,
    InRangeImpl<i8>,
    basic_string<i8>,
    ContainerDictionary<basic_string<i8>>,
    OptionalStringDictionaryEntry,
>;

pub type SequenceContainerOfImplValue =
    SequenceContainerOfImpl<VectorValueAllocator, Domain<value::Value>, ListCopyableAny>;

impl<T: Copy> SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny> {
    #[inline]
    pub unsafe fn construct_move_vector_sequence_container_of_impl_move(this: *mut Self, p1: *mut Self)
    where
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: NewMove,
        Domain<T>: json_parser::ConstructCopy<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>>::construct_move_vector_sequence_container_of_impl_sequence_container_of_impl_base_move(this as *mut SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>, p1 as *mut SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>);
    }

    #[inline]
    pub unsafe fn construct_with_domain(this: *mut Self, p1: *mut Domain<T>)
    where
        DomainModel<Self, vector<T, allocator<T>>>: rt::Destroy + domain_type_erasure::Construct<Self>,
        Domain<T>:
            rt::Destroy + json_parser::ConstructCopy<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: New,
    {
        <SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>>::construct_with_inner_domain(
            this as *mut SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>,
            p1,
        );
    }
}

impl<T: Copy, InnerDomain: Copy, U: Copy> SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: functional::Destroy,
        InnerDomain: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
        U: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        <SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomain, U>>::destroy_2(
            this as *mut SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomain, U>,
        );
    }
}

pub type SequenceContainerOfImplI32 = SequenceContainerOfImpl<
    VectorI32Allocator,
    InRangeImpl<i32>,
    VectorI32Allocator,
    ContainerDictionary<VectorI32Allocator>,
    OptionalI32VectorDictionaryEntry,
>;

pub type SequenceContainerOfImplU8 = SequenceContainerOfImpl<
    VectorWasmType,
    ArbitraryImpl<u8>,
    VectorWasmType,
    ContainerDictionary<VectorWasmType>,
    OptionalU8VectorDictionaryEntry,
>;

impl<T: Copy, InnerDomain: Copy, U: Copy, V: Copy, W: Copy>
    SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U, V, W>
{
    #[inline]
    pub unsafe fn construct_with__2(this: *mut Self, p1: *mut InnerDomain)
    where
        InnerDomain: rt::Destroy + modules_fuzztest::New<*mut InnerDomain, false, (), (), (), false>,
        ContainerOfImplBase<Self, vector<T, allocator<T>>, InnerDomain, U, V, W>: Construct_2<InnerDomain>,
    {
        SequenceContainerOfImplBase::<vector<T, allocator<T>>, InnerDomain, U, V, W>::construct_with_inner_2(
            this as *mut SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomain, U, V, W>,
            p1,
        );
    }
}

pub type SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl =
    SequenceContainerOfImpl<VectorWasmType, MapImplI8, ListI8TupleAllocator>;

pub type SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl =
    SequenceContainerOfImpl<VectorWasmType, MapImplI8InRangeImpl, ListI8VariantTupleAllocator>;

pub type SequenceContainerOfImplU16 = SequenceContainerOfImpl<
    VectorU16Allocator,
    ArbitraryImpl<u16>,
    VectorU16Allocator,
    ContainerDictionary<VectorU16Allocator>,
    OptionalU16VectorDictionaryEntry,
>;

pub type SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl =
    SequenceContainerOfImpl<VectorU16Allocator, MapImplI8_2, ListI8TupleAllocator>;

pub type SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl =
    SequenceContainerOfImpl<VectorU16Allocator, MapImplI8InRangeImpl_2, ListI8VariantTupleAllocator>;

pub type SequenceContainerOfImplDriverActionSpec = SequenceContainerOfImpl<
    VectorDriverActionSpecAllocator,
    AggregateOfImplDriverActionKind,
    ListElementOfImplCorpusTypeTupleAllocatorU8,
>;

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    SequenceContainerOfImpl<
        vector<T, allocator<T>>,
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
        list::list<tuple_2<W, X>, allocator<tuple_2<W, X>>>,
    >
{
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: functional::Destroy,
        V: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
        U: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    {
        <SequenceContainerOfImplBase<
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list::list<tuple_2<W, X>, allocator<tuple_2<W, X>>>,
        >>::destroy_3(
            this as *mut SequenceContainerOfImplBase<
                vector<T, allocator<T>>,
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                list::list<tuple_2<W, X>, allocator<tuple_2<W, X>>>,
            >,
        );
    }
}

pub type SequenceContainerOfImplEdgeSpec =
    SequenceContainerOfImpl<VectorEdgeSpecAllocator, AggregateOfImplU8ArbitraryImpl, ListU8TupleAllocator>;

pub type SequenceContainerOfImplSourceModuleSpec =
    SequenceContainerOfImpl<VectorSourceModuleSpecAllocator, AggregateOfImplEdgeSpec, ListU8TupleListTupleAllocator>;

pub type SequenceContainerOfImplStmtSpec = SequenceContainerOfImpl<
    VectorStmtSpecAllocator,
    AggregateOfImplWrapperKind,
    ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
>;

pub type SequenceContainerOfImplSyntheticModuleKind = SequenceContainerOfImpl<
    VectorSyntheticModuleKindAllocator,
    ElementOfImpl<SyntheticModuleKind>,
    ListElementOfImplCorpusTypeAllocator,
>;

impl SequenceContainerOfImplSyntheticModuleKind {
    #[inline]
    pub unsafe fn construct_move_synthetic_module_kind(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplBaseSyntheticModuleKind::construct_move_synthetic_module_kind(
            this as *mut SequenceContainerOfImplBaseSyntheticModuleKind,
            p1 as *mut SequenceContainerOfImplBaseSyntheticModuleKind,
        );
    }
}

pub type SequenceContainerOfImplFuzzBinopOp =
    SequenceContainerOfImpl<VectorFuzzBinopOpAllocator, Domain<FuzzBinopOp>, ListCopyableAny>;

impl SequenceContainerOfImplFuzzBinopOp {
    #[inline]
    pub unsafe fn destroy_fuzz_binop_op(this: *mut Self) {
        SequenceContainerOfImplBaseFuzzBinopOp::destroy_fuzz_binop_op(
            this as *mut SequenceContainerOfImplBaseFuzzBinopOp,
        );
    }
}

pub type SequenceContainerOfImplFieldType = SequenceContainerOfImpl<
    VectorFieldTypeAllocator,
    AggregateOfImplConstructorOfClosure,
    ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
>;

pub type SequenceContainerOfImplModule =
    SequenceContainerOfImpl<VectorModuleAllocator, Domain<Module>, ListCopyableAny>;

pub type SequenceContainerOfImplRecursionGroup =
    SequenceContainerOfImpl<VectorRecursionGroupAllocator, OneOfImplRecursionGroup, ListTuple>;

pub type SequenceContainerOfImplConstructorOfClosureSubType =
    SequenceContainerOfImpl<VectorSubTypeAllocator, MapImplU32, ListVariant>;

impl SequenceContainerOfImplConstructorOfClosureSubType {
    #[inline]
    pub unsafe fn destroy_sub_type(this: *mut Self) {
        SequenceContainerOfImplBaseSubType::destroy_sub_type(this as *mut SequenceContainerOfImplBaseSubType);
    }
}

pub type SequenceContainerOfImplConstructorOfClosureValType = SequenceContainerOfImpl<
    VectorValTypeAllocator,
    MapImplNumTypeVariant,
    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
>;

impl<T: Copy, InnerDomain: Copy, U: Copy, V: Copy, W: Copy>
    json_parser::ConstructCopy<
        *const SequenceContainerOfImpl<T, InnerDomain, U, V, W>,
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
    > for SequenceContainerOfImpl<T, InnerDomain, U, V, W>
where
    ContainerOfImplBase<Self, T, InnerDomain, U, V, W>: ConstructCopy,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        SequenceContainerOfImpl::<T, InnerDomain, U, V, W>::construct_copy(this, p1)
    }
}

impl<T: Copy, U: Copy>
    json_parser::ConstructCopy<
        *mut SequenceContainerOfImpl<
            T,
            ArbitraryImpl<U>,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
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
        0,
    >
    for SequenceContainerOfImpl<
        T,
        ArbitraryImpl<U>,
        T,
        ContainerDictionary<T>,
        optional_2<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: NewMove,
    optional_2<
        DictionaryEntry<T>,
        __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
    >: json_parser::ConstructCopy<
            *mut optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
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
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImpl::<
            T,
            ArbitraryImpl<U>,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >::construct_move(this, p1)
    }
}

impl<T: Copy, U: Copy>
    json_parser::ConstructCopy<
        *mut SequenceContainerOfImpl<
            T,
            InRangeImpl<U>,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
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
        0,
    >
    for SequenceContainerOfImpl<
        T,
        InRangeImpl<U>,
        T,
        ContainerDictionary<T>,
        optional_2<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >,
    >
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: NewMove,
    optional_2<
        DictionaryEntry<T>,
        __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
    >: json_parser::ConstructCopy<
            *mut optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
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
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImpl::<
            T,
            InRangeImpl<U>,
            T,
            ContainerDictionary<T>,
            optional_2<
                DictionaryEntry<T>,
                __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
            >,
        >::construct_move(this, p1)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    json_parser::ConstructCopy<
        *mut SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, vector<T, allocator<T>>>,
            list::list<tuple<W>, allocator<tuple<W>>>,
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
    >
    for SequenceContainerOfImpl<
        vector<T, allocator<T>>,
        MapImpl<U, V, T, W, vector<T, allocator<T>>>,
        list::list<tuple<W>, allocator<tuple<W>>>,
    >
where
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: NewMove,
    MapImpl<U, V, T, W, vector<T, allocator<T>>>: json_parser::ConstructCopy<
            *mut MapImpl<U, V, T, W, vector<T, allocator<T>>>,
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
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        <SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            MapImpl<U, V, T, W, vector<T, allocator<T>>>,
            list::list<tuple<W>, allocator<tuple<W>>>,
        >>::construct_move(this, p1)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    json_parser::ConstructCopy<
        *mut SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list::list<tuple_2<W, X>, allocator<tuple_2<W, X>>>,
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
    >
    for SequenceContainerOfImpl<
        vector<T, allocator<T>>,
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
        list::list<tuple_2<W, X>, allocator<tuple_2<W, X>>>,
    >
where
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: NewMove,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    tuple_2<U, V>: json_parser::ConstructCopy<*mut tuple_2<U, V>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        <SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list::list<tuple_2<W, X>, allocator<tuple_2<W, X>>>,
        >>::construct_move(this, p1)
    }
}

impl
    json_parser::ConstructCopy<
        *mut SequenceContainerOfImplSourceModuleSpec,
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
    > for SequenceContainerOfImplSourceModuleSpec
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplSourceModuleSpec::construct_move(this, p1)
    }
}

impl json_parser::ConstructCopy<*mut SequenceContainerOfImplStmtSpec, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for SequenceContainerOfImplStmtSpec
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplStmtSpec::construct_move(this, p1)
    }
}

impl
    json_parser::ConstructCopy<*mut SequenceContainerOfImplRecursionGroup, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for SequenceContainerOfImplRecursionGroup
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplRecursionGroup::construct_move(this, p1)
    }
}

impl
    json_parser::ConstructCopy<
        *mut SequenceContainerOfImplConstructorOfClosureSubType,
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
    > for SequenceContainerOfImplConstructorOfClosureSubType
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplConstructorOfClosureSubType::construct_move(this, p1)
    }
}

impl<T: Copy, InnerDomain: Copy, U: Copy, V: Copy, W: Copy> modules_fuzztest::Destroy<(), (), (), 0, 0, 0>
    for SequenceContainerOfImpl<T, InnerDomain, U, V, W>
where
    ContainerOfImplBase<Self, T, InnerDomain, U, V, W>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SequenceContainerOfImpl::<T, InnerDomain, U, V, W>::destroy(this) }
}

impl<InnerDomain: Copy, T: Copy, U: Copy, V: Copy, W: Copy> Construct_3<InnerDomain>
    for SequenceContainerOfImpl<T, InnerDomain, U, V, W>
where
    InnerDomain:
        rt::Destroy + json_parser::ConstructCopy<*mut InnerDomain, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    ContainerOfImplBase<Self, T, InnerDomain, U, V, W>: Construct<InnerDomain>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: *mut InnerDomain) {
        SequenceContainerOfImpl::<T, InnerDomain, U, V, W>::construct_with_(this, p1)
    }
}

impl<T: Copy>
    json_parser::ConstructCopy<
        *mut SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>,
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
    > for SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>
where
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: NewMove,
    Domain<T>: json_parser::ConstructCopy<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        <SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, ListCopyableAny>>::construct_move_vector_sequence_container_of_impl_move(this, p1)
    }
}

impl
    json_parser::ConstructCopy<
        *mut SequenceContainerOfImplSyntheticModuleKind,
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
    > for SequenceContainerOfImplSyntheticModuleKind
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        SequenceContainerOfImplSyntheticModuleKind::construct_move_synthetic_module_kind(this, p1)
    }
}

impl rt::Destroy for SequenceContainerOfImplI8InRangeImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImplI8InRangeImpl) {
        SequenceContainerOfImplI8InRangeImpl::destroy(this)
    }
}

impl rt::Destroy for SequenceContainerOfImplValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImplValue) { SequenceContainerOfImplValue::destroy_2(this) }
}

impl rt::Destroy for SequenceContainerOfImplI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImplI32) { SequenceContainerOfImplI32::destroy(this) }
}

impl rt::Destroy for SequenceContainerOfImplU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImplU8) { SequenceContainerOfImplU8::destroy(this) }
}

impl rt::Destroy for SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl) {
        SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImpl::destroy(this)
    }
}

impl rt::Destroy for SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl) {
        SequenceContainerOfImplArbitraryBytesClosureU8I8InRangeImplOneOfImpl::destroy(this)
    }
}

impl rt::Destroy for SequenceContainerOfImplU16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImplU16) { SequenceContainerOfImplU16::destroy(this) }
}

impl rt::Destroy for SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl) {
        SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImpl::destroy(this)
    }
}

impl rt::Destroy for SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl) {
        SequenceContainerOfImplArbitraryBytesClosureU16I8InRangeImplOneOfImpl::destroy(this)
    }
}

impl rt::Destroy for SequenceContainerOfImplDriverActionSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImplDriverActionSpec) {
        SequenceContainerOfImplDriverActionSpec::destroy_3(this)
    }
}

impl rt::Destroy for SequenceContainerOfImplEdgeSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImplEdgeSpec) { SequenceContainerOfImplEdgeSpec::destroy_3(this) }
}

impl rt::Destroy for SequenceContainerOfImplSourceModuleSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImplSourceModuleSpec) {
        SequenceContainerOfImplSourceModuleSpec::destroy_2(this)
    }
}

impl rt::Destroy for SequenceContainerOfImplStmtSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImplStmtSpec) { SequenceContainerOfImplStmtSpec::destroy(this) }
}

impl rt::Destroy for SequenceContainerOfImplSyntheticModuleKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImplSyntheticModuleKind) {
        SequenceContainerOfImplSyntheticModuleKind::destroy(this)
    }
}

impl rt::Destroy for SequenceContainerOfImplFuzzBinopOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImplFuzzBinopOp) {
        SequenceContainerOfImplFuzzBinopOp::destroy_fuzz_binop_op(this)
    }
}

impl rt::Destroy for SequenceContainerOfImplFieldType {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImplFieldType) { SequenceContainerOfImplFieldType::destroy_3(this) }
}

impl rt::Destroy for SequenceContainerOfImplModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImplModule) { SequenceContainerOfImplModule::destroy_2(this) }
}

impl rt::Destroy for SequenceContainerOfImplRecursionGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImplRecursionGroup) {
        SequenceContainerOfImplRecursionGroup::destroy_2(this)
    }
}

impl rt::Destroy for SequenceContainerOfImplConstructorOfClosureSubType {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImplConstructorOfClosureSubType) {
        SequenceContainerOfImplConstructorOfClosureSubType::destroy_sub_type(this)
    }
}

impl rt::Destroy for SequenceContainerOfImplConstructorOfClosureValType {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImplConstructorOfClosureValType) {
        SequenceContainerOfImplConstructorOfClosureValType::destroy(this)
    }
}
