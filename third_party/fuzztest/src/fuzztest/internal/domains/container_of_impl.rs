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

use crate::include::v8_maybe;
use crate::lib::functional;
use crate::lib::absl::types::span::Span;
use crate::lib::algorithm::max;
use crate::lib::functional::{NewMove, __policy_func, __policy_storage, eq, function};
use crate::lib::iterator::__wrap_iter;
use crate::lib::list::{DeleteNode, __list_const_iterator, __list_imp, __list_iterator, list, ne, ne_list_const_iterator};
use crate::lib::memory::allocator;
use crate::lib::optional::{
    NULLOPT, OptionalMoveBaseTrue, __optional_copy_base, __optional_destruct_base, __optional_move_base,
    __optional_storage_base, optional, optional_2,
};
use crate::lib::string::string;
use crate::lib::vector::{VectorConstructTransaction, vector};
use crate::src::heap::memory_pool;
use crate::src::maglev::maglev_known_node_aspects::{Begin, End};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl, Destroy_4, RequireCustomCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::DomainBase;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{ContainerPrinter, StringPrinter};
#[cfg(feature = "unittests")]
use crate::experimental::fuzztests::modules_fuzztest::{
    DriverActionSpec, EdgeSpec, SourceModuleSpec, StmtSpec, SyntheticModuleKind,
};
#[cfg(feature = "unittests")]
use crate::imports::construct_with_file_and_failure_msg;
#[cfg(feature = "unittests")]
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
#[cfg(feature = "unittests")]
use crate::lib::absl::log::internal::voidify::Voidify;
#[cfg(feature = "unittests")]
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
#[cfg(feature = "unittests")]
use crate::lib::absl::random::distributions::{uniform_bit_gen_ref, zipf};
#[cfg(feature = "unittests")]
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
#[cfg(feature = "unittests")]
use crate::lib::absl::strings::str_format::str_format_3;
#[cfg(feature = "unittests")]
use crate::lib::json::value;
#[cfg(feature = "unittests")]
use crate::lib::map::MapValueString;
#[cfg(feature = "unittests")]
use crate::lib::optional::{
    OptionalCopyableAnyList, OptionalElementOfImplCorpusTypeListU8, OptionalElementOfImplCorpusTypeVariant,
    OptionalElementOfImplCorpusTypeVariantList, OptionalI32VectorDictionaryEntry, OptionalI8List, OptionalI8Tuple,
    OptionalI8TupleList, OptionalMoveBaseStringDictionaryEntry, OptionalStringList, OptionalTupleVariantList,
    OptionalU16DictionaryEntry, OptionalU8DictionaryEntry, OptionalU8List, OptionalU8ListTuple, OptionalVariantTuple,
};
#[cfg(feature = "unittests")]
use crate::lib::tuple::{TupleElementOfImplCorpusTypeVariantList, TupleI8Variant, TupleU8ListU8};
#[cfg(feature = "unittests")]
use crate::lib::variant::VariantVariant;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleElementOfImplCorpusTypeU8, TupleElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeVariantVariant,
    TupleI8, TupleStringBasicStringCopyableAny, TupleU8ElementOfImplCorpusType,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::invalid_argument_error;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::AggregateOfImplU8InRangeImplSourceModuleSpec;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::insert_random_chunk;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    CONTAINER_HAS_MEMORY_DICT, PERMANENT_DICT_MAX_SIZE,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplI8, OneOfImplRecursionGroup,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::BUF_SIZE_VALUE_MASK_STRING_2;
#[cfg(feature = "unittests")]
use crate::test_::unittests::regexp::regexp_fuzzer::ArbitraryBytesClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzBinopOp;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, Module, RecursionGroup, SubType, ValType};
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::FindOrPrepareInsertSmallString;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::meta;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{serialization_helpers, value_mutation_helpers};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplConstructorOfClosure, AggregateOfImplDriverActionKind, AggregateOfImplMutateClosure,
    AggregateOfImplOpKind, AggregateOfImplRecursionGroup, AggregateOfImplStringValue, AggregateOfImplU8,
    InitWithTraversalCtx, InitWithTraversalCtxValue, Mutate, MutateCopyableAny,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::{
    ApplyDictionaryMutationAndSavePermanentCandidateClosure, ApplyDictionaryMutationAndSavePermanentCandidateClosure_2,
    MemoryDictionaryMutationClosure, erase_random_chunk, memory_dictionary_mutation,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{
    Domain, UntypedMutate, UntypedSerializeCorpus,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::DomainModel;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl, MapImplBoolArbitraryImpl, MapImplGetValueClosure, MapImplI32InRangeImpl, MapImplI8, MapImplI8InRangeImpl,
    MapImplI8InRangeImpl_2, MapImplI8_2, MapImplNumTypeVariant,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers::{ParseCorpus_3, ParseCorpus_4};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::{
    InitTraversalContext, TraversalContext,
};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::value_mutation_helpers::Call_2;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::logging::abort_in_test;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{CallWithI, SwitchClosure};
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::status::prefix;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    TableOfRecentlyComparedBuffers, TablesOfRecentCompares, choose_offset,
};
#[cfg(not(feature = "libv8.so"))]
use crate::imports::{str_cat, str_cat_with_c_and_d};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::NewWithZone;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::functional::function_ref;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::functional::function_ref::FunctionRef;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate2;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::strings::str_cat::AlphaNum;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::algorithm::Advance;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::{New, NewCopy, equal_to};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::iterator::{eq_wrap_iter, next};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::list::{
    CreateNode, ListElementOfImplCorpusType, ListIteratorElementOfImplCorpusType, __list_node, __list_node_base,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{ConstructAt, __allocation_guard};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::{
    OptionalElementOfImplCorpusTypeListElementOfImplCorpusType, OptionalI32List, OptionalI32Vector,
    OptionalStringBasicString, OptionalU16, OptionalU8Vector,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::set::SetI32Allocator;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::split_buffer::{SplitBufferConstructTransaction, __split_buffer};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::{TupleInRangeImpl, TupleOneOfImpl, tuple_2, tuple_4};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, flat_hash_set};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{Call, HashElement, HashKey};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    EqualTo, Value, raw_hash_set_2, raw_hash_set_iterator,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::{
    OperatorBase, StatusOrData, StatusOrData_2,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::status::status::{Status, ok_status};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::domain_core::ConstructI8;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::{
    aggregate_of_impl, container_mutation_helpers, domain_base,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    BindAggregateI32, Deref, FromValue, FromValueValue, FromValueWithValue, Ok, ValidateCorpusValue,
    ValidateCorpusValueString,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::{CopyPart, Size};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{NewWithV, ReportBadSeedAndExit};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    Assign, GetMatchingContainerDictionaryEntries, MakeContainer,
};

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
#[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
pub type ContainerOfImplBaseString = ContainerOfImplBase<
    AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>,
    MapValueString,
    AggregateOfImplStringValue,
    list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
>;

impl<Derived: Copy, T: Copy, InnerDomainT: Copy, U: Copy>
    ContainerOfImplBase<Derived, T, InnerDomainT, list<U, allocator<U>>>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        VectorConstructTransaction<
            list<U, allocator<U>>,
            allocator<list<U, allocator<U>>>,
            vector<list<U, allocator<U>>, allocator<list<U, allocator<U>>>>,
        >: rt::Destroy,
        list<U, allocator<U>>:
            memory_pool::ConstructMove<*const list<U, allocator<U>>, 0, (), (), (), (), (), (), (), (), (), ()>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
        InnerDomainT: memory_pool::ConstructMove<*const InnerDomainT, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        *(this as *mut DomainBase<Derived, T, list<U, allocator<U>>>) =
            <DomainBase<Derived, T, list<U, allocator<U>>>>::new_copy_domain_base_5(
                other as *const DomainBase<Derived, T, list<U, allocator<U>>>,
            );
        <InnerDomainT as memory_pool::ConstructMove<*const InnerDomainT, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(&raw mut (*this).inner, &raw const (*other).inner);
        (*this).min_size = (*other).min_size;
        (*this).max_size = (*other).max_size;
        (*this).validate_max_size = (*other).validate_max_size;
        (*this).temporary_dict = (*other).temporary_dict;
        (*this).manual_dict = (*other).manual_dict;
        optional_2::<
            function<*mut vector<T, allocator<T>>>,
            __optional_move_base<
                function<*mut vector<T, allocator<T>>>,
                __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
            >,
        >::construct_copy_optional(
            &raw mut (*this).manual_dict_provider, &raw const (*other).manual_dict_provider
        );
        (*this).permanent_dict = (*other).permanent_dict;
        (*this).permanent_dict_candidate = (*other).permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        InnerDomainT: memory_pool::ConstructMove<*mut InnerDomainT, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        *(this as *mut DomainBase<Derived, T, list<U, allocator<U>>>) =
            <DomainBase<Derived, T, list<U, allocator<U>>>>::new_move(
                other as *mut DomainBase<Derived, T, list<U, allocator<U>>>,
            );
        <InnerDomainT as memory_pool::ConstructMove<*mut InnerDomainT, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(&raw mut (*this).inner, &raw mut (*other).inner);
        (*this).min_size = (*other).min_size;
        (*this).max_size = (*other).max_size;
        (*this).validate_max_size = (*other).validate_max_size;
        (*this).temporary_dict = (*other).temporary_dict;
        (*this).manual_dict = (*other).manual_dict;
        optional_2::<
            function<*mut vector<T, allocator<T>>>,
            __optional_move_base<
                function<*mut vector<T, allocator<T>>>,
                __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
            >,
        >::construct_move(&raw mut (*this).manual_dict_provider, &raw mut (*other).manual_dict_provider);
        (*this).permanent_dict = (*other).permanent_dict;
        (*this).permanent_dict_candidate = (*other).permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
        InnerDomainT: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
        __list_imp<U, allocator<U>>: DeleteNode<U>,
    {
        optional_2::<
            function<*mut vector<T, allocator<T>>>,
            __optional_move_base<
                function<*mut vector<T, allocator<T>>>,
                __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
            >,
        >::destroy(&raw mut (*this).manual_dict_provider);
        <InnerDomainT as v8_maybe::Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).inner);
        <DomainBase<Derived, T, list<U, allocator<U>>>>::destroy_2(
            this as *mut DomainBase<Derived, T, list<U, allocator<U>>>,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
        InnerDomainT: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    {
        optional_2::<
            function<*mut vector<T, allocator<T>>>,
            __optional_move_base<
                function<*mut vector<T, allocator<T>>>,
                __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
            >,
        >::destroy(&raw mut (*this).manual_dict_provider);
        <InnerDomainT as v8_maybe::Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).inner);
        <DomainBase<Derived, T, list<U, allocator<U>>>>::destroy_3(
            this as *mut DomainBase<Derived, T, list<U, allocator<U>>>,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_with_inner(this: *mut Self, inner: *mut InnerDomainT)
    where
        DomainModel<Derived, T>: rt::Destroy + domain_base::Construct<Derived>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: New,
        InnerDomainT: memory_pool::ConstructMove<*mut InnerDomainT, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        *(this as *mut DomainBase<Derived, T, list<U, allocator<U>>>) =
            <DomainBase<Derived, T, list<U, allocator<U>>>>::new();
        <InnerDomainT as memory_pool::ConstructMove<*mut InnerDomainT, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(&raw mut (*this).inner, inner);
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

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn update_memory_dictionary(
        this: *mut Self,
        val: *const list<U, allocator<U>>,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        // TODO(JunyangShao): Implement dictionary propagation to container
        // elements. For now the propagation stops in container domains.
        // Because all elements share an `inner` and will share
        // a dictionary if we propagate it, which makes the dictionary
        // not efficient.
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn parse_corpus_ir_object(
        ret: *mut optional_2<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >,
        this: *const Self,
        obj: *const IRObject,
    ) where
        list<U, allocator<U>>: rt::Destroy,
        optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>: rt::Destroy,
        InnerDomainT: ParseCorpus_2<U, (), (), ()>,
        __list_imp<U, allocator<U>>: CreateNode<U, *mut U, U>,
    {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        let mut subs = IRObject::subs(obj);
        if !optional::<Span<IRObject>>::to_bool_2(&raw const subs) {
            *ret = optional_2::<
                list<U, allocator<U>>,
                __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
            >::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(res = list::<U, allocator<U>>::construct());
        let range = optional::<Span<IRObject>>::deref_mut_2(&raw mut subs);
        for elem in rt::each((*range).begin(), (*range).end()) {
            {
                let mut parsed_elem = rt::room::<optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>>();
                <InnerDomainT as ParseCorpus_2<U, (), (), ()>>::parse_corpus(
                    &raw mut parsed_elem,
                    &raw const (*this).inner,
                    elem,
                );
                let _parsed_elem = rt::guard(&raw mut parsed_elem);
                if optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::to_bool(
                    &raw const parsed_elem,
                ) {
                    list::<U, allocator<U>>::insert(
                        res,
                        __list_const_iterator::<U>::from___list_iterator(list::<U, allocator<U>>::end_mut(res)),
                        optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::deref_mut(
                            &raw mut parsed_elem,
                        ),
                    );
                } else {
                    *ret = optional_2::<
                        list<U, allocator<U>>,
                        __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                    >::from_nullopt_t(NULLOPT);
                    return;
                }
            }
        }
        optional_2::<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >::construct_from_v(ret, res);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const list<U, allocator<U>>)
    where
        InnerDomainT: SerializeCorpus<U>,
    {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = IRObject::mutable_subs(ret);
        let mut begin = list::<U, allocator<U>>::begin(v);
        let end = list::<U, allocator<U>>::end(v);
        while ne_list_const_iterator::<U>(begin, end) {
            let elem = begin.deref();
            {
                rt::temp!(t, IRObject);
                <InnerDomainT as SerializeCorpus<U>>::serialize_corpus(t.p(), &raw const (*this).inner, elem);
                vector::<IRObject, allocator<IRObject>>::push_back_move_2(subs, t.live());
            }
            __list_const_iterator::<U>::inc(&raw mut begin);
        }
        core::mem::forget(_obj);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const list<U, allocator<U>>)
    where
        InnerDomainT: ValidateCorpusValue<U, (), (), (), (), ()>,
    {
        // Check size.
        if list::<U, allocator<U>>::size(corpus_value) < Self::min_size(this) {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = rt::room!(AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                rt::temp!(t_5, string);
                str_cat_with_c_and_d(
                    t_5.p(),
                    {
                        t_3 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_3
                    },
                    {
                        AlphaNum::construct_from_usize(t, list::<U, allocator<U>>::size(corpus_value));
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
        if Self::validate_max_size(this) && list::<U, allocator<U>>::size(corpus_value) > Self::max_size(this) {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = rt::room!(AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                rt::temp!(t_5, string);
                str_cat_with_c_and_d(
                    t_5.p(),
                    {
                        t_3 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_3
                    },
                    {
                        AlphaNum::construct_from_usize(t, list::<U, allocator<U>>::size(corpus_value));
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
        let mut begin = list::<U, allocator<U>>::begin(corpus_value);
        let end = list::<U, allocator<U>>::end(corpus_value);
        while ne_list_const_iterator::<U>(begin, end) {
            {
                let elem = begin.deref();
                let mut s = rt::room!(Status);
                <InnerDomainT as ValidateCorpusValue<U, (), (), (), (), ()>>::validate_corpus_value(
                    &raw mut s,
                    &raw const (*this).inner,
                    elem,
                );
                let _s = rt::guard(&raw mut s);
                if !Status::ok(&raw const s) {
                    {
                        rt::local!(t, AlphaNum);
                        let mut t_2 = rt::room!(AlphaNum);
                        rt::temp!(t_3, string);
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
                        prefix(ret, &raw const s, string::to_string_view(t_3.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator::<U>::inc(&raw mut begin);
        }
        ok_status(ret);
    }
}

#[cfg(feature = "unittests")]
pub type ContainerOfImplBaseI32Allocator = ContainerOfImplBase<
    AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>,
    SetI32Allocator,
    InRangeImpl<i32>,
    list<i32, allocator<i32>>,
>;

#[cfg(feature = "unittests")]
pub type ContainerOfImplBaseI8CharTraits = ContainerOfImplBase<
    SequenceContainerOfImplI8ArbitraryImpl,
    string,
    ArbitraryImpl<i8>,
    string,
    ContainerDictionary<string>,
    optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
>;

#[cfg(feature = "unittests")]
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
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: NewMove,
        T: NewWithZone<*mut T, (), false, (), (), false>,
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
            other
                as *mut DomainBase<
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
        (*this).inner = ArbitraryImpl::<U>::new_move(&raw mut (*other).inner);
        (*this).min_size = (*other).min_size;
        (*this).max_size = (*other).max_size;
        (*this).validate_max_size = (*other).validate_max_size;
        (*this).temporary_dict = ContainerDictionary::<T>::new_move(&raw mut (*other).temporary_dict);
        (*this).manual_dict = ContainerDictionary::<T>::new_move(&raw mut (*other).manual_dict);
        optional_2::<
            function<*mut vector<T, allocator<T>>>,
            __optional_move_base<
                function<*mut vector<T, allocator<T>>>,
                __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
            >,
        >::construct_move(&raw mut (*this).manual_dict_provider, &raw mut (*other).manual_dict_provider);
        (*this).permanent_dict = ContainerDictionary::<T>::new_move(&raw mut (*other).permanent_dict);
        optional_2::<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >::construct_move(&raw mut (*this).permanent_dict_candidate, &raw mut (*other).permanent_dict_candidate);
    }
}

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
    pub unsafe fn destroy(this: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
        InnerDomainT: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
        T: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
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
        <InnerDomainT as v8_maybe::Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).inner);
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

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn update_memory_dictionary(this: *mut Self, val: *const T, cmp_tables: *const TablesOfRecentCompares)
    where
        flat_hash_set<
            DictionaryEntry<T>,
            Hash<DictionaryEntry<T>>,
            equal_to<DictionaryEntry<T>>,
            allocator<DictionaryEntry<T>>,
            raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<T>>>,
        >: rt::Destroy,
        vector<DictionaryEntry<T>, allocator<DictionaryEntry<T>>>: rt::Destroy
            + table_of_recent_compares::New<
                T,
                raw_hash_set_iterator<FlatHashSetPolicy<DictionaryEntry<T>>, DictionaryEntry<T>>,
            > + table_of_recent_compares::Insert<DictionaryEntry<T>, __wrap_iter<*const DictionaryEntry<T>>>,
        __split_buffer<DictionaryEntry<T>>: rt::Destroy,
        TableOfRecentlyComparedBuffers: GetMatchingContainerDictionaryEntries<T>,
        raw_hash_set_2<FlatHashSetPolicy<DictionaryEntry<T>>>: FindOrPrepareInsertSmallString<T>
            + EqualTo<*const DictionaryEntry<T>, DictionaryEntry<T>, DictionaryEntry<T>, (), ()>
            + raw_hash_set::Construct<DictionaryEntry<T>, *const DictionaryEntry<T>, *const DictionaryEntry<T>>,
        HashElement<Hash<DictionaryEntry<T>>, true, 0>: Call<*const DictionaryEntry<T>, DictionaryEntry<T>>,
        FlatHashSetPolicy<DictionaryEntry<T>>: Value,
        FunctionRef<unsafe fn(usize, usize) -> usize>: function_ref::New<
                *mut HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, *const DictionaryEntry<T>>,
                HashKey<Hash<DictionaryEntry<T>>, DictionaryEntry<T>, true, 0, *const DictionaryEntry<T>>,
            >,
        T: Size + v8_maybe::Destroy<(), (), (), 0, 0, 0> + NewWithZone<*mut T, (), false, (), (), false>,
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
            if __optional_storage_base::<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>::has_value(
                &raw const (*this).permanent_dict_candidate.base.base.base.base.base,
            ) && ContainerDictionary::<T>::size(&raw const (*this).permanent_dict) < PERMANENT_DICT_MAX_SIZE
            {
                ContainerDictionary::<T>::add_entry(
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

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn parse_corpus(
        ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        this: *const Self,
        obj: *const IRObject,
    ) where
        IRObject: ToCorpus<T>,
    {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        <IRObject as ToCorpus<T>>::to_corpus(ret, obj);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const T)
    where
        IRObject: FromCorpus<T>,
    {
        <IRObject as FromCorpus<T>>::from_corpus(ret, v);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn validate_corpus_value<U: Copy>(ret: *mut Status, this: *const Self, corpus_value: *const T)
    where
        T: Size + Begin<*const T, __wrap_iter<*const U>> + End<*const T, __wrap_iter<*const U>>,
        InnerDomainT: ValidateCorpusValue<U, (), (), (), (), ()>,
    {
        // Check size.
        if <T as Size>::size(corpus_value) < Self::min_size(this) {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = rt::room!(AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                rt::temp!(t_5, string);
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
                rt::temp!(t_5, string);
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
            <T as End<*const T, __wrap_iter<*const U>>>::end(corpus_value).__i,
        ) {
            let mut s = rt::room!(Status);
            <InnerDomainT as ValidateCorpusValue<U, (), (), (), (), ()>>::validate_corpus_value(
                &raw mut s,
                &raw const (*this).inner,
                elem,
            );
            let _s = rt::guard(&raw mut s);
            if !Status::ok(&raw const s) {
                {
                    rt::local!(t, AlphaNum);
                    let mut t_2 = rt::room!(AlphaNum);
                    rt::temp!(t_3, string);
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
                    prefix(ret, &raw const s, string::to_string_view(t_3.live()));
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
        vector<T, allocator<T>>: rt::Destroy,
        Self: WithDictionary<T, InnerDomainT>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    {
        if __optional_storage_base::<
            function<*mut vector<T, allocator<T>>>,
            __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
        >::has_value(&raw const (*this).manual_dict_provider.base.base.base.base.base)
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
            <function<*mut vector<T, allocator<T>>>>::call(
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
            <Self as WithDictionary<T, InnerDomainT>>::with_dictionary(
                this,
                <Span<T>>::with_array(
                    vector::<T, allocator<T>>::data_mut(&raw mut manual_dict),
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

#[cfg(feature = "unittests")]
pub type ContainerOfImplBaseI8Allocator = ContainerOfImplBase<
    SequenceContainerOfImplI8InRangeImpl,
    string,
    InRangeImpl<i8>,
    string,
    ContainerDictionary<string>,
    optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
>;

#[cfg(feature = "unittests")]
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
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        VectorConstructTransaction<
            DictionaryEntry<T>,
            allocator<DictionaryEntry<T>>,
            vector<DictionaryEntry<T>, allocator<DictionaryEntry<T>>>,
        >: rt::Destroy,
        DomainBase<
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
        >: aggregate_of_impl::NewCopy,
        InRangeImpl<U>: memory_pool::ConstructMove<*const InRangeImpl<U>, 0, (), (), (), (), (), (), (), (), (), ()>,
        DictionaryEntry<T>: NewWithZone<*const DictionaryEntry<T>, (), false, (), (), false>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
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
        >) = <DomainBase<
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
        > as aggregate_of_impl::NewCopy>::new_copy(
            other
                as *const DomainBase<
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
        <InRangeImpl<U> as memory_pool::ConstructMove<
            *const InRangeImpl<U>,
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
        >>::construct_move(&raw mut (*this).inner, &raw const (*other).inner);
        (*this).min_size = (*other).min_size;
        (*this).max_size = (*other).max_size;
        (*this).validate_max_size = (*other).validate_max_size;
        (*this).temporary_dict = ContainerDictionary::<T>::new_copy(&raw const (*other).temporary_dict);
        (*this).manual_dict = ContainerDictionary::<T>::new_copy(&raw const (*other).manual_dict);
        optional_2::<
            function<*mut vector<T, allocator<T>>>,
            __optional_move_base<
                function<*mut vector<T, allocator<T>>>,
                __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
            >,
        >::construct_copy_optional(
            &raw mut (*this).manual_dict_provider, &raw const (*other).manual_dict_provider
        );
        (*this).permanent_dict = ContainerDictionary::<T>::new_copy(&raw const (*other).permanent_dict);
        optional_2::<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >::construct_copy_optional(
            &raw mut (*this).permanent_dict_candidate,
            &raw const (*other).permanent_dict_candidate,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: NewMove,
        T: NewWithZone<*mut T, (), false, (), (), false>,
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
            other
                as *mut DomainBase<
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
        InRangeImpl::<U>::construct_move(&raw mut (*this).inner, &raw mut (*other).inner);
        (*this).min_size = (*other).min_size;
        (*this).max_size = (*other).max_size;
        (*this).validate_max_size = (*other).validate_max_size;
        (*this).temporary_dict = ContainerDictionary::<T>::new_move(&raw mut (*other).temporary_dict);
        (*this).manual_dict = ContainerDictionary::<T>::new_move(&raw mut (*other).manual_dict);
        optional_2::<
            function<*mut vector<T, allocator<T>>>,
            __optional_move_base<
                function<*mut vector<T, allocator<T>>>,
                __optional_destruct_base<function<*mut vector<T, allocator<T>>>>,
            >,
        >::construct_move(&raw mut (*this).manual_dict_provider, &raw mut (*other).manual_dict_provider);
        (*this).permanent_dict = ContainerDictionary::<T>::new_move(&raw mut (*other).permanent_dict);
        optional_2::<
            DictionaryEntry<T>,
            __optional_move_base<DictionaryEntry<T>, __optional_destruct_base<DictionaryEntry<T>>>,
        >::construct_move(&raw mut (*this).permanent_dict_candidate, &raw mut (*other).permanent_dict_candidate);
    }

    #[inline]
    pub unsafe fn construct_with_inner(this: *mut Self, inner: *mut InRangeImpl<U>)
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
            + domain_base::Construct<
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

#[cfg(feature = "unittests")]
pub type ContainerOfImplBaseValue = ContainerOfImplBase<
    SequenceContainerOfImplValue,
    vector<value::Value, allocator<value::Value>>,
    Domain<value::Value>,
    list<CopyableAny, allocator<CopyableAny>>,
>;

#[cfg(feature = "unittests")]
impl<T: Copy>
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        vector<T, allocator<T>>,
        Domain<T>,
        list<CopyableAny, allocator<CopyableAny>>,
    >
{
    #[inline]
    pub unsafe fn construct_move_vector_sequence_container_of_impl_container_of_impl_base_move(
        this: *mut Self,
        other: *mut Self,
    ) where
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: NewMove,
        Domain<T>: memory_pool::ConstructMove<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        *(this as *mut DomainBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            vector<T, allocator<T>>,
            list<CopyableAny, allocator<CopyableAny>>,
        >) = <DomainBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            vector<T, allocator<T>>,
            list<CopyableAny, allocator<CopyableAny>>,
        >>::new_move(
            other
                as *mut DomainBase<
                    SequenceContainerOfImpl<
                        vector<T, allocator<T>>,
                        Domain<T>,
                        list<CopyableAny, allocator<CopyableAny>>,
                    >,
                    vector<T, allocator<T>>,
                    list<CopyableAny, allocator<CopyableAny>>,
                >,
        );
        <Domain<T> as memory_pool::ConstructMove<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(&raw mut (*this).inner, &raw const (*other).inner);
        (*this).min_size = (*other).min_size;
        (*this).max_size = (*other).max_size;
        (*this).validate_max_size = (*other).validate_max_size;
        (*this).temporary_dict = (*other).temporary_dict;
        (*this).manual_dict = (*other).manual_dict;
        optional_2::<
            function<*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
            __optional_move_base<
                function<*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
                __optional_destruct_base<
                    function<*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>>,
                >,
            >,
        >::construct_move(&raw mut (*this).manual_dict_provider, &raw mut (*other).manual_dict_provider);
        (*this).permanent_dict = (*other).permanent_dict;
        (*this).permanent_dict_candidate = (*other).permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn construct_with_inner_domain(this: *mut Self, inner: *mut Domain<T>)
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
        Domain<T>: memory_pool::ConstructMove<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        *(this as *mut DomainBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            vector<T, allocator<T>>,
            list<CopyableAny, allocator<CopyableAny>>,
        >) = <DomainBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            vector<T, allocator<T>>,
            list<CopyableAny, allocator<CopyableAny>>,
        >>::new();
        <Domain<T> as memory_pool::ConstructMove<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(&raw mut (*this).inner, inner);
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

    #[inline]
    pub unsafe fn serialize_corpus_copyable_any<U: Copy>(
        ret: *mut IRObject,
        this: *const Self,
        v: *const list<CopyableAny, allocator<CopyableAny>>,
    ) where
        DomainModel<U, T>: UntypedSerializeCorpus,
    {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = IRObject::mutable_subs(ret);
        let mut begin = list::<CopyableAny, allocator<CopyableAny>>::begin(v);
        let end = list::<CopyableAny, allocator<CopyableAny>>::end(v);
        while ne_list_const_iterator::<CopyableAny>(begin, end) {
            let elem = begin.deref();
            {
                rt::temp!(t, IRObject);
                Domain::<T>::serialize_corpus::<U>(t.p(), &raw const (*this).inner, elem);
                vector::<IRObject, allocator<IRObject>>::push_back_move_2(subs, t.live());
            }
            __list_const_iterator::<CopyableAny>::inc(&raw mut begin);
        }
        core::mem::forget(_obj);
    }
}

#[cfg(feature = "unittests")]
pub type ContainerOfImplBaseI32 = ContainerOfImplBase<
    SequenceContainerOfImplI32,
    vector<i32, allocator<i32>>,
    InRangeImpl<i32>,
    vector<i32, allocator<i32>>,
    ContainerDictionary<vector<i32, allocator<i32>>>,
    OptionalI32VectorDictionaryEntry,
>;

#[cfg(feature = "unittests")]
pub type ContainerOfImplBaseU8 = ContainerOfImplBase<
    SequenceContainerOfImplU8,
    vector<u8, allocator<u8>>,
    ArbitraryImpl<u8>,
    vector<u8, allocator<u8>>,
    ContainerDictionary<vector<u8, allocator<u8>>>,
    OptionalU8DictionaryEntry,
>;

#[cfg(feature = "unittests")]
pub type ContainerOfImplBaseArbitraryBytesClosureU8 = ContainerOfImplBase<
    SequenceContainerOfImplArbitraryBytesClosureU8,
    vector<u8, allocator<u8>>,
    MapImplI8,
    list<TupleI8, allocator<TupleI8>>,
>;

#[cfg(feature = "unittests")]
pub type ContainerOfImplBaseArbitraryBytesClosureI8U8 = ContainerOfImplBase<
    SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl,
    vector<u8, allocator<u8>>,
    MapImplI8InRangeImpl,
    list<TupleI8Variant, allocator<TupleI8Variant>>,
>;

#[cfg(feature = "unittests")]
pub type ContainerOfImplBaseU16 = ContainerOfImplBase<
    SequenceContainerOfImplU16,
    vector<u16, allocator<u16>>,
    ArbitraryImpl<u16>,
    vector<u16, allocator<u16>>,
    ContainerDictionary<vector<u16, allocator<u16>>>,
    OptionalU16DictionaryEntry,
>;

#[cfg(feature = "unittests")]
pub type ContainerOfImplBaseArbitraryBytesClosureU16 = ContainerOfImplBase<
    SequenceContainerOfImplArbitraryBytesClosureU16,
    vector<u16, allocator<u16>>,
    MapImplI8_2,
    list<TupleI8, allocator<TupleI8>>,
>;

#[cfg(feature = "unittests")]
pub type ContainerOfImplBaseArbitraryBytesClosureI8U16 = ContainerOfImplBase<
    SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl,
    vector<u16, allocator<u16>>,
    MapImplI8InRangeImpl_2,
    list<TupleI8Variant, allocator<TupleI8Variant>>,
>;

#[cfg(feature = "unittests")]
pub type ContainerOfImplBaseDriverActionSpec = ContainerOfImplBase<
    SequenceContainerOfImplDriverActionSpec,
    vector<DriverActionSpec, allocator<DriverActionSpec>>,
    AggregateOfImplDriverActionKind,
    list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
>;

#[cfg(not(feature = "libv8.so"))]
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
    pub unsafe fn destroy_3(this: *mut Self)
    where
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: functional::Destroy,
        X: Destroy_4,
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
        AggregateOfImpl::<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>::destroy_2(&raw mut (*this).inner);
        <DomainBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                list<W, allocator<W>>,
            >,
            vector<T, allocator<T>>,
            list<W, allocator<W>>,
        >>::destroy_3(
            this as *mut DomainBase<
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                    list<W, allocator<W>>,
                >,
                vector<T, allocator<T>>,
                list<W, allocator<W>>,
            >,
        );
    }
}

#[cfg(feature = "unittests")]
pub type ContainerOfImplBaseEdgeSpec = ContainerOfImplBase<
    SequenceContainerOfImplEdgeSpec,
    vector<EdgeSpec, allocator<EdgeSpec>>,
    AggregateOfImplU8,
    list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type ContainerOfImplBaseU8InRangeImpl = ContainerOfImplBase<
    SequenceContainerOfImplSourceModuleSpec,
    vector<SourceModuleSpec, allocator<SourceModuleSpec>>,
    AggregateOfImplU8InRangeImplSourceModuleSpec,
    list<TupleU8ListU8, allocator<TupleU8ListU8>>,
>;

#[cfg(feature = "unittests")]
pub type ContainerOfImplBaseOpKind = ContainerOfImplBase<
    SequenceContainerOfImplStmtSpec,
    vector<StmtSpec, allocator<StmtSpec>>,
    AggregateOfImplOpKind,
    ListElementOfImplCorpusType,
>;

#[cfg(feature = "unittests")]
pub type ContainerOfImplBaseSyntheticModuleKind = ContainerOfImplBase<
    SequenceContainerOfImplSyntheticModuleKind,
    vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
    ElementOfImpl<SyntheticModuleKind>,
    list<ElementOfImplCorpusType, allocator<usize>>,
>;

#[cfg(feature = "unittests")]
pub type ContainerOfImplBaseFuzzBinopOp = ContainerOfImplBase<
    SequenceContainerOfImplFuzzBinopOp,
    vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
    Domain<FuzzBinopOp>,
    list<CopyableAny, allocator<CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type ContainerOfImplBaseFieldType = ContainerOfImplBase<
    SequenceContainerOfImplFieldType,
    vector<FieldType, allocator<FieldType>>,
    AggregateOfImplConstructorOfClosure,
    list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
>;

#[cfg(feature = "unittests")]
pub type ContainerOfImplBaseModule = ContainerOfImplBase<
    SequenceContainerOfImplModule,
    vector<Module, allocator<Module>>,
    Domain<Module>,
    list<CopyableAny, allocator<CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type ContainerOfImplBaseRecursionGroup = ContainerOfImplBase<
    SequenceContainerOfImplRecursionGroup,
    vector<RecursionGroup, allocator<RecursionGroup>>,
    OneOfImplRecursionGroup,
    list<VariantVariant, allocator<VariantVariant>>,
>;

#[cfg(feature = "unittests")]
pub type ContainerOfImplBaseSubType = ContainerOfImplBase<
    SequenceContainerOfImplConstructorOfClosureSubType,
    vector<SubType, allocator<SubType>>,
    MapImplBoolArbitraryImpl,
    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
>;

#[cfg(feature = "unittests")]
pub type ContainerOfImplBaseConstructorOfClosure = ContainerOfImplBase<
    SequenceContainerOfImplConstructorOfClosureValType,
    vector<ValType, allocator<ValType>>,
    MapImplNumTypeVariant,
    list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
>;

#[cfg(feature = "unittests")]
impl<Derived: Copy, T: Copy, InnerDomainT: Copy, U: Copy> ConstructCopy
    for ContainerOfImplBase<Derived, T, InnerDomainT, list<U, allocator<U>>>
where
    VectorConstructTransaction<
        list<U, allocator<U>>,
        allocator<list<U, allocator<U>>>,
        vector<list<U, allocator<U>>, allocator<list<U, allocator<U>>>>,
    >: rt::Destroy,
    list<U, allocator<U>>:
        memory_pool::ConstructMove<*const list<U, allocator<U>>, 0, (), (), (), (), (), (), (), (), (), ()>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    InnerDomainT: memory_pool::ConstructMove<*const InnerDomainT, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        <ContainerOfImplBase<Derived, T, InnerDomainT, list<U, allocator<U>>>>::construct_copy(this, other)
    }
}

impl<Derived: Copy, T: Copy, InnerDomainT: Copy, U: Copy> ConstructMove
    for ContainerOfImplBase<Derived, T, InnerDomainT, list<U, allocator<U>>>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    InnerDomainT: memory_pool::ConstructMove<*mut InnerDomainT, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        <ContainerOfImplBase<Derived, T, InnerDomainT, list<U, allocator<U>>>>::construct_move(this, other)
    }
}

impl<Derived: Copy, T: Copy, InnerDomainT: Copy, U: Copy> Destroy
    for ContainerOfImplBase<Derived, T, InnerDomainT, list<U, allocator<U>>>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    InnerDomainT: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        <ContainerOfImplBase<Derived, T, InnerDomainT, list<U, allocator<U>>>>::destroy(this)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseI8CharTraits as ConstructCopy: construct_copy(this: *mut Self, other: *const Self) = Self::construct_copy);

#[cfg(feature = "unittests")]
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
    T: NewWithZone<*mut T, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) {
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
        >::construct_move(this, other)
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
    InnerDomainT: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    T: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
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
        >::destroy(this)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ConstructCopy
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
    VectorConstructTransaction<
        DictionaryEntry<T>,
        allocator<DictionaryEntry<T>>,
        vector<DictionaryEntry<T>, allocator<DictionaryEntry<T>>>,
    >: rt::Destroy,
    DomainBase<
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
    >: aggregate_of_impl::NewCopy,
    InRangeImpl<U>: memory_pool::ConstructMove<*const InRangeImpl<U>, 0, (), (), (), (), (), (), (), (), (), ()>,
    DictionaryEntry<T>: NewWithZone<*const DictionaryEntry<T>, (), false, (), (), false>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *const Self) {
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
        >::construct_copy(this, other)
    }
}

#[cfg(feature = "unittests")]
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
    T: NewWithZone<*mut T, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) {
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
        >::construct_move(this, other)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseU8 as ConstructCopy: construct_copy(this: *mut Self, other: *const Self) = Self::construct_copy);

#[cfg(feature = "unittests")]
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
    pub unsafe fn construct_with_inner(this: *mut Self, inner: *mut ArbitraryImpl<T>)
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
            + domain_base::Construct<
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

#[cfg(feature = "unittests")]
impl<T: Copy, InnerDomainT: Copy, U: Copy>
    ContainerOfImplBase<AssociativeContainerOfImpl<T, InnerDomainT, U>, T, InnerDomainT, list<U, allocator<U>>>
{
    #[inline]
    pub unsafe fn mutate<const N: bool>(
        this: *mut Self,
        val: *mut list<U, allocator<U>>,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) where
        list<U, allocator<U>>: Erase<U>,
        AssociativeContainerOfImpl<T, InnerDomainT, U>: Grow<U> + MutateElementWithVal<U>,
    {
        optional::<bool>::assign(&raw mut (*this).permanent_dict_candidate, NULLOPT);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t, LogMessageFatal);
                if !(Self::min_size(this) <= list::<U, allocator<U>>::size(val)) {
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
                                list::<U, allocator<U>>::size(val),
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
                if !(Self::min_size(this) <= list::<U, allocator<U>>::size(val)
                    && list::<U, allocator<U>>::size(val) <= Self::max_size(this))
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
                                        list::<U, allocator<U>>::size(val),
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
        let can_shrink = list::<U, allocator<U>>::size(val) > Self::min_size(this);
        let can_grow = !only_shrink && list::<U, allocator<U>>::size(val) < Self::max_size(this);
        let can_change = list::<U, allocator<U>>::size(val) != 0;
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
                <list<U, allocator<U>> as Erase<U>>::erase(
                    val,
                    __list_const_iterator::<U>::from___list_iterator(choose_position::<
                        list<U, allocator<U>>,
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
                <AssociativeContainerOfImpl<T, InnerDomainT, U> as MutateElementWithVal<U>>::mutate_element(
                    Self::self_(this),
                    val,
                    prng,
                    metadata,
                    only_shrink,
                    choose_position::<list<U, allocator<U>>, __list_iterator<U>>(val, IncludeEnd::No, prng),
                );
            }
        }
    }
}

#[cfg(feature = "unittests")]
impl<InnerDomainT: Copy>
    ContainerOfImplBase<
        SequenceContainerOfImpl<
            string,
            InnerDomainT,
            string,
            ContainerDictionary<string>,
            optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >,
        string,
        InnerDomainT,
        string,
        ContainerDictionary<string>,
        optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
    >
{
    #[inline]
    pub unsafe fn mutate<const N: bool>(
        this: *mut Self,
        val: *mut string,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) where
        InnerDomainT: aggregate_of_impl::Init<i8>
            + Mutate<i8, (), (), (), (), false>
            + ValidateCorpusValue<i8, (), (), (), (), ()>,
    {
        optional_2::<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>::assign(
            &raw mut (*this).permanent_dict_candidate,
            NULLOPT,
        );
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t, LogMessageFatal);
                if !(Self::min_size(this) <= string::size(val)) {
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
                                string::size(val),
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
                if !(Self::min_size(this) <= string::size(val) && string::size(val) <= Self::max_size(this)) {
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
                                        string::size(val),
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
        let can_shrink = string::size(val) > Self::min_size(this);
        let can_grow = !only_shrink && string::size(val) < Self::max_size(this);
        let can_change = string::size(val) != 0;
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
                erase_random_chunk::<string, i8>(val, prng, Self::min_size(this));
                return;
            }
        }
        if can_grow {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                let element_val = <InnerDomainT as aggregate_of_impl::Init<i8>>::init(&raw mut (*this).inner, prng);
                insert_random_chunk(val, prng, Self::max_size(this), element_val);
                return;
            }
        }
        if can_change {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                // If possible, mutate a consecutive chunk.
                let changes: usize = if string::size(val) == 1 {
                    1
                } else {
                    1usize.wrapping_add(zipf::<usize>(&raw mut prng, string::size(val).wrapping_sub(1), 2.0, 1.0))
                };
                let change_offset = choose_offset(string::size(val).wrapping_sub(changes).wrapping_add(1), prng);
                let mut it_start = next::<__wrap_iter<*mut i8>>(string::begin_mut(val), change_offset as isize);
                let it_end = next::<__wrap_iter<*mut i8>>(it_start, changes as isize);
                while !eq_wrap_iter::<i8>(it_start, it_end) {
                    SequenceContainerOfImplBase::<
                        string,
                        InnerDomainT,
                        string,
                        ContainerDictionary<string>,
                        optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                    >::mutate_element::<i8>(
                        Self::self_(this)
                            as *mut SequenceContainerOfImplBase<
                                string,
                                InnerDomainT,
                                string,
                                ContainerDictionary<string>,
                                optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                            >,
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        it_start,
                    );
                    it_start = next::<__wrap_iter<*mut i8>>(it_start, 1);
                }
                return;
            }
        }
        if can_use_memory_dict {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                rt::scoped!(string, old_val = string::new_copy(val));
                let mut mutated = memory_dictionary_mutation::<string, { BUF_SIZE_VALUE_MASK_STRING_2 }, i8>(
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
                            Self::validate_corpus_value::<i8>(t.p(), this, val);
                            t.live()
                        })
                } {
                    string::assign_move(val, &raw mut old_val);
                    mutated = false;
                }
                // If dict failed, fall back to changing an element.
                if !mutated {
                    SequenceContainerOfImplBase::<
                        string,
                        InnerDomainT,
                        string,
                        ContainerDictionary<string>,
                        optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                    >::mutate_element::<i8>(
                        Self::self_(this)
                            as *mut SequenceContainerOfImplBase<
                                string,
                                InnerDomainT,
                                string,
                                ContainerDictionary<string>,
                                optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                            >,
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        choose_position::<string, __wrap_iter<*mut i8>>(val, IncludeEnd::No, prng),
                    );
                }
            }
        }
    }

    #[inline]
    pub unsafe fn with_dictionary(
        this: *mut Self,
        manual_dict: Span<string>,
    ) -> *mut SequenceContainerOfImpl<
        string,
        InnerDomainT,
        string,
        ContainerDictionary<string>,
        optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
    > {
        for entry in rt::each(manual_dict.begin(), manual_dict.end()) {
            {
                rt::temp!(t, LogMessageFatal);
                if !(string::size(entry) <= Self::max_size(this)) {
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
            ContainerDictionary::<string>::add_entry(
                &raw mut (*this).manual_dict,
                &mut rt::scoped(DictionaryEntry::<string> {
                    position_hint: optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT),
                    value: string::new_copy(entry),
                })
                .0,
            );
        }
        Self::self_(this)
    }

    #[inline]
    pub unsafe fn get_value(ret: *mut string, this: *const Self, value: *const string) {
        *ret = string::new_copy(value);
    }

    #[inline]
    pub unsafe fn from_value(ret: *mut OptionalStringBasicString, this: *const Self, value: *const string) {
        *ret = OptionalStringBasicString::from_v_3(value);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, InnerDomainT: Copy, U: Copy>
    ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomainT, list<U, allocator<U>>>,
        vector<T, allocator<T>>,
        InnerDomainT,
        list<U, allocator<U>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn mutate<V: Copy, W: Copy>(
        this: *mut Self,
        val: *mut list<U, allocator<U>>,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) where
        list<U, allocator<U>>: Erase<U>,
        SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomainT, list<U, allocator<U>>>:
            GrowOne<U> + MutateElement<U, V, W>,
    {
        optional::<bool>::assign(&raw mut (*this).permanent_dict_candidate, NULLOPT);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t, LogMessageFatal);
                if !(Self::min_size(this) <= list::<U, allocator<U>>::size(val)) {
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
                                list::<U, allocator<U>>::size(val),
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
                if !(Self::min_size(this) <= list::<U, allocator<U>>::size(val)
                    && list::<U, allocator<U>>::size(val) <= Self::max_size(this))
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
                                        list::<U, allocator<U>>::size(val),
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
        let can_shrink = list::<U, allocator<U>>::size(val) > Self::min_size(this);
        let can_grow = !only_shrink && list::<U, allocator<U>>::size(val) < Self::max_size(this);
        let can_change = list::<U, allocator<U>>::size(val) != 0;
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
                <list<U, allocator<U>> as Erase<U>>::erase(
                    val,
                    __list_const_iterator::<U>::from___list_iterator(choose_position::<
                        list<U, allocator<U>>,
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
                <SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomainT, list<U, allocator<U>>> as GrowOne<U>>::grow_one(Self::self_(this) as *mut SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomainT, list<U, allocator<U>>>, val, prng);
                return;
            }
        }
        if can_change {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                // If possible, mutate a consecutive chunk.
                <SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomainT, list<U, allocator<U>>> as MutateElement<U, V, W>>::mutate_element(Self::self_(this) as *mut SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomainT, list<U, allocator<U>>>, val, prng, metadata, only_shrink, choose_position::<list<U, allocator<U>>, __list_iterator<U>>(val, IncludeEnd::No, prng));
            }
        }
    }

    #[inline]
    pub unsafe fn get_value<V: Copy>(
        ret: *mut vector<T, allocator<T>>,
        this: *const Self,
        value: *const list<U, allocator<U>>,
    ) where
        vector<T, allocator<T>>: rt::Destroy + InsertWithPosition<T>,
        InnerDomainT: GetValue<U, T, V>,
    {
        *ret = vector::<T, allocator<T>>::new();
        let _result = rt::guard(ret);
        let mut begin = list::<U, allocator<U>>::begin(value);
        let end = list::<U, allocator<U>>::end(value);
        while ne_list_const_iterator::<U>(begin, end) {
            let v = begin.deref();
            <vector<T, allocator<T>> as InsertWithPosition<T>>::insert(
                ret,
                __wrap_iter::<*const T>::from_ptr(vector::<T, allocator<T>>::end_mut(ret)),
                &mut <InnerDomainT as GetValue<U, T, V>>::get_value(&raw const (*this).inner, v),
            );
            __list_const_iterator::<U>::inc(&raw mut begin);
        }
        core::mem::forget(_result);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_value_list(
        ret: *mut vector<T, allocator<T>>,
        this: *const Self,
        value: *const list<U, allocator<U>>,
    ) where
        vector<T, allocator<T>>: rt::Destroy + InsertWithPositionSourceModuleSpec<T>,
        T: rt::Destroy,
        InnerDomainT: aggregate_of_impl::GetValue<T, U, ()>,
    {
        *ret = vector::<T, allocator<T>>::new();
        let _result = rt::guard(ret);
        let mut begin = list::<U, allocator<U>>::begin(value);
        let end = list::<U, allocator<U>>::end(value);
        while ne_list_const_iterator::<U>(begin, end) {
            let v = begin.deref();
            {
                rt::temp!(t, T);
                <vector<T, allocator<T>> as InsertWithPositionSourceModuleSpec<T>>::insert(
                    ret,
                    __wrap_iter::<*const T>::from_ptr(vector::<T, allocator<T>>::end_mut(ret)),
                    {
                        <InnerDomainT as aggregate_of_impl::GetValue<T, U, ()>>::get_value(
                            t.p(),
                            &raw const (*this).inner,
                            v,
                        );
                        t.live()
                    },
                );
            }
            __list_const_iterator::<U>::inc(&raw mut begin);
        }
        core::mem::forget(_result);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn from_value_vector_2(
        ret: *mut optional_2<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >,
        this: *const Self,
        value: *const vector<T, allocator<T>>,
    ) where
        list<U, allocator<U>>: rt::Destroy,
        optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>: rt::Destroy,
        InnerDomainT: FromValue<U, T, (), (), (), (), ()>,
        __list_imp<U, allocator<U>>: CreateNode<U, *mut U, U>,
    {
        rt::object!(copus_value = list::<U, allocator<U>>::construct());
        for elem in rt::each(vector::<T, allocator<T>>::begin(value).__i, vector::<T, allocator<T>>::end(value).__i) {
            let mut inner_value = rt::room::<optional_2<U, __optional_move_base<U, __optional_destruct_base<U>>>>();
            <InnerDomainT as FromValue<U, T, (), (), (), (), ()>>::from_value(
                &raw mut inner_value,
                &raw const (*this).inner,
                elem,
            );
            let _inner_value = rt::guard(&raw mut inner_value);
            if !optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::to_bool(&raw const inner_value) {
                *ret = optional_2::<
                    list<U, allocator<U>>,
                    __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                >::from_nullopt_t(NULLOPT);
                return;
            }
            list::<U, allocator<U>>::push_back(
                copus_value,
                optional_2::<U, __optional_move_base<U, __optional_destruct_base<U>>>::deref_move(&raw mut inner_value),
            );
        }
        optional_2::<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >::construct_from_v(ret, copus_value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn from_value(
        ret: *mut optional_2<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >,
        this: *const Self,
        value: *const vector<T, allocator<T>>,
    ) where
        __allocation_guard<allocator<__list_node<U>>, __list_node<U>>: rt::Destroy,
        list<U, allocator<U>>: rt::Destroy,
        InnerDomainT: FromValueValue<T, optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>, (), ()>,
        *mut __list_node<U>: ConstructAt<
                *mut __list_node_base<U>,
                *mut __list_node_base<U>,
                *mut *mut __list_node_base<U>,
                *mut *mut __list_node_base<U>,
            >,
    {
        rt::object!(copus_value = list::<U, allocator<U>>::construct());
        for elem in rt::each(vector::<T, allocator<T>>::begin(value).__i, vector::<T, allocator<T>>::end(value).__i) {
            let mut inner_value = <InnerDomainT as FromValueValue<
                T,
                optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>,
                (),
                (),
            >>::from_value(&raw const (*this).inner, elem);
            if !optional_2::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::to_bool(&raw const inner_value) {
                *ret = optional_2::<
                    list<U, allocator<U>>,
                    __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                >::from_nullopt_t(NULLOPT);
                return;
            }
            list::<U, allocator<U>>::push_back_2(
                copus_value,
                optional_2::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::deref_move(&raw mut inner_value),
            );
        }
        optional_2::<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >::construct_from_v(ret, copus_value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn from_value_vector(
        ret: *mut optional_2<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >,
        this: *const Self,
        value: *const vector<T, allocator<T>>,
    ) where
        list<U, allocator<U>>: rt::Destroy,
        InnerDomainT: FromValueValue<T, optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>, (), ()>,
        __list_imp<U, allocator<U>>: CreateNode<U, *mut U, U>,
    {
        rt::object!(copus_value = list::<U, allocator<U>>::construct());
        for elem in rt::each(vector::<T, allocator<T>>::begin(value).__i, vector::<T, allocator<T>>::end(value).__i) {
            let mut inner_value = <InnerDomainT as FromValueValue<
                T,
                optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>,
                (),
                (),
            >>::from_value(&raw const (*this).inner, elem);
            if !optional_2::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::to_bool(&raw const inner_value) {
                *ret = optional_2::<
                    list<U, allocator<U>>,
                    __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                >::from_nullopt_t(NULLOPT);
                return;
            }
            list::<U, allocator<U>>::push_back(
                copus_value,
                optional_2::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::deref_move(&raw mut inner_value),
            );
        }
        optional_2::<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >::construct_from_v(ret, copus_value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn parse_corpus(
        ret: *mut optional_2<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >,
        this: *const Self,
        obj: *const IRObject,
    ) where
        list<U, allocator<U>>: rt::Destroy + Insert<U>,
        InnerDomainT: ParseCorpus<optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>>,
    {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        let mut subs = IRObject::subs(obj);
        if !optional::<Span<IRObject>>::to_bool_2(&raw const subs) {
            *ret = optional_2::<
                list<U, allocator<U>>,
                __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
            >::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(res = list::<U, allocator<U>>::construct());
        let range = optional::<Span<IRObject>>::deref_mut_2(&raw mut subs);
        for elem in rt::each((*range).begin(), (*range).end()) {
            let mut parsed_elem = <InnerDomainT as ParseCorpus<
                optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>,
            >>::parse_corpus(&raw const (*this).inner, elem);
            if optional_2::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::to_bool(&raw const parsed_elem) {
                <list<U, allocator<U>> as Insert<U>>::insert(
                    res,
                    __list_const_iterator::<U>::from___list_iterator(list::<U, allocator<U>>::end_mut(res)),
                    optional_2::<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>::deref_mut_2(
                        &raw mut parsed_elem,
                    ),
                );
            } else {
                *ret = optional_2::<
                    list<U, allocator<U>>,
                    __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                >::from_nullopt_t(NULLOPT);
                return;
            }
        }
        optional_2::<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >::construct_from_v(ret, res);
    }
}

impl<T: Copy, InnerDomainT: Copy>
    ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            InnerDomainT,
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
        InnerDomainT,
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
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn mutate<const N: bool, const M: usize>(
        this: *mut Self,
        val: *mut vector<T, allocator<T>>,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        DictionaryEntry<vector<T, allocator<T>>>: rt::Destroy,
        optional_2<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >: rt::Destroy
            + Assign<DictionaryEntry<vector<T, allocator<T>>>, *const DictionaryEntry<vector<T, allocator<T>>>>,
        vector<DictionaryEntry<vector<T, allocator<T>>>, allocator<DictionaryEntry<vector<T, allocator<T>>>>>:
            rt::Destroy,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy + container_mutation_helpers::Insert<T>,
        InnerDomainT:
            aggregate_of_impl::Init<T> + Mutate<T, (), (), (), (), false> + ValidateCorpusValue<T, (), (), (), (), ()>,
        TableOfRecentlyComparedBuffers:
            GetMatchingContainerDictionaryEntries<vector<T, allocator<T>>> + MakeContainer<vector<T, allocator<T>>, T>,
        Self: WithDictionary<vector<T, allocator<T>>, InnerDomainT>,
        ApplyDictionaryMutationAndSavePermanentCandidateClosure<vector<T, allocator<T>>>: Call_2,
        ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<vector<T, allocator<T>>>:
            value_mutation_helpers::Call,
        *const vector<T, allocator<T>>: CopyPart<vector<T, allocator<T>>>,
        MemoryDictionaryMutationClosure<vector<T, allocator<T>>>: value_mutation_helpers::Call,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: functional::Destroy,
    {
        optional_2::<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_move_base<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
            >,
        >::assign(&raw mut (*this).permanent_dict_candidate, NULLOPT);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t, LogMessageFatal);
                if !(Self::min_size(this) <= vector::<T, allocator<T>>::size(val)) {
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
                                vector::<T, allocator<T>>::size(val),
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
                if !(Self::min_size(this) <= vector::<T, allocator<T>>::size(val)
                    && vector::<T, allocator<T>>::size(val) <= Self::max_size(this))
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
                                        vector::<T, allocator<T>>::size(val),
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
        let can_shrink = vector::<T, allocator<T>>::size(val) > Self::min_size(this);
        let can_grow = !only_shrink && vector::<T, allocator<T>>::size(val) < Self::max_size(this);
        let can_change = vector::<T, allocator<T>>::size(val) != 0;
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
                erase_random_chunk::<vector<T, allocator<T>>, T>(val, prng, Self::min_size(this));
                return;
            }
        }
        if can_grow {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                let element_val = <InnerDomainT as aggregate_of_impl::Init<T>>::init(&raw mut (*this).inner, prng);
                container_mutation_helpers::insert_random_chunk::<T>(val, prng, Self::max_size(this), element_val);
                return;
            }
        }
        if can_change {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                // If possible, mutate a consecutive chunk.
                let changes: usize = if vector::<T, allocator<T>>::size(val) == 1 {
                    1
                } else {
                    1usize.wrapping_add(zipf::<usize>(
                        &raw mut prng,
                        vector::<T, allocator<T>>::size(val).wrapping_sub(1),
                        2.0,
                        1.0,
                    ))
                };
                let change_offset =
                    choose_offset(vector::<T, allocator<T>>::size(val).wrapping_sub(changes).wrapping_add(1), prng);
                let mut it_start =
                    next::<__wrap_iter<*mut T>>(vector::<T, allocator<T>>::begin_mut(val), change_offset as isize);
                let it_end = next::<__wrap_iter<*mut T>>(it_start, changes as isize);
                while !eq_wrap_iter::<T>(it_start, it_end) {
                    SequenceContainerOfImplBase::<
                        vector<T, allocator<T>>,
                        InnerDomainT,
                        vector<T, allocator<T>>,
                        ContainerDictionary<vector<T, allocator<T>>>,
                        optional_2<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_move_base<
                                DictionaryEntry<vector<T, allocator<T>>>,
                                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                            >,
                        >,
                    >::mutate_element::<T>(
                        Self::self_(this)
                            as *mut SequenceContainerOfImplBase<
                                vector<T, allocator<T>>,
                                InnerDomainT,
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
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        it_start,
                    );
                    it_start = next::<__wrap_iter<*mut T>>(it_start, 1);
                }
                return;
            }
        }
        if can_use_memory_dict {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                rt::scoped!(vector<T, allocator<T>>, old_val = vector::<T, allocator<T>>::new_copy(val));
                let mut mutated = memory_dictionary_mutation::<vector<T, allocator<T>>, M, T>(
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
                            Self::validate_corpus_value::<T>(t.p(), this, val);
                            t.live()
                        })
                } {
                    vector::<T, allocator<T>>::assign_move(val, &raw mut old_val);
                    mutated = false;
                }
                // If dict failed, fall back to changing an element.
                if !mutated {
                    SequenceContainerOfImplBase::<
                        vector<T, allocator<T>>,
                        InnerDomainT,
                        vector<T, allocator<T>>,
                        ContainerDictionary<vector<T, allocator<T>>>,
                        optional_2<
                            DictionaryEntry<vector<T, allocator<T>>>,
                            __optional_move_base<
                                DictionaryEntry<vector<T, allocator<T>>>,
                                __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                            >,
                        >,
                    >::mutate_element::<T>(
                        Self::self_(this)
                            as *mut SequenceContainerOfImplBase<
                                vector<T, allocator<T>>,
                                InnerDomainT,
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
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        choose_position::<vector<T, allocator<T>>, __wrap_iter<*mut T>>(val, IncludeEnd::No, prng),
                    );
                }
            }
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn with_dictionary(
        this: *mut Self,
        manual_dict: Span<vector<T, allocator<T>>>,
    ) -> *mut SequenceContainerOfImpl<
        vector<T, allocator<T>>,
        InnerDomainT,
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
        __split_buffer<DictionaryEntry<vector<T, allocator<T>>>>: rt::Destroy,
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        DictionaryEntry<vector<T, allocator<T>>>: rt::Destroy,
    {
        for entry in rt::each(manual_dict.begin(), manual_dict.end()) {
            {
                rt::temp!(t, LogMessageFatal);
                if !(vector::<T, allocator<T>>::size(entry) <= Self::max_size(this)) {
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
            ContainerDictionary::<vector<T, allocator<T>>>::add_entry(
                &raw mut (*this).manual_dict,
                &mut rt::scoped(DictionaryEntry::<vector<T, allocator<T>>> {
                    position_hint: optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT),
                    value: vector::<T, allocator<T>>::new_copy(entry),
                })
                .0,
            );
        }
        Self::self_(this)
    }

    #[inline]
    pub unsafe fn get_value(ret: *mut vector<T, allocator<T>>, this: *const Self, value: *const vector<T, allocator<T>>)
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        *ret = vector::<T, allocator<T>>::new_copy(value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn from_value(
        ret: *mut optional_2<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >,
        this: *const Self,
        value: *const vector<T, allocator<T>>,
    ) where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        *ret = optional_2::<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >::from_v_vector(value);
    }
}

#[cfg(not(feature = "libv8.so"))]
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
    #[cfg(feature = "unittests")]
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

    #[cfg(feature = "unittests")]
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

    #[cfg(feature = "unittests")]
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

#[cfg(feature = "unittests")]
impl<T: Copy>
    ContainerOfImplBase<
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
    >
{
    #[inline]
    pub unsafe fn from_value_vector_3(
        ret: *mut OptionalI8List,
        this: *const Self,
        value: *const vector<T, allocator<T>>,
    ) {
        rt::object!(copus_value = list::<TupleI8, allocator<TupleI8>>::construct());
        for elem in rt::each(vector::<T, allocator<T>>::begin(value).__i, vector::<T, allocator<T>>::end(value).__i) {
            let mut inner_value = MapImpl::<
                ArbitraryBytesClosure<T>,
                InRangeImpl<i8>,
                T,
                TupleI8,
                TupleInRangeImpl<InRangeImpl<i8>>,
                vector<T, allocator<T>>,
            >::from_value(&raw const (*this).inner, elem);
            if !inner_value.to_bool_2() {
                *ret = OptionalI8List::from_nullopt_t(NULLOPT);
                return;
            }
            list::<TupleI8, allocator<TupleI8>>::push_back_2(
                copus_value,
                OptionalI8Tuple::deref_move_2(&raw mut inner_value),
            );
        }
        OptionalI8List::construct_from_v(ret, copus_value);
    }

    #[inline]
    pub unsafe fn parse_corpus_ir_object_2(ret: *mut OptionalI8List, this: *const Self, obj: *const IRObject) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        let mut subs = IRObject::subs(obj);
        if !optional::<Span<IRObject>>::to_bool_2(&raw const subs) {
            *ret = OptionalI8List::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(res = list::<TupleI8, allocator<TupleI8>>::construct());
        let range = optional::<Span<IRObject>>::deref_mut_2(&raw mut subs);
        for elem in rt::each((*range).begin(), (*range).end()) {
            let mut parsed_elem =
                MapImpl::<
                    ArbitraryBytesClosure<T>,
                    InRangeImpl<i8>,
                    T,
                    TupleI8,
                    TupleInRangeImpl<InRangeImpl<i8>>,
                    vector<T, allocator<T>>,
                >::parse_corpus::<i8, vector<i8, allocator<i8>>>(&raw const (*this).inner, elem);
            if parsed_elem.to_bool_2() {
                list::<TupleI8, allocator<TupleI8>>::insert_2(
                    res,
                    __list_const_iterator::<TupleI8>::from___list_iterator(
                        list::<TupleI8, allocator<TupleI8>>::end_mut(res),
                    ),
                    OptionalI8Tuple::deref_mut(&raw mut parsed_elem),
                );
            } else {
                *ret = OptionalI8List::from_nullopt_t(NULLOPT);
                return;
            }
        }
        OptionalI8List::construct_from_v(ret, res);
    }
}

#[cfg(feature = "unittests")]
impl<InnerDomainT: Copy, Derived: Copy, T: Copy, U: Copy> Construct<InnerDomainT>
    for ContainerOfImplBase<Derived, T, InnerDomainT, list<U, allocator<U>>>
where
    DomainModel<Derived, T>: rt::Destroy + domain_base::Construct<Derived>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: New,
    InnerDomainT: memory_pool::ConstructMove<*mut InnerDomainT, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, inner: *mut InnerDomainT) {
        <ContainerOfImplBase<Derived, T, InnerDomainT, list<U, allocator<U>>>>::construct_with_inner(this, inner)
    }
}

#[cfg(feature = "unittests")]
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
        + domain_base::Construct<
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
        >::construct_with_inner(this, inner)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> ConstructU8<ArbitraryImpl<T>>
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
        + domain_base::Construct<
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
        >::construct_with_inner(this, inner)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseSyntheticModuleKind as ConstructU8<ElementOfImpl<SyntheticModuleKind>>: construct(this: *mut Self, inner: *mut ElementOfImpl<SyntheticModuleKind>) = Self::construct_with_inner_synthetic_module_kind);

#[cfg(feature = "unittests")]
pub trait MutateElementWithVal<T>: Sized {
    unsafe fn mutate_element(
        this: *mut Self,
        val: *mut list<T, allocator<T>>,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<T>,
    );
}

#[cfg(feature = "unittests")]
pub trait GrowOne<T>: Sized {
    unsafe fn grow_one(this: *mut Self, val: *mut list<T, allocator<T>>, prng: BitGenRef);
}

#[cfg(feature = "unittests")]
pub trait MutateElement<T, U, V>: Sized {
    unsafe fn mutate_element(
        this: *mut Self,
        p1: *mut list<T, allocator<T>>,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<T>,
    );
}

pub trait Erase<_Tp>: Sized {
    unsafe fn erase(this: *mut Self, __p: __list_const_iterator<_Tp>) -> __list_iterator<_Tp>;
}

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy, InnerDomainT: Copy, const N: bool> MutateCopyableAny<list<U, allocator<U>>, (), (), N, 0>
    for ContainerOfImplBase<AssociativeContainerOfImpl<T, InnerDomainT, U>, T, InnerDomainT, list<U, allocator<U>>>
where
    list<U, allocator<U>>: Erase<U>,
    AssociativeContainerOfImpl<T, InnerDomainT, U>: Grow<U> + MutateElementWithVal<U>,
{
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut list<U, allocator<U>>,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        <ContainerOfImplBase<AssociativeContainerOfImpl<T, InnerDomainT, U>, T, InnerDomainT, list<U, allocator<U>>>>::mutate::<N>(this, val, prng, metadata, only_shrink)
    }
}

#[cfg(feature = "unittests")]
impl<InnerDomainT: Copy, const N: bool> MutateCopyableAny<string, (), (), N, 0>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            string,
            InnerDomainT,
            string,
            ContainerDictionary<string>,
            optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >,
        string,
        InnerDomainT,
        string,
        ContainerDictionary<string>,
        optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
    >
where
    InnerDomainT:
        aggregate_of_impl::Init<i8> + Mutate<i8, (), (), (), (), false> + ValidateCorpusValue<i8, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut string,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                string,
                InnerDomainT,
                string,
                ContainerDictionary<string>,
                optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
            >,
            string,
            InnerDomainT,
            string,
            ContainerDictionary<string>,
            optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >::mutate::<N>(this, val, prng, metadata, only_shrink)
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy, InnerDomainT: Copy, V: Copy, W: Copy> MutateCopyableAny<list<U, allocator<U>>, V, W, false, 0>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomainT, list<U, allocator<U>>>,
        vector<T, allocator<T>>,
        InnerDomainT,
        list<U, allocator<U>>,
    >
where
    list<U, allocator<U>>: Erase<U>,
    SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomainT, list<U, allocator<U>>>:
        GrowOne<U> + MutateElement<U, V, W>,
{
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut list<U, allocator<U>>,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomainT, list<U, allocator<U>>>,
            vector<T, allocator<T>>,
            InnerDomainT,
            list<U, allocator<U>>,
        >>::mutate::<V, W>(this, val, prng, metadata, only_shrink)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, InnerDomainT: Copy, const N: bool, const M: usize>
    MutateCopyableAny<vector<T, allocator<T>>, (), (), N, M>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<T, allocator<T>>,
            InnerDomainT,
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
        InnerDomainT,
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
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    DictionaryEntry<vector<T, allocator<T>>>: rt::Destroy,
    optional_2<
        DictionaryEntry<vector<T, allocator<T>>>,
        __optional_move_base<
            DictionaryEntry<vector<T, allocator<T>>>,
            __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
        >,
    >: rt::Destroy + Assign<DictionaryEntry<vector<T, allocator<T>>>, *const DictionaryEntry<vector<T, allocator<T>>>>,
    vector<DictionaryEntry<vector<T, allocator<T>>>, allocator<DictionaryEntry<vector<T, allocator<T>>>>>: rt::Destroy,
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
    vector<T, allocator<T>>: rt::Destroy + container_mutation_helpers::Insert<T>,
    InnerDomainT:
        aggregate_of_impl::Init<T> + Mutate<T, (), (), (), (), false> + ValidateCorpusValue<T, (), (), (), (), ()>,
    TableOfRecentlyComparedBuffers:
        GetMatchingContainerDictionaryEntries<vector<T, allocator<T>>> + MakeContainer<vector<T, allocator<T>>, T>,
    Self: WithDictionary<vector<T, allocator<T>>, InnerDomainT>,
    ApplyDictionaryMutationAndSavePermanentCandidateClosure<vector<T, allocator<T>>>: Call_2,
    ApplyDictionaryMutationAndSavePermanentCandidateClosure_2<vector<T, allocator<T>>>: value_mutation_helpers::Call,
    *const vector<T, allocator<T>>: CopyPart<vector<T, allocator<T>>>,
    MemoryDictionaryMutationClosure<vector<T, allocator<T>>>: value_mutation_helpers::Call,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: functional::Destroy,
{
    #[inline(always)]
    unsafe fn mutate(
        this: *mut Self,
        val: *mut vector<T, allocator<T>>,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                InnerDomainT,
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
            InnerDomainT,
            vector<T, allocator<T>>,
            ContainerDictionary<vector<T, allocator<T>>>,
            optional_2<
                DictionaryEntry<vector<T, allocator<T>>>,
                __optional_move_base<
                    DictionaryEntry<vector<T, allocator<T>>>,
                    __optional_destruct_base<DictionaryEntry<vector<T, allocator<T>>>>,
                >,
            >,
        >::mutate::<N, M>(this, val, prng, metadata, only_shrink)
    }
}

#[cfg(feature = "unittests")]
impl<InnerDomainT: Copy> WithDictionary<string, InnerDomainT>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            string,
            InnerDomainT,
            string,
            ContainerDictionary<string>,
            optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >,
        string,
        InnerDomainT,
        string,
        ContainerDictionary<string>,
        optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
    >
{
    #[inline(always)]
    unsafe fn with_dictionary(
        this: *mut Self,
        manual_dict: Span<string>,
    ) -> *mut SequenceContainerOfImpl<
        string,
        InnerDomainT,
        string,
        ContainerDictionary<string>,
        optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
    > {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                string,
                InnerDomainT,
                string,
                ContainerDictionary<string>,
                optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
            >,
            string,
            InnerDomainT,
            string,
            ContainerDictionary<string>,
            optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >::with_dictionary(this, manual_dict)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseI32 as WithDictionary<vector<i32, allocator<i32>>, InRangeImpl<i32>>: with_dictionary(this: *mut Self, manual_dict: Span<vector<i32, allocator<i32>>>) -> *mut SequenceContainerOfImplI32 = Self::with_dictionary);
#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseU16 as WithDictionary<vector<u16, allocator<u16>>, ArbitraryImpl<u16>>: with_dictionary(this: *mut Self, manual_dict: Span<vector<u16, allocator<u16>>>) -> *mut SequenceContainerOfImplU16 = Self::with_dictionary);
#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseU8 as WithDictionary<vector<u8, allocator<u8>>, ArbitraryImpl<u8>>: with_dictionary(this: *mut Self, manual_dict: Span<vector<u8, allocator<u8>>>) -> *mut SequenceContainerOfImplU8 = Self::with_dictionary_u8);

#[cfg(not(feature = "libv8.so"))]
pub trait GetValue<T, U, V>: Sized {
    unsafe fn get_value(this: *const Self, v: *const T) -> U;
}

pub trait InsertWithPosition<_Tp>: Sized {
    unsafe fn insert(this: *mut Self, __position: __wrap_iter<*const _Tp>, __x: *mut _Tp) -> __wrap_iter<*mut _Tp>;
}

pub trait InsertWithPositionSourceModuleSpec<_Tp>: Sized {
    unsafe fn insert(this: *mut Self, __position: __wrap_iter<*const _Tp>, __x: *mut _Tp) -> __wrap_iter<*mut _Tp>;
}

#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseString as domain_base::GetValue<MapValueString, list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>: get_value(ret: *mut MapValueString, this: *const Self, value: *const list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>) = Self::get_value);
#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseI32Allocator as domain_base::GetValue<SetI32Allocator, list<i32, allocator<i32>>>: get_value(ret: *mut SetI32Allocator, this: *const Self, value: *const list<i32, allocator<i32>>) = Self::get_value);

#[cfg(feature = "unittests")]
impl<InnerDomainT: Copy> domain_base::GetValue<string, string>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            string,
            InnerDomainT,
            string,
            ContainerDictionary<string>,
            optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >,
        string,
        InnerDomainT,
        string,
        ContainerDictionary<string>,
        optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
    >
{
    #[inline(always)]
    unsafe fn get_value(ret: *mut string, this: *const Self, value: *const string) {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                string,
                InnerDomainT,
                string,
                ContainerDictionary<string>,
                optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
            >,
            string,
            InnerDomainT,
            string,
            ContainerDictionary<string>,
            optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >::get_value(ret, this, value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseValue as domain_base::GetValue<vector<value::Value, allocator<value::Value>>, list<CopyableAny, allocator<CopyableAny>>>: get_value(ret: *mut vector<value::Value, allocator<value::Value>>, this: *const Self, value: *const list<CopyableAny, allocator<CopyableAny>>) = Self::get_value_value);
#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseI32 as domain_base::GetValue<vector<i32, allocator<i32>>, vector<i32, allocator<i32>>>: get_value(ret: *mut vector<i32, allocator<i32>>, this: *const Self, value: *const vector<i32, allocator<i32>>) = Self::get_value);
#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseU16 as domain_base::GetValue<vector<u16, allocator<u16>>, vector<u16, allocator<u16>>>: get_value(ret: *mut vector<u16, allocator<u16>>, this: *const Self, value: *const vector<u16, allocator<u16>>) = Self::get_value);
#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseU8 as domain_base::GetValue<vector<u8, allocator<u8>>, vector<u8, allocator<u8>>>: get_value(ret: *mut vector<u8, allocator<u8>>, this: *const Self, value: *const vector<u8, allocator<u8>>) = Self::get_value_u8);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> domain_base::GetValue<vector<u8, allocator<u8>>, list<T, allocator<T>>>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<u8, allocator<u8>>,
            MapImpl<ArbitraryBytesClosure<u8>, U, u8, T, V, vector<u8, allocator<u8>>>,
            list<T, allocator<T>>,
        >,
        vector<u8, allocator<u8>>,
        MapImpl<ArbitraryBytesClosure<u8>, U, u8, T, V, vector<u8, allocator<u8>>>,
        list<T, allocator<T>>,
    >
where
    MapImplGetValueClosure<MapImpl<ArbitraryBytesClosure<u8>, U, u8, T, V, vector<u8, allocator<u8>>>, T>:
        meta::Call<u8, (), ()>,
{
    #[inline(always)]
    unsafe fn get_value(ret: *mut vector<u8, allocator<u8>>, this: *const Self, value: *const list<T, allocator<T>>) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<
                vector<u8, allocator<u8>>,
                MapImpl<ArbitraryBytesClosure<u8>, U, u8, T, V, vector<u8, allocator<u8>>>,
                list<T, allocator<T>>,
            >,
            vector<u8, allocator<u8>>,
            MapImpl<ArbitraryBytesClosure<u8>, U, u8, T, V, vector<u8, allocator<u8>>>,
            list<T, allocator<T>>,
        >>::get_value::<()>(ret, this, value)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> domain_base::GetValue<vector<u16, allocator<u16>>, list<T, allocator<T>>>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            vector<u16, allocator<u16>>,
            MapImpl<ArbitraryBytesClosure<u16>, U, u16, T, V>,
            list<T, allocator<T>>,
        >,
        vector<u16, allocator<u16>>,
        MapImpl<ArbitraryBytesClosure<u16>, U, u16, T, V>,
        list<T, allocator<T>>,
    >
where
    MapImplGetValueClosure<MapImpl<ArbitraryBytesClosure<u16>, U, u16, T, V>, T>: meta::Call<u16, (), ()>,
{
    #[inline(always)]
    unsafe fn get_value(ret: *mut vector<u16, allocator<u16>>, this: *const Self, value: *const list<T, allocator<T>>) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<
                vector<u16, allocator<u16>>,
                MapImpl<ArbitraryBytesClosure<u16>, U, u16, T, V>,
                list<T, allocator<T>>,
            >,
            vector<u16, allocator<u16>>,
            MapImpl<ArbitraryBytesClosure<u16>, U, u16, T, V>,
            list<T, allocator<T>>,
        >>::get_value::<()>(ret, this, value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseDriverActionSpec as domain_base::GetValue<vector<DriverActionSpec, allocator<DriverActionSpec>>, list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>: get_value(ret: *mut vector<DriverActionSpec, allocator<DriverActionSpec>>, this: *const Self, value: *const list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>) = Self::get_value::<()>);
#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseEdgeSpec as domain_base::GetValue<vector<EdgeSpec, allocator<EdgeSpec>>, list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>>: get_value(ret: *mut vector<EdgeSpec, allocator<EdgeSpec>>, this: *const Self, value: *const list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>) = Self::get_value::<()>);
#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseOpKind as domain_base::GetValue<vector<StmtSpec, allocator<StmtSpec>>, ListElementOfImplCorpusType>: get_value(ret: *mut vector<StmtSpec, allocator<StmtSpec>>, this: *const Self, value: *const ListElementOfImplCorpusType) = Self::get_value::<()>);
#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseFuzzBinopOp as domain_base::GetValue<vector<FuzzBinopOp, allocator<FuzzBinopOp>>, list<CopyableAny, allocator<CopyableAny>>>: get_value(ret: *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>, this: *const Self, value: *const list<CopyableAny, allocator<CopyableAny>>) = Self::get_value::<MapImplI32InRangeImpl>);
#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseU8InRangeImpl as domain_base::GetValue<vector<SourceModuleSpec, allocator<SourceModuleSpec>>, list<TupleU8ListU8, allocator<TupleU8ListU8>>>: get_value(ret: *mut vector<SourceModuleSpec, allocator<SourceModuleSpec>>, this: *const Self, value: *const list<TupleU8ListU8, allocator<TupleU8ListU8>>) = Self::get_value_list);
#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseModule as domain_base::GetValue<vector<Module, allocator<Module>>, list<CopyableAny, allocator<CopyableAny>>>: get_value(ret: *mut vector<Module, allocator<Module>>, this: *const Self, value: *const list<CopyableAny, allocator<CopyableAny>>) = Self::get_value_list);
#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseRecursionGroup as domain_base::GetValue<vector<RecursionGroup, allocator<RecursionGroup>>, list<VariantVariant, allocator<VariantVariant>>>: get_value(ret: *mut vector<RecursionGroup, allocator<RecursionGroup>>, this: *const Self, value: *const list<VariantVariant, allocator<VariantVariant>>) = Self::get_value_list);
#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseSubType as domain_base::GetValue<vector<SubType, allocator<SubType>>, list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>: get_value(ret: *mut vector<SubType, allocator<SubType>>, this: *const Self, value: *const list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>) = Self::get_value_list);
#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseSyntheticModuleKind as domain_base::GetValue<vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>, list<ElementOfImplCorpusType, allocator<usize>>>: get_value(ret: *mut vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>, this: *const Self, value: *const list<ElementOfImplCorpusType, allocator<usize>>) = Self::get_value_synthetic_module_kind);
#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseFieldType as domain_base::GetValue<vector<FieldType, allocator<FieldType>>, list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>: get_value(ret: *mut vector<FieldType, allocator<FieldType>>, this: *const Self, value: *const list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>) = Self::get_value_field_type);
#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseConstructorOfClosure as domain_base::GetValue<vector<ValType, allocator<ValType>>, list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>: get_value(ret: *mut vector<ValType, allocator<ValType>>, this: *const Self, value: *const list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>) = Self::get_value_val_type);
#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseString as FromValueWithValue<TupleStringBasicStringCopyableAny, MapValueString>: from_value(ret: *mut OptionalStringList, this: *const Self, value: *const MapValueString) = Self::from_value);
#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseI32Allocator as FromValueWithValue<i32, SetI32Allocator>: from_value(ret: *mut OptionalI32List, this: *const Self, value: *const SetI32Allocator) = Self::from_value);

#[cfg(feature = "unittests")]
impl<InnerDomainT: Copy> domain_base::FromValueWithValue<string>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<
            string,
            InnerDomainT,
            string,
            ContainerDictionary<string>,
            optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >,
        string,
        InnerDomainT,
        string,
        ContainerDictionary<string>,
        optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
    >
{
    #[inline(always)]
    unsafe fn from_value(ret: *mut OptionalStringBasicString, this: *const Self, value: *const string) {
        ContainerOfImplBase::<
            SequenceContainerOfImpl<
                string,
                InnerDomainT,
                string,
                ContainerDictionary<string>,
                optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
            >,
            string,
            InnerDomainT,
            string,
            ContainerDictionary<string>,
            optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >::from_value(ret, this, value)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> FromValueWithValue<CopyableAny, vector<T, allocator<T>>>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        vector<T, allocator<T>>,
        Domain<T>,
        list<CopyableAny, allocator<CopyableAny>>,
    >
where
    Domain<T>: FromValue<CopyableAny, T, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn from_value(ret: *mut OptionalCopyableAnyList, this: *const Self, value: *const vector<T, allocator<T>>) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            vector<T, allocator<T>>,
            Domain<T>,
            list<CopyableAny, allocator<CopyableAny>>,
        >>::from_value_vector_2(ret, this, value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseRecursionGroup as FromValueWithValue<VariantVariant, vector<RecursionGroup, allocator<RecursionGroup>>>: from_value(ret: *mut OptionalTupleVariantList, this: *const Self, value: *const vector<RecursionGroup, allocator<RecursionGroup>>) = Self::from_value_vector_2);
#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseI32 as domain_base::FromValueWithValue<vector<i32, allocator<i32>>>: from_value(ret: *mut OptionalI32Vector, this: *const Self, value: *const vector<i32, allocator<i32>>) = Self::from_value);
#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseU16 as domain_base::FromValueWithValue<vector<u16, allocator<u16>>>: from_value(ret: *mut OptionalU16, this: *const Self, value: *const vector<u16, allocator<u16>>) = Self::from_value);
#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseU8 as domain_base::FromValueWithValue<vector<u8, allocator<u8>>>: from_value(ret: *mut OptionalU8Vector, this: *const Self, value: *const vector<u8, allocator<u8>>) = Self::from_value_u8);

#[cfg(feature = "unittests")]
impl<T: Copy> FromValueWithValue<TupleI8, vector<T, allocator<T>>>
    for ContainerOfImplBase<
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
    >
{
    #[inline(always)]
    unsafe fn from_value(ret: *mut OptionalI8List, this: *const Self, value: *const vector<T, allocator<T>>) {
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
        >>::from_value_vector_3(ret, this, value)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> FromValueWithValue<TupleI8Variant, vector<T, allocator<T>>>
    for ContainerOfImplBase<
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
    >
{
    #[inline(always)]
    unsafe fn from_value(ret: *mut OptionalI8TupleList, this: *const Self, value: *const vector<T, allocator<T>>) {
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
        >>::from_value(ret, this, value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseDriverActionSpec as FromValueWithValue<TupleElementOfImplCorpusTypeU8, vector<DriverActionSpec, allocator<DriverActionSpec>>>: from_value(ret: *mut OptionalElementOfImplCorpusTypeListU8, this: *const Self, value: *const vector<DriverActionSpec, allocator<DriverActionSpec>>) = Self::from_value);
#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseEdgeSpec as FromValueWithValue<TupleU8ElementOfImplCorpusType, vector<EdgeSpec, allocator<EdgeSpec>>>: from_value(ret: *mut OptionalU8List, this: *const Self, value: *const vector<EdgeSpec, allocator<EdgeSpec>>) = Self::from_value);
#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseU8InRangeImpl as FromValueWithValue<TupleU8ListU8, vector<SourceModuleSpec, allocator<SourceModuleSpec>>>: from_value(ret: *mut OptionalU8ListTuple, this: *const Self, value: *const vector<SourceModuleSpec, allocator<SourceModuleSpec>>) = Self::from_value_source_module_spec);
#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseOpKind as FromValueWithValue<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, vector<StmtSpec, allocator<StmtSpec>>>: from_value(ret: *mut OptionalElementOfImplCorpusTypeListElementOfImplCorpusType, this: *const Self, value: *const vector<StmtSpec, allocator<StmtSpec>>) = Self::from_value_vector);
#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseConstructorOfClosure as FromValueWithValue<TupleElementOfImplCorpusTypeVariant, vector<ValType, allocator<ValType>>>: from_value(ret: *mut OptionalElementOfImplCorpusTypeVariant, this: *const Self, value: *const vector<ValType, allocator<ValType>>) = Self::from_value_vector);
#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseFieldType as FromValueWithValue<TupleElementOfImplCorpusTypeVariantVariant, vector<FieldType, allocator<FieldType>>>: from_value(ret: *mut OptionalElementOfImplCorpusTypeVariantList, this: *const Self, value: *const vector<FieldType, allocator<FieldType>>) = Self::from_value_field_type);
#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseSubType as FromValueWithValue<TupleElementOfImplCorpusTypeVariantList, vector<SubType, allocator<SubType>>>: from_value(ret: *mut OptionalVariantTuple, this: *const Self, value: *const vector<SubType, allocator<SubType>>) = Self::from_value_sub_type);

#[cfg(feature = "unittests")]
pub trait ParseCorpus_2<T, U, V, W>: Sized {
    unsafe fn parse_corpus(
        ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        this: *const Self,
        obj: *const IRObject,
    );
}

#[cfg(feature = "unittests")]
pub trait ParseCorpus<T>: Sized {
    unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> T;
}

#[cfg(feature = "unittests")]
pub trait ToCorpus<T>: Sized {
    unsafe fn to_corpus(
        ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        this: *const IRObject,
    );
}

pub trait Insert<_Tp>: Sized {
    unsafe fn insert(this: *mut Self, __p: __list_const_iterator<_Tp>, __x: *mut _Tp) -> __list_iterator<_Tp>;
}

#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseI32Allocator as ParseCorpus_4<i32>: parse_corpus(ret: *mut OptionalI32List, this: *const Self, obj: *const IRObject) = Self::parse_corpus);

#[cfg(feature = "unittests")]
impl<T: Copy, InnerDomainT: Copy> ParseCorpus_3<T>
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
    IRObject: ToCorpus<T>,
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
        >::parse_corpus(ret, this, obj)
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy, InnerDomainT: Copy> ParseCorpus_4<U>
    for ContainerOfImplBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomainT, list<U, allocator<U>>>,
        vector<T, allocator<T>>,
        InnerDomainT,
        list<U, allocator<U>>,
    >
where
    list<U, allocator<U>>: rt::Destroy + Insert<U>,
    InnerDomainT: ParseCorpus<optional_2<U, OptionalMoveBaseTrue<U, __optional_copy_base<U>>>>,
{
    #[inline(always)]
    unsafe fn parse_corpus(
        ret: *mut optional_2<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >,
        this: *const Self,
        obj: *const IRObject,
    ) {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomainT, list<U, allocator<U>>>,
            vector<T, allocator<T>>,
            InnerDomainT,
            list<U, allocator<U>>,
        >>::parse_corpus(ret, this, obj)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ContainerOfImplBaseFieldType as ParseCorpus_3<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>: parse_corpus(ret: *mut OptionalElementOfImplCorpusTypeVariantList, this: *const Self, obj: *const IRObject) = Self::parse_corpus_field_type);

#[cfg(feature = "unittests")]
pub trait SerializeCorpus<T>: Sized {
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const T);
}

#[cfg(feature = "unittests")]
pub trait FromCorpus<T>: Sized {
    unsafe fn from_corpus(ret: *mut IRObject, value: *const T);
}

#[cfg(feature = "unittests")]
impl<U: Copy, Derived: Copy, T: Copy, InnerDomainT: Copy> serialization_helpers::SerializeCorpus<list<U, allocator<U>>>
    for ContainerOfImplBase<Derived, T, InnerDomainT, list<U, allocator<U>>>
where
    InnerDomainT: SerializeCorpus<U>,
{
    #[inline(always)]
    unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const list<U, allocator<U>>) {
        <ContainerOfImplBase<Derived, T, InnerDomainT, list<U, allocator<U>>>>::serialize_corpus(ret, this, v)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, InnerDomainT: Copy> serialization_helpers::SerializeCorpus<T>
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
        >::serialize_corpus(ret, this, v)
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, Derived: Copy, T: Copy, InnerDomainT: Copy> ValidateCorpusValueString<list<U, allocator<U>>, ()>
    for ContainerOfImplBase<Derived, T, InnerDomainT, list<U, allocator<U>>>
where
    InnerDomainT: ValidateCorpusValue<U, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const list<U, allocator<U>>) {
        <ContainerOfImplBase<Derived, T, InnerDomainT, list<U, allocator<U>>>>::validate_corpus_value(
            ret,
            this,
            corpus_value,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, InnerDomainT: Copy, U: Copy> ValidateCorpusValueString<T, U>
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
    T: Size + Begin<*const T, __wrap_iter<*const U>> + End<*const T, __wrap_iter<*const U>>,
    InnerDomainT: ValidateCorpusValue<U, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const T) {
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
        >::validate_corpus_value::<U>(ret, this, corpus_value)
    }
}

pub trait WithDictionary<T, InnerDomainT>: Sized {
    unsafe fn with_dictionary(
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
    >;
}

/// Base class for associative container domains, such as Domain<std::set> and
/// Domain<absl::flat_hash_map>; these container have a key_type, used for
/// element access by key.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssociativeContainerOfImpl<T, InnerDomain, U = TupleStringBasicStringCopyableAny> {
    pub base: ContainerOfImplBase<AssociativeContainerOfImpl<T, InnerDomain, U>, T, InnerDomain, list<U, allocator<U>>>,
    pub _of: std::marker::PhantomData<U>,
}

#[cfg(feature = "unittests")]
impl<T: Copy, InnerDomain: Copy, U: Copy> AssociativeContainerOfImpl<T, InnerDomain, U> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        VectorConstructTransaction<
            list<U, allocator<U>>,
            allocator<list<U, allocator<U>>>,
            vector<list<U, allocator<U>>, allocator<list<U, allocator<U>>>>,
        >: rt::Destroy,
        list<U, allocator<U>>:
            memory_pool::ConstructMove<*const list<U, allocator<U>>, 0, (), (), (), (), (), (), (), (), (), ()>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
        InnerDomain: memory_pool::ConstructMove<*const InnerDomain, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        <ContainerOfImplBase<AssociativeContainerOfImpl<T, InnerDomain, U>, T, InnerDomain, list<U, allocator<U>>>>::construct_copy(this as *mut ContainerOfImplBase<Self, T, InnerDomain, list<U, allocator<U>>>, other as *const ContainerOfImplBase<Self, T, InnerDomain, list<U, allocator<U>>>);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
        InnerDomain: memory_pool::ConstructMove<*mut InnerDomain, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        <ContainerOfImplBase<AssociativeContainerOfImpl<T, InnerDomain, U>, T, InnerDomain, list<U, allocator<U>>>>::construct_move(this as *mut ContainerOfImplBase<Self, T, InnerDomain, list<U, allocator<U>>>, other as *mut ContainerOfImplBase<Self, T, InnerDomain, list<U, allocator<U>>>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, inner: *mut InnerDomain)
    where
        DomainModel<Self, T>: rt::Destroy + domain_base::Construct<Self>,
        InnerDomain:
            rt::Destroy + memory_pool::ConstructMove<*mut InnerDomain, 0, (), (), (), (), (), (), (), (), (), ()>,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: New,
    {
        {
            rt::temp!(t, InnerDomain);
            <InnerDomain as memory_pool::ConstructMove<*mut InnerDomain, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(t.p(), inner);
            <ContainerOfImplBase<AssociativeContainerOfImpl<T, InnerDomain, U>, T, InnerDomain, list<U, allocator<U>>>>::construct_with_inner(this as *mut ContainerOfImplBase<Self, T, InnerDomain, list<U, allocator<U>>>, t.live());
        }
    }

    #[inline]
    pub unsafe fn init(ret: *mut list<U, allocator<U>>, this: *mut Self, prng: BitGenRef)
    where
        optional_2<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >: rt::Destroy,
        list<U, allocator<U>>: rt::Destroy
            + memory_pool::ConstructMove<*const list<U, allocator<U>>, 0, (), (), (), (), (), (), (), (), (), ()>,
        DomainBase<Self, T, list<U, allocator<U>>>: MaybeGetRandomSeed<U>,
        Self: Grow<U>,
    {
        {
            let mut seed = rt::room::<
                optional_2<
                    list<U, allocator<U>>,
                    __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                >,
            >();
            <DomainBase<Self, T, list<U, allocator<U>>> as MaybeGetRandomSeed<U>>::maybe_get_random_seed(
                &raw mut seed,
                this as *mut DomainBase<Self, T, list<U, allocator<U>>>,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<
                list<U, allocator<U>>,
                __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
            >::to_bool(&raw const seed)
            {
                <list<U, allocator<U>> as memory_pool::ConstructMove<
                    *const list<U, allocator<U>>,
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
                >>::construct_move(
                    ret,
                    optional_2::<
                        list<U, allocator<U>>,
                        __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                    >::deref_mut(&raw mut seed),
                );
                return;
            }
        }
        let size = <ContainerOfImplBase<
            AssociativeContainerOfImpl<T, InnerDomain, U>,
            T,
            InnerDomain,
            list<U, allocator<U>>,
        >>::choose_random_initial_size(
            this as *mut ContainerOfImplBase<Self, T, InnerDomain, list<U, allocator<U>>>,
            prng,
        );
        list::<U, allocator<U>>::construct(ret);
        let _val = rt::guard(ret);
        <Self as Grow<U>>::grow(this, ret, prng, size, 10000);
        if list::<U, allocator<U>>::size(ret) < <ContainerOfImplBase<AssociativeContainerOfImpl<T, InnerDomain, U>, T, InnerDomain, list<U, allocator<U>>>>::min_size(this as *const ContainerOfImplBase<Self, T, InnerDomain, list<U, allocator<U>>>) {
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
                let mut t = rt::room!(FormatSpecTemplate2<655355, 655355>);
                let mut t_2 = rt::room!(usize);
                let mut t_3 = rt::room!(usize);
                rt::temp!(t_4, string);
                str_format_3::<655355, 655355, usize, usize>(t_4.p(), {
                    t = FormatSpecTemplate2::<655355, 655355>::new(c"\n\n[!] Ineffective use of WithSize()/WithMinSize() detected!\n\nThe domain failed trying to find enough values that satisfy the constraints.\nThe minimum size requested is %u and we could only find %u elements.\n\nPlease verify that the inner domain can provide enough values.\n".as_ptr());
                    &raw const t
                }, {
                    t_2 = <ContainerOfImplBase<AssociativeContainerOfImpl<T, InnerDomain, U>, T, InnerDomain, list<U, allocator<U>>>>::min_size(this as *const ContainerOfImplBase<Self, T, InnerDomain, list<U, allocator<U>>>);
                    &raw const t_2
                }, {
                    t_3 = list::<U, allocator<U>>::size(ret);
                    &raw const t_3
                });
                abort_in_test(t_4.live())
            }
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn grow_one(this: *mut Self, val: *mut list<U, allocator<U>>, prng: BitGenRef)
    where
        Self: Grow<U>,
    {
        let failures_allowed: usize = 100;
        <Self as Grow<U>>::grow(this, val, prng, 1, failures_allowed);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, InnerDomain: Copy, U: Copy>
    memory_pool::ConstructMove<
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
    > for AssociativeContainerOfImpl<T, InnerDomain, U>
where
    VectorConstructTransaction<
        list<U, allocator<U>>,
        allocator<list<U, allocator<U>>>,
        vector<list<U, allocator<U>>, allocator<list<U, allocator<U>>>>,
    >: rt::Destroy,
    list<U, allocator<U>>:
        memory_pool::ConstructMove<*const list<U, allocator<U>>, 0, (), (), (), (), (), (), (), (), (), ()>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewCopy,
    InnerDomain: memory_pool::ConstructMove<*const InnerDomain, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *const Self) {
        AssociativeContainerOfImpl::<T, InnerDomain, U>::construct_copy(this, other)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, InnerDomain: Copy, U: Copy>
    memory_pool::ConstructMove<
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
    > for AssociativeContainerOfImpl<T, InnerDomain, U>
where
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: NewMove,
    InnerDomain: memory_pool::ConstructMove<*mut InnerDomain, 0, (), (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        AssociativeContainerOfImpl::<T, InnerDomain, U>::construct_move(this, other)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue> as v8_maybe::Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = <AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>::destroy);
#[cfg(feature = "unittests")]
rt::forward!(AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32> as v8_maybe::Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = AssociativeContainerOfImpl::<SetI32Allocator, InRangeImpl<i32>, i32>::destroy);

#[cfg(feature = "unittests")]
impl<InnerDomain: Copy, T: Copy, U: Copy> ConstructI8<InnerDomain> for AssociativeContainerOfImpl<T, InnerDomain, U>
where
    DomainModel<Self, T>: rt::Destroy + domain_base::Construct<Self>,
    InnerDomain: rt::Destroy + memory_pool::ConstructMove<*mut InnerDomain, 0, (), (), (), (), (), (), (), (), (), ()>,
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: New,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, inner: *mut InnerDomain) {
        AssociativeContainerOfImpl::<T, InnerDomain, U>::construct(this, inner)
    }
}

#[cfg(feature = "unittests")]
pub trait Grow<T>: Sized {
    unsafe fn grow(
        this: *mut Self,
        val: *mut list<T, allocator<T>>,
        prng: BitGenRef,
        n: usize,
        failures_allowed: usize,
    );
}

#[cfg(feature = "unittests")]
pub trait MaybeGetRandomSeed<T>: Sized {
    unsafe fn maybe_get_random_seed(
        ret: *mut optional_2<
            list<T, allocator<T>>,
            __optional_move_base<list<T, allocator<T>>, __optional_destruct_base<list<T, allocator<T>>>>,
        >,
        this: *mut Self,
        prng: BitGenRef,
    );
}

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy, InnerDomain: Copy> Init<list<U, allocator<U>>, (), ()>
    for AssociativeContainerOfImpl<T, InnerDomain, U>
where
    optional_2<
        list<U, allocator<U>>,
        __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
    >: rt::Destroy,
    list<U, allocator<U>>: rt::Destroy
        + memory_pool::ConstructMove<*const list<U, allocator<U>>, 0, (), (), (), (), (), (), (), (), (), ()>,
    DomainBase<Self, T, list<U, allocator<U>>>: MaybeGetRandomSeed<U>,
    Self: Grow<U>,
{
    #[inline(always)]
    unsafe fn init(ret: *mut list<U, allocator<U>>, this: *mut Self, prng: BitGenRef) {
        AssociativeContainerOfImpl::<T, InnerDomain, U>::init(ret, this, prng)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue> as Grow<TupleStringBasicStringCopyableAny>: grow(this: *mut Self, val: *mut list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>, prng: BitGenRef, n: usize, failures_allowed: usize) = <AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>::grow);
#[cfg(feature = "unittests")]
rt::forward!(AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32> as Grow<i32>: grow(this: *mut Self, val: *mut list<i32, allocator<i32>>, prng: BitGenRef, n: usize, failures_allowed: usize) = AssociativeContainerOfImpl::<SetI32Allocator, InRangeImpl<i32>, i32>::grow);
#[cfg(feature = "unittests")]
rt::forward!(AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue> as MutateElementWithVal<TupleStringBasicStringCopyableAny>: mutate_element(this: *mut Self, val: *mut list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool, it: __list_iterator<TupleStringBasicStringCopyableAny>) = <AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>::mutate_element);
#[cfg(feature = "unittests")]
rt::forward!(AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32> as MutateElementWithVal<i32>: mutate_element(this: *mut Self, val: *mut list<i32, allocator<i32>>, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool, it: __list_iterator<i32>) = AssociativeContainerOfImpl::<SetI32Allocator, InRangeImpl<i32>, i32>::mutate_element);

pub trait ConstructCopy: Sized {
    unsafe fn construct_copy(this: *mut Self, other: *const Self);
}

pub trait ConstructMove: Sized {
    unsafe fn construct_move(this: *mut Self, other: *mut Self);
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImplBase<T, InnerDomain, U, V = bool, W = optional<V>> {
    pub base: ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>,
}

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplBaseI8CharTraits = SequenceContainerOfImplBase<
    string,
    ArbitraryImpl<i8>,
    string,
    ContainerDictionary<string>,
    optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
>;

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, InnerDomain: Copy, U: Copy, V: Copy, W: Copy> SequenceContainerOfImplBase<T, InnerDomain, U, V, W> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>: ConstructCopy,
    {
        <ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W> as ConstructCopy>::construct_copy(this as *mut ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>, other as *const ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>: ConstructMove,
    {
        <ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W> as ConstructMove>::construct_move(this as *mut ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>, other as *mut ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>: Destroy,
    {
        <ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W> as Destroy>::destroy(this as *mut ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_with_inner(this: *mut Self, inner: *mut InnerDomain)
    where
        InnerDomain:
            rt::Destroy + memory_pool::ConstructMove<*mut InnerDomain, 0, (), (), (), (), (), (), (), (), (), ()>,
        ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>:
            Construct<InnerDomain>,
    {
        {
            rt::temp!(t, InnerDomain);
            <InnerDomain as memory_pool::ConstructMove<*mut InnerDomain, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(t.p(), inner);
            <ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W> as Construct<InnerDomain>>::construct(this as *mut ContainerOfImplBase<SequenceContainerOfImpl<T, InnerDomain, U, V, W>, T, InnerDomain, U, V, W>, t.live());
        }
    }
}

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplBaseI8Allocator = SequenceContainerOfImplBase<
    string,
    InRangeImpl<i8>,
    string,
    ContainerDictionary<string>,
    optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplBaseValue = SequenceContainerOfImplBase<
    vector<value::Value, allocator<value::Value>>,
    Domain<value::Value>,
    list<CopyableAny, allocator<CopyableAny>>,
>;

#[cfg(feature = "unittests")]
impl<T: Copy>
    SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>
{
    #[inline]
    pub unsafe fn construct_move_vector_sequence_container_of_impl_sequence_container_of_impl_base_move(
        this: *mut Self,
        other: *mut Self,
    ) where
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: NewMove,
        Domain<T>: memory_pool::ConstructMove<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            vector<T, allocator<T>>,
            Domain<T>,
            list<CopyableAny, allocator<CopyableAny>>,
        >>::construct_move_vector_sequence_container_of_impl_container_of_impl_base_move(
            this as *mut ContainerOfImplBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
                vector<T, allocator<T>>,
                Domain<T>,
                list<CopyableAny, allocator<CopyableAny>>,
            >,
            other
                as *mut ContainerOfImplBase<
                    SequenceContainerOfImpl<
                        vector<T, allocator<T>>,
                        Domain<T>,
                        list<CopyableAny, allocator<CopyableAny>>,
                    >,
                    vector<T, allocator<T>>,
                    Domain<T>,
                    list<CopyableAny, allocator<CopyableAny>>,
                >,
        );
    }

    #[inline]
    pub unsafe fn construct_with_inner_domain(this: *mut Self, inner: *mut Domain<T>)
    where
        DomainModel<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            vector<T, allocator<T>>,
        >: rt::Destroy
            + domain_base::Construct<
                SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
            >,
        Domain<T>:
            rt::Destroy + memory_pool::ConstructMove<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), ()>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: New,
    {
        {
            rt::temp!(t, Domain<T>);
            <Domain<T> as memory_pool::ConstructMove<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(t.p(), inner);
            <ContainerOfImplBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
                vector<T, allocator<T>>,
                Domain<T>,
                list<CopyableAny, allocator<CopyableAny>>,
            >>::construct_with_inner_domain(
                this as *mut ContainerOfImplBase<
                    SequenceContainerOfImpl<
                        vector<T, allocator<T>>,
                        Domain<T>,
                        list<CopyableAny, allocator<CopyableAny>>,
                    >,
                    vector<T, allocator<T>>,
                    Domain<T>,
                    list<CopyableAny, allocator<CopyableAny>>,
                >,
                t.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn count_number_of_fields_copyable_any(
        this: *mut Self,
        val: *mut list<CopyableAny, allocator<CopyableAny>>,
    ) -> usize
    where
        Domain<T>: CountNumberOfFields,
    {
        let mut total_weight: usize = 0;
        let mut begin = list::<CopyableAny, allocator<CopyableAny>>::begin_mut(val);
        let end = list::<CopyableAny, allocator<CopyableAny>>::end_mut(val);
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
        val: *mut list<CopyableAny, allocator<CopyableAny>>,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize
    where
        Domain<T>: MutateSelectedField,
    {
        let mut field_counter: usize = 0;
        let mut begin = list::<CopyableAny, allocator<CopyableAny>>::begin_mut(val);
        let end = list::<CopyableAny, allocator<CopyableAny>>::end_mut(val);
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
        p1: *mut list<CopyableAny, allocator<CopyableAny>>,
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

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, InnerDomain: Copy, U: Copy>
    SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>
{
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: functional::Destroy,
        InnerDomain: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
        __list_imp<U, allocator<U>>: DeleteNode<U>,
    {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
            vector<T, allocator<T>>,
            InnerDomain,
            list<U, allocator<U>>,
        >>::destroy_2(
            this as *mut ContainerOfImplBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
                vector<T, allocator<T>>,
                InnerDomain,
                list<U, allocator<U>>,
            >,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init_bit_gen_ref(ret: *mut list<U, allocator<U>>, this: *mut Self, prng: BitGenRef)
    where
        __split_buffer<list<U, allocator<U>>>: rt::Destroy,
        optional_2<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >: rt::Destroy,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        list<U, allocator<U>>: rt::Destroy
            + memory_pool::ConstructMove<*const list<U, allocator<U>>, 0, (), (), (), (), (), (), (), (), (), ()>,
        U: rt::Destroy,
        __list_imp<U, allocator<U>>: DeleteNode<U> + CreateNode<U, *const U, *const U> + CreateNode<U, *mut U, U>,
        ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
            vector<T, allocator<T>>,
            InnerDomain,
            list<U, allocator<U>>,
        >: FromValueWithValue<U, vector<T, allocator<T>>>,
        InnerDomain: ValidateCorpusValue<U, (), (), (), (), ()> + Init<U, (), ()>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: functional::Assign,
    {
        {
            let mut seed = rt::room::<
                optional_2<
                    list<U, allocator<U>>,
                    __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                >,
            >();
            <DomainBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
                vector<T, allocator<T>>,
                list<U, allocator<U>>,
            >>::maybe_get_random_seed_bit_gen_ref_4::<InnerDomain>(
                &raw mut seed,
                this as *mut DomainBase<
                    SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
                    vector<T, allocator<T>>,
                    list<U, allocator<U>>,
                >,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<
                list<U, allocator<U>>,
                __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
            >::to_bool(&raw const seed)
            {
                list::<U, allocator<U>>::construct_copy(
                    ret,
                    optional_2::<
                        list<U, allocator<U>>,
                        __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                    >::deref_mut(&raw mut seed),
                );
                return;
            }
        }
        let size = <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
            vector<T, allocator<T>>,
            InnerDomain,
            list<U, allocator<U>>,
        >>::choose_random_initial_size(
            this as *mut ContainerOfImplBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
                vector<T, allocator<T>>,
                InnerDomain,
                list<U, allocator<U>>,
            >,
            prng,
        );
        list::<U, allocator<U>>::construct(ret);
        let _val = rt::guard(ret);
        while list::<U, allocator<U>>::size(ret) < size {
            {
                rt::temp!(t, U);
                list::<U, allocator<U>>::insert(
                    ret,
                    __list_const_iterator::<U>::from___list_iterator(list::<U, allocator<U>>::end_mut(ret)),
                    {
                        <InnerDomain as Init<U, (), ()>>::init(t.p(), &raw mut (*this).base.inner, prng);
                        t.live()
                    },
                );
            }
        }
        core::mem::forget(_val);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init(ret: *mut list<U, allocator<U>>, this: *mut Self, prng: BitGenRef)
    where
        optional_2<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >: rt::Destroy,
        list<U, allocator<U>>: rt::Destroy
            + memory_pool::ConstructMove<*const list<U, allocator<U>>, 0, (), (), (), (), (), (), (), (), (), ()>
            + Insert<U>,
        DomainBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
            vector<T, allocator<T>>,
            list<U, allocator<U>>,
        >: MaybeGetRandomSeed<U>,
        InnerDomain: aggregate_of_impl::Init<U>,
    {
        {
            let mut seed = rt::room::<
                optional_2<
                    list<U, allocator<U>>,
                    __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                >,
            >();
            <DomainBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
                vector<T, allocator<T>>,
                list<U, allocator<U>>,
            > as MaybeGetRandomSeed<U>>::maybe_get_random_seed(
                &raw mut seed,
                this as *mut DomainBase<
                    SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
                    vector<T, allocator<T>>,
                    list<U, allocator<U>>,
                >,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<
                list<U, allocator<U>>,
                __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
            >::to_bool(&raw const seed)
            {
                <list<U, allocator<U>> as memory_pool::ConstructMove<
                    *const list<U, allocator<U>>,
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
                >>::construct_move(
                    ret,
                    optional_2::<
                        list<U, allocator<U>>,
                        __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                    >::deref_mut(&raw mut seed),
                );
                return;
            }
        }
        let size = <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
            vector<T, allocator<T>>,
            InnerDomain,
            list<U, allocator<U>>,
        >>::choose_random_initial_size(
            this as *mut ContainerOfImplBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
                vector<T, allocator<T>>,
                InnerDomain,
                list<U, allocator<U>>,
            >,
            prng,
        );
        list::<U, allocator<U>>::construct(ret);
        let _val = rt::guard(ret);
        while list::<U, allocator<U>>::size(ret) < size {
            <list<U, allocator<U>> as Insert<U>>::insert(
                ret,
                __list_const_iterator::<U>::from___list_iterator(list::<U, allocator<U>>::end_mut(ret)),
                &mut <InnerDomain as aggregate_of_impl::Init<U>>::init(&raw mut (*this).base.inner, prng),
            );
        }
        core::mem::forget(_val);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<list<U, allocator<U>>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
        >,
    ) where
        list<U, allocator<U>>: rt::Destroy + Insert<U>,
        optional_2<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >: rt::Destroy,
        InitTraversalContext<InnerDomain>: rt::Destroy,
        StatusOr<U>: rt::Destroy,
        TraversalContext<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>>:
            FailWithBudgetExceeded_2,
        DomainBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
            vector<T, allocator<T>>,
            list<U, allocator<U>>,
        >: MaybeGetRandomSeed<U>,
        InnerDomain: InitWithTraversalCtxValue<U, (), ()>,
    {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>>::status(&raw mut status_value, ctx as *const TraversalContext<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>>);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                <StatusOr<list<U, allocator<U>>>>::construct_from_status_status(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>>::is_resource_exhausted(ctx as *const TraversalContext<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>>) {
            if <ContainerOfImplBase<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>, vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>>::min_size(this as *const ContainerOfImplBase<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>, vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>) > 0 {
                <TraversalContext<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>> as FailWithBudgetExceeded_2>::fail_with_budget_exceeded(ctx as *mut TraversalContext<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>>);
                {
                    rt::temp!(t, Status);
                    TraversalContext::<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>>::status(t.p(), ctx as *const TraversalContext<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>>);
                    <StatusOr<list<U, allocator<U>>>>::construct_from_status(ret, t.live());
                }
                return;
            }
            {
                rt::temp!(t, list<U, allocator<U>>);
                list::<U, allocator<U>>::construct(t.p());
                <StatusOr<list<U, allocator<U>>>>::construct_from_u_2::<*mut list<U, allocator<U>>, list<U, allocator<U>>>(ret, t.live());
            }
            return;
        }
        {
            let mut seed = rt::room::<
                optional_2<
                    list<U, allocator<U>>,
                    __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                >,
            >();
            <DomainBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
                vector<T, allocator<T>>,
                list<U, allocator<U>>,
            > as MaybeGetRandomSeed<U>>::maybe_get_random_seed(
                &raw mut seed,
                this as *mut DomainBase<
                    SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
                    vector<T, allocator<T>>,
                    list<U, allocator<U>>,
                >,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<
                list<U, allocator<U>>,
                __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
            >::to_bool(&raw const seed)
            {
                <StatusOr<list<U, allocator<U>>>>::construct_from_u_2::<
                    *mut list<U, allocator<U>>,
                    list<U, allocator<U>>,
                >(
                    ret,
                    optional_2::<
                        list<U, allocator<U>>,
                        __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                    >::deref_move(&raw mut seed),
                );
                return;
            }
        }
        let size = <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
            vector<T, allocator<T>>,
            InnerDomain,
            list<U, allocator<U>>,
        >>::choose_random_initial_size(
            this as *mut ContainerOfImplBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
                vector<T, allocator<T>>,
                InnerDomain,
                list<U, allocator<U>>,
            >,
            prng,
        );
        rt::object!(val = list::<U, allocator<U>>::construct());
        while list::<U, allocator<U>>::size(val) < size {
            let mut elem = rt::room::<StatusOr<U>>();
            <InnerDomain as InitWithTraversalCtxValue<U, (), ()>>::init_with_traversal_ctx(
                &raw mut elem,
                &raw mut (*this).base.inner,
                prng,
                &mut rt::scoped(InitTraversalContext::<InnerDomain>::new::<
                    SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
                >(ctx))
                .0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !<StatusOr<U>>::ok(&raw const elem) {
                if list::<U, allocator<U>>::size(val)
                    >= <ContainerOfImplBase<
                        SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
                        vector<T, allocator<T>>,
                        InnerDomain,
                        list<U, allocator<U>>,
                    >>::min_size(
                        this as *const ContainerOfImplBase<
                            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
                            vector<T, allocator<T>>,
                            InnerDomain,
                            list<U, allocator<U>>,
                        >,
                    )
                {
                    <StatusOr<list<U, allocator<U>>>>::construct_from_u_2::<
                        *mut list<U, allocator<U>>,
                        list<U, allocator<U>>,
                    >(ret, val);
                    return;
                }
                {
                    rt::temp!(t, Status);
                    <StatusOr<U>>::status_move(t.p(), &raw mut elem);
                    <StatusOr<list<U, allocator<U>>>>::construct_from_status(ret, t.live());
                }
                return;
            }
            <list<U, allocator<U>> as Insert<U>>::insert(
                val,
                __list_const_iterator::<U>::from___list_iterator(list::<U, allocator<U>>::end_mut(val)),
                OperatorBase::<U>::deref_move(&raw mut elem as *mut OperatorBase<U>),
            );
        }
        <StatusOr<list<U, allocator<U>>>>::construct_from_u_2::<*mut list<U, allocator<U>>, list<U, allocator<U>>>(
            ret, val,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init_with_traversal_ctx_bit_gen_ref<V: Copy>(
        ret: *mut StatusOr<list<U, allocator<U>>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
        >,
    ) where
        list<U, allocator<U>>: rt::Destroy + Insert<U>,
        optional_2<
            list<U, allocator<U>>,
            __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
        >: rt::Destroy,
        InitTraversalContext<InnerDomain>: rt::Destroy,
        StatusOr<U, V>: rt::Destroy + Ok + aggregate_of_impl::Status,
        TraversalContext<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>>:
            FailWithBudgetExceeded,
        DomainBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
            vector<T, allocator<T>>,
            list<U, allocator<U>>,
        >: MaybeGetRandomSeed<U>,
        DomainBase<InnerDomain, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>:
            InitWithTraversalCtx<U, V, InitTraversalContext<InnerDomain>, ()>,
        OperatorBase<U>: Deref<U>,
    {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>>::status(&raw mut status_value, ctx as *const TraversalContext<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>>);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                <StatusOr<list<U, allocator<U>>>>::construct_from_status_status(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>>::is_resource_exhausted(ctx as *const TraversalContext<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>>) {
            if <ContainerOfImplBase<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>, vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>>::min_size(this as *const ContainerOfImplBase<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>, vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>) > 0 {
                <TraversalContext<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>> as FailWithBudgetExceeded>::fail_with_budget_exceeded(ctx as *mut TraversalContext<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>>);
                {
                    rt::temp!(t, Status);
                    TraversalContext::<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>>::status(t.p(), ctx as *const TraversalContext<SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>>);
                    <StatusOr<list<U, allocator<U>>>>::construct_from_status(ret, t.live());
                }
                return;
            }
            {
                rt::temp!(t, list<U, allocator<U>>);
                list::<U, allocator<U>>::construct(t.p());
                <StatusOr<list<U, allocator<U>>>>::construct_from_u_2::<*mut list<U, allocator<U>>, list<U, allocator<U>>>(ret, t.live());
            }
            return;
        }
        {
            let mut seed = rt::room::<
                optional_2<
                    list<U, allocator<U>>,
                    __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                >,
            >();
            <DomainBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
                vector<T, allocator<T>>,
                list<U, allocator<U>>,
            > as MaybeGetRandomSeed<U>>::maybe_get_random_seed(
                &raw mut seed,
                this as *mut DomainBase<
                    SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
                    vector<T, allocator<T>>,
                    list<U, allocator<U>>,
                >,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if optional_2::<
                list<U, allocator<U>>,
                __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
            >::to_bool(&raw const seed)
            {
                <StatusOr<list<U, allocator<U>>>>::construct_from_u_2::<
                    *mut list<U, allocator<U>>,
                    list<U, allocator<U>>,
                >(
                    ret,
                    optional_2::<
                        list<U, allocator<U>>,
                        __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
                    >::deref_move(&raw mut seed),
                );
                return;
            }
        }
        let size = <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
            vector<T, allocator<T>>,
            InnerDomain,
            list<U, allocator<U>>,
        >>::choose_random_initial_size(
            this as *mut ContainerOfImplBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
                vector<T, allocator<T>>,
                InnerDomain,
                list<U, allocator<U>>,
            >,
            prng,
        );
        rt::object!(val = list::<U, allocator<U>>::construct());
        while list::<U, allocator<U>>::size(val) < size {
            let mut elem = rt::room::<StatusOr<U, V>>();
            <DomainBase<InnerDomain, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>> as InitWithTraversalCtx<
                U,
                V,
                InitTraversalContext<InnerDomain>,
                (),
            >>::init_with_traversal_ctx(
                &raw mut elem,
                &raw mut (*this).base.inner
                    as *mut DomainBase<InnerDomain, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>,
                prng,
                &mut rt::scoped(InitTraversalContext::<InnerDomain>::new::<
                    SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
                >(ctx))
                .0,
            );
            let _elem = rt::guard(&raw mut elem);
            if !<StatusOr<U, V> as Ok>::ok(&raw const elem) {
                if list::<U, allocator<U>>::size(val)
                    >= <ContainerOfImplBase<
                        SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
                        vector<T, allocator<T>>,
                        InnerDomain,
                        list<U, allocator<U>>,
                    >>::min_size(
                        this as *const ContainerOfImplBase<
                            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
                            vector<T, allocator<T>>,
                            InnerDomain,
                            list<U, allocator<U>>,
                        >,
                    )
                {
                    <StatusOr<list<U, allocator<U>>>>::construct_from_u_2::<
                        *mut list<U, allocator<U>>,
                        list<U, allocator<U>>,
                    >(ret, val);
                    return;
                }
                {
                    rt::temp!(t, Status);
                    <StatusOr<U, V> as aggregate_of_impl::Status>::status(t.p(), &raw mut elem);
                    <StatusOr<list<U, allocator<U>>>>::construct_from_status(ret, t.live());
                }
                return;
            }
            <list<U, allocator<U>> as Insert<U>>::insert(
                val,
                __list_const_iterator::<U>::from___list_iterator(list::<U, allocator<U>>::end_mut(val)),
                <OperatorBase<U> as Deref<U>>::deref(&raw mut elem as *mut OperatorBase<U>),
            );
        }
        <StatusOr<list<U, allocator<U>>>>::construct_from_u_2::<*mut list<U, allocator<U>>, list<U, allocator<U>>>(
            ret, val,
        );
    }

    #[inline]
    pub unsafe fn count_number_of_fields(this: *mut Self, val: *mut list<U, allocator<U>>) -> usize {
        let mut total_weight: usize = 0;
        let mut begin = list::<U, allocator<U>>::begin_mut(val);
        let end = list::<U, allocator<U>>::end_mut(val);
        while ne::<U>(begin, end) {
            let i = begin.deref();
            total_weight = total_weight.wrapping_add(DomainBase::<
                InnerDomain,
                T,
                U,
                vector<U, allocator<U>>,
                vector<T, allocator<T>>,
            >::count_number_of_fields(
                &raw mut (*this).base.inner
                    as *mut DomainBase<InnerDomain, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>,
                i,
            ));
            __list_iterator::<U>::inc(&raw mut begin);
        }
        total_weight
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn mutate_selected_field(
        this: *mut Self,
        val: *mut list<U, allocator<U>>,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let mut field_counter: usize = 0;
        let mut begin = list::<U, allocator<U>>::begin_mut(val);
        let end = list::<U, allocator<U>>::end_mut(val);
        while ne::<U>(begin, end) {
            let i = begin.deref();
            field_counter = field_counter.wrapping_add(DomainBase::<
                InnerDomain,
                T,
                U,
                vector<U, allocator<U>>,
                vector<T, allocator<T>>,
            >::mutate_selected_field(
                &raw mut (*this).base.inner
                    as *mut DomainBase<InnerDomain, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>,
                i,
                prng,
                metadata,
                only_shrink,
                selected_field_index.wrapping_sub(field_counter),
            ));
            if field_counter >= selected_field_index {
                break;
            }
            __list_iterator::<U>::inc(&raw mut begin);
        }
        field_counter
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn grow_one_2(this: *mut Self, val: *mut list<U, allocator<U>>, prng: BitGenRef)
    where
        U: rt::Destroy,
        __list_imp<U, allocator<U>>: CreateNode<U, *mut U, U>,
        InnerDomain: Init<U, (), ()>,
    {
        {
            rt::temp!(t, U);
            list::<U, allocator<U>>::insert(
                val,
                __list_const_iterator::<U>::from___list_iterator(choose_position::<
                    list<U, allocator<U>>,
                    __list_iterator<U>,
                >(val, IncludeEnd::Yes, prng)),
                {
                    <InnerDomain as Init<U, (), ()>>::init(t.p(), &raw mut (*this).base.inner, prng);
                    t.live()
                },
            );
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn grow_one(this: *mut Self, val: *mut list<U, allocator<U>>, prng: BitGenRef)
    where
        list<U, allocator<U>>: Insert<U>,
        InnerDomain: aggregate_of_impl::Init<U>,
    {
        <list<U, allocator<U>> as Insert<U>>::insert(
            val,
            __list_const_iterator::<U>::from___list_iterator(choose_position::<
                list<U, allocator<U>>,
                __list_iterator<U>,
            >(val, IncludeEnd::Yes, prng)),
            &mut <InnerDomain as aggregate_of_impl::Init<U>>::init(&raw mut (*this).base.inner, prng),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn mutate_element<V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        p1: *mut list<U, allocator<U>>,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<U>,
    ) where
        InnerDomain: Mutate<U, V, W, X, Y, false>,
    {
        <InnerDomain as Mutate<U, V, W, X, Y, false>>::mutate(
            &raw mut (*this).base.inner,
            it.deref(),
            prng,
            metadata,
            only_shrink,
        );
    }
}

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplBaseI32 = SequenceContainerOfImplBase<
    vector<i32, allocator<i32>>,
    InRangeImpl<i32>,
    vector<i32, allocator<i32>>,
    ContainerDictionary<vector<i32, allocator<i32>>>,
    OptionalI32VectorDictionaryEntry,
>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplBaseU8 = SequenceContainerOfImplBase<
    vector<u8, allocator<u8>>,
    ArbitraryImpl<u8>,
    vector<u8, allocator<u8>>,
    ContainerDictionary<vector<u8, allocator<u8>>>,
    OptionalU8DictionaryEntry,
>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplBaseArbitraryBytesClosureU8 =
    SequenceContainerOfImplBase<vector<u8, allocator<u8>>, MapImplI8, list<TupleI8, allocator<TupleI8>>>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplBaseArbitraryBytesClosureI8U8 = SequenceContainerOfImplBase<
    vector<u8, allocator<u8>>,
    MapImplI8InRangeImpl,
    list<TupleI8Variant, allocator<TupleI8Variant>>,
>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplBaseU16 = SequenceContainerOfImplBase<
    vector<u16, allocator<u16>>,
    ArbitraryImpl<u16>,
    vector<u16, allocator<u16>>,
    ContainerDictionary<vector<u16, allocator<u16>>>,
    OptionalU16DictionaryEntry,
>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplBaseArbitraryBytesClosureU16 =
    SequenceContainerOfImplBase<vector<u16, allocator<u16>>, MapImplI8_2, list<TupleI8, allocator<TupleI8>>>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplBaseArbitraryBytesClosureI8U16 = SequenceContainerOfImplBase<
    vector<u16, allocator<u16>>,
    MapImplI8InRangeImpl_2,
    list<TupleI8Variant, allocator<TupleI8Variant>>,
>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplBaseDriverActionSpec = SequenceContainerOfImplBase<
    vector<DriverActionSpec, allocator<DriverActionSpec>>,
    AggregateOfImplDriverActionKind,
    list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
>;

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    SequenceContainerOfImplBase<
        vector<T, allocator<T>>,
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
        list<W, allocator<W>>,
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
        X: Destroy_4,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<
                vector<T, allocator<T>>,
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                list<W, allocator<W>>,
            >,
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list<W, allocator<W>>,
        >>::destroy_3(
            this as *mut ContainerOfImplBase<
                SequenceContainerOfImpl<
                    vector<T, allocator<T>>,
                    AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                    list<W, allocator<W>>,
                >,
                vector<T, allocator<T>>,
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                list<W, allocator<W>>,
            >,
        );
    }
}

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplBaseEdgeSpec = SequenceContainerOfImplBase<
    vector<EdgeSpec, allocator<EdgeSpec>>,
    AggregateOfImplU8,
    list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplBaseU8InRangeImpl = SequenceContainerOfImplBase<
    vector<SourceModuleSpec, allocator<SourceModuleSpec>>,
    AggregateOfImplU8InRangeImplSourceModuleSpec,
    list<TupleU8ListU8, allocator<TupleU8ListU8>>,
>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplBaseOpKind = SequenceContainerOfImplBase<
    vector<StmtSpec, allocator<StmtSpec>>,
    AggregateOfImplOpKind,
    ListElementOfImplCorpusType,
>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplBaseSyntheticModuleKind = SequenceContainerOfImplBase<
    vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
    ElementOfImpl<SyntheticModuleKind>,
    list<ElementOfImplCorpusType, allocator<usize>>,
>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplBaseFuzzBinopOp = SequenceContainerOfImplBase<
    vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
    Domain<FuzzBinopOp>,
    list<CopyableAny, allocator<CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplBaseFieldType = SequenceContainerOfImplBase<
    vector<FieldType, allocator<FieldType>>,
    AggregateOfImplConstructorOfClosure,
    list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplBaseModule = SequenceContainerOfImplBase<
    vector<Module, allocator<Module>>,
    Domain<Module>,
    list<CopyableAny, allocator<CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplBaseRecursionGroup = SequenceContainerOfImplBase<
    vector<RecursionGroup, allocator<RecursionGroup>>,
    OneOfImplRecursionGroup,
    list<VariantVariant, allocator<VariantVariant>>,
>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplBaseSubType = SequenceContainerOfImplBase<
    vector<SubType, allocator<SubType>>,
    MapImplBoolArbitraryImpl,
    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplBaseConstructorOfClosure = SequenceContainerOfImplBase<
    vector<ValType, allocator<ValType>>,
    MapImplNumTypeVariant,
    list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
>;

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, InnerDomain: Copy, U: Copy, V: Copy, W: Copy>
    SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomain, U, V, W>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_with_inner_2(this: *mut Self, inner: *mut InnerDomain)
    where
        InnerDomain: rt::Destroy + NewWithZone<*mut InnerDomain, (), false, (), (), false>,
        ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U, V, W>,
            vector<T, allocator<T>>,
            InnerDomain,
            U,
            V,
            W,
        >: ConstructU8<InnerDomain>,
    {
        <ContainerOfImplBase<
            SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U, V, W>,
            vector<T, allocator<T>>,
            InnerDomain,
            U,
            V,
            W,
        > as ConstructU8<InnerDomain>>::construct(
            this as *mut ContainerOfImplBase<
                SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U, V, W>,
                vector<T, allocator<T>>,
                InnerDomain,
                U,
                V,
                W,
            >,
            &mut rt::scoped(<InnerDomain as NewWithZone<*mut InnerDomain, (), false, (), (), false>>::new(inner)).0,
        );
    }
}

#[cfg(feature = "unittests")]
impl<InnerDomain: Copy>
    SequenceContainerOfImplBase<
        string,
        InnerDomain,
        string,
        ContainerDictionary<string>,
        optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
    >
{
    #[inline]
    pub unsafe fn init(ret: *mut string, this: *mut Self, prng: BitGenRef)
    where
        InnerDomain: aggregate_of_impl::Init<i8> + ValidateCorpusValue<i8, (), (), (), (), ()>,
    {
        {
            let mut seed = rt::room!(OptionalStringBasicString);
            DomainBase::<
                SequenceContainerOfImpl<
                    string,
                    InnerDomain,
                    string,
                    ContainerDictionary<string>,
                    optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                >,
                string,
                string,
                vector<string, allocator<string>>,
                vector<string, allocator<string>>,
            >::maybe_get_random_seed::<i8, ()>(
                &raw mut seed,
                this as *mut DomainBase<
                    SequenceContainerOfImpl<
                        string,
                        InnerDomain,
                        string,
                        ContainerDictionary<string>,
                        optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                    >,
                    string,
                    string,
                    vector<string, allocator<string>>,
                    vector<string, allocator<string>>,
                >,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if OptionalStringBasicString::to_bool(&raw const seed) {
                *ret = string::new_copy(OptionalStringBasicString::deref_mut(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase::<
            SequenceContainerOfImpl<
                string,
                InnerDomain,
                string,
                ContainerDictionary<string>,
                optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
            >,
            string,
            InnerDomain,
            string,
            ContainerDictionary<string>,
            optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >::choose_random_initial_size(
            this as *mut ContainerOfImplBase<
                SequenceContainerOfImpl<
                    string,
                    InnerDomain,
                    string,
                    ContainerDictionary<string>,
                    optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                >,
                string,
                InnerDomain,
                string,
                ContainerDictionary<string>,
                optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
            >,
            prng,
        );
        *ret = string::new();
        let _val = rt::guard(ret);
        while string::size(ret) < size {
            string::insert_wrap_iter(
                ret,
                __wrap_iter::<*const i8>::from_ptr(string::end_mut(ret)),
                <InnerDomain as aggregate_of_impl::Init<i8>>::init(&raw mut (*this).base.inner, prng),
            );
        }
        core::mem::forget(_val);
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<string>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<
            SequenceContainerOfImpl<
                string,
                InnerDomain,
                string,
                ContainerDictionary<string>,
                optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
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
                optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
            >,
        >: FailWithBudgetExceeded_3,
        InnerDomain: aggregate_of_impl::Init<i8> + ValidateCorpusValue<i8, (), (), (), (), ()>,
    {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<
                SequenceContainerOfImpl<
                    string,
                    InnerDomain,
                    string,
                    ContainerDictionary<string>,
                    optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                >,
            >::status(
                &raw mut status_value,
                ctx as *const TraversalContext<
                    SequenceContainerOfImpl<
                        string,
                        InnerDomain,
                        string,
                        ContainerDictionary<string>,
                        optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                    >,
                >,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                <StatusOr<string>>::construct_from_status_status(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::<
            SequenceContainerOfImpl<
                string,
                InnerDomain,
                string,
                ContainerDictionary<string>,
                optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
            >,
        >::is_resource_exhausted(
            ctx as *const TraversalContext<
                SequenceContainerOfImpl<
                    string,
                    InnerDomain,
                    string,
                    ContainerDictionary<string>,
                    optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                >,
            >,
        ) {
            if ContainerOfImplBase::<
                SequenceContainerOfImpl<
                    string,
                    InnerDomain,
                    string,
                    ContainerDictionary<string>,
                    optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                >,
                string,
                InnerDomain,
                string,
                ContainerDictionary<string>,
                optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
            >::min_size(
                this as *const ContainerOfImplBase<
                    SequenceContainerOfImpl<
                        string,
                        InnerDomain,
                        string,
                        ContainerDictionary<string>,
                        optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                    >,
                    string,
                    InnerDomain,
                    string,
                    ContainerDictionary<string>,
                    optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                >,
            ) > 0
            {
                <TraversalContext<
                    SequenceContainerOfImpl<
                        string,
                        InnerDomain,
                        string,
                        ContainerDictionary<string>,
                        optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                    >,
                > as FailWithBudgetExceeded_3>::fail_with_budget_exceeded(
                    ctx as *mut TraversalContext<
                        SequenceContainerOfImpl<
                            string,
                            InnerDomain,
                            string,
                            ContainerDictionary<string>,
                            optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                        >,
                    >,
                );
                {
                    rt::temp!(t, Status);
                    TraversalContext::<
                        SequenceContainerOfImpl<
                            string,
                            InnerDomain,
                            string,
                            ContainerDictionary<string>,
                            optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                        >,
                    >::status(
                        t.p(),
                        ctx as *const TraversalContext<
                            SequenceContainerOfImpl<
                                string,
                                InnerDomain,
                                string,
                                ContainerDictionary<string>,
                                optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                            >,
                        >,
                    );
                    <StatusOr<string>>::construct_from_status(ret, t.live());
                }
                return;
            }
            <StatusOr<string>>::construct_from_u(ret, &mut rt::scoped(string::new()).0);
            return;
        }
        {
            let mut seed = rt::room!(OptionalStringBasicString);
            DomainBase::<
                SequenceContainerOfImpl<
                    string,
                    InnerDomain,
                    string,
                    ContainerDictionary<string>,
                    optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                >,
                string,
                string,
                vector<string, allocator<string>>,
                vector<string, allocator<string>>,
            >::maybe_get_random_seed::<i8, ()>(
                &raw mut seed,
                this as *mut DomainBase<
                    SequenceContainerOfImpl<
                        string,
                        InnerDomain,
                        string,
                        ContainerDictionary<string>,
                        optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                    >,
                    string,
                    string,
                    vector<string, allocator<string>>,
                    vector<string, allocator<string>>,
                >,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if OptionalStringBasicString::to_bool(&raw const seed) {
                <StatusOr<string>>::construct_from_u(ret, OptionalStringBasicString::deref_move(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBase::<
            SequenceContainerOfImpl<
                string,
                InnerDomain,
                string,
                ContainerDictionary<string>,
                optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
            >,
            string,
            InnerDomain,
            string,
            ContainerDictionary<string>,
            optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >::choose_random_initial_size(
            this as *mut ContainerOfImplBase<
                SequenceContainerOfImpl<
                    string,
                    InnerDomain,
                    string,
                    ContainerDictionary<string>,
                    optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                >,
                string,
                InnerDomain,
                string,
                ContainerDictionary<string>,
                optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
            >,
            prng,
        );
        rt::scoped!(string, val = string::new());
        while string::size(&raw const val) < size {
            let mut elem = rt::room!(StatusOr<i8, StatusOrData_2<i8>>);
            DomainBase::<InnerDomain, i8, i8, vector<i8, allocator<i8>>, vector<i8, allocator<i8>>>::init_with_traversal_ctx_3(&raw mut elem, &raw mut (*this).base.inner as *mut DomainBase<InnerDomain, i8, i8, vector<i8, allocator<i8>>, vector<i8, allocator<i8>>>, prng, &mut rt::scoped(InitTraversalContext::<InnerDomain>::new::<SequenceContainerOfImpl<string, InnerDomain, string, ContainerDictionary<string>, optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>>>(ctx)).0);
            let _elem = rt::guard(&raw mut elem);
            if !StatusOr::<i8, StatusOrData_2<i8>>::ok(&raw const elem) {
                if string::size(&raw const val)
                    >= ContainerOfImplBase::<
                        SequenceContainerOfImpl<
                            string,
                            InnerDomain,
                            string,
                            ContainerDictionary<string>,
                            optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                        >,
                        string,
                        InnerDomain,
                        string,
                        ContainerDictionary<string>,
                        optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                    >::min_size(
                        this as *const ContainerOfImplBase<
                            SequenceContainerOfImpl<
                                string,
                                InnerDomain,
                                string,
                                ContainerDictionary<string>,
                                optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                            >,
                            string,
                            InnerDomain,
                            string,
                            ContainerDictionary<string>,
                            optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
                        >,
                    )
                {
                    <StatusOr<string>>::construct_from_u(ret, &raw mut val);
                    return;
                }
                {
                    rt::temp!(t, Status);
                    StatusOr::<i8, StatusOrData_2<i8>>::status_move(t.p(), &raw mut elem);
                    <StatusOr<string>>::construct_from_status(ret, t.live());
                }
                return;
            }
            string::insert_wrap_iter(
                &raw mut val,
                __wrap_iter::<*const i8>::from_ptr(string::end_mut(&raw mut val)),
                *OperatorBase::<i8>::deref_move_2(&raw mut elem as *mut OperatorBase<i8>),
            );
        }
        <StatusOr<string>>::construct_from_u(ret, &raw mut val);
    }
}

#[cfg(not(feature = "libv8.so"))]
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
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init(ret: *mut vector<T, allocator<T>>, this: *mut Self, prng: BitGenRef)
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        SplitBufferConstructTransaction<T, allocator<T>, __split_buffer<T>>: rt::Destroy,
        __split_buffer<T>: rt::Destroy,
        optional_2<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >: rt::Destroy + NewWithV<vector<T, allocator<T>>, *mut vector<T, allocator<T>>>,
        vector<T, allocator<T>>: rt::Destroy,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        __split_buffer<vector<T, allocator<T>>>: rt::Destroy,
        InnerDomain: aggregate_of_impl::Init<T> + ValidateCorpusValue<T, (), (), (), (), ()>,
        ContainerOfImplBase<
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
        >: domain_base::FromValueWithValue<vector<T, allocator<T>>>,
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
        >: functional::Assign,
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
            >::maybe_get_random_seed_bit_gen_ref_5::<T>(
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
                *ret = vector::<T, allocator<T>>::new_copy(optional_2::<
                    vector<T, allocator<T>>,
                    __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
                >::deref_mut(&raw mut seed));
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
            vector::<T, allocator<T>>::insert(
                ret,
                __wrap_iter::<*const T>::from_ptr(vector::<T, allocator<T>>::end_mut(ret)),
                &mut <InnerDomain as aggregate_of_impl::Init<T>>::init(&raw mut (*this).base.inner, prng),
            );
        }
        core::mem::forget(_val);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init_with_traversal_ctx<U: Copy>(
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
        vector<T, allocator<T>>: rt::Destroy + InsertWithPosition<T>,
        optional_2<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >: rt::Destroy + NewWithV<vector<T, allocator<T>>, *mut vector<T, allocator<T>>>,
        InitTraversalContext<InnerDomain>: rt::Destroy,
        StatusOr<T, U>: rt::Destroy + Ok + aggregate_of_impl::Status,
        vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
        __split_buffer<vector<T, allocator<T>>>: rt::Destroy,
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
        >: FailWithBudgetExceeded_4,
        DomainBase<InnerDomain, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>:
            InitWithTraversalCtx<T, U, InitTraversalContext<InnerDomain>, ()>,
        OperatorBase<T>: Deref<T>,
        ContainerOfImplBase<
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
        >: domain_base::FromValueWithValue<vector<T, allocator<T>>>,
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
        InnerDomain: ValidateCorpusValue<T, (), (), (), (), ()>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: functional::Assign,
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
                > as FailWithBudgetExceeded_4>::fail_with_budget_exceeded(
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
            >::maybe_get_random_seed_bit_gen_ref_5::<T>(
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
                    >::deref_move(&raw mut seed),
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
                T,
                U,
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
                    <StatusOr<T, U> as aggregate_of_impl::Status>::status(t.p(), &raw mut elem);
                    <StatusOr<vector<T, allocator<T>>>>::construct_from_status(ret, t.live());
                }
                return;
            }
            <vector<T, allocator<T>> as InsertWithPosition<T>>::insert(
                &raw mut val,
                __wrap_iter::<*const T>::from_ptr(vector::<T, allocator<T>>::end_mut(&raw mut val)),
                <OperatorBase<T> as Deref<T>>::deref(&raw mut elem as *mut OperatorBase<T>),
            );
        }
        <StatusOr<vector<T, allocator<T>>>>::construct_from_u(ret, &raw mut val);
    }
}

#[cfg(not(feature = "libv8.so"))]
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
    pub unsafe fn count_number_of_fields<U: Copy>(this: *mut Self, val: *mut T) -> usize
    where
        T: Begin<*mut T, __wrap_iter<*mut U>> + End<*mut T, __wrap_iter<*mut U>>,
    {
        let mut total_weight: usize = 0;
        for i in rt::each(
            <T as Begin<*mut T, __wrap_iter<*mut U>>>::begin(val).__i,
            <T as End<*mut T, __wrap_iter<*mut U>>>::end(val).__i,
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

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn mutate_selected_field<U: Copy>(
        this: *mut Self,
        val: *mut T,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize
    where
        T: Begin<*mut T, __wrap_iter<*mut U>> + End<*mut T, __wrap_iter<*mut U>>,
    {
        let mut field_counter: usize = 0;
        for i in rt::each(
            <T as Begin<*mut T, __wrap_iter<*mut U>>>::begin(val).__i,
            <T as End<*mut T, __wrap_iter<*mut U>>>::end(val).__i,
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

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn mutate_element<U: Copy>(
        this: *mut Self,
        p1: *mut T,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __wrap_iter<*mut U>,
    ) where
        InnerDomain: Mutate<U, (), (), (), (), false>,
    {
        <InnerDomain as Mutate<U, (), (), (), (), false>>::mutate(
            &raw mut (*this).base.inner,
            it.deref(),
            prng,
            metadata,
            only_shrink,
        );
    }
}

pub trait Construct<InnerDomainT>: Sized {
    unsafe fn construct(this: *mut Self, inner: *mut InnerDomainT);
}

pub trait ConstructU8<InnerDomainT>: Sized {
    unsafe fn construct(this: *mut Self, inner: *mut InnerDomainT);
}

#[cfg(feature = "unittests")]
pub trait Init<T, U, V>: Sized {
    unsafe fn init(ret: *mut T, this: *mut Self, prng: BitGenRef);
}

#[cfg(feature = "unittests")]
impl<InnerDomain: Copy> domain_base::Init<string>
    for SequenceContainerOfImplBase<
        string,
        InnerDomain,
        string,
        ContainerDictionary<string>,
        optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
    >
where
    InnerDomain: aggregate_of_impl::Init<i8> + ValidateCorpusValue<i8, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn init(ret: *mut string, this: *mut Self, prng: BitGenRef) {
        SequenceContainerOfImplBase::<
            string,
            InnerDomain,
            string,
            ContainerDictionary<string>,
            optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >::init(ret, this, prng)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplBaseI32 as domain_base::Init<vector<i32, allocator<i32>>>: init(ret: *mut vector<i32, allocator<i32>>, this: *mut Self, prng: BitGenRef) = Self::init);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplBaseU16 as domain_base::Init<vector<u16, allocator<u16>>>: init(ret: *mut vector<u16, allocator<u16>>, this: *mut Self, prng: BitGenRef) = Self::init);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplBaseU8 as domain_base::Init<vector<u8, allocator<u8>>>: init(ret: *mut vector<u8, allocator<u8>>, this: *mut Self, prng: BitGenRef) = Self::init_u8);

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy, InnerDomain: Copy> domain_base::Init<list<U, allocator<U>>>
    for SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>
where
    optional_2<
        list<U, allocator<U>>,
        __optional_move_base<list<U, allocator<U>>, __optional_destruct_base<list<U, allocator<U>>>>,
    >: rt::Destroy,
    list<U, allocator<U>>: rt::Destroy
        + memory_pool::ConstructMove<*const list<U, allocator<U>>, 0, (), (), (), (), (), (), (), (), (), ()>
        + Insert<U>,
    DomainBase<
        SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
        vector<T, allocator<T>>,
        list<U, allocator<U>>,
    >: MaybeGetRandomSeed<U>,
    InnerDomain: aggregate_of_impl::Init<U>,
{
    #[inline(always)]
    unsafe fn init(ret: *mut list<U, allocator<U>>, this: *mut Self, prng: BitGenRef) {
        <SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>>::init(
            ret, this, prng,
        )
    }
}

pub trait FailWithBudgetExceeded_3: Sized {
    unsafe fn fail_with_budget_exceeded(this: *mut Self);
}

pub trait FailWithBudgetExceeded_2: Sized {
    unsafe fn fail_with_budget_exceeded(this: *mut Self);
}

pub trait FailWithBudgetExceeded_4: Sized {
    unsafe fn fail_with_budget_exceeded(this: *mut Self);
}

pub trait FailWithBudgetExceeded: Sized {
    unsafe fn fail_with_budget_exceeded(this: *mut Self);
}

#[cfg(feature = "unittests")]
impl<InnerDomain: Copy>
    InitWithTraversalCtx<
        string,
        StatusOrData<string>,
        InitTraversalContext<
            SequenceContainerOfImpl<
                string,
                InnerDomain,
                string,
                ContainerDictionary<string>,
                optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
            >,
        >,
        (),
    >
    for SequenceContainerOfImplBase<
        string,
        InnerDomain,
        string,
        ContainerDictionary<string>,
        optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
    >
where
    InitTraversalContext<InnerDomain>: rt::Destroy,
    TraversalContext<
        SequenceContainerOfImpl<
            string,
            InnerDomain,
            string,
            ContainerDictionary<string>,
            optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >,
    >: FailWithBudgetExceeded_3,
    InnerDomain: aggregate_of_impl::Init<i8> + ValidateCorpusValue<i8, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<string>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<
            SequenceContainerOfImpl<
                string,
                InnerDomain,
                string,
                ContainerDictionary<string>,
                optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
            >,
        >,
    ) {
        SequenceContainerOfImplBase::<
            string,
            InnerDomain,
            string,
            ContainerDictionary<string>,
            optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >::init_with_traversal_ctx(ret, this, prng, ctx)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    InitWithTraversalCtx<
        list<CopyableAny, allocator<CopyableAny>>,
        StatusOrData<list<CopyableAny, allocator<CopyableAny>>>,
        InitTraversalContext<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        >,
        (),
    > for SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>
where
    InitTraversalContext<Domain<T>>: rt::Destroy,
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
    TraversalContext<
        SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
    >: FailWithBudgetExceeded_2,
    Domain<T>: InitWithTraversalCtxValue<CopyableAny, (), ()>
        + FromValue<CopyableAny, T, (), (), (), (), ()>
        + ValidateCorpusValue<CopyableAny, (), (), (), (), ()>,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: functional::Assign,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<list<CopyableAny, allocator<CopyableAny>>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<
            SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>,
        >,
    ) {
        <SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>>::init_with_traversal_ctx(ret, this, prng, ctx)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplBaseDriverActionSpec as InitWithTraversalCtx<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>, StatusOrData<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>, InitTraversalContext<SequenceContainerOfImplDriverActionSpec>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<SequenceContainerOfImplDriverActionSpec>) = Self::init_with_traversal_ctx);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplBaseEdgeSpec as InitWithTraversalCtx<list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>, StatusOrData<list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>>, InitTraversalContext<SequenceContainerOfImplEdgeSpec>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<SequenceContainerOfImplEdgeSpec>) = Self::init_with_traversal_ctx);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplBaseU8InRangeImpl as InitWithTraversalCtx<list<TupleU8ListU8, allocator<TupleU8ListU8>>, StatusOrData<list<TupleU8ListU8, allocator<TupleU8ListU8>>>, InitTraversalContext<SequenceContainerOfImplSourceModuleSpec>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<list<TupleU8ListU8, allocator<TupleU8ListU8>>>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<SequenceContainerOfImplSourceModuleSpec>) = Self::init_with_traversal_ctx);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplBaseOpKind as InitWithTraversalCtx<ListElementOfImplCorpusType, StatusOrData<ListElementOfImplCorpusType>, InitTraversalContext<SequenceContainerOfImplStmtSpec>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<ListElementOfImplCorpusType>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<SequenceContainerOfImplStmtSpec>) = Self::init_with_traversal_ctx);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplBaseFieldType as InitWithTraversalCtx<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>, StatusOrData<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>, InitTraversalContext<SequenceContainerOfImplFieldType>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<SequenceContainerOfImplFieldType>) = Self::init_with_traversal_ctx);

#[cfg(feature = "unittests")]
impl<T: Copy, InnerDomain: Copy, U: Copy>
    InitWithTraversalCtx<
        vector<T, allocator<T>>,
        StatusOrData<vector<T, allocator<T>>>,
        InitTraversalContext<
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
        U,
    >
    for SequenceContainerOfImplBase<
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
where
    vector<T, allocator<T>>: rt::Destroy + InsertWithPosition<T>,
    optional_2<
        vector<T, allocator<T>>,
        __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
    >: rt::Destroy + NewWithV<vector<T, allocator<T>>, *mut vector<T, allocator<T>>>,
    InitTraversalContext<InnerDomain>: rt::Destroy,
    StatusOr<T, U>: rt::Destroy + Ok + aggregate_of_impl::Status,
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
    __split_buffer<vector<T, allocator<T>>>: rt::Destroy,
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
    >: FailWithBudgetExceeded_4,
    DomainBase<InnerDomain, T, T, vector<T, allocator<T>>, vector<T, allocator<T>>>:
        InitWithTraversalCtx<T, U, InitTraversalContext<InnerDomain>, ()>,
    OperatorBase<T>: Deref<T>,
    ContainerOfImplBase<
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
    >: domain_base::FromValueWithValue<vector<T, allocator<T>>>,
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
    InnerDomain: ValidateCorpusValue<T, (), (), (), (), ()>,
    __policy_func<
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: functional::Assign,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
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
    ) {
        SequenceContainerOfImplBase::<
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
        >::init_with_traversal_ctx::<U>(ret, this, prng, ctx)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    InitWithTraversalCtx<
        list<TupleI8, allocator<TupleI8>>,
        StatusOrData<list<TupleI8, allocator<TupleI8>>>,
        InitTraversalContext<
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
        >,
        (),
    >
    for SequenceContainerOfImplBase<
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
where
    InitTraversalContext<
        MapImpl<
            ArbitraryBytesClosure<T>,
            InRangeImpl<i8>,
            T,
            TupleI8,
            TupleInRangeImpl<InRangeImpl<i8>>,
            vector<T, allocator<T>>,
        >,
    >: rt::Destroy,
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
    vector<T, allocator<T>>: rt::Destroy,
    TraversalContext<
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
    >: FailWithBudgetExceeded,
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
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: functional::Assign,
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
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Assign,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<list<TupleI8, allocator<TupleI8>>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<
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
        >,
    ) {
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
        >>::init_with_traversal_ctx_bit_gen_ref::<StatusOrData_2<TupleI8>>(ret, this, prng, ctx)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    InitWithTraversalCtx<
        list<TupleI8Variant, allocator<TupleI8Variant>>,
        StatusOrData<list<TupleI8Variant, allocator<TupleI8Variant>>>,
        InitTraversalContext<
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
        >,
        (),
    >
    for SequenceContainerOfImplBase<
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
where
    InitTraversalContext<
        MapImpl<
            ArbitraryBytesClosure<T>,
            OneOfImplI8,
            T,
            TupleI8Variant,
            TupleOneOfImpl<OneOfImplI8>,
            vector<T, allocator<T>>,
        >,
    >: rt::Destroy,
    vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>: rt::Destroy,
    vector<T, allocator<T>>: rt::Destroy,
    TraversalContext<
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
    >: FailWithBudgetExceeded,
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
        unsafe fn(*mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>, *const __policy_storage),
    >: functional::Assign,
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
    __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Assign,
{
    #[inline(always)]
    unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<list<TupleI8Variant, allocator<TupleI8Variant>>>,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext<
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
        >,
    ) {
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
        >>::init_with_traversal_ctx_bit_gen_ref::<StatusOrData<TupleI8Variant>>(ret, this, prng, ctx)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplBaseSyntheticModuleKind as InitWithTraversalCtx<list<ElementOfImplCorpusType, allocator<usize>>, StatusOrData<list<ElementOfImplCorpusType, allocator<usize>>>, InitTraversalContext<SequenceContainerOfImplSyntheticModuleKind>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<list<ElementOfImplCorpusType, allocator<usize>>>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<SequenceContainerOfImplSyntheticModuleKind>) = Self::init_with_traversal_ctx_bit_gen_ref::<StatusOrData<usize>>);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplBaseRecursionGroup as InitWithTraversalCtx<list<VariantVariant, allocator<VariantVariant>>, StatusOrData<list<VariantVariant, allocator<VariantVariant>>>, InitTraversalContext<SequenceContainerOfImplRecursionGroup>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<list<VariantVariant, allocator<VariantVariant>>>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<SequenceContainerOfImplRecursionGroup>) = Self::init_with_traversal_ctx_bit_gen_ref::<StatusOrData<VariantVariant>>);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplBaseConstructorOfClosure as InitWithTraversalCtx<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>, StatusOrData<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>, InitTraversalContext<SequenceContainerOfImplConstructorOfClosureValType>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<SequenceContainerOfImplConstructorOfClosureValType>) = Self::init_with_traversal_ctx_bit_gen_ref::<StatusOrData<TupleElementOfImplCorpusTypeVariant>>);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplBaseSubType as InitWithTraversalCtx<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>, StatusOrData<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>, InitTraversalContext<SequenceContainerOfImplConstructorOfClosureSubType>, ()>: init_with_traversal_ctx(ret: *mut StatusOr<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>, this: *mut Self, prng: BitGenRef, ctx: *mut InitTraversalContext<SequenceContainerOfImplConstructorOfClosureSubType>) = Self::init_with_traversal_ctx_sub_type);

#[cfg(feature = "unittests")]
pub trait CountNumberOfFields: Sized {
    unsafe fn count_number_of_fields(this: *mut Self, corpus_value: *mut CopyableAny) -> usize;
}

#[cfg(feature = "unittests")]
pub trait MutateSelectedField: Sized {
    unsafe fn mutate_selected_field(
        this: *mut Self,
        corpus_value: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize;
}

#[cfg(feature = "unittests")]
impl<T: Copy> GrowOne<CopyableAny>
    for SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>
where
    Domain<T>: Init<CopyableAny, (), ()>,
{
    #[inline(always)]
    unsafe fn grow_one(this: *mut Self, val: *mut list<CopyableAny, allocator<CopyableAny>>, prng: BitGenRef) {
        <SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>>::grow_one_2(this, val, prng)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplBaseU8InRangeImpl as GrowOne<TupleU8ListU8>: grow_one(this: *mut Self, val: *mut list<TupleU8ListU8, allocator<TupleU8ListU8>>, prng: BitGenRef) = Self::grow_one_2);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplBaseRecursionGroup as GrowOne<VariantVariant>: grow_one(this: *mut Self, val: *mut list<VariantVariant, allocator<VariantVariant>>, prng: BitGenRef) = Self::grow_one_2);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplBaseSubType as GrowOne<TupleElementOfImplCorpusTypeVariantList>: grow_one(this: *mut Self, val: *mut list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>, prng: BitGenRef) = Self::grow_one_2);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> GrowOne<T>
    for SequenceContainerOfImplBase<
        vector<U, allocator<U>>,
        MapImpl<V, W, U, T, X, vector<U, allocator<U>>>,
        list<T, allocator<T>>,
    >
where
    list<T, allocator<T>>: Insert<T>,
    MapImpl<V, W, U, T, X, vector<U, allocator<U>>>: aggregate_of_impl::Init<T>,
{
    #[inline(always)]
    unsafe fn grow_one(this: *mut Self, val: *mut list<T, allocator<T>>, prng: BitGenRef) {
        <SequenceContainerOfImplBase<
            vector<U, allocator<U>>,
            MapImpl<V, W, U, T, X, vector<U, allocator<U>>>,
            list<T, allocator<T>>,
        >>::grow_one(this, val, prng)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> GrowOne<T>
    for SequenceContainerOfImplBase<
        vector<U, allocator<U>>,
        AggregateOfImpl<U, { RequireCustomCorpusType::Yes as i32 }, V, W, T, X>,
        list<T, allocator<T>>,
    >
where
    list<T, allocator<T>>: Insert<T>,
    AggregateOfImpl<U, { RequireCustomCorpusType::Yes as i32 }, V, W, T, X>: aggregate_of_impl::Init<T>,
{
    #[inline(always)]
    unsafe fn grow_one(this: *mut Self, val: *mut list<T, allocator<T>>, prng: BitGenRef) {
        <SequenceContainerOfImplBase<
            vector<U, allocator<U>>,
            AggregateOfImpl<U, { RequireCustomCorpusType::Yes as i32 }, V, W, T, X>,
            list<T, allocator<T>>,
        >>::grow_one(this, val, prng)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplBaseOpKind as GrowOne<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>: grow_one(this: *mut Self, val: *mut ListElementOfImplCorpusType, prng: BitGenRef) = Self::grow_one);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplBaseSyntheticModuleKind as GrowOne<ElementOfImplCorpusType>: grow_one(this: *mut Self, val: *mut list<ElementOfImplCorpusType, allocator<usize>>, prng: BitGenRef) = Self::grow_one);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplBaseValue as MutateElement<CopyableAny, (), ()>: mutate_element(this: *mut Self, p1: *mut list<CopyableAny, allocator<CopyableAny>>, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool, it: __list_iterator<CopyableAny>) = Self::mutate_element::<(), (), (), ()>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> MutateElement<T, (), ()>
    for SequenceContainerOfImplBase<
        vector<U, allocator<U>>,
        MapImpl<V, W, U, T, X, vector<U, allocator<U>>>,
        list<T, allocator<T>>,
    >
where
    MapImpl<V, W, U, T, X, vector<U, allocator<U>>>: Mutate<T, (), (), (), (), false>,
{
    #[inline(always)]
    unsafe fn mutate_element(
        this: *mut Self,
        p1: *mut list<T, allocator<T>>,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<T>,
    ) {
        <SequenceContainerOfImplBase<
            vector<U, allocator<U>>,
            MapImpl<V, W, U, T, X, vector<U, allocator<U>>>,
            list<T, allocator<T>>,
        >>::mutate_element::<(), (), (), ()>(this, p1, prng, metadata, only_shrink, it)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy> MutateElement<T, Y, Z>
    for SequenceContainerOfImplBase<
        vector<U, allocator<U>>,
        AggregateOfImpl<U, { RequireCustomCorpusType::Yes as i32 }, V, W, T, X>,
        list<T, allocator<T>>,
    >
where
    *mut T: BindAggregateI32<Y, Z>,
    SwitchClosure<
        2,
        AggregateOfImplMutateClosure<
            AggregateOfImpl<U, { RequireCustomCorpusType::Yes as i32 }, V, W, T, X>,
            tuple_2<*mut Y, *mut Z>,
        >,
    >: CallWithI<
            *const Option<
                unsafe fn(
                    *mut AggregateOfImplMutateClosure<
                        AggregateOfImpl<U, { RequireCustomCorpusType::Yes as i32 }, V, W, T, X>,
                        tuple_2<*mut Y, *mut Z>,
                    >,
                ),
            >,
            (),
            (),
            (),
            (),
            (),
        >,
{
    #[inline(always)]
    unsafe fn mutate_element(
        this: *mut Self,
        p1: *mut list<T, allocator<T>>,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        it: __list_iterator<T>,
    ) {
        <SequenceContainerOfImplBase<
            vector<U, allocator<U>>,
            AggregateOfImpl<U, { RequireCustomCorpusType::Yes as i32 }, V, W, T, X>,
            list<T, allocator<T>>,
        >>::mutate_element::<Y, Z, (), ()>(this, p1, prng, metadata, only_shrink, it)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplBaseU8InRangeImpl as MutateElement<TupleU8ListU8, (), ()>: mutate_element(this: *mut Self, p1: *mut list<TupleU8ListU8, allocator<TupleU8ListU8>>, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool, it: __list_iterator<TupleU8ListU8>) = Self::mutate_element::<(), (), (), ()>);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplBaseOpKind as MutateElement<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, (), ()>: mutate_element(this: *mut Self, p1: *mut ListElementOfImplCorpusType, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool, it: ListIteratorElementOfImplCorpusType) = Self::mutate_element::<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplBaseSyntheticModuleKind as MutateElement<ElementOfImplCorpusType, (), ()>: mutate_element(this: *mut Self, p1: *mut list<ElementOfImplCorpusType, allocator<usize>>, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool, it: __list_iterator<ElementOfImplCorpusType>) = Self::mutate_element::<(), (), (), ()>);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplBaseRecursionGroup as MutateElement<VariantVariant, (), ()>: mutate_element(this: *mut Self, p1: *mut list<VariantVariant, allocator<VariantVariant>>, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool, it: __list_iterator<VariantVariant>) = Self::mutate_element::<(), (), (), ()>);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplBaseSubType as MutateElement<TupleElementOfImplCorpusTypeVariantList, (), ()>: mutate_element(this: *mut Self, p1: *mut list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool, it: __list_iterator<TupleElementOfImplCorpusTypeVariantList>) = Self::mutate_element::<(), (), (), ()>);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplBaseFuzzBinopOp as MutateElement<CopyableAny, (), ()>: mutate_element(this: *mut Self, p1: *mut list<CopyableAny, allocator<CopyableAny>>, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool, it: __list_iterator<CopyableAny>) = Self::mutate_element_copyable_any::<MapImplI32InRangeImpl>);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplBaseModule as MutateElement<CopyableAny, (), ()>: mutate_element(this: *mut Self, p1: *mut list<CopyableAny, allocator<CopyableAny>>, prng: BitGenRef, metadata: *const MutationMetadata, only_shrink: bool, it: __list_iterator<CopyableAny>) = Self::mutate_element_copyable_any::<AggregateOfImplRecursionGroup>);

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceContainerOfImpl<T, InnerDomain, U, V = bool, W = optional<V>> {
    pub base: SequenceContainerOfImplBase<T, InnerDomain, U, V, W>,
}

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplI8ArbitraryImpl = SequenceContainerOfImpl<
    string,
    ArbitraryImpl<i8>,
    string,
    ContainerDictionary<string>,
    optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
>;

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, InnerDomain: Copy, U: Copy, V: Copy, W: Copy> SequenceContainerOfImpl<T, InnerDomain, U, V, W> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self)
    where
        ContainerOfImplBase<Self, T, InnerDomain, U, V, W>: ConstructCopy,
    {
        SequenceContainerOfImplBase::<T, InnerDomain, U, V, W>::construct_copy(
            this as *mut SequenceContainerOfImplBase<T, InnerDomain, U, V, W>,
            other as *const SequenceContainerOfImplBase<T, InnerDomain, U, V, W>,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        ContainerOfImplBase<Self, T, InnerDomain, U, V, W>: ConstructMove,
    {
        SequenceContainerOfImplBase::<T, InnerDomain, U, V, W>::construct_move(
            this as *mut SequenceContainerOfImplBase<T, InnerDomain, U, V, W>,
            other as *mut SequenceContainerOfImplBase<T, InnerDomain, U, V, W>,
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

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_with_(this: *mut Self, p1: *mut InnerDomain)
    where
        InnerDomain:
            rt::Destroy + memory_pool::ConstructMove<*mut InnerDomain, 0, (), (), (), (), (), (), (), (), (), ()>,
        ContainerOfImplBase<Self, T, InnerDomain, U, V, W>: Construct<InnerDomain>,
    {
        SequenceContainerOfImplBase::<T, InnerDomain, U, V, W>::construct_with_inner(
            this as *mut SequenceContainerOfImplBase<T, InnerDomain, U, V, W>,
            p1,
        );
    }
}

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplI8InRangeImpl = SequenceContainerOfImpl<
    string,
    InRangeImpl<i8>,
    string,
    ContainerDictionary<string>,
    optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplValue = SequenceContainerOfImpl<
    vector<value::Value, allocator<value::Value>>,
    Domain<value::Value>,
    list<CopyableAny, allocator<CopyableAny>>,
>;

#[cfg(feature = "unittests")]
impl<T: Copy> SequenceContainerOfImpl<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>> {
    #[inline]
    pub unsafe fn construct_move_vector_sequence_container_of_impl_move(this: *mut Self, other: *mut Self)
    where
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: NewMove,
        Domain<T>: memory_pool::ConstructMove<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        <SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>>::construct_move_vector_sequence_container_of_impl_sequence_container_of_impl_base_move(this as *mut SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>, other as *mut SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>);
    }

    #[inline]
    pub unsafe fn construct_with_domain(this: *mut Self, p1: *mut Domain<T>)
    where
        DomainModel<Self, vector<T, allocator<T>>>: rt::Destroy + domain_base::Construct<Self>,
        Domain<T>:
            rt::Destroy + memory_pool::ConstructMove<*const Domain<T>, 0, (), (), (), (), (), (), (), (), (), ()>,
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: New,
    {
        <SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>>::construct_with_inner_domain(this as *mut SequenceContainerOfImplBase<vector<T, allocator<T>>, Domain<T>, list<CopyableAny, allocator<CopyableAny>>>, p1);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, InnerDomain: Copy, U: Copy>
    SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>
{
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        __policy_func<
            unsafe fn(
                *mut vector<vector<T, allocator<T>>, allocator<vector<T, allocator<T>>>>,
                *const __policy_storage,
            ),
        >: functional::Destroy,
        InnerDomain: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
        __list_imp<U, allocator<U>>: DeleteNode<U>,
    {
        <SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>>::destroy_2(
            this as *mut SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomain, list<U, allocator<U>>>,
        );
    }
}

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplI32 = SequenceContainerOfImpl<
    vector<i32, allocator<i32>>,
    InRangeImpl<i32>,
    vector<i32, allocator<i32>>,
    ContainerDictionary<vector<i32, allocator<i32>>>,
    OptionalI32VectorDictionaryEntry,
>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplU8 = SequenceContainerOfImpl<
    vector<u8, allocator<u8>>,
    ArbitraryImpl<u8>,
    vector<u8, allocator<u8>>,
    ContainerDictionary<vector<u8, allocator<u8>>>,
    OptionalU8DictionaryEntry,
>;

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, InnerDomain: Copy, U: Copy, V: Copy, W: Copy>
    SequenceContainerOfImpl<vector<T, allocator<T>>, InnerDomain, U, V, W>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_with__2(this: *mut Self, p1: *mut InnerDomain)
    where
        InnerDomain: rt::Destroy + NewWithZone<*mut InnerDomain, (), false, (), (), false>,
        ContainerOfImplBase<Self, vector<T, allocator<T>>, InnerDomain, U, V, W>: ConstructU8<InnerDomain>,
    {
        SequenceContainerOfImplBase::<vector<T, allocator<T>>, InnerDomain, U, V, W>::construct_with_inner_2(
            this as *mut SequenceContainerOfImplBase<vector<T, allocator<T>>, InnerDomain, U, V, W>,
            p1,
        );
    }
}

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplArbitraryBytesClosureU8 =
    SequenceContainerOfImpl<vector<u8, allocator<u8>>, MapImplI8, list<TupleI8, allocator<TupleI8>>>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl = SequenceContainerOfImpl<
    vector<u8, allocator<u8>>,
    MapImplI8InRangeImpl,
    list<TupleI8Variant, allocator<TupleI8Variant>>,
>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplU16 = SequenceContainerOfImpl<
    vector<u16, allocator<u16>>,
    ArbitraryImpl<u16>,
    vector<u16, allocator<u16>>,
    ContainerDictionary<vector<u16, allocator<u16>>>,
    OptionalU16DictionaryEntry,
>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplArbitraryBytesClosureU16 =
    SequenceContainerOfImpl<vector<u16, allocator<u16>>, MapImplI8_2, list<TupleI8, allocator<TupleI8>>>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl = SequenceContainerOfImpl<
    vector<u16, allocator<u16>>,
    MapImplI8InRangeImpl_2,
    list<TupleI8Variant, allocator<TupleI8Variant>>,
>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplDriverActionSpec = SequenceContainerOfImpl<
    vector<DriverActionSpec, allocator<DriverActionSpec>>,
    AggregateOfImplDriverActionKind,
    list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
>;

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>
    SequenceContainerOfImpl<
        vector<T, allocator<T>>,
        AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
        list<W, allocator<W>>,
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
        X: Destroy_4,
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
    {
        <SequenceContainerOfImplBase<
            vector<T, allocator<T>>,
            AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
            list<W, allocator<W>>,
        >>::destroy_3(
            this as *mut SequenceContainerOfImplBase<
                vector<T, allocator<T>>,
                AggregateOfImpl<T, { RequireCustomCorpusType::Yes as i32 }, U, V, W, X>,
                list<W, allocator<W>>,
            >,
        );
    }
}

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplEdgeSpec = SequenceContainerOfImpl<
    vector<EdgeSpec, allocator<EdgeSpec>>,
    AggregateOfImplU8,
    list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplSourceModuleSpec = SequenceContainerOfImpl<
    vector<SourceModuleSpec, allocator<SourceModuleSpec>>,
    AggregateOfImplU8InRangeImplSourceModuleSpec,
    list<TupleU8ListU8, allocator<TupleU8ListU8>>,
>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplStmtSpec =
    SequenceContainerOfImpl<vector<StmtSpec, allocator<StmtSpec>>, AggregateOfImplOpKind, ListElementOfImplCorpusType>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplSyntheticModuleKind = SequenceContainerOfImpl<
    vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
    ElementOfImpl<SyntheticModuleKind>,
    list<ElementOfImplCorpusType, allocator<usize>>,
>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplFuzzBinopOp = SequenceContainerOfImpl<
    vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
    Domain<FuzzBinopOp>,
    list<CopyableAny, allocator<CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplFieldType = SequenceContainerOfImpl<
    vector<FieldType, allocator<FieldType>>,
    AggregateOfImplConstructorOfClosure,
    list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplModule = SequenceContainerOfImpl<
    vector<Module, allocator<Module>>,
    Domain<Module>,
    list<CopyableAny, allocator<CopyableAny>>,
>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplRecursionGroup = SequenceContainerOfImpl<
    vector<RecursionGroup, allocator<RecursionGroup>>,
    OneOfImplRecursionGroup,
    list<VariantVariant, allocator<VariantVariant>>,
>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplConstructorOfClosureSubType = SequenceContainerOfImpl<
    vector<SubType, allocator<SubType>>,
    MapImplBoolArbitraryImpl,
    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
>;

#[cfg(feature = "unittests")]
pub type SequenceContainerOfImplConstructorOfClosureValType = SequenceContainerOfImpl<
    vector<ValType, allocator<ValType>>,
    MapImplNumTypeVariant,
    list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
>;

#[cfg(feature = "unittests")]
impl<T: Copy>
    memory_pool::ConstructMove<
        *const SequenceContainerOfImpl<
            string,
            T,
            string,
            ContainerDictionary<string>,
            optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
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
    >
    for SequenceContainerOfImpl<
        string,
        T,
        string,
        ContainerDictionary<string>,
        optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
    >
where
    ContainerOfImplBase<
        Self,
        string,
        T,
        string,
        ContainerDictionary<string>,
        optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
    >: ConstructCopy,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *const Self) {
        SequenceContainerOfImpl::<
            string,
            T,
            string,
            ContainerDictionary<string>,
            optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >::construct_copy(this, other)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplValue as memory_pool::ConstructMove<*const SequenceContainerOfImplValue, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplI32 as memory_pool::ConstructMove<*const SequenceContainerOfImplI32, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    memory_pool::ConstructMove<
        *const SequenceContainerOfImpl<vector<u8, allocator<u8>>, T, U, V, W>,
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
    > for SequenceContainerOfImpl<vector<u8, allocator<u8>>, T, U, V, W>
where
    ContainerOfImplBase<Self, vector<u8, allocator<u8>>, T, U, V, W>: ConstructCopy,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *const Self) {
        SequenceContainerOfImpl::<vector<u8, allocator<u8>>, T, U, V, W>::construct_copy(this, other)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy>
    memory_pool::ConstructMove<
        *const SequenceContainerOfImpl<
            vector<u16, allocator<u16>>,
            MapImpl<ArbitraryBytesClosure<u16>, T, u16, U, V>,
            list<U, allocator<U>>,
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
    >
    for SequenceContainerOfImpl<
        vector<u16, allocator<u16>>,
        MapImpl<ArbitraryBytesClosure<u16>, T, u16, U, V>,
        list<U, allocator<U>>,
    >
where
    VectorConstructTransaction<
        list<U, allocator<U>>,
        allocator<list<U, allocator<U>>>,
        vector<list<U, allocator<U>>, allocator<list<U, allocator<U>>>>,
    >: rt::Destroy,
    list<U, allocator<U>>:
        memory_pool::ConstructMove<*const list<U, allocator<U>>, 0, (), (), (), (), (), (), (), (), (), ()>,
    MapImpl<ArbitraryBytesClosure<u16>, T, u16, U, V>: memory_pool::ConstructMove<
            *const MapImpl<ArbitraryBytesClosure<u16>, T, u16, U, V>,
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
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *const Self) {
        <SequenceContainerOfImpl<
            vector<u16, allocator<u16>>,
            MapImpl<ArbitraryBytesClosure<u16>, T, u16, U, V>,
            list<U, allocator<U>>,
        >>::construct_copy(this, other)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplDriverActionSpec as memory_pool::ConstructMove<*const SequenceContainerOfImplDriverActionSpec, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplEdgeSpec as memory_pool::ConstructMove<*const SequenceContainerOfImplEdgeSpec, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplSourceModuleSpec as memory_pool::ConstructMove<*const SequenceContainerOfImplSourceModuleSpec, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplStmtSpec as memory_pool::ConstructMove<*const SequenceContainerOfImplStmtSpec, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplFuzzBinopOp as memory_pool::ConstructMove<*const SequenceContainerOfImplFuzzBinopOp, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplFieldType as memory_pool::ConstructMove<*const SequenceContainerOfImplFieldType, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplModule as memory_pool::ConstructMove<*const SequenceContainerOfImplModule, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplRecursionGroup as memory_pool::ConstructMove<*const SequenceContainerOfImplRecursionGroup, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplConstructorOfClosureSubType as memory_pool::ConstructMove<*const SequenceContainerOfImplConstructorOfClosureSubType, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplConstructorOfClosureValType as memory_pool::ConstructMove<*const SequenceContainerOfImplConstructorOfClosureValType, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);

#[cfg(feature = "unittests")]
impl<T: Copy>
    memory_pool::ConstructMove<
        *mut SequenceContainerOfImpl<
            string,
            T,
            string,
            ContainerDictionary<string>,
            optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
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
    >
    for SequenceContainerOfImpl<
        string,
        T,
        string,
        ContainerDictionary<string>,
        optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
    >
where
    ContainerOfImplBase<
        Self,
        string,
        T,
        string,
        ContainerDictionary<string>,
        optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
    >: ConstructMove,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        SequenceContainerOfImpl::<
            string,
            T,
            string,
            ContainerDictionary<string>,
            optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
        >::construct_move(this, other)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplI32 as memory_pool::ConstructMove<*mut SequenceContainerOfImplI32, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    memory_pool::ConstructMove<
        *mut SequenceContainerOfImpl<vector<u8, allocator<u8>>, T, U, V, W>,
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
    > for SequenceContainerOfImpl<vector<u8, allocator<u8>>, T, U, V, W>
where
    ContainerOfImplBase<Self, vector<u8, allocator<u8>>, T, U, V, W>: ConstructMove,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        SequenceContainerOfImpl::<vector<u8, allocator<u8>>, T, U, V, W>::construct_move(this, other)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    memory_pool::ConstructMove<
        *mut SequenceContainerOfImpl<vector<u16, allocator<u16>>, T, U, V, W>,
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
    > for SequenceContainerOfImpl<vector<u16, allocator<u16>>, T, U, V, W>
where
    ContainerOfImplBase<Self, vector<u16, allocator<u16>>, T, U, V, W>: ConstructMove,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        SequenceContainerOfImpl::<vector<u16, allocator<u16>>, T, U, V, W>::construct_move(this, other)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplDriverActionSpec as memory_pool::ConstructMove<*mut SequenceContainerOfImplDriverActionSpec, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplEdgeSpec as memory_pool::ConstructMove<*mut SequenceContainerOfImplEdgeSpec, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplSourceModuleSpec as memory_pool::ConstructMove<*mut SequenceContainerOfImplSourceModuleSpec, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplStmtSpec as memory_pool::ConstructMove<*mut SequenceContainerOfImplStmtSpec, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplFieldType as memory_pool::ConstructMove<*mut SequenceContainerOfImplFieldType, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplRecursionGroup as memory_pool::ConstructMove<*mut SequenceContainerOfImplRecursionGroup, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplConstructorOfClosureSubType as memory_pool::ConstructMove<*mut SequenceContainerOfImplConstructorOfClosureSubType, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplConstructorOfClosureValType as memory_pool::ConstructMove<*mut SequenceContainerOfImplConstructorOfClosureValType, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);

impl<T: Copy, InnerDomain: Copy, U: Copy, V: Copy, W: Copy> v8_maybe::Destroy<(), (), (), 0, 0, 0>
    for SequenceContainerOfImpl<T, InnerDomain, U, V, W>
where
    ContainerOfImplBase<Self, T, InnerDomain, U, V, W>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SequenceContainerOfImpl::<T, InnerDomain, U, V, W>::destroy(this) }
}

#[cfg(feature = "unittests")]
impl<InnerDomain: Copy, T: Copy, U: Copy, V: Copy, W: Copy> ConstructI8<InnerDomain>
    for SequenceContainerOfImpl<T, InnerDomain, U, V, W>
where
    InnerDomain: rt::Destroy + memory_pool::ConstructMove<*mut InnerDomain, 0, (), (), (), (), (), (), (), (), (), ()>,
    ContainerOfImplBase<Self, T, InnerDomain, U, V, W>: Construct<InnerDomain>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, p1: *mut InnerDomain) {
        SequenceContainerOfImpl::<T, InnerDomain, U, V, W>::construct_with_(this, p1)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplValue as memory_pool::ConstructMove<*mut SequenceContainerOfImplValue, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move_vector_sequence_container_of_impl_move);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplFuzzBinopOp as memory_pool::ConstructMove<*mut SequenceContainerOfImplFuzzBinopOp, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move_vector_sequence_container_of_impl_move);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplModule as memory_pool::ConstructMove<*mut SequenceContainerOfImplModule, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move_vector_sequence_container_of_impl_move);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplU16 as memory_pool::ConstructMove<*const SequenceContainerOfImplU16, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy_u16);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplSyntheticModuleKind as memory_pool::ConstructMove<*const SequenceContainerOfImplSyntheticModuleKind, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy_synthetic_module_kind);
#[cfg(feature = "unittests")]
rt::forward!(SequenceContainerOfImplSyntheticModuleKind as memory_pool::ConstructMove<*mut SequenceContainerOfImplSyntheticModuleKind, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move_synthetic_module_kind);

#[cfg(feature = "libv8.so")]
#[path = "../../../../../../embed/third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
