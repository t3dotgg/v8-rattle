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

use crate::experimental::fuzztests::modules_fuzztest::{SourceModuleSpec, SyntheticModuleKind};
use crate::imports::{construct_with_file_and_failure_msg, str_cat, str_cat_with_c_and_d};
use crate::lib::map;
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::{uniform_bit_gen_ref, zipf};
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::absl::types::span::Span;
use crate::lib::functional::function;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, next};
use crate::lib::json::value::Value;
use crate::lib::list::{__list_const_iterator, __list_iterator, list, ne_list_const_iterator};
use crate::lib::map::{MapConstIteratorValue, MapValueString};
use crate::lib::memory::allocator;
use crate::lib::optional::{
    NULLOPT, OptionalElementOfImplCorpusTypeList, OptionalElementOfImplCorpusTypeVariantList,
    OptionalElementOfImplCorpusTypeVariant_4, OptionalFnFunction_3, OptionalI32List,
    OptionalMoveBaseElementOfImplCorpusTypeVariantVariant, OptionalMoveBaseFnFunction_12,
    OptionalMoveBaseFnFunction_13, OptionalMoveBaseFnFunction_17, OptionalMoveBaseFnFunction_6,
    OptionalMoveBaseFnFunction_7, OptionalMoveBaseStringDictionaryEntry, OptionalStringList,
    OptionalStringTupleCopyableAny, OptionalTupleVariantList_2, OptionalU16DictionaryEntry, OptionalU8DictionaryEntry,
    OptionalU8ListTuple, OptionalU8TupleList_2, OptionalU8Vector, OptionalVariantTuple, optional, optional_2,
};
use crate::lib::set::SetI32Allocator;
use crate::lib::string::string;
use crate::lib::tree::{TreeNodeValue, __tree_const_iterator, __tree_node_2, ne_tree_const_iterator};
use crate::lib::tuple::{TupleElementOfImplCorpusTypeVariantList, TupleU8ListU8};
use crate::lib::utility::pair;
use crate::lib::variant::{CopyAssignmentElementOfImplCorpusTypeTuple, variant_3};
use crate::lib::vector::{
    VectorFuzzBinopOp, VectorSubType, VectorSyntheticModuleKind, VectorU16Vector, VectorU8Vector, vector,
};
use crate::src::copies::lib::vector::VectorBool;
use crate::test_::unittests::copies::lib::tuple::{
    TupleElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeVariantVariant, TupleStringBasicStringCopyableAny,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::invalid_argument_error;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::AggregateOfImplU8InRangeImplSourceModuleSpec;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::erase_random_chunk;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::HAS_CUSTOM_CORPUS_TYPE;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::BUF_SIZE_VALUE_MASK_U8_2;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzBinopOp;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, SubType, ValType};
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::OperatorBase;
use crate::third_party::abseil_cpp::absl::status::status::{Status, ok_status};
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplConstructorOfClosure, AggregateOfImplStringValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::{
    insert_random_chunk, memory_dictionary_mutation,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, ContainerOfImplBaseConstructorOfClosure, ContainerOfImplBaseFieldType,
    ContainerOfImplBaseFuzzBinopOp, ContainerOfImplBaseI32, ContainerOfImplBaseI32Allocator,
    ContainerOfImplBaseI8Allocator, ContainerOfImplBaseI8CharTraits, ContainerOfImplBaseString,
    ContainerOfImplBaseSubType, ContainerOfImplBaseSyntheticModuleKind, ContainerOfImplBaseU16, ContainerOfImplBaseU8,
    ContainerOfImplBaseU8InRangeImpl, ContainerOfImplBaseValue, IncludeEnd,
    SequenceContainerOfImplArbitraryBytesClosureU16, SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl,
    SequenceContainerOfImplArbitraryBytesClosureU8, SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl,
    SequenceContainerOfImplBaseFuzzBinopOp, SequenceContainerOfImplBaseI8CharTraits,
    SequenceContainerOfImplBaseSubType, SequenceContainerOfImplBaseSyntheticModuleKind, SequenceContainerOfImplBaseU16,
    SequenceContainerOfImplBaseU8, SequenceContainerOfImplConstructorOfClosureSubType,
    SequenceContainerOfImplConstructorOfClosureValType, SequenceContainerOfImplDriverActionSpec,
    SequenceContainerOfImplEdgeSpec, SequenceContainerOfImplFieldType, SequenceContainerOfImplFuzzBinopOp,
    SequenceContainerOfImplI32, SequenceContainerOfImplI8ArbitraryImpl, SequenceContainerOfImplI8InRangeImpl,
    SequenceContainerOfImplModule, SequenceContainerOfImplRecursionGroup, SequenceContainerOfImplSourceModuleSpec,
    SequenceContainerOfImplStmtSpec, SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplU16,
    SequenceContainerOfImplU8, SequenceContainerOfImplValue, choose_position,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseFuzzBinopOpSequenceContainerOfImpl, DomainBaseI32InRangeImpl,
    DomainBaseI32SetAssociativeContainerOfImpl, DomainBaseStringSequenceContainerOfImplArbitraryImpl,
    DomainBaseSubType, DomainBaseSyntheticModuleKind, DomainBaseU16SequenceContainerOfImplU16,
    DomainBaseU8SequenceContainerOfImplU8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImplBoolArbitraryImpl, MapImplNumTypeVariant,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::{
    InitTraversalContext, TraversalContext,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{IS_VECTOR_V, IS_VECTOR_V_2};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::status::prefix;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry, choose_offset,
};

impl ContainerOfImplBaseI8CharTraits {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBaseStringSequenceContainerOfImplArbitraryImpl) =
            DomainBaseStringSequenceContainerOfImplArbitraryImpl::new_copy(
                other as *const DomainBaseStringSequenceContainerOfImplArbitraryImpl,
            );
        (*this).inner = ArbitraryImpl::<i8>::new_copy_2(&raw const (*other).inner);
        (*this).min_size = (*other).min_size;
        (*this).max_size = (*other).max_size;
        (*this).validate_max_size = (*other).validate_max_size;
        (*this).temporary_dict = ContainerDictionary::<string>::new_copy(&raw const (*other).temporary_dict);
        (*this).manual_dict = ContainerDictionary::<string>::new_copy(&raw const (*other).manual_dict);
        OptionalFnFunction_3::construct_copy_optional(
            &raw mut (*this).manual_dict_provider,
            &raw const (*other).manual_dict_provider,
        );
        (*this).permanent_dict = ContainerDictionary::<string>::new_copy(&raw const (*other).permanent_dict);
        optional_2::<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>::construct_copy_optional(
            &raw mut (*this).permanent_dict_candidate,
            &raw const (*other).permanent_dict_candidate,
        );
    }

    /// Some container mutation only applies to vector or string types which do
    /// not have a custom corpus type.
    pub const IS_VECTOR_OR_STRING: bool = !HAS_CUSTOM_CORPUS_TYPE;

    /// The current implementation of container dictionary only supports
    /// vector or string container value_type, whose InnerDomain is
    /// an `ArbitraryImpl<T2>` where T2 is an integral type.
    pub const CONTAINER_HAS_MEMORY_DICT: bool = Self::IS_VECTOR_OR_STRING;

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut DomainBaseStringSequenceContainerOfImplArbitraryImpl) =
            DomainBaseStringSequenceContainerOfImplArbitraryImpl::new();
        (*this).inner = ArbitraryImpl::<i8>::new();
        (*this).min_size = 0;
        (*this).max_size = optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
        (*this).validate_max_size = true;
        (*this).temporary_dict = ContainerDictionary::<string>::new();
        (*this).manual_dict = ContainerDictionary::<string>::new();
        (*this).manual_dict_provider = OptionalFnFunction_3::new();
        (*this).permanent_dict = ContainerDictionary::<string>::new();
        (*this).permanent_dict_candidate =
            optional_2::<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>::from_nullopt_t(NULLOPT);
    }
}

impl ContainerOfImplBaseU8 {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBaseU8SequenceContainerOfImplU8) =
            DomainBaseU8SequenceContainerOfImplU8::new_copy_u8(other as *const DomainBaseU8SequenceContainerOfImplU8);
        (*this).inner = ArbitraryImpl::<u8>::new_copy_2(&raw const (*other).inner);
        (*this).min_size = (*other).min_size;
        (*this).max_size = (*other).max_size;
        (*this).validate_max_size = (*other).validate_max_size;
        (*this).temporary_dict =
            ContainerDictionary::<vector<u8, allocator<u8>>>::new_copy_u8(&raw const (*other).temporary_dict);
        (*this).manual_dict =
            ContainerDictionary::<vector<u8, allocator<u8>>>::new_copy_u8(&raw const (*other).manual_dict);
        optional_2::<function<*mut VectorU8Vector>, OptionalMoveBaseFnFunction_6>::construct_copy_optional(
            &raw mut (*this).manual_dict_provider,
            &raw const (*other).manual_dict_provider,
        );
        (*this).permanent_dict =
            ContainerDictionary::<vector<u8, allocator<u8>>>::new_copy_u8(&raw const (*other).permanent_dict);
        OptionalU8DictionaryEntry::construct_copy_u8(
            &raw mut (*this).permanent_dict_candidate,
            &raw const (*other).permanent_dict_candidate,
        );
    }

    pub const IS_VECTOR_OR_STRING: bool = !HAS_CUSTOM_CORPUS_TYPE && IS_VECTOR_V_2;

    pub const CONTAINER_HAS_MEMORY_DICT: bool = Self::IS_VECTOR_OR_STRING;

    #[inline]
    pub unsafe fn mutate_u8(
        this: *mut Self,
        val: *mut vector<u8, allocator<u8>>,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        OptionalU8DictionaryEntry::assign(&raw mut (*this).permanent_dict_candidate, NULLOPT);
        if !Self::validate_max_size(this) {
            {
                rt::temp!(t, LogMessageFatal);
                if !(Self::min_size(this) <= vector::<u8, allocator<u8>>::size(val)) {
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
                                vector::<u8, allocator<u8>>::size(val),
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
                if !(Self::min_size(this) <= vector::<u8, allocator<u8>>::size(val)
                    && vector::<u8, allocator<u8>>::size(val) <= Self::max_size(this))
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
                                        vector::<u8, allocator<u8>>::size(val),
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
        let can_shrink = vector::<u8, allocator<u8>>::size(val) > Self::min_size(this);
        let can_grow = !only_shrink && vector::<u8, allocator<u8>>::size(val) < Self::max_size(this);
        let can_change = vector::<u8, allocator<u8>>::size(val) != 0;
        let can_use_memory_dict =
            !only_shrink && Self::CONTAINER_HAS_MEMORY_DICT && can_change && !(*metadata).cmp_tables.is_null();
        let action_count = can_shrink as i32 + can_grow as i32 + can_change as i32 + can_use_memory_dict as i32;
        if action_count == 0 {
            return;
        }
        let mut action = uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(&raw mut prng, 0, action_count);
        if can_shrink {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                erase_random_chunk(val, prng, Self::min_size(this));
                return;
            }
        }
        if can_grow {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                let element_val = ArbitraryImpl::<u8>::init(&raw mut (*this).inner, prng);
                insert_random_chunk::<u8>(val, prng, Self::max_size(this), element_val);
                return;
            }
        }
        if can_change {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                // If possible, mutate a consecutive chunk.
                let changes: usize = if vector::<u8, allocator<u8>>::size(val) == 1 {
                    1
                } else {
                    1usize.wrapping_add(zipf::<usize>(
                        &raw mut prng,
                        vector::<u8, allocator<u8>>::size(val).wrapping_sub(1),
                        2.0,
                        1.0,
                    ))
                };
                let change_offset =
                    choose_offset(vector::<u8, allocator<u8>>::size(val).wrapping_sub(changes).wrapping_add(1), prng);
                let mut it_start =
                    next::<__wrap_iter<*mut u8>>(vector::<u8, allocator<u8>>::begin_mut(val), change_offset as isize);
                let it_end = next::<__wrap_iter<*mut u8>>(it_start, changes as isize);
                while !eq_wrap_iter::<u8>(it_start, it_end) {
                    SequenceContainerOfImplBaseU8::mutate_element::<u8>(
                        Self::self_(this) as *mut SequenceContainerOfImplBaseU8,
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        it_start,
                    );
                    it_start = next::<__wrap_iter<*mut u8>>(it_start, 1);
                }
                return;
            }
        }
        if can_use_memory_dict {
            let is = action == 0;
            action = action.wrapping_sub(1);
            if is {
                rt::scoped!(vector<u8, allocator<u8>>, old_val = vector::<u8, allocator<u8>>::new_copy_vector(val));
                let mut mutated =
                    memory_dictionary_mutation::<vector<u8, allocator<u8>>, { BUF_SIZE_VALUE_MASK_U8_2 }, u8>(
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
                            Self::validate_corpus_value::<u8>(t.p(), this, val);
                            t.live()
                        })
                } {
                    vector::<u8, allocator<u8>>::assign_move(val, &raw mut old_val);
                    mutated = false;
                }
                // If dict failed, fall back to changing an element.
                if !mutated {
                    SequenceContainerOfImplBaseU8::mutate_element::<u8>(
                        Self::self_(this) as *mut SequenceContainerOfImplBaseU8,
                        val,
                        prng,
                        metadata,
                        only_shrink,
                        choose_position::<vector<u8, allocator<u8>>, __wrap_iter<*mut u8>>(val, IncludeEnd::No, prng),
                    );
                }
            }
        }
    }

    #[inline]
    pub unsafe fn with_dictionary_u8(
        this: *mut Self,
        manual_dict: Span<vector<u8, allocator<u8>>>,
    ) -> *mut SequenceContainerOfImplU8 {
        for entry in rt::each(manual_dict.begin(), manual_dict.end()) {
            {
                rt::temp!(t, LogMessageFatal);
                if !(vector::<u8, allocator<u8>>::size(entry) <= Self::max_size(this)) {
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
            ContainerDictionary::<vector<u8, allocator<u8>>>::add_entry(
                &raw mut (*this).manual_dict,
                &mut rt::scoped(DictionaryEntry::<vector<u8, allocator<u8>>> {
                    position_hint: optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT),
                    value: vector::<u8, allocator<u8>>::new_copy_vector(entry),
                })
                .0,
            );
        }
        Self::self_(this)
    }

    #[inline]
    pub unsafe fn get_value_u8(
        ret: *mut vector<u8, allocator<u8>>,
        this: *const Self,
        value: *const vector<u8, allocator<u8>>,
    ) {
        *ret = vector::<u8, allocator<u8>>::new_copy_vector(value);
    }

    #[inline]
    pub unsafe fn from_value_u8(
        ret: *mut OptionalU8Vector,
        this: *const Self,
        value: *const vector<u8, allocator<u8>>,
    ) {
        *ret = OptionalU8Vector::from_v_u8(value);
    }

    #[inline]
    pub unsafe fn serialize_corpus_u8(ret: *mut IRObject, this: *const Self, v: *const vector<u8, allocator<u8>>) {
        IRObject::from_corpus_u8(ret, v);
    }
}

impl ContainerOfImplBaseU16 {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBaseU16SequenceContainerOfImplU16) =
            DomainBaseU16SequenceContainerOfImplU16::new_copy_domain_base_5(
                other as *const DomainBaseU16SequenceContainerOfImplU16,
            );
        (*this).inner = ArbitraryImpl::<u16>::new_copy(&raw const (*other).inner);
        (*this).min_size = (*other).min_size;
        (*this).max_size = (*other).max_size;
        (*this).validate_max_size = (*other).validate_max_size;
        (*this).temporary_dict =
            ContainerDictionary::<vector<u16, allocator<u16>>>::new_copy(&raw const (*other).temporary_dict);
        (*this).manual_dict =
            ContainerDictionary::<vector<u16, allocator<u16>>>::new_copy(&raw const (*other).manual_dict);
        optional_2::<function<*mut VectorU16Vector>, OptionalMoveBaseFnFunction_7>::construct_copy_optional(
            &raw mut (*this).manual_dict_provider,
            &raw const (*other).manual_dict_provider,
        );
        (*this).permanent_dict =
            ContainerDictionary::<vector<u16, allocator<u16>>>::new_copy(&raw const (*other).permanent_dict);
        OptionalU16DictionaryEntry::construct_copy_optional(
            &raw mut (*this).permanent_dict_candidate,
            &raw const (*other).permanent_dict_candidate,
        );
    }

    pub const IS_VECTOR_OR_STRING: bool = !HAS_CUSTOM_CORPUS_TYPE && IS_VECTOR_V_2;

    pub const CONTAINER_HAS_MEMORY_DICT: bool = Self::IS_VECTOR_OR_STRING;
}

impl ContainerOfImplBaseSyntheticModuleKind {
    #[inline]
    pub unsafe fn construct_copy_synthetic_module_kind(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBaseSyntheticModuleKind) =
            DomainBaseSyntheticModuleKind::new_copy_domain_base_5(other as *const DomainBaseSyntheticModuleKind);
        (*this).inner = <ElementOfImpl<SyntheticModuleKind>>::new_copy(&raw const (*other).inner);
        (*this).min_size = (*other).min_size;
        (*this).max_size = (*other).max_size;
        (*this).validate_max_size = (*other).validate_max_size;
        (*this).temporary_dict = (*other).temporary_dict;
        (*this).manual_dict = (*other).manual_dict;
        optional_2::<function<*mut VectorSyntheticModuleKind>, OptionalMoveBaseFnFunction_12>::construct_copy_optional(
            &raw mut (*this).manual_dict_provider,
            &raw const (*other).manual_dict_provider,
        );
        (*this).permanent_dict = (*other).permanent_dict;
        (*this).permanent_dict_candidate = (*other).permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn construct_move_synthetic_module_kind(this: *mut Self, other: *mut Self) {
        *(this as *mut DomainBaseSyntheticModuleKind) =
            DomainBaseSyntheticModuleKind::new_move(other as *mut DomainBaseSyntheticModuleKind);
        (*this).inner = <ElementOfImpl<SyntheticModuleKind>>::new_move(&raw mut (*other).inner);
        (*this).min_size = (*other).min_size;
        (*this).max_size = (*other).max_size;
        (*this).validate_max_size = (*other).validate_max_size;
        (*this).temporary_dict = (*other).temporary_dict;
        (*this).manual_dict = (*other).manual_dict;
        optional_2::<function<*mut VectorSyntheticModuleKind>, OptionalMoveBaseFnFunction_12>::construct_move(
            &raw mut (*this).manual_dict_provider,
            &raw mut (*other).manual_dict_provider,
        );
        (*this).permanent_dict = (*other).permanent_dict;
        (*this).permanent_dict_candidate = (*other).permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn construct_with_inner_synthetic_module_kind(
        this: *mut Self,
        inner: *mut ElementOfImpl<SyntheticModuleKind>,
    ) {
        *(this as *mut DomainBaseSyntheticModuleKind) = DomainBaseSyntheticModuleKind::new();
        (*this).inner = <ElementOfImpl<SyntheticModuleKind>>::new_move(inner);
        (*this).min_size = 0;
        (*this).max_size = optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
        (*this).validate_max_size = true;
        (*this).temporary_dict = false;
        (*this).manual_dict = false;
        (*this).manual_dict_provider =
            optional_2::<function<*mut VectorSyntheticModuleKind>, OptionalMoveBaseFnFunction_12>::new();
        (*this).permanent_dict = false;
        (*this).permanent_dict_candidate = optional::<bool>::from_nullopt_t_bool(NULLOPT);
    }

    #[inline]
    pub unsafe fn get_value_synthetic_module_kind(
        ret: *mut vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
        this: *const Self,
        value: *const list<ElementOfImplCorpusType, allocator<usize>>,
    ) {
        *ret = vector::<SyntheticModuleKind, allocator<SyntheticModuleKind>>::new();
        let _result = rt::guard(ret);
        let mut begin = list::<ElementOfImplCorpusType, allocator<usize>>::begin(value);
        let end = list::<ElementOfImplCorpusType, allocator<usize>>::end(value);
        while ne_list_const_iterator::<ElementOfImplCorpusType>(begin, end) {
            let v = begin.deref();
            vector::<SyntheticModuleKind, allocator<SyntheticModuleKind>>::insert_2(
                ret,
                __wrap_iter::<*const SyntheticModuleKind>::from_ptr(vector::<
                    SyntheticModuleKind,
                    allocator<SyntheticModuleKind>,
                >::end_mut(ret)),
                &mut <ElementOfImpl<SyntheticModuleKind>>::get_value(&raw const (*this).inner, *v),
            );
            __list_const_iterator::<ElementOfImplCorpusType>::inc(&raw mut begin);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_value_synthetic_module_kind(
        ret: *mut OptionalElementOfImplCorpusTypeList,
        this: *const Self,
        value: *const vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
    ) {
        rt::object!(copus_value = list::<ElementOfImplCorpusType, allocator<usize>>::construct());
        for elem in rt::each(
            vector::<SyntheticModuleKind, allocator<SyntheticModuleKind>>::begin(value).__i,
            vector::<SyntheticModuleKind, allocator<SyntheticModuleKind>>::end(value).__i,
        ) {
            let mut inner_value = <ElementOfImpl<SyntheticModuleKind>>::from_value(&raw const (*this).inner, *elem);
            if !inner_value.to_bool() {
                *ret = OptionalElementOfImplCorpusTypeList::from_nullopt_t(NULLOPT);
                return;
            }
            list::<ElementOfImplCorpusType, allocator<usize>>::push_back_2(
                copus_value,
                optional::<usize>::deref_move(&raw mut inner_value),
            );
        }
        OptionalElementOfImplCorpusTypeList::construct_from_v(ret, copus_value);
    }

    #[inline]
    pub unsafe fn parse_corpus_synthetic_module_kind(
        ret: *mut OptionalElementOfImplCorpusTypeList,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        let mut subs = IRObject::subs(obj);
        if !optional::<Span<IRObject>>::to_bool_2(&raw const subs) {
            *ret = OptionalElementOfImplCorpusTypeList::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(res = list::<ElementOfImplCorpusType, allocator<usize>>::construct());
        let range = optional::<Span<IRObject>>::deref_mut_2(&raw mut subs);
        for elem in rt::each((*range).begin(), (*range).end()) {
            let mut parsed_elem = <ElementOfImpl<SyntheticModuleKind>>::parse_corpus(&raw const (*this).inner, elem);
            if parsed_elem.to_bool() {
                list::<ElementOfImplCorpusType, allocator<usize>>::insert_2(
                    res,
                    __list_const_iterator::<ElementOfImplCorpusType>::from___list_iterator(list::<
                        ElementOfImplCorpusType,
                        allocator<usize>,
                    >::end_mut(
                        res
                    )),
                    optional::<usize>::deref_mut(&raw mut parsed_elem),
                );
            } else {
                *ret = OptionalElementOfImplCorpusTypeList::from_nullopt_t(NULLOPT);
                return;
            }
        }
        OptionalElementOfImplCorpusTypeList::construct_from_v(ret, res);
    }

    #[inline]
    pub unsafe fn serialize_corpus_synthetic_module_kind(
        ret: *mut IRObject,
        this: *const Self,
        v: *const list<ElementOfImplCorpusType, allocator<usize>>,
    ) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = IRObject::mutable_subs(ret);
        let mut begin = list::<ElementOfImplCorpusType, allocator<usize>>::begin(v);
        let end = list::<ElementOfImplCorpusType, allocator<usize>>::end(v);
        while ne_list_const_iterator::<ElementOfImplCorpusType>(begin, end) {
            let elem = begin.deref();
            {
                rt::temp!(t, IRObject);
                <ElementOfImpl<SyntheticModuleKind>>::serialize_corpus(t.p(), &raw const (*this).inner, *elem);
                vector::<IRObject, allocator<IRObject>>::push_back_move_2(subs, t.live());
            }
            __list_const_iterator::<ElementOfImplCorpusType>::inc(&raw mut begin);
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn validate_corpus_value_synthetic_module_kind(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const list<ElementOfImplCorpusType, allocator<usize>>,
    ) {
        // Check size.
        if list::<ElementOfImplCorpusType, allocator<usize>>::size(corpus_value) < Self::min_size(this) {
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
                        AlphaNum::construct_from_usize(
                            t,
                            list::<ElementOfImplCorpusType, allocator<usize>>::size(corpus_value),
                        );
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
            && list::<ElementOfImplCorpusType, allocator<usize>>::size(corpus_value) > Self::max_size(this)
        {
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
                        AlphaNum::construct_from_usize(
                            t,
                            list::<ElementOfImplCorpusType, allocator<usize>>::size(corpus_value),
                        );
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
        let mut begin = list::<ElementOfImplCorpusType, allocator<usize>>::begin(corpus_value);
        let end = list::<ElementOfImplCorpusType, allocator<usize>>::end(corpus_value);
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
            __list_const_iterator::<ElementOfImplCorpusType>::inc(&raw mut begin);
        }
        ok_status(ret);
    }
}

impl ContainerOfImplBaseFuzzBinopOp {
    #[inline]
    pub unsafe fn destroy_fuzz_binop_op(this: *mut Self) {
        optional_2::<function<*mut VectorFuzzBinopOp>, OptionalMoveBaseFnFunction_13>::destroy(
            &raw mut (*this).manual_dict_provider,
        );
        Domain::<FuzzBinopOp>::destroy_2(&raw mut (*this).inner);
        DomainBaseFuzzBinopOpSequenceContainerOfImpl::destroy_2(
            this as *mut DomainBaseFuzzBinopOpSequenceContainerOfImpl,
        );
    }
}

impl ContainerOfImplBaseSubType {
    #[inline]
    pub unsafe fn destroy_sub_type(this: *mut Self) {
        optional_2::<function<*mut VectorSubType>, OptionalMoveBaseFnFunction_17>::destroy(
            &raw mut (*this).manual_dict_provider,
        );
        MapImplBoolArbitraryImpl::destroy_constructor_of_closure(&raw mut (*this).inner);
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
        ret: *mut OptionalVariantTuple,
        this: *const Self,
        value: *const vector<SubType, allocator<SubType>>,
    ) {
        rt::object!(
            copus_value = list::<
                TupleElementOfImplCorpusTypeVariantList,
                allocator<TupleElementOfImplCorpusTypeVariantList>,
            >::construct()
        );
        for elem in rt::each(
            vector::<SubType, allocator<SubType>>::begin(value).__i,
            vector::<SubType, allocator<SubType>>::end(value).__i,
        ) {
            rt::object!(
                OptionalTupleVariantList_2,
                inner_value =
                    MapImplBoolArbitraryImpl::from_value_constructor_of_closure(&raw const (*this).inner, elem)
            );
            if !OptionalTupleVariantList_2::to_bool_2(inner_value) {
                *ret = OptionalVariantTuple::from_nullopt_t(NULLOPT);
                return;
            }
            list::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::push_back(copus_value, OptionalTupleVariantList_2::deref_move_2(inner_value));
        }
        OptionalVariantTuple::construct_from_v(ret, copus_value);
    }

    #[inline]
    pub unsafe fn parse_corpus_sub_type(ret: *mut OptionalVariantTuple, this: *const Self, obj: *const IRObject) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        let mut subs = IRObject::subs(obj);
        if !optional::<Span<IRObject>>::to_bool_2(&raw const subs) {
            *ret = OptionalVariantTuple::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(res = list::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::construct());
        let range = optional::<Span<IRObject>>::deref_mut_2(&raw mut subs);
        for elem in rt::each((*range).begin(), (*range).end()) {
            {
                rt::object!(
                    OptionalTupleVariantList_2,
                    parsed_elem =
                        MapImplBoolArbitraryImpl::parse_corpus_constructor_of_closure(&raw const (*this).inner, elem)
                );
                if OptionalTupleVariantList_2::to_bool_2(parsed_elem) {
                    list::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::insert(res, __list_const_iterator::<TupleElementOfImplCorpusTypeVariantList>::from___list_iterator(list::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::end_mut(res)), OptionalTupleVariantList_2::deref_mut_2(parsed_elem));
                } else {
                    *ret = OptionalVariantTuple::from_nullopt_t(NULLOPT);
                    return;
                }
            }
        }
        OptionalVariantTuple::construct_from_v(ret, res);
    }
}

impl ContainerOfImplBaseI32Allocator {
    pub const IS_VECTOR_OR_STRING: bool =
        !DomainBaseI32SetAssociativeContainerOfImpl::HAS_CUSTOM_CORPUS_TYPE && IS_VECTOR_V;

    pub const CONTAINER_HAS_MEMORY_DICT: bool = Self::IS_VECTOR_OR_STRING;

    #[inline]
    pub unsafe fn get_value(ret: *mut SetI32Allocator, this: *const Self, value: *const list<i32, allocator<i32>>) {
        SetI32Allocator::construct(ret);
        let _result = rt::guard(ret);
        let mut begin = list::<i32, allocator<i32>>::begin(value);
        let end = list::<i32, allocator<i32>>::end(value);
        while ne_list_const_iterator::<i32>(begin, end) {
            let v = begin.deref();
            SetI32Allocator::insert_tree_const_iterator::<__tree_node_2<i32>>(
                ret,
                SetI32Allocator::end_mut_2(ret),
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
    pub unsafe fn from_value(ret: *mut OptionalI32List, this: *const Self, value: *const SetI32Allocator) {
        rt::object!(copus_value = list::<i32, allocator<i32>>::construct());
        let mut begin = SetI32Allocator::begin_2(value);
        let end = SetI32Allocator::end_2(value);
        while ne_tree_const_iterator::<i32, __tree_node_2<i32>>(begin, end) {
            let elem = __tree_const_iterator::<i32, *mut __tree_node_2<i32>>::deref::<i32>(&raw const begin);
            let mut inner_value = DomainBaseI32InRangeImpl::from_value(
                &raw const (*this).inner as *const DomainBaseI32InRangeImpl,
                *elem,
            );
            if !inner_value.to_bool() {
                *ret = OptionalI32List::from_nullopt_t(NULLOPT);
                return;
            }
            list::<i32, allocator<i32>>::push_back_2(copus_value, optional::<i32>::deref_move(&raw mut inner_value));
            __tree_const_iterator::<i32, *mut __tree_node_2<i32>>::inc(&raw mut begin);
        }
        OptionalI32List::construct_from_v(ret, copus_value);
    }

    #[inline]
    pub unsafe fn parse_corpus(ret: *mut OptionalI32List, this: *const Self, obj: *const IRObject) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        let mut subs = IRObject::subs(obj);
        if !optional::<Span<IRObject>>::to_bool_2(&raw const subs) {
            *ret = OptionalI32List::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(res = list::<i32, allocator<i32>>::construct());
        let range = optional::<Span<IRObject>>::deref_mut_2(&raw mut subs);
        for elem in rt::each((*range).begin(), (*range).end()) {
            let mut parsed_elem = DomainBaseI32InRangeImpl::parse_corpus(
                &raw const (*this).inner as *const DomainBaseI32InRangeImpl,
                elem,
            );
            if parsed_elem.to_bool() {
                list::<i32, allocator<i32>>::insert_2(
                    res,
                    __list_const_iterator::<i32>::from___list_iterator(list::<i32, allocator<i32>>::end_mut(res)),
                    optional::<i32>::deref_mut(&raw mut parsed_elem),
                );
            } else {
                *ret = OptionalI32List::from_nullopt_t(NULLOPT);
                return;
            }
        }
        OptionalI32List::construct_from_v(ret, res);
    }

    #[inline]
    pub unsafe fn serialize_corpus_i32(ret: *mut IRObject, this: *const Self, v: *const list<i32, allocator<i32>>) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = IRObject::mutable_subs(ret);
        let mut begin = list::<i32, allocator<i32>>::begin(v);
        let end = list::<i32, allocator<i32>>::end(v);
        while ne_list_const_iterator::<i32>(begin, end) {
            let elem = begin.deref();
            {
                rt::temp!(t, IRObject);
                DomainBaseI32InRangeImpl::serialize_corpus(
                    t.p(),
                    &raw const (*this).inner as *const DomainBaseI32InRangeImpl,
                    *elem,
                );
                vector::<IRObject, allocator<IRObject>>::push_back_move_2(subs, t.live());
            }
            __list_const_iterator::<i32>::inc(&raw mut begin);
        }
        core::mem::forget(_obj);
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

pub const CONTAINER_HAS_MEMORY_DICT: bool = false;

impl ContainerOfImplBaseString {
    #[inline]
    pub unsafe fn get_value(
        ret: *mut MapValueString,
        this: *const Self,
        value: *const list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
    ) {
        MapValueString::construct(ret);
        let _result = rt::guard(ret);
        let mut begin =
            list::<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>::begin(value);
        let end = list::<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>::end(value);
        while ne_list_const_iterator::<TupleStringBasicStringCopyableAny>(begin, end) {
            let v = begin.deref();
            {
                rt::temp!(t, pair<string, Value>);
                MapValueString::insert_string(
                    ret,
                    MapConstIteratorValue::from___value_type_tree_iterator(MapValueString::end_mut(ret)),
                    {
                        AggregateOfImplStringValue::get_value(t.p(), &raw const (*this).inner, v);
                        t.live()
                    },
                );
            }
            __list_const_iterator::<TupleStringBasicStringCopyableAny>::inc(&raw mut begin);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_value(ret: *mut OptionalStringList, this: *const Self, value: *const MapValueString) {
        rt::object!(
            copus_value =
                list::<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>::construct()
        );
        let mut begin = MapValueString::begin(value);
        let end = MapValueString::end(value);
        while map::ne_tree_const_iterator::<string, Value, TreeNodeValue>(begin, end) {
            {
                let elem = MapConstIteratorValue::deref(&raw const begin);
                let mut inner_value = rt::room!(OptionalStringTupleCopyableAny);
                {
                    rt::temp!(t, pair<string, Value>);
                    pair::<string, Value>::construct_from_string(t.p(), elem);
                    AggregateOfImplStringValue::from_value::<(), ()>(
                        &raw mut inner_value,
                        &raw const (*this).inner,
                        t.live(),
                    );
                }
                let _inner_value = rt::guard(&raw mut inner_value);
                if !OptionalStringTupleCopyableAny::to_bool(&raw const inner_value) {
                    *ret = OptionalStringList::from_nullopt_t(NULLOPT);
                    return;
                }
                list::<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>::push_back(
                    copus_value,
                    OptionalStringTupleCopyableAny::deref_move(&raw mut inner_value),
                );
            }
            MapConstIteratorValue::inc(&raw mut begin);
        }
        OptionalStringList::construct_from_v(ret, copus_value);
    }
}

impl ContainerOfImplBaseValue {
    #[inline]
    pub unsafe fn get_value_value(
        ret: *mut vector<Value, allocator<Value>>,
        this: *const Self,
        value: *const list<CopyableAny, allocator<CopyableAny>>,
    ) {
        *ret = vector::<Value, allocator<Value>>::new();
        let _result = rt::guard(ret);
        let mut begin = list::<CopyableAny, allocator<CopyableAny>>::begin(value);
        let end = list::<CopyableAny, allocator<CopyableAny>>::end(value);
        while ne_list_const_iterator::<CopyableAny>(begin, end) {
            let v = begin.deref();
            {
                rt::temp!(t, Value);
                vector::<Value, allocator<Value>>::insert_value(
                    ret,
                    __wrap_iter::<*const Value>::from_ptr(vector::<Value, allocator<Value>>::end_mut(ret)),
                    {
                        Domain::<Value>::get_value_copyable_any(t.p(), &raw const (*this).inner, v);
                        t.live()
                    },
                );
            }
            __list_const_iterator::<CopyableAny>::inc(&raw mut begin);
        }
        core::mem::forget(_result);
    }
}

impl ContainerOfImplBaseFieldType {
    #[inline]
    pub unsafe fn get_value_field_type(
        ret: *mut vector<FieldType, allocator<FieldType>>,
        this: *const Self,
        value: *const list<
            TupleElementOfImplCorpusTypeVariantVariant,
            allocator<TupleElementOfImplCorpusTypeVariantVariant>,
        >,
    ) {
        *ret = vector::<FieldType, allocator<FieldType>>::new();
        let _result = rt::guard(ret);
        let mut begin = list::<
            TupleElementOfImplCorpusTypeVariantVariant,
            allocator<TupleElementOfImplCorpusTypeVariantVariant>,
        >::begin(value);
        let end = list::<
            TupleElementOfImplCorpusTypeVariantVariant,
            allocator<TupleElementOfImplCorpusTypeVariantVariant>,
        >::end(value);
        while ne_list_const_iterator::<TupleElementOfImplCorpusTypeVariantVariant>(begin, end) {
            let v = begin.deref();
            vector::<FieldType, allocator<FieldType>>::insert_wrap_iter_3::<29>(
                ret,
                __wrap_iter::<*const FieldType>::from_ptr(vector::<FieldType, allocator<FieldType>>::end_mut(ret)),
                &mut AggregateOfImplConstructorOfClosure::get_value_2(&raw const (*this).inner, v),
            );
            __list_const_iterator::<TupleElementOfImplCorpusTypeVariantVariant>::inc(&raw mut begin);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_value_field_type(
        ret: *mut OptionalElementOfImplCorpusTypeVariantList,
        this: *const Self,
        value: *const vector<FieldType, allocator<FieldType>>,
    ) {
        rt::object!(
            copus_value = list::<
                TupleElementOfImplCorpusTypeVariantVariant,
                allocator<TupleElementOfImplCorpusTypeVariantVariant>,
            >::construct()
        );
        for elem in rt::each(
            vector::<FieldType, allocator<FieldType>>::begin(value).__i,
            vector::<FieldType, allocator<FieldType>>::end(value).__i,
        ) {
            let mut inner_value = AggregateOfImplConstructorOfClosure::from_value_2(&raw const (*this).inner, elem);
            if !OptionalElementOfImplCorpusTypeVariant_4::to_bool_3(&raw const inner_value) {
                *ret = OptionalElementOfImplCorpusTypeVariantList::from_nullopt_t(NULLOPT);
                return;
            }
            list::<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>::push_back(copus_value, OptionalElementOfImplCorpusTypeVariant_4::deref_move_3(&raw mut inner_value));
        }
        OptionalElementOfImplCorpusTypeVariantList::construct_from_v(ret, copus_value);
    }

    #[inline]
    pub unsafe fn parse_corpus_field_type(
        ret: *mut OptionalElementOfImplCorpusTypeVariantList,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        let mut subs = IRObject::subs(obj);
        if !optional::<Span<IRObject>>::to_bool_2(&raw const subs) {
            *ret = OptionalElementOfImplCorpusTypeVariantList::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(
            res = list::<
                TupleElementOfImplCorpusTypeVariantVariant,
                allocator<TupleElementOfImplCorpusTypeVariantVariant>,
            >::construct()
        );
        let range = optional::<Span<IRObject>>::deref_mut_2(&raw mut subs);
        for elem in rt::each((*range).begin(), (*range).end()) {
            let mut parsed_elem = AggregateOfImplConstructorOfClosure::parse_corpus_ir_object::<
                optional_2<
                    variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
                    OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
                >,
                bool,
                VectorBool,
            >(&raw const (*this).inner, elem);
            if OptionalElementOfImplCorpusTypeVariant_4::to_bool_3(&raw const parsed_elem) {
                list::<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>::insert(res, __list_const_iterator::<TupleElementOfImplCorpusTypeVariantVariant>::from___list_iterator(list::<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>::end_mut(res)), OptionalElementOfImplCorpusTypeVariant_4::deref_mut_3(&raw mut parsed_elem));
            } else {
                *ret = OptionalElementOfImplCorpusTypeVariantList::from_nullopt_t(NULLOPT);
                return;
            }
        }
        OptionalElementOfImplCorpusTypeVariantList::construct_from_v(ret, res);
    }
}

impl ContainerOfImplBaseConstructorOfClosure {
    #[inline]
    pub unsafe fn get_value_val_type(
        ret: *mut vector<ValType, allocator<ValType>>,
        this: *const Self,
        value: *const list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
    ) {
        *ret = vector::<ValType, allocator<ValType>>::new();
        let _result = rt::guard(ret);
        let mut begin =
            list::<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>::begin(value);
        let end =
            list::<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>::end(value);
        while ne_list_const_iterator::<TupleElementOfImplCorpusTypeVariant>(begin, end) {
            let v = begin.deref();
            vector::<ValType, allocator<ValType>>::insert_val_type(
                ret,
                __wrap_iter::<*const ValType>::from_ptr(vector::<ValType, allocator<ValType>>::end_mut(ret)),
                &mut MapImplNumTypeVariant::get_value(&raw const (*this).inner, v),
            );
            __list_const_iterator::<TupleElementOfImplCorpusTypeVariant>::inc(&raw mut begin);
        }
        core::mem::forget(_result);
    }
}

impl ContainerOfImplBaseU8InRangeImpl {
    #[inline]
    pub unsafe fn from_value_source_module_spec(
        ret: *mut OptionalU8ListTuple,
        this: *const Self,
        value: *const vector<SourceModuleSpec, allocator<SourceModuleSpec>>,
    ) {
        rt::object!(copus_value = list::<TupleU8ListU8, allocator<TupleU8ListU8>>::construct());
        for elem in rt::each(
            vector::<SourceModuleSpec, allocator<SourceModuleSpec>>::begin(value).__i,
            vector::<SourceModuleSpec, allocator<SourceModuleSpec>>::end(value).__i,
        ) {
            let mut inner_value = rt::room!(OptionalU8TupleList_2);
            AggregateOfImplU8InRangeImplSourceModuleSpec::from_value(
                &raw mut inner_value,
                &raw const (*this).inner,
                elem,
            );
            let _inner_value = rt::guard(&raw mut inner_value);
            if !OptionalU8TupleList_2::to_bool_2(&raw const inner_value) {
                *ret = OptionalU8ListTuple::from_nullopt_t(NULLOPT);
                return;
            }
            list::<TupleU8ListU8, allocator<TupleU8ListU8>>::push_back(
                copus_value,
                OptionalU8TupleList_2::deref_move_2(&raw mut inner_value),
            );
        }
        OptionalU8ListTuple::construct_from_v(ret, copus_value);
    }

    #[inline]
    pub unsafe fn parse_corpus_source_module_spec(
        ret: *mut OptionalU8ListTuple,
        this: *const Self,
        obj: *const IRObject,
    ) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        let mut subs = IRObject::subs(obj);
        if !optional::<Span<IRObject>>::to_bool_2(&raw const subs) {
            *ret = OptionalU8ListTuple::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(res = list::<TupleU8ListU8, allocator<TupleU8ListU8>>::construct());
        let range = optional::<Span<IRObject>>::deref_mut_2(&raw mut subs);
        for elem in rt::each((*range).begin(), (*range).end()) {
            {
                let mut parsed_elem = rt::room!(OptionalU8TupleList_2);
                AggregateOfImplU8InRangeImplSourceModuleSpec::parse_corpus(
                    &raw mut parsed_elem,
                    &raw const (*this).inner,
                    elem,
                );
                let _parsed_elem = rt::guard(&raw mut parsed_elem);
                if OptionalU8TupleList_2::to_bool_2(&raw const parsed_elem) {
                    list::<TupleU8ListU8, allocator<TupleU8ListU8>>::insert(
                        res,
                        __list_const_iterator::<TupleU8ListU8>::from___list_iterator(list::<
                            TupleU8ListU8,
                            allocator<TupleU8ListU8>,
                        >::end_mut(
                            res
                        )),
                        OptionalU8TupleList_2::deref_mut_2(&raw mut parsed_elem),
                    );
                } else {
                    *ret = OptionalU8ListTuple::from_nullopt_t(NULLOPT);
                    return;
                }
            }
        }
        OptionalU8ListTuple::construct_from_v(ret, res);
    }
}

pub const PERMANENT_DICT_MAX_SIZE: usize = 512;

impl AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ContainerOfImplBaseString::destroy_2(this as *mut ContainerOfImplBaseString);
    }

    /// Try to grow `val` by `n` elements.
    #[inline]
    pub unsafe fn grow(
        this: *mut Self,
        val: *mut list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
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
        let mut real_value = rt::room!(MapValueString);
        ContainerOfImplBaseString::get_value(&raw mut real_value, this as *const ContainerOfImplBaseString, val);
        let _real_value = rt::guard(&raw mut real_value);
        let final_size = MapValueString::size(&raw const real_value).wrapping_add(n);
        while MapValueString::size(&raw const real_value) < final_size {
            let mut new_element = rt::room!(TupleStringBasicStringCopyableAny);
            AggregateOfImplStringValue::init(&raw mut new_element, &raw mut (*this).base.inner, prng);
            let _new_element = rt::guard(&raw mut new_element);
            if {
                rt::temp!(t, pair<string, Value>);
                AggregateOfImplStringValue::get_value(t.p(), &raw const (*this).base.inner, &raw const new_element);
                MapValueString::insert_pair(&raw mut real_value, t.live()).second
            } {
                list::<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>::push_back(
                    val,
                    &raw mut new_element,
                );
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
        val: *mut list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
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
        list::<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>::splice_with_i(
            original_element_list,
            __list_const_iterator::<TupleStringBasicStringCopyableAny>::from___list_iterator(list::<
                TupleStringBasicStringCopyableAny,
                allocator<TupleStringBasicStringCopyableAny>,
            >::end_mut(
                original_element_list
            )),
            val,
            __list_const_iterator::<TupleStringBasicStringCopyableAny>::from___list_iterator(it),
        );
        let mut real_value = rt::room!(MapValueString);
        ContainerOfImplBaseString::get_value(&raw mut real_value, this as *const ContainerOfImplBaseString, val);
        let _real_value = rt::guard(&raw mut real_value);
        while failures_allowed > 0 {
            rt::scoped!(
                TupleStringBasicStringCopyableAny,
                new_element =
                    TupleStringBasicStringCopyableAny::new_copy(list::<
                        TupleStringBasicStringCopyableAny,
                        allocator<TupleStringBasicStringCopyableAny>,
                    >::front_mut(original_element_list))
            );
            AggregateOfImplStringValue::mutate::<string, CopyableAny>(
                &raw mut (*this).base.inner,
                &raw mut new_element,
                prng,
                metadata,
                only_shrink,
            );
            if {
                rt::temp!(t, pair<string, Value>);
                AggregateOfImplStringValue::get_value(t.p(), &raw const (*this).base.inner, &raw const new_element);
                MapValueString::insert_pair(&raw mut real_value, t.live()).second
            } {
                list::<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>::push_back(
                    val,
                    &raw mut new_element,
                );
                return;
            } else {
                failures_allowed -= 1;
            }
        }
        // Give up and put the element back.
        list::<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>::splice(
            val,
            __list_const_iterator::<TupleStringBasicStringCopyableAny>::from___list_iterator(list::<
                TupleStringBasicStringCopyableAny,
                allocator<TupleStringBasicStringCopyableAny>,
            >::end_mut(
                val
            )),
            original_element_list,
        );
    }
}

impl AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ContainerOfImplBaseI32Allocator::destroy(this as *mut ContainerOfImplBaseI32Allocator);
    }

    #[inline]
    pub unsafe fn grow(
        this: *mut Self,
        val: *mut list<i32, allocator<i32>>,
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
        ContainerOfImplBaseI32Allocator::get_value(
            &raw mut real_value,
            this as *const ContainerOfImplBaseI32Allocator,
            val,
        );
        let _real_value = rt::guard(&raw mut real_value);
        let final_size = SetI32Allocator::size(&raw const real_value).wrapping_add(n);
        while SetI32Allocator::size(&raw const real_value) < final_size {
            let mut new_element = InRangeImpl::<i32>::init(&raw mut (*this).base.inner, prng);
            if SetI32Allocator::insert_i32(
                &raw mut real_value,
                &mut DomainBaseI32InRangeImpl::get_value(
                    &raw mut (*this).base.inner as *const DomainBaseI32InRangeImpl,
                    new_element,
                ),
            )
            .second
            {
                list::<i32, allocator<i32>>::push_back_2(val, &raw mut new_element);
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
        val: *mut list<i32, allocator<i32>>,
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
        rt::object!(original_element_list = list::<i32, allocator<i32>>::construct());
        list::<i32, allocator<i32>>::splice_with_i(
            original_element_list,
            __list_const_iterator::<i32>::from___list_iterator(list::<i32, allocator<i32>>::end_mut(
                original_element_list,
            )),
            val,
            __list_const_iterator::<i32>::from___list_iterator(it),
        );
        let mut real_value = rt::room!(SetI32Allocator);
        ContainerOfImplBaseI32Allocator::get_value(
            &raw mut real_value,
            this as *const ContainerOfImplBaseI32Allocator,
            val,
        );
        let _real_value = rt::guard(&raw mut real_value);
        while failures_allowed > 0 {
            let mut new_element = *list::<i32, allocator<i32>>::front_mut(original_element_list);
            InRangeImpl::<i32>::mutate(&raw mut (*this).base.inner, &raw mut new_element, prng, metadata, only_shrink);
            if SetI32Allocator::insert_i32(
                &raw mut real_value,
                &mut DomainBaseI32InRangeImpl::get_value(
                    &raw mut (*this).base.inner as *const DomainBaseI32InRangeImpl,
                    new_element,
                ),
            )
            .second
            {
                list::<i32, allocator<i32>>::push_back_2(val, &raw mut new_element);
                return;
            } else {
                failures_allowed -= 1;
            }
        }
        // Give up and put the element back.
        list::<i32, allocator<i32>>::splice(
            val,
            __list_const_iterator::<i32>::from___list_iterator(list::<i32, allocator<i32>>::end_mut(val)),
            original_element_list,
        );
    }
}

/// Base class for associative container domains, such as Domain<std::set> and
/// Domain<absl::flat_hash_map>; these container have a key_type, used for
/// element access by key.
impl rt::Destroy for AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>) {
        <AssociativeContainerOfImpl<MapValueString, AggregateOfImplStringValue>>::destroy(this)
    }
}

impl rt::Destroy for AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>) {
        AssociativeContainerOfImpl::<SetI32Allocator, InRangeImpl<i32>, i32>::destroy(this)
    }
}

impl SequenceContainerOfImplBaseU16 {
    #[inline]
    pub unsafe fn construct_copy_u16(this: *mut Self, other: *const Self) {
        ContainerOfImplBaseU16::construct_copy(
            this as *mut ContainerOfImplBaseU16,
            other as *const ContainerOfImplBaseU16,
        );
    }
}

impl SequenceContainerOfImplBaseSyntheticModuleKind {
    #[inline]
    pub unsafe fn construct_copy_synthetic_module_kind(this: *mut Self, other: *const Self) {
        ContainerOfImplBaseSyntheticModuleKind::construct_copy_synthetic_module_kind(
            this as *mut ContainerOfImplBaseSyntheticModuleKind,
            other as *const ContainerOfImplBaseSyntheticModuleKind,
        );
    }

    #[inline]
    pub unsafe fn construct_move_synthetic_module_kind(this: *mut Self, other: *mut Self) {
        ContainerOfImplBaseSyntheticModuleKind::construct_move_synthetic_module_kind(
            this as *mut ContainerOfImplBaseSyntheticModuleKind,
            other as *mut ContainerOfImplBaseSyntheticModuleKind,
        );
    }
}

impl SequenceContainerOfImplBaseFuzzBinopOp {
    #[inline]
    pub unsafe fn destroy_fuzz_binop_op(this: *mut Self) {
        ContainerOfImplBaseFuzzBinopOp::destroy_fuzz_binop_op(this as *mut ContainerOfImplBaseFuzzBinopOp);
    }
}

impl SequenceContainerOfImplBaseSubType {
    #[inline]
    pub unsafe fn destroy_sub_type(this: *mut Self) {
        ContainerOfImplBaseSubType::destroy_sub_type(this as *mut ContainerOfImplBaseSubType);
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx_sub_type(
        ret: *mut StatusOr<
            list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
        >,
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
                <StatusOr<
                    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
                >>::construct_from_status_status(ret, &raw const status_value);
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
                    <StatusOr<
                        list<
                            TupleElementOfImplCorpusTypeVariantList,
                            allocator<TupleElementOfImplCorpusTypeVariantList>,
                        >,
                    >>::construct_from_status(ret, t.live());
                }
                return;
            }
            {
                rt::temp!(t, list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>);
                list::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::construct(t.p());
                <StatusOr<
                    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
                >>::construct_from_u_2::<
                    *mut list<
                        TupleElementOfImplCorpusTypeVariantList,
                        allocator<TupleElementOfImplCorpusTypeVariantList>,
                    >,
                    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
                >(ret, t.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(OptionalVariantTuple);
            DomainBaseSubType::maybe_get_random_seed_bit_gen_ref_4::<MapImplBoolArbitraryImpl>(
                &raw mut seed,
                this as *mut DomainBaseSubType,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if OptionalVariantTuple::to_bool(&raw const seed) {
                <StatusOr<
                    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
                >>::construct_from_u_2::<
                    *mut list<
                        TupleElementOfImplCorpusTypeVariantList,
                        allocator<TupleElementOfImplCorpusTypeVariantList>,
                    >,
                    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
                >(ret, OptionalVariantTuple::deref_move(&raw mut seed));
                return;
            }
        }
        let size =
            ContainerOfImplBaseSubType::choose_random_initial_size(this as *mut ContainerOfImplBaseSubType, prng);
        rt::object!(val = list::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::construct());
        while list::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::size(
            val,
        ) < size
        {
            rt::object!(StatusOr<TupleElementOfImplCorpusTypeVariantList>, elem = <DomainBase<MapImplBoolArbitraryImpl, SubType, TupleElementOfImplCorpusTypeVariantList>>::init_with_traversal_ctx_2::<()>(&raw mut (*this).base.inner as *mut DomainBase<MapImplBoolArbitraryImpl, SubType, TupleElementOfImplCorpusTypeVariantList>, prng, &mut rt::scoped(InitTraversalContext::<MapImplBoolArbitraryImpl>::new::<SequenceContainerOfImplConstructorOfClosureSubType>(ctx)).0));
            if !<StatusOr<TupleElementOfImplCorpusTypeVariantList>>::ok(elem) {
                if list::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::size(val) >= ContainerOfImplBaseSubType::min_size(this as *const ContainerOfImplBaseSubType) {
                    <StatusOr<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>>::construct_from_u_2::<*mut list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>, list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>(ret, val);
                    return;
                }
                {
                    rt::temp!(t, Status);
                    <StatusOr<TupleElementOfImplCorpusTypeVariantList>>::status_move(t.p(), elem);
                    <StatusOr<
                        list<
                            TupleElementOfImplCorpusTypeVariantList,
                            allocator<TupleElementOfImplCorpusTypeVariantList>,
                        >,
                    >>::construct_from_status(ret, t.live());
                }
                return;
            }
            list::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::insert(
                val,
                __list_const_iterator::<TupleElementOfImplCorpusTypeVariantList>::from___list_iterator(list::<
                    TupleElementOfImplCorpusTypeVariantList,
                    allocator<TupleElementOfImplCorpusTypeVariantList>,
                >::end_mut(
                    val
                )),
                OperatorBase::<TupleElementOfImplCorpusTypeVariantList>::deref_move(
                    elem as *mut OperatorBase<TupleElementOfImplCorpusTypeVariantList>,
                ),
            );
        }
        <StatusOr<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>>::construct_from_u_2::<*mut list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>, list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>(ret, val);
    }
}

impl SequenceContainerOfImplBaseI8CharTraits {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ContainerOfImplBaseI8CharTraits::construct(this as *mut ContainerOfImplBaseI8CharTraits);
    }
}

impl SequenceContainerOfImplBaseU8 {
    #[inline]
    pub unsafe fn init_u8(ret: *mut vector<u8, allocator<u8>>, this: *mut Self, prng: BitGenRef) {
        {
            let mut seed = rt::room!(OptionalU8Vector);
            DomainBaseU8SequenceContainerOfImplU8::maybe_get_random_seed_bit_gen_ref_5::<u8>(
                &raw mut seed,
                this as *mut DomainBaseU8SequenceContainerOfImplU8,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if OptionalU8Vector::to_bool(&raw const seed) {
                *ret = vector::<u8, allocator<u8>>::new_copy_vector(OptionalU8Vector::deref_mut(&raw mut seed));
                return;
            }
        }
        let size = ContainerOfImplBaseU8::choose_random_initial_size(this as *mut ContainerOfImplBaseU8, prng);
        *ret = vector::<u8, allocator<u8>>::new();
        let _val = rt::guard(ret);
        while vector::<u8, allocator<u8>>::size(ret) < size {
            vector::<u8, allocator<u8>>::insert_2(
                ret,
                __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(ret)),
                &mut ArbitraryImpl::<u8>::init(&raw mut (*this).base.inner, prng),
            );
        }
        core::mem::forget(_val);
    }
}

impl SequenceContainerOfImplI8ArbitraryImpl {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SequenceContainerOfImplBaseI8CharTraits::construct(this as *mut SequenceContainerOfImplBaseI8CharTraits);
    }
}

impl SequenceContainerOfImplU16 {
    #[inline]
    pub unsafe fn construct_copy_u16(this: *mut Self, other: *const Self) {
        SequenceContainerOfImplBaseU16::construct_copy_u16(
            this as *mut SequenceContainerOfImplBaseU16,
            other as *const SequenceContainerOfImplBaseU16,
        );
    }
}

impl SequenceContainerOfImplSyntheticModuleKind {
    #[inline]
    pub unsafe fn construct_copy_synthetic_module_kind(this: *mut Self, other: *const Self) {
        SequenceContainerOfImplBaseSyntheticModuleKind::construct_copy_synthetic_module_kind(
            this as *mut SequenceContainerOfImplBaseSyntheticModuleKind,
            other as *const SequenceContainerOfImplBaseSyntheticModuleKind,
        );
    }

    #[inline]
    pub unsafe fn construct_move_synthetic_module_kind(this: *mut Self, other: *mut Self) {
        SequenceContainerOfImplBaseSyntheticModuleKind::construct_move_synthetic_module_kind(
            this as *mut SequenceContainerOfImplBaseSyntheticModuleKind,
            other as *mut SequenceContainerOfImplBaseSyntheticModuleKind,
        );
    }
}

impl SequenceContainerOfImplFuzzBinopOp {
    #[inline]
    pub unsafe fn destroy_fuzz_binop_op(this: *mut Self) {
        SequenceContainerOfImplBaseFuzzBinopOp::destroy_fuzz_binop_op(
            this as *mut SequenceContainerOfImplBaseFuzzBinopOp,
        );
    }
}

impl SequenceContainerOfImplConstructorOfClosureSubType {
    #[inline]
    pub unsafe fn destroy_sub_type(this: *mut Self) {
        SequenceContainerOfImplBaseSubType::destroy_sub_type(this as *mut SequenceContainerOfImplBaseSubType);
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

impl rt::Destroy for SequenceContainerOfImplArbitraryBytesClosureU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImplArbitraryBytesClosureU8) {
        SequenceContainerOfImplArbitraryBytesClosureU8::destroy(this)
    }
}

impl rt::Destroy for SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl) {
        SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl::destroy(this)
    }
}

impl rt::Destroy for SequenceContainerOfImplU16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImplU16) { SequenceContainerOfImplU16::destroy(this) }
}

impl rt::Destroy for SequenceContainerOfImplArbitraryBytesClosureU16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImplArbitraryBytesClosureU16) {
        SequenceContainerOfImplArbitraryBytesClosureU16::destroy(this)
    }
}

impl rt::Destroy for SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl) {
        SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl::destroy(this)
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
