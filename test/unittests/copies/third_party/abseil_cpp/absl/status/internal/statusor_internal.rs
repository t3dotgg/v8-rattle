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

use crate::lib::list::list;
use crate::lib::memory::allocator;
use crate::lib::optional::OptionalStringBasicString;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleCopyableAnyTupleCopyableAny, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeVariantList, TupleI32I32U8, TupleI32I32U8Allocator, TupleList, TupleU8ListTupleU8,
    tuple, tuple_4,
};
use crate::lib::utility::in_place_t;
use crate::lib::vector::vector;
use crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariantVariant;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::{
    OperatorBase, StatusOrData, StatusOrDataCopyableAnyTuple, StatusOrDataElementOfImplCorpusTypeTupleCopyableAny,
    StatusOrDataTuple, StatusOrData_2, placement_new,
};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::common::crashing_input_filename::InputFileComponents;
use crate::third_party::fuzztest::src::common::remote_file::RemoteFile;
use crate::third_party::fuzztest::src::common::remote_file_oss::LocalRemoteFile;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;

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
        placement_new::<*mut RemoteFile>((*this).dummy() as *mut rt::c_void, arg as *mut RemoteFile);
    }
}

impl StatusOrData<OptionalStringBasicString> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, other: *mut StatusOrData<string>) {
        if StatusOrData::<string>::ok(other) {
            Self::make_value(this, StatusOrData::<string>::maybe_move_data(other));
            Self::make_status(this);
        } else {
            Self::make_status_status(this, &raw mut (*other).status);
        }
    }

    #[inline]
    pub unsafe fn make_value(this: *mut Self, arg: *mut string) {
        placement_new::<OptionalStringBasicString>(
            (*this).dummy() as *mut rt::c_void,
            OptionalStringBasicString::from_v(arg),
        );
    }
}

impl StatusOrData<CopyableAny> {
    #[inline]
    pub unsafe fn construct_in_place_t_in_place_t(this: *mut Self, p1: in_place_t, args: *mut CopyableAny) {
        (*this).data = CopyableAny::new_copy(args);
        Self::make_status(this);
    }
}

impl StatusOrData<string_view> {
    #[inline]
    pub unsafe fn construct_in_place_t_i8(this: *mut Self, p1: in_place_t, args: *const [i8; 12]) {
        (*this).data = string_view::from_s(args as *const i8);
        Self::make_status(this);
    }

    #[inline]
    pub unsafe fn value_or_impl(this: *const Self, default_value: *const [i8; 16]) -> string_view {
        if Self::ok(this) {
            return (*this).data;
        }
        string_view::from_s(default_value as *const i8)
    }
}

impl StatusOrDataCopyableAnyTuple {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
            tuple_4::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>::destroy(&raw mut (*this).data);
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }
}

impl StatusOrData<tuple<CopyableAny, CopyableAny, CopyableAny>> {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
            tuple::<CopyableAny, CopyableAny, CopyableAny>::destroy(&raw mut (*this).data);
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }
}

impl StatusOrData<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>> {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
            tuple::<ElementOfImplCorpusType, CopyableAny, CopyableAny>::destroy_3(&raw mut (*this).data);
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }
}

impl StatusOrDataElementOfImplCorpusTypeTupleCopyableAny {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
            tuple_4::<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>::destroy_2(
                &raw mut (*this).data,
            );
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }
}

impl StatusOrData<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny> {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny::destroy_copyable_any_tuple(&raw mut (*this).data);
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }
}

impl StatusOrData<TupleI32I32U8Allocator> {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
            TupleI32I32U8Allocator::destroy_3(&raw mut (*this).data);
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }
}

impl StatusOrData<TupleI32I32U8> {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
            TupleI32I32U8::destroy_4(&raw mut (*this).data);
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }
}

impl StatusOrData<TupleU8ListTupleU8> {
    #[inline]
    pub unsafe fn destroy_u8(this: *mut Self) {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
            TupleU8ListTupleU8::destroy_element_of_impl_corpus_type(&raw mut (*this).data);
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }
}

impl StatusOrDataTuple {
    #[inline]
    pub unsafe fn destroy_tuple_variant(this: *mut Self) {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
            TupleList::<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >::destroy_element_of_impl_corpus_type(&raw mut (*this).data);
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
            TupleCopyableAnyTupleCopyableAny::destroy_copyable_any(&raw mut (*this).data);
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }
}

impl StatusOrData<TupleElementOfImplCorpusTypeVariantList> {
    #[inline]
    pub unsafe fn destroy_tuple_list(this: *mut Self) {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
            TupleElementOfImplCorpusTypeVariantList::destroy_5(&raw mut (*this).data);
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }
}

impl StatusOrData<vector<string, allocator<string>>> {
    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) {
        if Self::ok(this) {
            Status::destroy(&raw mut (*this).status);
            vector::<string, allocator<string>>::destroy_2(&raw mut (*this).data);
        } else {
            Status::destroy(&raw mut (*this).status);
        }
    }
}

impl OperatorBase<string> {
    #[inline]
    pub unsafe fn self_(this: *const Self) -> *const StatusOr<string> { this as *const StatusOr<string> }

    #[inline]
    pub unsafe fn deref(this: *const Self) -> *const string {
        StatusOrData::<string>::ensure_ok(Self::self_(this) as *const StatusOrData<string>);
        &raw const (*Self::self_(this)).base.data
    }

    #[inline]
    pub unsafe fn arrow(this: *const Self) -> *const string { Self::deref(this) }
}

impl OperatorBase<bool> {
    #[inline]
    pub unsafe fn deref_mut_bool(this: *mut Self) -> *mut bool {
        StatusOrData_2::<bool>::ensure_ok(Self::self_mut::<StatusOrData_2<bool>>(this) as *const StatusOrData_2<bool>);
        (*Self::self_mut::<StatusOrData_2<bool>>(this)).base.data()
    }
}

impl OperatorBase<InputFileComponents> {
    #[inline]
    pub unsafe fn arrow_mut(this: *mut Self) -> *mut InputFileComponents { Self::deref_mut(this) }
}
