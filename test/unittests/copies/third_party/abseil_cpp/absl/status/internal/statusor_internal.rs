// Copyright 2020 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/abseil-cpp/absl/status/internal/statusor_internal.h

use crate::lib::list::ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator;
use crate::lib::optional::OptionalStringBasicString;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{
    TupleBoolElementOfImplCorpusType, TupleCopyableAnyCopyableAnyTupleCopyableAny,
    TupleCopyableAnyElementOfImplCorpusType_2, TupleCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeCopyableAny_2, TupleElementOfImplCorpusTypeListU8, TupleI32U8U8, TupleI32U8U8Allocator,
    tuple, tuple_2,
};
use crate::lib::utility::in_place_t;
use crate::lib::variant::VariantTupleListTupleVariantTupleListTuple;
use crate::lib::vector::VectorStringAllocator;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::statusor::StatusOrList;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::{
    OperatorBase, StatusOrData, StatusOrDataElementOfImplCorpusTypeTupleCopyableAny, StatusOrDataStringView,
    StatusOrData_2,
};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::statusor::{StatusOr, StatusOrBool, throw_bad_status_or_access};
use crate::third_party::fuzztest::src::common::crashing_input_filename::InputFileComponents;
use crate::third_party::fuzztest::src::common::remote_file::RemoteFile;
use crate::third_party::fuzztest::src::common::remote_file_oss::LocalRemoteFile;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;

/// Construct an instance of T in `p` through placement new, passing Args... to
/// the constructor.
/// This abstraction is here mostly for the gcc performance fix.
pub unsafe fn placement_new(p: *mut rt::c_void, __v: *mut basic_string<i8>) {
    OptionalStringBasicString::construct_from_v(p as *mut OptionalStringBasicString, __v);
}

impl StatusOrData<*mut RemoteFile> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, other: *mut StatusOrData<*mut LocalRemoteFile>) {
        if StatusOrData::<*mut LocalRemoteFile>::ok(other) {
            Self::make_value(this, *StatusOrData::<*mut LocalRemoteFile>::maybe_move_data(other));
            Self::make_status(this);
        } else {
            Self::make_status_status(this, &raw mut (*other).status);
        }
    }

    /// Construct the value (ie. data) through placement new with the passed
    /// argument.
    #[inline]
    pub unsafe fn make_value(this: *mut Self, arg: *mut LocalRemoteFile) {
        statusor_internal::placement_new::<*mut RemoteFile>((*this).dummy() as *mut rt::c_void, arg as *mut RemoteFile);
    }
}

impl StatusOrData<OptionalStringBasicString> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, other: *mut StatusOrData<basic_string<i8>>) {
        if StatusOrData::<basic_string<i8>>::ok(other) {
            Self::make_value(this, StatusOrData::<basic_string<i8>>::maybe_move_data(other));
            Self::make_status(this);
        } else {
            Self::make_status_status(this, &raw mut (*other).status);
        }
    }

    #[inline]
    pub unsafe fn make_value(this: *mut Self, arg: *mut basic_string<i8>) {
        placement_new((*this).dummy() as *mut rt::c_void, arg);
    }
}

impl StatusOrData<CopyableAny> {
    #[inline]
    pub unsafe fn construct_in_place_t_copyable_any(this: *mut Self, p1: in_place_t, args: *mut CopyableAny) {
        (*this).data = CopyableAny::new_copy(args);
        Self::make_status(this);
    }
}

impl StatusOrDataStringView {
    #[inline]
    pub unsafe fn construct_in_place_t_i8(this: *mut Self, p1: in_place_t, args: *const [i8; 12]) {
        (*this).data = basic_string_view::<i8, CharTraitsI8>::from_s(args as *const i8);
        Self::make_status(this);
    }

    #[inline]
    pub unsafe fn value_or_impl(
        this: *const Self,
        default_value: *const [i8; 16],
    ) -> basic_string_view<i8, CharTraitsI8> {
        if Self::ok(this) {
            return (*this).data;
        }
        basic_string_view::<i8, CharTraitsI8>::from_s(default_value as *const i8)
    }
}

impl StatusOrData<TupleCopyableAnyElementOfImplCorpusType_2> {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
            TupleCopyableAnyElementOfImplCorpusType_2::destroy_2(&raw mut (*this).data);
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }
}

impl StatusOrDataElementOfImplCorpusTypeTupleCopyableAny {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
            tuple_2::<ElementOfImplCorpusType, CopyableAny>::destroy_2(&raw mut (*this).data);
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }
}

impl StatusOrData<TupleElementOfImplCorpusTypeCopyableAny_2> {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
            TupleElementOfImplCorpusTypeCopyableAny_2::destroy_3(&raw mut (*this).data);
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }
}

impl StatusOrData<TupleCopyableAnyTupleCopyableAny> {
    #[inline]
    pub unsafe fn destroy_copyable_any_tuple(this: *mut Self) {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
            TupleCopyableAnyTupleCopyableAny::destroy_4(&raw mut (*this).data);
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }
}

impl StatusOrData<TupleI32U8U8> {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
            TupleI32U8U8::destroy_5(&raw mut (*this).data);
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }
}

impl StatusOrData<TupleI32U8U8Allocator> {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
            TupleI32U8U8Allocator::destroy_4(&raw mut (*this).data);
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }
}

impl StatusOrData<TupleElementOfImplCorpusTypeListU8> {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type_list(this: *mut Self) {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
            TupleElementOfImplCorpusTypeListU8::destroy_u8_tuple_list_tuple_list(&raw mut (*this).data);
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }
}

impl StatusOrData<tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>> {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type_tuple_variant_tuple_variant_tuple(this: *mut Self) {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
            tuple::<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>::destroy_element_of_impl_corpus_type(&raw mut (*this).data);
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }
}

impl StatusOrData<TupleCopyableAnyCopyableAnyTupleCopyableAny> {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
            TupleCopyableAnyCopyableAnyTupleCopyableAny::destroy_6(&raw mut (*this).data);
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }
}

impl StatusOrData<tuple<TupleElementOfImplCorpusTypeListU8>> {
    #[inline]
    pub unsafe fn destroy_u8(this: *mut Self) {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
            tuple::<TupleElementOfImplCorpusTypeListU8>::destroy_u8_tuple_list_tuple_list_tuple(&raw mut (*this).data);
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }
}

impl StatusOrData<TupleBoolElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn destroy_bool(this: *mut Self) {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
            TupleBoolElementOfImplCorpusType::destroy_6(&raw mut (*this).data);
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }
}

impl StatusOrData<VectorStringAllocator> {
    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
            VectorStringAllocator::destroy_2(&raw mut (*this).data);
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }
}

impl OperatorBase<basic_string<i8>> {
    #[inline]
    pub unsafe fn self_(this: *const Self) -> *const StatusOr<basic_string<i8>> {
        this as *const StatusOr<basic_string<i8>>
    }

    #[inline]
    pub unsafe fn deref(this: *const Self) -> *const basic_string<i8> {
        StatusOrData::<basic_string<i8>>::ensure_ok(Self::self_(this) as *const StatusOrData<basic_string<i8>>);
        &raw const (*Self::self_(this)).base.data
    }

    #[inline]
    pub unsafe fn arrow(this: *const Self) -> *const basic_string<i8> { Self::deref(this) }
}

impl OperatorBase<bool> {
    #[inline]
    pub unsafe fn deref_mut_bool(this: *mut Self) -> *mut bool {
        StatusOrData_2::<bool>::ensure_ok(Self::self_mut::<StatusOrBool>(this) as *const StatusOrData_2<bool>);
        (*Self::self_mut::<StatusOrBool>(this)).base.data()
    }
}

impl OperatorBase<VariantTupleListTupleVariantTupleListTuple> {
    #[inline]
    pub unsafe fn deref_mut_list(this: *mut Self) -> *mut VariantTupleListTupleVariantTupleListTuple {
        StatusOrData::<VariantTupleListTupleVariantTupleListTuple>::ensure_ok(
            Self::self_mut::<StatusOrList>(this) as *const StatusOrData<VariantTupleListTupleVariantTupleListTuple>
        );
        &raw mut (*Self::self_mut::<StatusOrList>(this)).base.data
    }

    #[inline]
    pub unsafe fn value_list(this: *mut Self) -> *mut VariantTupleListTupleVariantTupleListTuple {
        if !StatusOrList::ok(Self::self_mut::<StatusOrList>(this)) {
            throw_bad_status_or_access(
                &mut rt::scoped(Status::new_move(&raw mut (*Self::self_mut::<StatusOrList>(this)).base.status)).0,
            );
        }
        &raw mut (*Self::self_mut::<StatusOrList>(this)).base.data
    }
}

impl OperatorBase<InputFileComponents> {
    #[inline]
    pub unsafe fn arrow_mut(this: *mut Self) -> *mut InputFileComponents { Self::deref_mut(this) }
}
