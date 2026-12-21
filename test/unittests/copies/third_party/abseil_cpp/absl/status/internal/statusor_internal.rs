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

use crate::lib::memory::allocator;
use crate::lib::optional::OptionalStringBasicString;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleTuple, TupleU8ListU8,
};
use crate::lib::utility::in_place_t;
use crate::lib::variant::VariantElementOfImplCorpusType;
use crate::lib::vector::vector;
use crate::test_::unittests::copies::lib::tuple::{
    TupleCopyableAny, TupleCopyableAnyCopyableAny, TupleElementOfImplCorpusTypeCopyableAny, TupleI32VectorI32,
    TupleStringBasicStringCopyableAny, TupleStringBasicStringI8, TupleStringBasicStringString, TupleU8Tuple,
    TupleVariant,
};
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::{
    OperatorBase, StatusOrData, StatusOrData_2, placement_new,
};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::common::crashing_input_filename::InputFileComponents;
use crate::third_party::fuzztest::src::common::remote_file::RemoteFile;
use crate::third_party::fuzztest::src::common::remote_file_oss::LocalRemoteFile;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::Configuration;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use rt::{Place as _, Ptr, Text as _};

impl StatusOrData<Ptr<RemoteFile>> {
    #[inline]
    pub unsafe fn construct(&self, other: Ptr<StatusOrData<Ptr<LocalRemoteFile>>>) {
        if other.ok() {
            self.make_value(*other.maybe_move_data());
            self.make_status();
        } else {
            self.make_status_status(other.status.p());
        }
    }

    /// Construct the value (ie. data) through placement new with the passed
    /// argument.
    #[inline]
    pub unsafe fn make_value(&self, arg: Ptr<LocalRemoteFile>) {
        placement_new::<Ptr<RemoteFile>>(self.dummy().cast(), arg.cast());
    }
}

impl StatusOrData<OptionalStringBasicString> {
    #[inline]
    pub unsafe fn construct(&self, other: Ptr<StatusOrData<string>>) {
        if other.ok() {
            self.make_value(other.maybe_move_data());
            self.make_status();
        } else {
            self.make_status_status(other.status.p());
        }
    }

    #[inline]
    pub unsafe fn destroy_string_optional(&self) {
        if self.ok() {
            self.status.destroy();
            self.data.destroy();
        } else {
            self.status.destroy();
        }
    }

    #[inline]
    pub unsafe fn make_value(&self, arg: Ptr<string>) {
        placement_new(self.dummy().cast(), OptionalStringBasicString::from_value(arg));
    }
}

impl StatusOrData<Configuration> {
    #[inline]
    pub unsafe fn construct_in_place_t_configuration(&self, p1: in_place_t, args: Ptr<Configuration>) {
        self.data.construct_move(args);
        self.make_status();
    }
}

impl StatusOrData<CopyableAny> {
    #[inline]
    pub unsafe fn construct_in_place_t_copyable_any_ref(&self, p1: in_place_t, args: Ptr<CopyableAny>) {
        self.m().data = CopyableAny::new_copy(args);
        self.make_status();
    }

    #[inline]
    pub unsafe fn destroy_copyable_any(&self) {
        if self.ok() {
            self.status.destroy();
            self.data.destroy();
        } else {
            self.status.destroy();
        }
    }
}

impl StatusOrData<ASTNode> {
    #[inline]
    pub unsafe fn construct_in_place_t_ast_node(&self, p1: in_place_t, args: Ptr<ASTNode>) {
        self.data.construct_move(args);
        self.make_status();
    }

    #[inline]
    pub unsafe fn destroy_ast_node(&self) {
        if self.ok() {
            self.status.destroy();
            self.data.destroy();
        } else {
            self.status.destroy();
        }
    }
}

impl StatusOrData<string_view> {
    #[inline]
    pub unsafe fn construct_in_place_t_i8(&self, p1: in_place_t, args: Ptr<[i8; 12]>) {
        self.m().data = string_view::from_value(args.cast());
        self.make_status();
    }

    #[inline]
    pub unsafe fn value_or_impl(&self, default_value: Ptr<[i8; 16]>) -> string_view {
        if self.ok() {
            return self.data;
        }
        string_view::from_value(default_value.cast())
    }
}

impl StatusOrData<TupleCopyableAnyCopyableAny> {
    #[inline]
    pub unsafe fn construct_in_place_t_copyable_any_tuple(
        &self,
        p1: in_place_t,
        args: Ptr<TupleCopyableAnyCopyableAny>,
    ) {
        self.m().data = TupleCopyableAnyCopyableAny::new_move(args);
        self.make_status();
    }

    #[inline]
    pub unsafe fn destroy_copyable_any_tuple(&self) {
        if self.ok() {
            self.status.destroy();
            self.data.destroy();
        } else {
            self.status.destroy();
        }
    }
}

impl StatusOrData<TupleCopyableAny> {
    #[inline]
    pub unsafe fn construct_in_place_t_copyable_any_tuple(&self, p1: in_place_t, args: Ptr<TupleCopyableAny>) {
        self.m().data = TupleCopyableAny::new_move(args);
        self.make_status();
    }

    #[inline]
    pub unsafe fn destroy_copyable_any_tuple(&self) {
        if self.ok() {
            self.status.destroy();
            self.data.destroy();
        } else {
            self.status.destroy();
        }
    }
}

impl StatusOrData<TupleElementOfImplCorpusTypeCopyableAny> {
    #[inline]
    pub unsafe fn construct_in_place_t_element_of_impl_corpus_type(
        &self,
        p1: in_place_t,
        args: Ptr<TupleElementOfImplCorpusTypeCopyableAny>,
    ) {
        self.m().data = TupleElementOfImplCorpusTypeCopyableAny::new_move(args);
        self.make_status();
    }

    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(&self) {
        if self.ok() {
            self.status.destroy();
            self.data.destroy();
        } else {
            self.status.destroy();
        }
    }
}

impl StatusOrData<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny> {
    #[inline]
    pub unsafe fn construct_in_place_t_element_of_impl_corpus_type(
        &self,
        p1: in_place_t,
        args: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
    ) {
        self.m().data = TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny::new_move(args);
        self.make_status();
    }

    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(&self) {
        if self.ok() {
            self.status.destroy();
            self.data.destroy();
        } else {
            self.status.destroy();
        }
    }
}

impl StatusOrData<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2> {
    #[inline]
    pub unsafe fn construct_in_place_t_element_of_impl_corpus_type(
        &self,
        p1: in_place_t,
        args: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
    ) {
        self.data.construct_move(args);
        self.make_status();
    }

    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(&self) {
        if self.ok() {
            self.status.destroy();
            self.data.destroy();
        } else {
            self.status.destroy();
        }
    }
}

impl StatusOrData<TupleVariant> {
    #[inline]
    pub unsafe fn construct_in_place_t_tuple(&self, p1: in_place_t, args: Ptr<TupleVariant>) {
        self.data.construct_move(args);
        self.make_status();
    }

    #[inline]
    pub unsafe fn destroy_tuple(&self) {
        if self.ok() {
            self.status.destroy();
            self.data.destroy();
        } else {
            self.status.destroy();
        }
    }
}

impl StatusOrData<TupleU8ListU8> {
    #[inline]
    pub unsafe fn construct_in_place_t_u8(&self, p1: in_place_t, args: Ptr<TupleU8ListU8>) {
        self.data.construct_move(args);
        self.make_status();
    }

    #[inline]
    pub unsafe fn destroy_u8(&self) {
        if self.ok() {
            self.status.destroy();
            self.data.destroy();
        } else {
            self.status.destroy();
        }
    }
}

impl StatusOrData<TupleStringBasicStringCopyableAny> {
    #[inline]
    pub unsafe fn construct_in_place_t_string(&self, p1: in_place_t, args: Ptr<TupleStringBasicStringCopyableAny>) {
        self.m().data = TupleStringBasicStringCopyableAny::new_move(args);
        self.make_status();
    }

    #[inline]
    pub unsafe fn destroy_string_tuple(&self) {
        if self.ok() {
            self.status.destroy();
            self.data.destroy();
        } else {
            self.status.destroy();
        }
    }
}

impl StatusOrData<TupleStringBasicStringString> {
    #[inline]
    pub unsafe fn construct_in_place_t_string(&self, p1: in_place_t, args: Ptr<TupleStringBasicStringString>) {
        self.m().data = TupleStringBasicStringString::new_move(args);
        self.make_status();
    }

    #[inline]
    pub unsafe fn destroy_string_tuple(&self) {
        if self.ok() {
            self.status.destroy();
            self.data.destroy();
        } else {
            self.status.destroy();
        }
    }
}

impl StatusOrData<TupleStringBasicStringI8> {
    #[inline]
    pub unsafe fn construct_in_place_t_string(&self, p1: in_place_t, args: Ptr<TupleStringBasicStringI8>) {
        self.m().data = TupleStringBasicStringI8::new_move(args);
        self.make_status();
    }

    #[inline]
    pub unsafe fn destroy_string_tuple(&self) {
        if self.ok() {
            self.status.destroy();
            self.data.destroy();
        } else {
            self.status.destroy();
        }
    }
}

impl StatusOrData<TupleTuple<TupleCopyableAny>> {
    #[inline]
    pub unsafe fn construct_in_place_t_copyable_any_tuple_tuple(
        &self,
        p1: in_place_t,
        args: Ptr<TupleTuple<TupleCopyableAny>>,
    ) {
        self.m().data = TupleTuple::<TupleCopyableAny>::new_move(args);
        self.make_status();
    }

    #[inline]
    pub unsafe fn destroy_copyable_any_tuple_tuple(&self) {
        if self.ok() {
            self.status.destroy();
            self.data.destroy();
        } else {
            self.status.destroy();
        }
    }
}

impl StatusOrData<TupleU8Tuple> {
    #[inline]
    pub unsafe fn construct_in_place_t_u8_list(&self, p1: in_place_t, args: Ptr<TupleU8Tuple>) {
        self.data.construct_move(args);
        self.make_status();
    }

    #[inline]
    pub unsafe fn destroy_u8_list(&self) {
        if self.ok() {
            self.status.destroy();
            self.data.destroy();
        } else {
            self.status.destroy();
        }
    }
}

impl StatusOrData<TupleI32VectorI32> {
    #[inline]
    pub unsafe fn construct_in_place_t_i32(&self, p1: in_place_t, args: Ptr<TupleI32VectorI32>) {
        self.m().data = TupleI32VectorI32::new_move(args);
        self.make_status();
    }

    #[inline]
    pub unsafe fn destroy_i32(&self) {
        if self.ok() {
            self.status.destroy();
            self.data.destroy();
        } else {
            self.status.destroy();
        }
    }
}

impl StatusOrData<VariantElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn construct_in_place_t_element_of_impl_corpus_type_variant(
        &self,
        p1: in_place_t,
        args: Ptr<VariantElementOfImplCorpusType>,
    ) {
        self.data.construct_move(args);
        self.make_status();
    }

    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type_variant(&self) {
        if self.ok() {
            self.status.destroy();
            self.data.destroy();
        } else {
            self.status.destroy();
        }
    }
}

impl StatusOrData_2<bool> {
    #[inline]
    pub unsafe fn construct_from_status(&self, v: Ptr<Status>) {
        self.m().status = Status::new_move(v);
        self.ensure_not_ok();
    }
}

impl StatusOrData<InputFileComponents> {
    #[inline]
    pub unsafe fn destroy_input_file_components(&self) {
        if self.ok() {
            self.status.destroy();
            self.data.destroy();
        } else {
            self.status.destroy();
        }
    }
}

impl StatusOrData<string> {
    #[inline]
    pub unsafe fn destroy_string_basic_string(&self) {
        if self.ok() {
            self.status.destroy();
            self.data.destroy();
        } else {
            self.status.destroy();
        }
    }
}

impl StatusOrData<vector<string, allocator<string>>> {
    #[inline]
    pub unsafe fn destroy_string_vector(&self) {
        if self.ok() {
            self.status.destroy();
            self.data.destroy_2();
        } else {
            self.status.destroy();
        }
    }
}

impl OperatorBase<string> {
    #[inline]
    pub unsafe fn self_(&self) -> Ptr<StatusOr<string>> { self.p().cast() }

    #[inline]
    pub unsafe fn deref(&self) -> Ptr<string> {
        self.self_().ensure_ok();
        self.self_().data.p()
    }

    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<string> { self.deref() }
}

impl OperatorBase<bool> {
    #[inline]
    pub unsafe fn deref_mut_bool(&self) -> Ptr<bool> {
        self.self_mut::<StatusOrData_2<bool>>().ensure_ok();
        self.self_mut::<StatusOrData_2<bool>>().data()
    }
}

impl OperatorBase<InputFileComponents> {
    #[inline]
    pub unsafe fn arrow_mut(&self) -> Ptr<InputFileComponents> { self.deref_mut() }
}

rt::leads!(OperatorBase<string> => string, |this| this.arrow());
