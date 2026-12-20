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
use crate::imports::{str_cat, str_cat_with_alpha_num_and_alpha_num};
use crate::lib::map;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::iterator::__wrap_iter;
use crate::lib::json::value::Value;
use crate::lib::list::{__list_const_iterator, __list_iterator, list, ne_list_const_iterator};
use crate::lib::map::{LazySynthThreeWayComparatorValue, MapConstIteratorValue, MapValueString};
use crate::lib::memory::allocator;
use crate::lib::optional::{
    NULLOPT, OptionalElementOfImplCorpusTypeList, OptionalElementOfImplCorpusTypeVariantList,
    OptionalElementOfImplCorpusTypeVariant_4, OptionalFnFunction_3, OptionalI32List, OptionalI32VectorDictionaryEntry,
    OptionalMoveBaseElementOfImplCorpusTypeVariantVariant, OptionalStringList, OptionalStringTupleCopyableAny,
    OptionalTupleVariantList_2, OptionalU8ListTuple, OptionalU8TupleList_2, OptionalVariantTuple, optional, optional_2,
};
use crate::lib::set::SetI32Allocator;
use crate::lib::string::string;
use crate::lib::tree::{__tree_const_iterator, __tree_node_2, ne_tree_const_iterator};
use crate::lib::tuple::{TupleElementOfImplCorpusTypeVariantList, TupleU8ListU8};
use crate::lib::utility::pair;
use crate::lib::variant::{CopyAssignmentElementOfImplCorpusTypeTuple, variant_3};
use crate::lib::vector::vector;
use crate::src::copies::lib::vector::VectorBool;
use crate::test_::unittests::copies::lib::tuple::{
    TupleElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeVariantVariant, TupleStringBasicStringCopyableAny,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::invalid_argument_error;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::AggregateOfImplU8InRangeImplSourceModuleSpec;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::HAS_CUSTOM_CORPUS_TYPE;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, SubType, ValType};
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::OperatorBase;
use crate::third_party::abseil_cpp::absl::status::status::{Status, ok_status};
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplConstructorOfClosure, AggregateOfImplStringValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, ContainerOfImplBaseConstructorOfClosure, ContainerOfImplBaseFieldType,
    ContainerOfImplBaseFuzzBinopOp, ContainerOfImplBaseI32, ContainerOfImplBaseI32Allocator,
    ContainerOfImplBaseI8Allocator, ContainerOfImplBaseI8CharTraits, ContainerOfImplBaseString,
    ContainerOfImplBaseSubType, ContainerOfImplBaseSyntheticModuleKind, ContainerOfImplBaseU16, ContainerOfImplBaseU8,
    ContainerOfImplBaseU8InRangeImpl, ContainerOfImplBaseValue, SequenceContainerOfImplArbitraryBytesClosureU16,
    SequenceContainerOfImplArbitraryBytesClosureU16OneOfImpl, SequenceContainerOfImplArbitraryBytesClosureU8,
    SequenceContainerOfImplArbitraryBytesClosureU8OneOfImpl, SequenceContainerOfImplBaseFuzzBinopOp,
    SequenceContainerOfImplBaseI8CharTraits, SequenceContainerOfImplBaseSubType,
    SequenceContainerOfImplBaseSyntheticModuleKind, SequenceContainerOfImplConstructorOfClosureSubType,
    SequenceContainerOfImplConstructorOfClosureValType, SequenceContainerOfImplDriverActionSpec,
    SequenceContainerOfImplEdgeSpec, SequenceContainerOfImplFieldType, SequenceContainerOfImplFuzzBinopOp,
    SequenceContainerOfImplI32, SequenceContainerOfImplI8ArbitraryImpl, SequenceContainerOfImplI8InRangeImpl,
    SequenceContainerOfImplModule, SequenceContainerOfImplRecursionGroup, SequenceContainerOfImplSourceModuleSpec,
    SequenceContainerOfImplStmtSpec, SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplU16,
    SequenceContainerOfImplU8, SequenceContainerOfImplValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseFuzzBinopOpSequenceContainerOfImpl, DomainBaseI32InRangeImpl,
    DomainBaseI32SetAssociativeContainerOfImpl, DomainBaseI32VectorSequenceContainerOfImpl,
    DomainBaseStringSequenceContainerOfImplArbitraryImpl, DomainBaseStringSequenceContainerOfImplInRangeImpl,
    DomainBaseSubType, DomainBaseSyntheticModuleKind,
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
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::ContainerDictionary;

impl ContainerOfImplBaseI8CharTraits {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBaseStringSequenceContainerOfImplArbitraryImpl) =
            DomainBaseStringSequenceContainerOfImplArbitraryImpl::new_copy_string(
                other as *const DomainBaseStringSequenceContainerOfImplArbitraryImpl,
            );
        (*this).inner = ArbitraryImpl::new_copy(&raw const (*other).inner);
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
        optional_2::construct_copy_optional(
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
        (*this).temporary_dict = ContainerDictionary::new();
        (*this).manual_dict = ContainerDictionary::new();
        (*this).manual_dict_provider = OptionalFnFunction_3::new();
        (*this).permanent_dict = ContainerDictionary::new();
        (*this).permanent_dict_candidate = optional_2::from_nullopt_t(NULLOPT);
    }
}

impl ContainerOfImplBaseI8Allocator {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBaseStringSequenceContainerOfImplInRangeImpl) =
            DomainBaseStringSequenceContainerOfImplInRangeImpl::new_copy_string(
                other as *const DomainBaseStringSequenceContainerOfImplInRangeImpl,
            );
        InRangeImpl::construct_copy(&raw mut (*this).inner, &raw const (*other).inner);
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
        optional_2::construct_copy_optional(
            &raw mut (*this).permanent_dict_candidate,
            &raw const (*other).permanent_dict_candidate,
        );
    }

    pub const IS_VECTOR_OR_STRING: bool = !HAS_CUSTOM_CORPUS_TYPE;

    pub const CONTAINER_HAS_MEMORY_DICT: bool = Self::IS_VECTOR_OR_STRING;
}

impl ContainerOfImplBaseI32 {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBaseI32VectorSequenceContainerOfImpl) =
            DomainBaseI32VectorSequenceContainerOfImpl::new_copy_domain_base_5(
                other as *const DomainBaseI32VectorSequenceContainerOfImpl,
            );
        InRangeImpl::construct_copy(&raw mut (*this).inner, &raw const (*other).inner);
        (*this).min_size = (*other).min_size;
        (*this).max_size = (*other).max_size;
        (*this).validate_max_size = (*other).validate_max_size;
        (*this).temporary_dict =
            ContainerDictionary::<vector<i32, allocator<i32>>>::new_copy(&raw const (*other).temporary_dict);
        (*this).manual_dict =
            ContainerDictionary::<vector<i32, allocator<i32>>>::new_copy(&raw const (*other).manual_dict);
        optional_2::construct_copy_optional(
            &raw mut (*this).manual_dict_provider,
            &raw const (*other).manual_dict_provider,
        );
        (*this).permanent_dict =
            ContainerDictionary::<vector<i32, allocator<i32>>>::new_copy(&raw const (*other).permanent_dict);
        OptionalI32VectorDictionaryEntry::construct_copy_optional(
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
        (*this).inner = ElementOfImpl::new_copy(&raw const (*other).inner);
        (*this).min_size = (*other).min_size;
        (*this).max_size = (*other).max_size;
        (*this).validate_max_size = (*other).validate_max_size;
        (*this).temporary_dict = (*other).temporary_dict;
        (*this).manual_dict = (*other).manual_dict;
        optional_2::construct_copy_optional(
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
        (*this).inner = ElementOfImpl::new_move(&raw mut (*other).inner);
        (*this).min_size = (*other).min_size;
        (*this).max_size = (*other).max_size;
        (*this).validate_max_size = (*other).validate_max_size;
        (*this).temporary_dict = (*other).temporary_dict;
        (*this).manual_dict = (*other).manual_dict;
        optional_2::construct_move(&raw mut (*this).manual_dict_provider, &raw mut (*other).manual_dict_provider);
        (*this).permanent_dict = (*other).permanent_dict;
        (*this).permanent_dict_candidate = (*other).permanent_dict_candidate;
    }

    #[inline]
    pub unsafe fn construct_with_inner_synthetic_module_kind(
        this: *mut Self,
        inner: *mut ElementOfImpl<SyntheticModuleKind>,
    ) {
        *(this as *mut DomainBaseSyntheticModuleKind) = DomainBaseSyntheticModuleKind::new();
        (*this).inner = ElementOfImpl::new_move(inner);
        (*this).min_size = 0;
        (*this).max_size = optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
        (*this).validate_max_size = true;
        (*this).temporary_dict = false;
        (*this).manual_dict = false;
        (*this).manual_dict_provider = optional_2::new();
        (*this).permanent_dict = false;
        (*this).permanent_dict_candidate = optional::<bool>::from_nullopt_t_bool(NULLOPT);
    }

    #[inline]
    pub unsafe fn get_value_synthetic_module_kind(
        ret: *mut vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
        this: *const Self,
        value: *const list<ElementOfImplCorpusType, allocator<usize>>,
    ) {
        *ret = vector::new();
        let _result = rt::guard(ret);
        let mut begin = list::begin(value);
        let end = list::end(value);
        while ne_list_const_iterator(begin, end) {
            let v = begin.deref();
            vector::insert(
                ret,
                __wrap_iter::from_ptr(vector::end_mut(ret)),
                &mut <ElementOfImpl<SyntheticModuleKind>>::get_value(&raw const (*this).inner, *v),
            );
            __list_const_iterator::inc(&raw mut begin);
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
        for elem in rt::each(vector::begin(value).__i, vector::end(value).__i) {
            let mut inner_value = <ElementOfImpl<SyntheticModuleKind>>::from_value(&raw const (*this).inner, *elem);
            if !inner_value.to_bool() {
                *ret = OptionalElementOfImplCorpusTypeList::from_nullopt_t(NULLOPT);
                return;
            }
            list::<ElementOfImplCorpusType, allocator<usize>>::push_back_2(
                copus_value,
                optional::deref_move(&raw mut inner_value),
            );
        }
        OptionalElementOfImplCorpusTypeList::construct_from_value(ret, copus_value);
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
        let mut begin = list::begin(v);
        let end = list::end(v);
        while ne_list_const_iterator(begin, end) {
            let elem = begin.deref();
            {
                rt::temp!(t, IRObject);
                ElementOfImpl::serialize_corpus(t.p(), &raw const (*this).inner, *elem);
                vector::push_back_move_2(subs, t.live());
            }
            __list_const_iterator::inc(&raw mut begin);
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
        if list::size(corpus_value) < Self::min_size(this) {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = rt::room!(AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(
                    t_5.p(),
                    {
                        t_3 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_3
                    },
                    {
                        AlphaNum::construct_from_usize(t, list::size(corpus_value));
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
        if Self::validate_max_size(this) && list::size(corpus_value) > Self::max_size(this) {
            {
                rt::local!(t, AlphaNum);
                rt::local!(t_2, AlphaNum);
                let mut t_3 = rt::room!(AlphaNum);
                let mut t_4 = rt::room!(AlphaNum);
                rt::temp!(t_5, string);
                str_cat_with_alpha_num_and_alpha_num(
                    t_5.p(),
                    {
                        t_3 = AlphaNum::new(c"Invalid size: ".as_ptr());
                        &raw const t_3
                    },
                    {
                        AlphaNum::construct_from_usize(t, list::size(corpus_value));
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
        let mut begin = list::begin(corpus_value);
        let end = list::end(corpus_value);
        while ne_list_const_iterator(begin, end) {
            {
                let elem = begin.deref();
                let mut s = rt::room!(Status);
                ElementOfImpl::validate_corpus_value(&raw mut s, &raw const (*this).inner, *elem);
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
                        prefix(ret, &raw const s, string::to_basic_string_view(t_3.live()));
                    }
                    return;
                }
                i = i.wrapping_add(1);
            }
            __list_const_iterator::inc(&raw mut begin);
        }
        ok_status(ret);
    }
}

impl ContainerOfImplBaseFuzzBinopOp {
    #[inline]
    pub unsafe fn destroy_fuzz_binop_op(this: *mut Self) {
        optional_2::destroy(&raw mut (*this).manual_dict_provider);
        Domain::destroy_2(&raw mut (*this).inner);
        DomainBaseFuzzBinopOpSequenceContainerOfImpl::destroy_2(
            this as *mut DomainBaseFuzzBinopOpSequenceContainerOfImpl,
        );
    }
}

impl ContainerOfImplBaseSubType {
    #[inline]
    pub unsafe fn destroy_sub_type(this: *mut Self) {
        optional_2::destroy(&raw mut (*this).manual_dict_provider);
        MapImplBoolArbitraryImpl::destroy_constructor_of_closure(&raw mut (*this).inner);
        DomainBaseSubType::destroy_2(this as *mut DomainBaseSubType);
    }

    /// These are specific for containers only. They are not part of the common
    /// Domain API.
    #[inline]
    pub unsafe fn with_size(this: *mut Self, s: usize) -> *mut SequenceContainerOfImplConstructorOfClosureSubType {
        (*this).min_size = s;
        (*this).max_size = optional::from_value_ref((*this).min_size);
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
        for elem in rt::each(vector::begin(value).__i, vector::end(value).__i) {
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
        OptionalVariantTuple::construct_from_value(ret, copus_value);
    }

    #[inline]
    pub unsafe fn parse_corpus_sub_type(ret: *mut OptionalVariantTuple, this: *const Self, obj: *const IRObject) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        let mut subs = IRObject::subs(obj);
        if !optional::to_bool_2(&raw const subs) {
            *ret = OptionalVariantTuple::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(res = list::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::construct());
        let range = optional::deref_mut_2(&raw mut subs);
        for elem in rt::each((*range).begin(), (*range).end()) {
            {
                rt::object!(
                    OptionalTupleVariantList_2,
                    parsed_elem =
                        MapImplBoolArbitraryImpl::parse_corpus_constructor_of_closure(&raw const (*this).inner, elem)
                );
                if OptionalTupleVariantList_2::to_bool_2(parsed_elem) {
                    list::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::insert(res, __list_const_iterator::from___list_iterator(list::end_mut(res)), OptionalTupleVariantList_2::deref_mut_2(parsed_elem));
                } else {
                    *ret = OptionalVariantTuple::from_nullopt_t(NULLOPT);
                    return;
                }
            }
        }
        OptionalVariantTuple::construct_from_value(ret, res);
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
        let mut begin = list::begin(value);
        let end = list::end(value);
        while ne_list_const_iterator(begin, end) {
            let v = begin.deref();
            SetI32Allocator::insert_tree_const_iterator::<__tree_node_2<i32>>(
                ret,
                SetI32Allocator::end_mut_2(ret),
                &mut DomainBaseI32InRangeImpl::get_value(
                    &raw const (*this).inner as *const DomainBaseI32InRangeImpl,
                    *v,
                ),
            );
            __list_const_iterator::inc(&raw mut begin);
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn from_value(ret: *mut OptionalI32List, this: *const Self, value: *const SetI32Allocator) {
        rt::object!(copus_value = list::<i32, allocator<i32>>::construct());
        let mut begin = SetI32Allocator::begin_2(value);
        let end = SetI32Allocator::end_2(value);
        while ne_tree_const_iterator(begin, end) {
            let elem = __tree_const_iterator::deref::<i32>(&raw const begin);
            let mut inner_value = DomainBaseI32InRangeImpl::from_value(
                &raw const (*this).inner as *const DomainBaseI32InRangeImpl,
                *elem,
            );
            if !inner_value.to_bool() {
                *ret = OptionalI32List::from_nullopt_t(NULLOPT);
                return;
            }
            list::<i32, allocator<i32>>::push_back_2(copus_value, optional::deref_move(&raw mut inner_value));
            __tree_const_iterator::inc(&raw mut begin);
        }
        OptionalI32List::construct_from_value(ret, copus_value);
    }

    #[inline]
    pub unsafe fn parse_corpus(ret: *mut OptionalI32List, this: *const Self, obj: *const IRObject) {
        // Use the generic serializer when no custom corpus type is used, since it
        // is more efficient. Eg a string value can be serialized as a string
        // instead of as a sequence of char values.
        let mut subs = IRObject::subs(obj);
        if !optional::to_bool_2(&raw const subs) {
            *ret = OptionalI32List::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(res = list::<i32, allocator<i32>>::construct());
        let range = optional::deref_mut_2(&raw mut subs);
        for elem in rt::each((*range).begin(), (*range).end()) {
            let mut parsed_elem = DomainBaseI32InRangeImpl::parse_corpus(
                &raw const (*this).inner as *const DomainBaseI32InRangeImpl,
                elem,
            );
            if parsed_elem.to_bool() {
                list::<i32, allocator<i32>>::insert_2(
                    res,
                    __list_const_iterator::from___list_iterator(list::end_mut(res)),
                    optional::deref_mut(&raw mut parsed_elem),
                );
            } else {
                *ret = OptionalI32List::from_nullopt_t(NULLOPT);
                return;
            }
        }
        OptionalI32List::construct_from_value(ret, res);
    }

    #[inline]
    pub unsafe fn serialize_corpus_i32(ret: *mut IRObject, this: *const Self, v: *const list<i32, allocator<i32>>) {
        *ret = IRObject::new();
        let _obj = rt::guard(ret);
        let subs = IRObject::mutable_subs(ret);
        let mut begin = list::begin(v);
        let end = list::end(v);
        while ne_list_const_iterator(begin, end) {
            let elem = begin.deref();
            {
                rt::temp!(t, IRObject);
                DomainBaseI32InRangeImpl::serialize_corpus(
                    t.p(),
                    &raw const (*this).inner as *const DomainBaseI32InRangeImpl,
                    *elem,
                );
                vector::push_back_move_2(subs, t.live());
            }
            __list_const_iterator::inc(&raw mut begin);
        }
        core::mem::forget(_obj);
    }
}

impl ContainerOfImplBaseU8 {
    pub const IS_VECTOR_OR_STRING: bool = !HAS_CUSTOM_CORPUS_TYPE && IS_VECTOR_V_2;

    pub const CONTAINER_HAS_MEMORY_DICT: bool = Self::IS_VECTOR_OR_STRING;

    #[inline]
    pub unsafe fn serialize_corpus_u8(ret: *mut IRObject, this: *const Self, v: *const vector<u8, allocator<u8>>) {
        IRObject::from_corpus_u8(ret, v);
    }
}

impl ContainerOfImplBaseU16 {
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
        let mut begin = list::begin(value);
        let end = list::end(value);
        while ne_list_const_iterator(begin, end) {
            let v = begin.deref();
            {
                rt::temp!(t, pair<string, Value>);
                MapValueString::insert_string_2(
                    ret,
                    MapConstIteratorValue::from___value_type_tree_iterator(MapValueString::end_mut(ret)),
                    {
                        AggregateOfImplStringValue::get_value(t.p(), &raw const (*this).inner, v);
                        t.live()
                    },
                );
            }
            __list_const_iterator::inc(&raw mut begin);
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
        while map::ne_tree_const_iterator(begin, end) {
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
        OptionalStringList::construct_from_value(ret, copus_value);
    }
}

impl ContainerOfImplBaseValue {
    #[inline]
    pub unsafe fn get_value_value(
        ret: *mut vector<Value, allocator<Value>>,
        this: *const Self,
        value: *const list<CopyableAny, allocator<CopyableAny>>,
    ) {
        *ret = vector::new();
        let _result = rt::guard(ret);
        let mut begin = list::begin(value);
        let end = list::end(value);
        while ne_list_const_iterator(begin, end) {
            let v = begin.deref();
            {
                rt::temp!(t, Value);
                vector::<Value, allocator<Value>>::insert_value(ret, __wrap_iter::from_ptr(vector::end_mut(ret)), {
                    Domain::get_value_copyable_any(t.p(), &raw const (*this).inner, v);
                    t.live()
                });
            }
            __list_const_iterator::inc(&raw mut begin);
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
        *ret = vector::new();
        let _result = rt::guard(ret);
        let mut begin = list::begin(value);
        let end = list::end(value);
        while ne_list_const_iterator(begin, end) {
            let v = begin.deref();
            vector::insert_wrap_iter_3::<29>(
                ret,
                __wrap_iter::from_ptr(vector::end_mut(ret)),
                &mut AggregateOfImplConstructorOfClosure::get_value_2(&raw const (*this).inner, v),
            );
            __list_const_iterator::inc(&raw mut begin);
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
        for elem in rt::each(vector::begin(value).__i, vector::end(value).__i) {
            let mut inner_value = AggregateOfImplConstructorOfClosure::from_value_2(&raw const (*this).inner, elem);
            if !OptionalElementOfImplCorpusTypeVariant_4::to_bool_3(&raw const inner_value) {
                *ret = OptionalElementOfImplCorpusTypeVariantList::from_nullopt_t(NULLOPT);
                return;
            }
            list::<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>::push_back(copus_value, OptionalElementOfImplCorpusTypeVariant_4::deref_move_3(&raw mut inner_value));
        }
        OptionalElementOfImplCorpusTypeVariantList::construct_from_value(ret, copus_value);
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
        if !optional::to_bool_2(&raw const subs) {
            *ret = OptionalElementOfImplCorpusTypeVariantList::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(
            res = list::<
                TupleElementOfImplCorpusTypeVariantVariant,
                allocator<TupleElementOfImplCorpusTypeVariantVariant>,
            >::construct()
        );
        let range = optional::deref_mut_2(&raw mut subs);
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
                list::<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>::insert(res, __list_const_iterator::from___list_iterator(list::end_mut(res)), OptionalElementOfImplCorpusTypeVariant_4::deref_mut_3(&raw mut parsed_elem));
            } else {
                *ret = OptionalElementOfImplCorpusTypeVariantList::from_nullopt_t(NULLOPT);
                return;
            }
        }
        OptionalElementOfImplCorpusTypeVariantList::construct_from_value(ret, res);
    }
}

impl ContainerOfImplBaseConstructorOfClosure {
    #[inline]
    pub unsafe fn get_value_val_type(
        ret: *mut vector<ValType, allocator<ValType>>,
        this: *const Self,
        value: *const list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
    ) {
        *ret = vector::new();
        let _result = rt::guard(ret);
        let mut begin = list::begin(value);
        let end = list::end(value);
        while ne_list_const_iterator(begin, end) {
            let v = begin.deref();
            vector::<ValType, allocator<ValType>>::insert_val_type(
                ret,
                __wrap_iter::from_ptr(vector::end_mut(ret)),
                &mut MapImplNumTypeVariant::get_value(&raw const (*this).inner, v),
            );
            __list_const_iterator::inc(&raw mut begin);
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
        for elem in rt::each(vector::begin(value).__i, vector::end(value).__i) {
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
        OptionalU8ListTuple::construct_from_value(ret, copus_value);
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
        if !optional::to_bool_2(&raw const subs) {
            *ret = OptionalU8ListTuple::from_nullopt_t(NULLOPT);
            return;
        }
        rt::object!(res = list::<TupleU8ListU8, allocator<TupleU8ListU8>>::construct());
        let range = optional::deref_mut_2(&raw mut subs);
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
                        __list_const_iterator::from___list_iterator(list::end_mut(res)),
                        OptionalU8TupleList_2::deref_mut_2(&raw mut parsed_elem),
                    );
                } else {
                    *ret = OptionalU8ListTuple::from_nullopt_t(NULLOPT);
                    return;
                }
            }
        }
        OptionalU8ListTuple::construct_from_value(ret, res);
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
                MapValueString::insert_pair::<(), (), LazySynthThreeWayComparatorValue>(&raw mut real_value, t.live())
                    .second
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
        list::splice_with___list_const_iterator(
            original_element_list,
            __list_const_iterator::from___list_iterator(list::end_mut(original_element_list)),
            val,
            __list_const_iterator::from___list_iterator(it),
        );
        let mut real_value = rt::room!(MapValueString);
        ContainerOfImplBaseString::get_value(&raw mut real_value, this as *const ContainerOfImplBaseString, val);
        let _real_value = rt::guard(&raw mut real_value);
        while failures_allowed > 0 {
            rt::scoped!(
                TupleStringBasicStringCopyableAny,
                new_element = TupleStringBasicStringCopyableAny::new_copy(list::front_mut(original_element_list))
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
                MapValueString::insert_pair::<(), (), LazySynthThreeWayComparatorValue>(&raw mut real_value, t.live())
                    .second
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
        list::splice(val, __list_const_iterator::from___list_iterator(list::end_mut(val)), original_element_list);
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
            if SetI32Allocator::insert_move_2(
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
        list::splice_with___list_const_iterator(
            original_element_list,
            __list_const_iterator::from___list_iterator(list::end_mut(original_element_list)),
            val,
            __list_const_iterator::from___list_iterator(it),
        );
        let mut real_value = rt::room!(SetI32Allocator);
        ContainerOfImplBaseI32Allocator::get_value(
            &raw mut real_value,
            this as *const ContainerOfImplBaseI32Allocator,
            val,
        );
        let _real_value = rt::guard(&raw mut real_value);
        while failures_allowed > 0 {
            let mut new_element = *list::front_mut(original_element_list);
            InRangeImpl::<i32>::mutate(&raw mut (*this).base.inner, &raw mut new_element, prng, metadata, only_shrink);
            if SetI32Allocator::insert_move_2(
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
        list::splice(val, __list_const_iterator::from___list_iterator(list::end_mut(val)), original_element_list);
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
            TraversalContext::status(
                &raw mut status_value,
                ctx as *const TraversalContext<SequenceContainerOfImplConstructorOfClosureSubType>,
            );
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOr::construct_from_status_status(ret, &raw const status_value);
                return;
            }
        }
        if TraversalContext::is_resource_exhausted(
            ctx as *const TraversalContext<SequenceContainerOfImplConstructorOfClosureSubType>,
        ) {
            if ContainerOfImplBaseSubType::min_size(this as *const ContainerOfImplBaseSubType) > 0 {
                TraversalContext::<SequenceContainerOfImplConstructorOfClosureSubType>::fail_with_budget_exceeded(
                    ctx as *mut TraversalContext<SequenceContainerOfImplConstructorOfClosureSubType>,
                );
                {
                    rt::temp!(t, Status);
                    TraversalContext::status(
                        t.p(),
                        ctx as *const TraversalContext<SequenceContainerOfImplConstructorOfClosureSubType>,
                    );
                    StatusOr::construct_from_status(ret, t.live());
                }
                return;
            }
            {
                rt::temp!(t, list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>);
                list::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::construct(t.p());
                StatusOr::construct_from_value_2::<
                    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
                    *mut list<
                        TupleElementOfImplCorpusTypeVariantList,
                        allocator<TupleElementOfImplCorpusTypeVariantList>,
                    >,
                >(ret, t.live());
            }
            return;
        }
        {
            let mut seed = rt::room!(OptionalVariantTuple);
            DomainBaseSubType::maybe_get_random_seed_bit_gen_ref_3::<MapImplBoolArbitraryImpl>(
                &raw mut seed,
                this as *mut DomainBaseSubType,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if OptionalVariantTuple::to_bool(&raw const seed) {
                StatusOr::construct_from_value_2::<
                    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
                    _,
                >(ret, OptionalVariantTuple::deref_move(&raw mut seed));
                return;
            }
        }
        let size =
            ContainerOfImplBaseSubType::choose_random_initial_size(this as *mut ContainerOfImplBaseSubType, prng);
        rt::object!(val = list::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::construct());
        while list::size(val) < size {
            rt::object!(StatusOr<TupleElementOfImplCorpusTypeVariantList>, elem = <DomainBase<MapImplBoolArbitraryImpl, SubType, TupleElementOfImplCorpusTypeVariantList>>::init_with_traversal_ctx_2::<()>(&raw mut (*this).base.inner as *mut DomainBase<MapImplBoolArbitraryImpl, SubType, TupleElementOfImplCorpusTypeVariantList>, prng, &mut rt::scoped(InitTraversalContext::<MapImplBoolArbitraryImpl>::new(ctx)).0));
            if !<StatusOr<TupleElementOfImplCorpusTypeVariantList>>::ok(elem) {
                if list::size(val) >= ContainerOfImplBaseSubType::min_size(this as *const ContainerOfImplBaseSubType) {
                    StatusOr::construct_from_value_2::<
                        list<
                            TupleElementOfImplCorpusTypeVariantList,
                            allocator<TupleElementOfImplCorpusTypeVariantList>,
                        >,
                        _,
                    >(ret, val);
                    return;
                }
                {
                    rt::temp!(t, Status);
                    <StatusOr<TupleElementOfImplCorpusTypeVariantList>>::status_move(t.p(), elem);
                    StatusOr::construct_from_status(ret, t.live());
                }
                return;
            }
            list::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::insert(
                val,
                __list_const_iterator::from___list_iterator(list::end_mut(val)),
                OperatorBase::deref_move(elem as *mut OperatorBase<TupleElementOfImplCorpusTypeVariantList>),
            );
        }
        StatusOr::construct_from_value_2::<
            list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
            _,
        >(ret, val);
    }
}

impl SequenceContainerOfImplBaseI8CharTraits {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ContainerOfImplBaseI8CharTraits::construct(this as *mut ContainerOfImplBaseI8CharTraits);
    }
}

impl SequenceContainerOfImplI8ArbitraryImpl {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SequenceContainerOfImplBaseI8CharTraits::construct(this as *mut SequenceContainerOfImplBaseI8CharTraits);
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
