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
// -----------------------------------------------------------------------------
// File: statusor.h
// -----------------------------------------------------------------------------
//
// An `absl::StatusOr<T>` represents a union of an `absl::Status` object
// and an object of type `T`. The `absl::StatusOr<T>` will either contain an
// object of type `T` (indicating a successful operation), or an error (of type
// `absl::Status`) explaining why such a value is not present.
//
// In general, check the success of an operation returning an
// `absl::StatusOr<T>` like you would an `absl::Status` by using the `ok()`
// member function.
//
// Example:
//
//   StatusOr<Foo> result = Calculation();
//   if (result.ok()) {
//     result->DoSomethingCool();
//   } else {
//     LOG(ERROR) << result.status();
//   }
//
// From third_party/abseil-cpp/absl/status/statusor.h

use crate::lib::__optional::nullopt_t::nullopt_t;
use crate::lib::__optional::optional::optional_string;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::in_place::{in_place, in_place_t};
use crate::lib::__vector::vector::{__Cr_vector_Edge_d92ad, vector_JsType, vector_i32, vector_string, vector_u16};
use crate::lib::list::{
    list_6dd3, list_98dd, list_CopyableAny, list_ElementOfImplCorpusType, list_c7b7, list_c801, list_db77, list_ff33,
    list_i32, list_tuple_ElementOfImplCorpusType_u8, list_tuple_i8, list_tuple_string_CopyableAny,
    list_tuple_u8_ElementOfImplCorpusType,
};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::time::time::Duration;
use crate::lib::tuple::{
    __Cr_tuple_39ed7, tuple_1705, tuple_225c, tuple_292b, tuple_4b37, tuple_59c5, tuple_5abf, tuple_5bd2, tuple_7018,
    tuple_7caf, tuple_8356, tuple_8723, tuple_ASTNode_CopyableAny_CopyableAny, tuple_CopyableAny_7dda,
    tuple_CopyableAny_CopyableAny, tuple_CopyableAny_aefe, tuple_ElementOfImplCorpusType_u8, tuple_array_i32_4,
    tuple_b38f, tuple_c20e, tuple_cefd, tuple_d73d, tuple_f893, tuple_fff1, tuple_i32_i32_tuple_i32,
    tuple_i32_i32_vector_u8, tuple_i32_i32_vector_u8_bool, tuple_list_i32_list_i32, tuple_string_CopyableAny,
    tuple_string_string, tuple_u8_ElementOfImplCorpusType, tuple_vector_i32_i32,
};
use crate::lib::variant::{
    variant_00fe, variant_37e9, variant_CopyableAny_dc04, variant_CopyableAny_f486,
    variant_ElementOfImplCorpusType_i32, variant_ElementOfImplCorpusType_u32, variant_ExitCodeT_SignalT, variant_d3fa,
    variant_e1d0, variant_ede0, variant_i8_ElementOfImplCorpusType,
};
use crate::test_::unittests::copies::lib::list::list_24c3;
use crate::test_::unittests::copies::lib::variant::{variant_09ab, variant_1f78};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::internal::statusor_internal::StatusOrData_u8;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::{
    StatusOrData_string_view, StatusOrData_tuple_string, StatusOrData_tuple_tuple_CopyableAny,
    internal_statusor_StatusOrData_af54d, internal_statusor_StatusOrData_c3f43,
};
use crate::third_party::abseil_cpp::absl::status::status::{OkStatus, Status};
use crate::third_party::abseil_cpp::absl::status::statusor::{
    StatusOr, StatusOr_5edc, StatusOr_array_i32_4, StatusOr_array_u8_16, StatusOr_bool, StatusOr_i8,
    StatusOr_string_view, StatusOr_tuple_bool, StatusOr_tuple_i8, StatusOr_tuple_string,
    StatusOr_tuple_tuple_CopyableAny,
};
use crate::third_party::fuzztest::src::common::crashing_input_filename::InputFileComponents;
use crate::third_party::fuzztest::src::common::remote_file::RemoteFile;
use crate::third_party::fuzztest::src::common::remote_file_oss::LocalRemoteFile;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::Configuration;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;

/// absl::StatusOr<T>
///
/// The `absl::StatusOr<T>` class template is a union of an `absl::Status` object
/// and an object of type `T`. The `absl::StatusOr<T>` models an object that is
/// either a usable object, or an error (of type `absl::Status`) explaining why
/// such an object is not present. An `absl::StatusOr<T>` is typically the return
/// value of a function which may fail.
///
/// An `absl::StatusOr<T>` can never hold an "OK" status (an
/// `absl::StatusCode::kOk` value); instead, the presence of an object of type
/// `T` indicates success. Instead of checking for a `kOk` value, use the
/// `absl::StatusOr<T>::ok()` member function. (It is for this reason, and code
/// readability, that using the `ok()` function is preferred for `absl::Status`
/// as well.)
///
/// Example:
///
///   StatusOr<Foo> result = DoBigCalculationThatCouldFail();
///   if (result.ok()) {
///     result->DoSomethingCool();
///   } else {
///     LOG(ERROR) << result.status();
///   }
///
/// Accessing the object held by an `absl::StatusOr<T>` should be performed via
/// `operator*` or `operator->`, after a call to `ok()` confirms that the
/// `absl::StatusOr<T>` holds an object of type `T`:
///
/// Example:
///
///   absl::StatusOr<int> i = GetCount();
///   if (i.ok()) {
///     updated_total += *i;
///   }
///
/// NOTE: using `absl::StatusOr<T>::value()` when no valid value is present will
/// throw an exception if exceptions are enabled or terminate the process when
/// exceptions are not enabled.
///
/// Example:
///
///   StatusOr<Foo> result = DoBigCalculationThatCouldFail();
///   const Foo& foo = result.value();    // Crash/exception if no value present
///   foo.DoSomethingCool();
///
/// A `absl::StatusOr<T*>` can be constructed from a null pointer like any other
/// pointer value, and the result will be that `ok()` returns `true` and
/// `value()` returns `nullptr`. Checking the value of pointer in an
/// `absl::StatusOr<T*>` generally requires a bit more care, to ensure both that
/// a value is present and that value is not null:
///
///  StatusOr<std::unique_ptr<Foo>> result = FooFactory::MakeNewFoo(arg);
///  if (!result.ok()) {
///    LOG(ERROR) << result.status();
///  } else if (*result == nullptr) {
///    LOG(ERROR) << "Unexpected null pointer";
///  } else {
///    (*result)->DoSomethingCool();
///  }
///
/// Example factory implementation returning StatusOr<T>:
///
///  StatusOr<Foo> FooFactory::MakeFoo(int arg) {
///    if (arg <= 0) {
///      return absl::Status(absl::StatusCode::kInvalidArgument,
///                          "Arg must be positive");
///    }
///    return Foo(arg);
///  }
impl rt::Destroy for StatusOr<Duration> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<Duration>) { <StatusOr<Duration>>::absl_dtor_4c959(this) }
}

impl rt::Destroy for StatusOr_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_bool) { StatusOr_bool::absl_dtor_bf963(this) }
}

impl rt::Destroy for StatusOr_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_i8) { StatusOr_i8::absl_dtor_bf963(this) }
}

impl rt::Destroy for StatusOr<f64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<f64>) { <StatusOr<f64>>::absl_dtor_4c959(this) }
}

impl rt::Destroy for StatusOr<*mut LocalRemoteFile> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<*mut LocalRemoteFile>) {
        <StatusOr<*mut LocalRemoteFile>>::absl_dtor_4c959(this)
    }
}

impl rt::Destroy for StatusOr<CopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<CopyableAny>) { <StatusOr<CopyableAny>>::absl_dtor_e28e7(this) }
}

impl StatusOr<CopyableAny> {
    #[inline]
    pub unsafe fn absl_dtor_e28e7(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<CopyableAny>::internal_statusor_dtor_21ba6(
            this as *mut internal_statusor_StatusOrData_c3f43<CopyableAny>,
        );
    }

    /// Constructs the inner value `T` in-place using the provided args, using the
    /// `T(U)` (direct-initialization) constructor. This constructor is only valid
    /// if `T` can be constructed from a `U`. Can accept move or copy constructors.
    ///
    /// This constructor is explicit if `U` is not convertible to `T`. To avoid
    /// ambiguity, this constructor is disabled if `U` is a `StatusOr<J>`, where
    /// `J` is convertible to `T`.
    #[inline]
    pub unsafe fn ctor_CopyableAny_ref_0(this: *mut Self, u: *mut CopyableAny) {
        Self::ctor_CopyableAny_ref(this, in_place, u);
    }

    #[inline]
    pub unsafe fn ctor_CopyableAny_0(this: *mut Self, u: *mut CopyableAny) {
        Self::ctor_CopyableAny(this, in_place, u);
    }

    /// Constructs the inner value `T` in-place using the provided args, using the
    /// `T(args...)` constructor.
    pub unsafe fn ctor_CopyableAny_ref(this: *mut Self, p1: in_place_t, args: *mut CopyableAny) {
        internal_statusor_StatusOrData_c3f43::<CopyableAny>::ctor_CopyableAny_ref(
            this as *mut internal_statusor_StatusOrData_c3f43<CopyableAny>,
            in_place,
            args,
        );
    }

    pub unsafe fn ctor_CopyableAny(this: *mut Self, p1: in_place_t, args: *mut CopyableAny) {
        internal_statusor_StatusOrData_c3f43::<CopyableAny>::ctor_CopyableAny(
            this as *mut internal_statusor_StatusOrData_c3f43<CopyableAny>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<usize>) { <StatusOr<usize>>::absl_dtor_4c959(this) }
}

impl rt::Destroy for StatusOr<InputFileComponents> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<InputFileComponents>) {
        <StatusOr<InputFileComponents>>::absl_dtor_8ec1e(this)
    }
}

impl StatusOr<InputFileComponents> {
    #[inline]
    pub unsafe fn absl_dtor_8ec1e(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<InputFileComponents>::internal_statusor_dtor_fd0b6(
            this as *mut internal_statusor_StatusOrData_c3f43<InputFileComponents>,
        );
    }

    #[inline]
    pub unsafe fn ctor_InputFileComponents_0(this: *mut Self, u: *mut InputFileComponents) {
        Self::ctor_InputFileComponents(this, in_place, u);
    }

    pub unsafe fn ctor_InputFileComponents(this: *mut Self, p1: in_place_t, args: *mut InputFileComponents) {
        internal_statusor_StatusOrData_c3f43::<InputFileComponents>::ctor_InputFileComponents(
            this as *mut internal_statusor_StatusOrData_c3f43<InputFileComponents>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<*mut RemoteFile> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<*mut RemoteFile>) { <StatusOr<*mut RemoteFile>>::absl_dtor_4c959(this) }
}

impl rt::Destroy for StatusOr<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<i32>) { <StatusOr<i32>>::absl_dtor_4c959(this) }
}

impl rt::Destroy for StatusOr<ASTNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<ASTNode>) { <StatusOr<ASTNode>>::absl_dtor_94b85(this) }
}

impl StatusOr<ASTNode> {
    #[inline]
    pub unsafe fn absl_dtor_94b85(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<ASTNode>::internal_statusor_dtor_5aeaa(
            this as *mut internal_statusor_StatusOrData_c3f43<ASTNode>,
        );
    }

    #[inline]
    pub unsafe fn ctor_ASTNode_0(this: *mut Self, u: *mut ASTNode) { Self::ctor_ASTNode(this, in_place, u); }

    pub unsafe fn ctor_ASTNode(this: *mut Self, p1: in_place_t, args: *mut ASTNode) {
        internal_statusor_StatusOrData_c3f43::<ASTNode>::ctor_ASTNode(
            this as *mut internal_statusor_StatusOrData_c3f43<ASTNode>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr_array_i32_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_array_i32_4) { StatusOr_array_i32_4::absl_dtor_4c959(this) }
}

impl rt::Destroy for StatusOr_array_u8_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_array_u8_16) { StatusOr_array_u8_16::absl_dtor_4c959(this) }
}

impl rt::Destroy for StatusOr<list_CopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<list_CopyableAny>) { <StatusOr<list_CopyableAny>>::absl_dtor_dd4cb(this) }
}

impl StatusOr<list_CopyableAny> {
    #[inline]
    pub unsafe fn absl_dtor_dd4cb(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<list_CopyableAny>::internal_statusor_dtor_57b9a(
            this as *mut internal_statusor_StatusOrData_c3f43<list_CopyableAny>,
        );
    }
}

impl rt::Destroy for StatusOr<list_ElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<list_ElementOfImplCorpusType>) {
        <StatusOr<list_ElementOfImplCorpusType>>::absl_dtor_f481d(this)
    }
}

impl rt::Destroy for StatusOr<list_i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<list_i32>) { <StatusOr<list_i32>>::absl_dtor_f481d(this) }
}

impl rt::Destroy for StatusOr<list_tuple_i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<list_tuple_i8>) { <StatusOr<list_tuple_i8>>::absl_dtor_f481d(this) }
}

impl rt::Destroy for StatusOr<list_db77> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<list_db77>) { <StatusOr<list_db77>>::absl_dtor_f481d(this) }
}

impl rt::Destroy for StatusOr<list_tuple_ElementOfImplCorpusType_u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<list_tuple_ElementOfImplCorpusType_u8>) {
        <StatusOr<list_tuple_ElementOfImplCorpusType_u8>>::absl_dtor_f481d(this)
    }
}

impl rt::Destroy for StatusOr<list_6dd3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<list_6dd3>) { <StatusOr<list_6dd3>>::absl_dtor_30828(this) }
}

impl StatusOr<list_6dd3> {
    #[inline]
    pub unsafe fn absl_dtor_30828(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<list_6dd3>::internal_statusor_dtor_f129d(
            this as *mut internal_statusor_StatusOrData_c3f43<list_6dd3>,
        );
    }
}

impl rt::Destroy for StatusOr<list_tuple_string_CopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<list_tuple_string_CopyableAny>) {
        <StatusOr<list_tuple_string_CopyableAny>>::absl_dtor_d4d20(this)
    }
}

impl StatusOr<list_tuple_string_CopyableAny> {
    #[inline]
    pub unsafe fn absl_dtor_d4d20(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<list_tuple_string_CopyableAny>::internal_statusor_dtor_1885f(
            this as *mut internal_statusor_StatusOrData_c3f43<list_tuple_string_CopyableAny>,
        );
    }
}

impl rt::Destroy for StatusOr<list_ff33> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<list_ff33>) { <StatusOr<list_ff33>>::absl_dtor_f481d(this) }
}

impl rt::Destroy for StatusOr<list_98dd> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<list_98dd>) { <StatusOr<list_98dd>>::absl_dtor_f481d(this) }
}

impl rt::Destroy for StatusOr<list_c7b7> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<list_c7b7>) { <StatusOr<list_c7b7>>::absl_dtor_a89c8(this) }
}

impl StatusOr<list_c7b7> {
    #[inline]
    pub unsafe fn absl_dtor_a89c8(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<list_c7b7>::internal_statusor_dtor_b60b7(
            this as *mut internal_statusor_StatusOrData_c3f43<list_c7b7>,
        );
    }
}

impl rt::Destroy for StatusOr<list_c801> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<list_c801>) { <StatusOr<list_c801>>::absl_dtor_f481d(this) }
}

impl rt::Destroy for StatusOr<list_tuple_u8_ElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<list_tuple_u8_ElementOfImplCorpusType>) {
        <StatusOr<list_tuple_u8_ElementOfImplCorpusType>>::absl_dtor_f481d(this)
    }
}

impl rt::Destroy for StatusOr<list_24c3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<list_24c3>) { <StatusOr<list_24c3>>::absl_dtor_cd52a(this) }
}

impl StatusOr<list_24c3> {
    #[inline]
    pub unsafe fn absl_dtor_cd52a(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<list_24c3>::internal_statusor_dtor_b37f8(
            this as *mut internal_statusor_StatusOrData_c3f43<list_24c3>,
        );
    }

    #[inline]
    pub unsafe fn ctor_86da(this: *mut Self, u: *mut list_24c3) { Self::ctor_173b(this, in_place, u); }

    pub unsafe fn ctor_173b(this: *mut Self, p1: in_place_t, args: *mut list_24c3) {
        internal_statusor_StatusOrData_c3f43::<list_24c3>::ctor_d4af(
            this as *mut internal_statusor_StatusOrData_c3f43<list_24c3>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<optional_string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<optional_string>) { <StatusOr<optional_string>>::absl_dtor_fc310(this) }
}

impl StatusOr<optional_string> {
    #[inline]
    pub unsafe fn absl_dtor_fc310(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<optional_string>::internal_statusor_dtor_6812f(
            this as *mut internal_statusor_StatusOrData_c3f43<optional_string>,
        );
    }

    #[inline]
    pub unsafe fn ctor_string_0_StatusOr_string_ref(this: *mut Self, other: *mut StatusOr<basic_string<i8>>) {
        internal_statusor_StatusOrData_c3f43::<optional_string>::ctor_string(
            this as *mut internal_statusor_StatusOrData_c3f43<optional_string>,
            other as *mut internal_statusor_StatusOrData_c3f43<basic_string<i8>>,
        );
    }

    #[inline]
    pub unsafe fn ctor_nullopt_t_ref_0(this: *mut Self, u: nullopt_t) { Self::ctor_nullopt_t_ref(this, in_place, u); }

    pub unsafe fn ctor_nullopt_t_ref(this: *mut Self, p1: in_place_t, args: nullopt_t) {
        internal_statusor_StatusOrData_c3f43::<optional_string>::ctor_nullopt_t_ref(
            this as *mut internal_statusor_StatusOrData_c3f43<optional_string>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<basic_string<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<basic_string<i8>>) { <StatusOr<basic_string<i8>>>::absl_dtor_c7618(this) }
}

impl StatusOr<basic_string<i8>> {
    #[inline]
    pub unsafe fn absl_dtor_c7618(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<basic_string<i8>>::internal_statusor_dtor_85914(
            this as *mut internal_statusor_StatusOrData_c3f43<basic_string<i8>>,
        );
    }

    #[inline]
    pub unsafe fn ctor_string_0(this: *mut Self, u: *mut basic_string<i8>) { Self::ctor_string(this, in_place, u); }

    pub unsafe fn ctor_string(this: *mut Self, p1: in_place_t, args: *mut basic_string<i8>) {
        internal_statusor_StatusOrData_c3f43::<basic_string<i8>>::ctor_string_in_place_t(
            this as *mut internal_statusor_StatusOrData_c3f43<basic_string<i8>>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr_string_view {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_string_view) { StatusOr_string_view::absl_dtor_4c959(this) }
}

impl rt::Destroy for StatusOr_tuple_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_tuple_bool) { StatusOr_tuple_bool::absl_dtor_bf963(this) }
}

impl rt::Destroy for StatusOr_tuple_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_tuple_i8) { StatusOr_tuple_i8::absl_dtor_bf963(this) }
}

impl rt::Destroy for StatusOr<__Cr_tuple_39ed7<f64>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<__Cr_tuple_39ed7<f64>>) {
        <StatusOr<__Cr_tuple_39ed7<f64>>>::absl_dtor_4c959(this)
    }
}

impl rt::Destroy for StatusOr<tuple_CopyableAny_7dda> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_CopyableAny_7dda>) {
        <StatusOr<tuple_CopyableAny_7dda>>::absl_dtor_32695(this)
    }
}

impl StatusOr<tuple_CopyableAny_7dda> {
    #[inline]
    pub unsafe fn absl_dtor_32695(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<tuple_CopyableAny_7dda>::internal_statusor_dtor_d1ebf(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_CopyableAny_7dda>,
        );
    }

    #[inline]
    pub unsafe fn ctor_7d09(this: *mut Self, u: *mut tuple_CopyableAny_7dda) { Self::ctor_5225(this, in_place, u); }

    pub unsafe fn ctor_5225(this: *mut Self, p1: in_place_t, args: *mut tuple_CopyableAny_7dda) {
        internal_statusor_StatusOrData_c3f43::<tuple_CopyableAny_7dda>::ctor_dd30(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_CopyableAny_7dda>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<tuple_CopyableAny_aefe> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_CopyableAny_aefe>) {
        <StatusOr<tuple_CopyableAny_aefe>>::absl_dtor_45414(this)
    }
}

impl StatusOr<tuple_CopyableAny_aefe> {
    #[inline]
    pub unsafe fn absl_dtor_45414(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<tuple_CopyableAny_aefe>::internal_statusor_dtor_1b5ba(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_CopyableAny_aefe>,
        );
    }

    #[inline]
    pub unsafe fn ctor_16d2(this: *mut Self, u: *mut tuple_CopyableAny_aefe) { Self::ctor_f1c1(this, in_place, u); }

    pub unsafe fn ctor_f1c1(this: *mut Self, p1: in_place_t, args: *mut tuple_CopyableAny_aefe) {
        internal_statusor_StatusOrData_c3f43::<tuple_CopyableAny_aefe>::ctor_ed53(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_CopyableAny_aefe>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<tuple_CopyableAny_CopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_CopyableAny_CopyableAny>) {
        <StatusOr<tuple_CopyableAny_CopyableAny>>::absl_dtor_5e80e(this)
    }
}

impl StatusOr<tuple_CopyableAny_CopyableAny> {
    #[inline]
    pub unsafe fn absl_dtor_5e80e(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<tuple_CopyableAny_CopyableAny>::internal_statusor_dtor_888c5(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_CopyableAny_CopyableAny>,
        );
    }

    #[inline]
    pub unsafe fn ctor_tuple_CopyableAny_CopyableAny_0(this: *mut Self, u: *mut tuple_CopyableAny_CopyableAny) {
        Self::ctor_tuple_CopyableAny_CopyableAny(this, in_place, u);
    }

    pub unsafe fn ctor_tuple_CopyableAny_CopyableAny(
        this: *mut Self,
        p1: in_place_t,
        args: *mut tuple_CopyableAny_CopyableAny,
    ) {
        internal_statusor_StatusOrData_c3f43::<tuple_CopyableAny_CopyableAny>::ctor_tuple_CopyableAny_CopyableAny(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_CopyableAny_CopyableAny>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<__Cr_tuple_39ed7<CopyableAny>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<__Cr_tuple_39ed7<CopyableAny>>) {
        <StatusOr<__Cr_tuple_39ed7<CopyableAny>>>::absl_dtor_5c68d(this)
    }
}

impl StatusOr<__Cr_tuple_39ed7<CopyableAny>> {
    #[inline]
    pub unsafe fn absl_dtor_5c68d(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<__Cr_tuple_39ed7<CopyableAny>>::internal_statusor_dtor_69fea(
            this as *mut internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<CopyableAny>>,
        );
    }

    #[inline]
    pub unsafe fn ctor_tuple_CopyableAny_0(this: *mut Self, u: *mut __Cr_tuple_39ed7<CopyableAny>) {
        Self::ctor_tuple_CopyableAny(this, in_place, u);
    }

    pub unsafe fn ctor_tuple_CopyableAny(this: *mut Self, p1: in_place_t, args: *mut __Cr_tuple_39ed7<CopyableAny>) {
        internal_statusor_StatusOrData_c3f43::<__Cr_tuple_39ed7<CopyableAny>>::ctor_tuple_CopyableAny(
            this as *mut internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<CopyableAny>>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<tuple_b38f> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_b38f>) { <StatusOr<tuple_b38f>>::absl_dtor_9a96f(this) }
}

impl StatusOr<tuple_b38f> {
    #[inline]
    pub unsafe fn absl_dtor_9a96f(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<tuple_b38f>::internal_statusor_dtor_d947f(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_b38f>,
        );
    }

    #[inline]
    pub unsafe fn ctor_1cf8(this: *mut Self, u: *mut tuple_b38f) { Self::ctor_32a2(this, in_place, u); }

    pub unsafe fn ctor_32a2(this: *mut Self, p1: in_place_t, args: *mut tuple_b38f) {
        internal_statusor_StatusOrData_c3f43::<tuple_b38f>::ctor_7000(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_b38f>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<tuple_1705> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_1705>) { <StatusOr<tuple_1705>>::absl_dtor_e5988(this) }
}

impl StatusOr<tuple_1705> {
    #[inline]
    pub unsafe fn absl_dtor_e5988(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<tuple_1705>::internal_statusor_dtor_7e062(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_1705>,
        );
    }

    #[inline]
    pub unsafe fn ctor_3b4d(this: *mut Self, u: *mut tuple_1705) { Self::ctor_21b5(this, in_place, u); }

    pub unsafe fn ctor_21b5(this: *mut Self, p1: in_place_t, args: *mut tuple_1705) {
        internal_statusor_StatusOrData_c3f43::<tuple_1705>::ctor_fef9(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_1705>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<tuple_c20e> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_c20e>) { <StatusOr<tuple_c20e>>::absl_dtor_1026d(this) }
}

impl StatusOr<tuple_c20e> {
    #[inline]
    pub unsafe fn absl_dtor_1026d(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<tuple_c20e>::internal_statusor_dtor_733df(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_c20e>,
        );
    }

    #[inline]
    pub unsafe fn ctor_031a(this: *mut Self, u: *mut tuple_c20e) { Self::ctor_7faf(this, in_place, u); }

    pub unsafe fn ctor_7faf(this: *mut Self, p1: in_place_t, args: *mut tuple_c20e) {
        internal_statusor_StatusOrData_c3f43::<tuple_c20e>::ctor_389e(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_c20e>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<tuple_5abf> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_5abf>) { <StatusOr<tuple_5abf>>::absl_dtor_013e6(this) }
}

impl StatusOr<tuple_5abf> {
    #[inline]
    pub unsafe fn absl_dtor_013e6(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<tuple_5abf>::internal_statusor_dtor_5ec54(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_5abf>,
        );
    }

    #[inline]
    pub unsafe fn ctor_174e(this: *mut Self, u: *mut tuple_5abf) { Self::ctor_daea(this, in_place, u); }

    pub unsafe fn ctor_daea(this: *mut Self, p1: in_place_t, args: *mut tuple_5abf) {
        internal_statusor_StatusOrData_c3f43::<tuple_5abf>::ctor_ac5d(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_5abf>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<tuple_8723> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_8723>) { <StatusOr<tuple_8723>>::absl_dtor_d1036(this) }
}

impl StatusOr<tuple_8723> {
    #[inline]
    pub unsafe fn absl_dtor_d1036(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<tuple_8723>::internal_statusor_dtor_d6458(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_8723>,
        );
    }

    #[inline]
    pub unsafe fn ctor_e0b4(this: *mut Self, u: *mut tuple_8723) { Self::ctor_ebf8(this, in_place, u); }

    pub unsafe fn ctor_ebf8(this: *mut Self, p1: in_place_t, args: *mut tuple_8723) {
        internal_statusor_StatusOrData_c3f43::<tuple_8723>::ctor_0166(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_8723>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<tuple_59c5> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_59c5>) { <StatusOr<tuple_59c5>>::absl_dtor_4c959(this) }
}

impl rt::Destroy for StatusOr<tuple_cefd> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_cefd>) { <StatusOr<tuple_cefd>>::absl_dtor_4c959(this) }
}

impl rt::Destroy for StatusOr<tuple_225c> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_225c>) { <StatusOr<tuple_225c>>::absl_dtor_4c959(this) }
}

impl rt::Destroy for StatusOr<tuple_292b> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_292b>) { <StatusOr<tuple_292b>>::absl_dtor_0f620(this) }
}

impl StatusOr<tuple_292b> {
    #[inline]
    pub unsafe fn absl_dtor_0f620(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<tuple_292b>::internal_statusor_dtor_718d0(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_292b>,
        );
    }

    #[inline]
    pub unsafe fn ctor_2899(this: *mut Self, u: *mut tuple_292b) { Self::ctor_5188(this, in_place, u); }

    pub unsafe fn ctor_5188(this: *mut Self, p1: in_place_t, args: *mut tuple_292b) {
        internal_statusor_StatusOrData_c3f43::<tuple_292b>::ctor_5737(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_292b>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<tuple_ElementOfImplCorpusType_u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_ElementOfImplCorpusType_u8>) {
        <StatusOr<tuple_ElementOfImplCorpusType_u8>>::absl_dtor_4c959(this)
    }
}

impl rt::Destroy for StatusOr<__Cr_tuple_39ed7<usize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<__Cr_tuple_39ed7<usize>>) {
        <StatusOr<__Cr_tuple_39ed7<usize>>>::absl_dtor_4c959(this)
    }
}

impl rt::Destroy for StatusOr<tuple_ASTNode_CopyableAny_CopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_ASTNode_CopyableAny_CopyableAny>) {
        <StatusOr<tuple_ASTNode_CopyableAny_CopyableAny>>::absl_dtor_b36ee(this)
    }
}

impl StatusOr<tuple_ASTNode_CopyableAny_CopyableAny> {
    #[inline]
    pub unsafe fn absl_dtor_b36ee(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<tuple_ASTNode_CopyableAny_CopyableAny>::internal_statusor_dtor_30d6b(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_ASTNode_CopyableAny_CopyableAny>,
        );
    }

    #[inline]
    pub unsafe fn ctor_ee64(this: *mut Self, u: *mut tuple_ASTNode_CopyableAny_CopyableAny) {
        Self::ctor_acb0(this, in_place, u);
    }

    pub unsafe fn ctor_acb0(this: *mut Self, p1: in_place_t, args: *mut tuple_ASTNode_CopyableAny_CopyableAny) {
        internal_statusor_StatusOrData_c3f43::<tuple_ASTNode_CopyableAny_CopyableAny>::ctor_e614(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_ASTNode_CopyableAny_CopyableAny>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<tuple_i32_i32_tuple_i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_i32_i32_tuple_i32>) {
        <StatusOr<tuple_i32_i32_tuple_i32>>::absl_dtor_4c959(this)
    }
}

impl rt::Destroy for StatusOr<tuple_i32_i32_vector_u8_bool> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_i32_i32_vector_u8_bool>) {
        <StatusOr<tuple_i32_i32_vector_u8_bool>>::absl_dtor_20e14(this)
    }
}

impl StatusOr<tuple_i32_i32_vector_u8_bool> {
    #[inline]
    pub unsafe fn absl_dtor_20e14(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<tuple_i32_i32_vector_u8_bool>::internal_statusor_dtor_de2d7(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_i32_i32_vector_u8_bool>,
        );
    }

    #[inline]
    pub unsafe fn ctor_tuple_i32_i32_vector_u8_bool_0(this: *mut Self, u: *mut tuple_i32_i32_vector_u8_bool) {
        Self::ctor_tuple_i32_i32_vector_u8_bool(this, in_place, u);
    }

    pub unsafe fn ctor_tuple_i32_i32_vector_u8_bool(
        this: *mut Self,
        p1: in_place_t,
        args: *mut tuple_i32_i32_vector_u8_bool,
    ) {
        internal_statusor_StatusOrData_c3f43::<tuple_i32_i32_vector_u8_bool>::ctor_tuple_i32_i32_vector_u8_bool(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_i32_i32_vector_u8_bool>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<tuple_i32_i32_vector_u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_i32_i32_vector_u8>) {
        <StatusOr<tuple_i32_i32_vector_u8>>::absl_dtor_5026a(this)
    }
}

impl StatusOr<tuple_i32_i32_vector_u8> {
    #[inline]
    pub unsafe fn absl_dtor_5026a(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<tuple_i32_i32_vector_u8>::internal_statusor_dtor_4e278(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_i32_i32_vector_u8>,
        );
    }

    #[inline]
    pub unsafe fn ctor_tuple_i32_i32_vector_u8_0(this: *mut Self, u: *mut tuple_i32_i32_vector_u8) {
        Self::ctor_tuple_i32_i32_vector_u8(this, in_place, u);
    }

    pub unsafe fn ctor_tuple_i32_i32_vector_u8(this: *mut Self, p1: in_place_t, args: *mut tuple_i32_i32_vector_u8) {
        internal_statusor_StatusOrData_c3f43::<tuple_i32_i32_vector_u8>::ctor_tuple_i32_i32_vector_u8(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_i32_i32_vector_u8>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<__Cr_tuple_39ed7<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<__Cr_tuple_39ed7<i32>>) {
        <StatusOr<__Cr_tuple_39ed7<i32>>>::absl_dtor_4c959(this)
    }
}

impl rt::Destroy for StatusOr<tuple_array_i32_4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_array_i32_4>) { <StatusOr<tuple_array_i32_4>>::absl_dtor_4c959(this) }
}

impl rt::Destroy for StatusOr<__Cr_tuple_39ed7<list_CopyableAny>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<__Cr_tuple_39ed7<list_CopyableAny>>) {
        <StatusOr<__Cr_tuple_39ed7<list_CopyableAny>>>::absl_dtor_3d50a(this)
    }
}

impl StatusOr<__Cr_tuple_39ed7<list_CopyableAny>> {
    #[inline]
    pub unsafe fn absl_dtor_3d50a(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<__Cr_tuple_39ed7<list_CopyableAny>>::internal_statusor_dtor_8e17e(
            this as *mut internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<list_CopyableAny>>,
        );
    }
}

impl rt::Destroy for StatusOr<tuple_list_i32_list_i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_list_i32_list_i32>) {
        <StatusOr<tuple_list_i32_list_i32>>::absl_dtor_2fdb2(this)
    }
}

impl StatusOr<tuple_list_i32_list_i32> {
    #[inline]
    pub unsafe fn absl_dtor_2fdb2(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<tuple_list_i32_list_i32>::internal_statusor_dtor_c4fc9(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_list_i32_list_i32>,
        );
    }

    #[inline]
    pub unsafe fn ctor_tuple_list_i32_list_i32_0(this: *mut Self, u: *mut tuple_list_i32_list_i32) {
        Self::ctor_tuple_list_i32_list_i32(this, in_place, u);
    }

    pub unsafe fn ctor_tuple_list_i32_list_i32(this: *mut Self, p1: in_place_t, args: *mut tuple_list_i32_list_i32) {
        internal_statusor_StatusOrData_c3f43::<tuple_list_i32_list_i32>::ctor_tuple_list_i32_list_i32(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_list_i32_list_i32>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<tuple_fff1> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_fff1>) { <StatusOr<tuple_fff1>>::absl_dtor_3a1d2(this) }
}

impl StatusOr<tuple_fff1> {
    #[inline]
    pub unsafe fn absl_dtor_3a1d2(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<tuple_fff1>::internal_statusor_dtor_30fb2(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_fff1>,
        );
    }

    #[inline]
    pub unsafe fn ctor_83dc(this: *mut Self, u: *mut tuple_fff1) { Self::ctor_4bd9(this, in_place, u); }

    pub unsafe fn ctor_4bd9(this: *mut Self, p1: in_place_t, args: *mut tuple_fff1) {
        internal_statusor_StatusOrData_c3f43::<tuple_fff1>::ctor_160b(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_fff1>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>) {
        <StatusOr<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>>::absl_dtor_1e433(this)
    }
}

impl StatusOr<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>> {
    #[inline]
    pub unsafe fn absl_dtor_1e433(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>::internal_statusor_dtor_3b428(this as *mut internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>);
    }
}

impl rt::Destroy for StatusOr<tuple_4b37> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_4b37>) { <StatusOr<tuple_4b37>>::absl_dtor_b4eb0(this) }
}

impl StatusOr<tuple_4b37> {
    #[inline]
    pub unsafe fn absl_dtor_b4eb0(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<tuple_4b37>::internal_statusor_dtor_50d65(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_4b37>,
        );
    }

    #[inline]
    pub unsafe fn ctor_1ea0(this: *mut Self, u: *mut tuple_4b37) { Self::ctor_97ab(this, in_place, u); }

    pub unsafe fn ctor_97ab(this: *mut Self, p1: in_place_t, args: *mut tuple_4b37) {
        internal_statusor_StatusOrData_c3f43::<tuple_4b37>::ctor_8a14(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_4b37>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<tuple_7018> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_7018>) { <StatusOr<tuple_7018>>::absl_dtor_ea200(this) }
}

impl StatusOr<tuple_7018> {
    #[inline]
    pub unsafe fn absl_dtor_ea200(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<tuple_7018>::internal_statusor_dtor_66676(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_7018>,
        );
    }

    #[inline]
    pub unsafe fn ctor_a95a(this: *mut Self, u: *mut tuple_7018) { Self::ctor_0338(this, in_place, u); }

    pub unsafe fn ctor_0338(this: *mut Self, p1: in_place_t, args: *mut tuple_7018) {
        internal_statusor_StatusOrData_c3f43::<tuple_7018>::ctor_6a61(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_7018>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<__Cr_tuple_39ed7<list_c801>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<__Cr_tuple_39ed7<list_c801>>) {
        <StatusOr<__Cr_tuple_39ed7<list_c801>>>::absl_dtor_473d4(this)
    }
}

impl StatusOr<__Cr_tuple_39ed7<list_c801>> {
    #[inline]
    pub unsafe fn absl_dtor_473d4(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<__Cr_tuple_39ed7<list_c801>>::internal_statusor_dtor_12670(
            this as *mut internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<list_c801>>,
        );
    }
}

impl rt::Destroy for StatusOr<tuple_5bd2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_5bd2>) { <StatusOr<tuple_5bd2>>::absl_dtor_f59be(this) }
}

impl StatusOr<tuple_5bd2> {
    #[inline]
    pub unsafe fn absl_dtor_f59be(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<tuple_5bd2>::internal_statusor_dtor_e4c00(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_5bd2>,
        );
    }

    #[inline]
    pub unsafe fn ctor_d1d3(this: *mut Self, u: *mut tuple_5bd2) { Self::ctor_0247(this, in_place, u); }

    pub unsafe fn ctor_0247(this: *mut Self, p1: in_place_t, args: *mut tuple_5bd2) {
        internal_statusor_StatusOrData_c3f43::<tuple_5bd2>::ctor_f2bb(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_5bd2>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<__Cr_tuple_39ed7<list_24c3>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<__Cr_tuple_39ed7<list_24c3>>) {
        <StatusOr<__Cr_tuple_39ed7<list_24c3>>>::absl_dtor_40b17(this)
    }
}

impl StatusOr<__Cr_tuple_39ed7<list_24c3>> {
    #[inline]
    pub unsafe fn absl_dtor_40b17(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<__Cr_tuple_39ed7<list_24c3>>::internal_statusor_dtor_ac6de(
            this as *mut internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<list_24c3>>,
        );
    }

    #[inline]
    pub unsafe fn ctor_b68f(this: *mut Self, u: *mut __Cr_tuple_39ed7<list_24c3>) {
        Self::ctor_84e6(this, in_place, u);
    }

    pub unsafe fn ctor_84e6(this: *mut Self, p1: in_place_t, args: *mut __Cr_tuple_39ed7<list_24c3>) {
        internal_statusor_StatusOrData_c3f43::<__Cr_tuple_39ed7<list_24c3>>::ctor_b764(
            this as *mut internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<list_24c3>>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<tuple_string_CopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_string_CopyableAny>) {
        <StatusOr<tuple_string_CopyableAny>>::absl_dtor_5adad(this)
    }
}

impl StatusOr<tuple_string_CopyableAny> {
    #[inline]
    pub unsafe fn absl_dtor_5adad(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<tuple_string_CopyableAny>::internal_statusor_dtor_b2f03(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_string_CopyableAny>,
        );
    }

    #[inline]
    pub unsafe fn ctor_tuple_string_CopyableAny_0(this: *mut Self, u: *mut tuple_string_CopyableAny) {
        Self::ctor_tuple_string_CopyableAny(this, in_place, u);
    }

    pub unsafe fn ctor_tuple_string_CopyableAny(this: *mut Self, p1: in_place_t, args: *mut tuple_string_CopyableAny) {
        internal_statusor_StatusOrData_c3f43::<tuple_string_CopyableAny>::ctor_tuple_string_CopyableAny(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_string_CopyableAny>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<tuple_string_string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_string_string>) {
        <StatusOr<tuple_string_string>>::absl_dtor_7dd72(this)
    }
}

impl StatusOr<tuple_string_string> {
    #[inline]
    pub unsafe fn absl_dtor_7dd72(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<tuple_string_string>::internal_statusor_dtor_16c43(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_string_string>,
        );
    }

    #[inline]
    pub unsafe fn ctor_tuple_string_string_0(this: *mut Self, u: *mut tuple_string_string) {
        Self::ctor_tuple_string_string(this, in_place, u);
    }

    pub unsafe fn ctor_tuple_string_string(this: *mut Self, p1: in_place_t, args: *mut tuple_string_string) {
        internal_statusor_StatusOrData_c3f43::<tuple_string_string>::ctor_tuple_string_string(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_string_string>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr_tuple_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_tuple_string) { StatusOr_tuple_string::absl_dtor_b1a53(this) }
}

impl StatusOr_tuple_string {
    #[inline]
    pub unsafe fn absl_dtor_b1a53(this: *mut Self) {
        StatusOrData_tuple_string::internal_statusor_dtor_fdc34(this as *mut StatusOrData_tuple_string);
    }

    #[inline]
    pub unsafe fn ctor_tuple_string_0(this: *mut Self, u: *mut __Cr_tuple_39ed7<basic_string<i8>>) {
        Self::ctor_tuple_string(this, in_place, u);
    }

    pub unsafe fn ctor_tuple_string(this: *mut Self, p1: in_place_t, args: *mut __Cr_tuple_39ed7<basic_string<i8>>) {
        StatusOrData_tuple_string::ctor_tuple_string(this as *mut StatusOrData_tuple_string, in_place, args);
    }
}

impl rt::Destroy for StatusOr<tuple_8356> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_8356>) { <StatusOr<tuple_8356>>::absl_dtor_e1551(this) }
}

impl StatusOr<tuple_8356> {
    #[inline]
    pub unsafe fn absl_dtor_e1551(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<tuple_8356>::internal_statusor_dtor_d6904(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_8356>,
        );
    }

    #[inline]
    pub unsafe fn ctor_c56a(this: *mut Self, u: *mut tuple_8356) { Self::ctor_fc7e(this, in_place, u); }

    pub unsafe fn ctor_fc7e(this: *mut Self, p1: in_place_t, args: *mut tuple_8356) {
        internal_statusor_StatusOrData_c3f43::<tuple_8356>::ctor_4430(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_8356>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr_tuple_tuple_CopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_tuple_tuple_CopyableAny) {
        StatusOr_tuple_tuple_CopyableAny::absl_dtor_c78d0(this)
    }
}

impl StatusOr_tuple_tuple_CopyableAny {
    #[inline]
    pub unsafe fn absl_dtor_c78d0(this: *mut Self) {
        StatusOrData_tuple_tuple_CopyableAny::internal_statusor_dtor_dbf15(
            this as *mut StatusOrData_tuple_tuple_CopyableAny,
        );
    }

    #[inline]
    pub unsafe fn ctor_tuple_tuple_CopyableAny_0(
        this: *mut Self,
        u: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    ) {
        Self::ctor_tuple_tuple_CopyableAny(this, in_place, u);
    }

    pub unsafe fn ctor_tuple_tuple_CopyableAny(
        this: *mut Self,
        p1: in_place_t,
        args: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    ) {
        StatusOrData_tuple_tuple_CopyableAny::ctor_tuple_tuple_CopyableAny(
            this as *mut StatusOrData_tuple_tuple_CopyableAny,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr_5edc {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_5edc) { StatusOr_5edc::absl_dtor_4c959(this) }
}

impl rt::Destroy for StatusOr<__Cr_tuple_39ed7<tuple_fff1>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<__Cr_tuple_39ed7<tuple_fff1>>) {
        <StatusOr<__Cr_tuple_39ed7<tuple_fff1>>>::absl_dtor_12bc3(this)
    }
}

impl StatusOr<__Cr_tuple_39ed7<tuple_fff1>> {
    #[inline]
    pub unsafe fn absl_dtor_12bc3(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<__Cr_tuple_39ed7<tuple_fff1>>::internal_statusor_dtor_c0991(
            this as *mut internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<tuple_fff1>>,
        );
    }

    #[inline]
    pub unsafe fn ctor_7111(this: *mut Self, u: *mut __Cr_tuple_39ed7<tuple_fff1>) {
        Self::ctor_e59c(this, in_place, u);
    }

    pub unsafe fn ctor_e59c(this: *mut Self, p1: in_place_t, args: *mut __Cr_tuple_39ed7<tuple_fff1>) {
        internal_statusor_StatusOrData_c3f43::<__Cr_tuple_39ed7<tuple_fff1>>::ctor_b8c6(
            this as *mut internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<tuple_fff1>>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<__Cr_tuple_39ed7<tuple_f893>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<__Cr_tuple_39ed7<tuple_f893>>) {
        <StatusOr<__Cr_tuple_39ed7<tuple_f893>>>::absl_dtor_4c959(this)
    }
}

impl rt::Destroy for StatusOr<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>) {
        <StatusOr<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>>::absl_dtor_4c959(this)
    }
}

impl rt::Destroy for StatusOr<tuple_7caf> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_7caf>) { <StatusOr<tuple_7caf>>::absl_dtor_4c959(this) }
}

impl rt::Destroy for StatusOr<__Cr_tuple_39ed7<variant_09ab>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<__Cr_tuple_39ed7<variant_09ab>>) {
        <StatusOr<__Cr_tuple_39ed7<variant_09ab>>>::absl_dtor_4c959(this)
    }
}

impl rt::Destroy for StatusOr<tuple_d73d> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_d73d>) { <StatusOr<tuple_d73d>>::absl_dtor_38f7f(this) }
}

impl StatusOr<tuple_d73d> {
    #[inline]
    pub unsafe fn absl_dtor_38f7f(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<tuple_d73d>::internal_statusor_dtor_79b1d(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_d73d>,
        );
    }

    #[inline]
    pub unsafe fn ctor_b94b(this: *mut Self, u: *mut tuple_d73d) { Self::ctor_247c(this, in_place, u); }

    pub unsafe fn ctor_247c(this: *mut Self, p1: in_place_t, args: *mut tuple_d73d) {
        internal_statusor_StatusOrData_c3f43::<tuple_d73d>::ctor_405f(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_d73d>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<tuple_f893> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_f893>) { <StatusOr<tuple_f893>>::absl_dtor_4c959(this) }
}

impl rt::Destroy for StatusOr<__Cr_tuple_39ed7<variant_ExitCodeT_SignalT>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<__Cr_tuple_39ed7<variant_ExitCodeT_SignalT>>) {
        <StatusOr<__Cr_tuple_39ed7<variant_ExitCodeT_SignalT>>>::absl_dtor_4c959(this)
    }
}

impl rt::Destroy for StatusOr<tuple_vector_i32_i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_vector_i32_i32>) {
        <StatusOr<tuple_vector_i32_i32>>::absl_dtor_8ae9e(this)
    }
}

impl StatusOr<tuple_vector_i32_i32> {
    #[inline]
    pub unsafe fn absl_dtor_8ae9e(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<tuple_vector_i32_i32>::internal_statusor_dtor_05a5f(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_vector_i32_i32>,
        );
    }

    #[inline]
    pub unsafe fn ctor_tuple_vector_i32_i32_0(this: *mut Self, u: *mut tuple_vector_i32_i32) {
        Self::ctor_tuple_vector_i32_i32(this, in_place, u);
    }

    pub unsafe fn ctor_tuple_vector_i32_i32(this: *mut Self, p1: in_place_t, args: *mut tuple_vector_i32_i32) {
        internal_statusor_StatusOrData_c3f43::<tuple_vector_i32_i32>::ctor_tuple_vector_i32_i32(
            this as *mut internal_statusor_StatusOrData_c3f43<tuple_vector_i32_i32>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<tuple_u8_ElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_u8_ElementOfImplCorpusType>) {
        <StatusOr<tuple_u8_ElementOfImplCorpusType>>::absl_dtor_4c959(this)
    }
}

impl rt::Destroy for StatusOr<__Cr_tuple_39ed7<u32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<__Cr_tuple_39ed7<u32>>) {
        <StatusOr<__Cr_tuple_39ed7<u32>>>::absl_dtor_4c959(this)
    }
}

impl rt::Destroy for StatusOr<variant_i8_ElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<variant_i8_ElementOfImplCorpusType>) {
        <StatusOr<variant_i8_ElementOfImplCorpusType>>::absl_dtor_4c959(this)
    }
}

impl rt::Destroy for StatusOr<variant_CopyableAny_dc04> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<variant_CopyableAny_dc04>) {
        <StatusOr<variant_CopyableAny_dc04>>::absl_dtor_2caf1(this)
    }
}

impl StatusOr<variant_CopyableAny_dc04> {
    #[inline]
    pub unsafe fn absl_dtor_2caf1(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<variant_CopyableAny_dc04>::internal_statusor_dtor_77184(
            this as *mut internal_statusor_StatusOrData_c3f43<variant_CopyableAny_dc04>,
        );
    }

    #[inline]
    pub unsafe fn ctor_2235(this: *mut Self, u: *mut variant_CopyableAny_dc04) { Self::ctor_e099(this, in_place, u); }

    pub unsafe fn ctor_e099(this: *mut Self, p1: in_place_t, args: *mut variant_CopyableAny_dc04) {
        internal_statusor_StatusOrData_c3f43::<variant_CopyableAny_dc04>::ctor_b524(
            this as *mut internal_statusor_StatusOrData_c3f43<variant_CopyableAny_dc04>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<variant_CopyableAny_f486> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<variant_CopyableAny_f486>) {
        <StatusOr<variant_CopyableAny_f486>>::absl_dtor_70112(this)
    }
}

impl StatusOr<variant_CopyableAny_f486> {
    #[inline]
    pub unsafe fn absl_dtor_70112(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<variant_CopyableAny_f486>::internal_statusor_dtor_38f81(
            this as *mut internal_statusor_StatusOrData_c3f43<variant_CopyableAny_f486>,
        );
    }

    #[inline]
    pub unsafe fn ctor_8786(this: *mut Self, u: *mut variant_CopyableAny_f486) { Self::ctor_36cf(this, in_place, u); }

    pub unsafe fn ctor_36cf(this: *mut Self, p1: in_place_t, args: *mut variant_CopyableAny_f486) {
        internal_statusor_StatusOrData_c3f43::<variant_CopyableAny_f486>::ctor_efc1(
            this as *mut internal_statusor_StatusOrData_c3f43<variant_CopyableAny_f486>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<variant_ede0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<variant_ede0>) { <StatusOr<variant_ede0>>::absl_dtor_4c959(this) }
}

impl rt::Destroy for StatusOr<variant_ElementOfImplCorpusType_i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<variant_ElementOfImplCorpusType_i32>) {
        <StatusOr<variant_ElementOfImplCorpusType_i32>>::absl_dtor_4c959(this)
    }
}

impl rt::Destroy for StatusOr<variant_d3fa> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<variant_d3fa>) { <StatusOr<variant_d3fa>>::absl_dtor_f4114(this) }
}

impl StatusOr<variant_d3fa> {
    #[inline]
    pub unsafe fn absl_dtor_f4114(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<variant_d3fa>::internal_statusor_dtor_4a202(
            this as *mut internal_statusor_StatusOrData_c3f43<variant_d3fa>,
        );
    }

    #[inline]
    pub unsafe fn ctor_7dbb(this: *mut Self, u: *mut variant_d3fa) { Self::ctor_1d21(this, in_place, u); }

    pub unsafe fn ctor_1d21(this: *mut Self, p1: in_place_t, args: *mut variant_d3fa) {
        internal_statusor_StatusOrData_c3f43::<variant_d3fa>::ctor_84d2(
            this as *mut internal_statusor_StatusOrData_c3f43<variant_d3fa>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<variant_e1d0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<variant_e1d0>) { <StatusOr<variant_e1d0>>::absl_dtor_00ec1(this) }
}

impl StatusOr<variant_e1d0> {
    #[inline]
    pub unsafe fn absl_dtor_00ec1(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<variant_e1d0>::internal_statusor_dtor_b5bb1(
            this as *mut internal_statusor_StatusOrData_c3f43<variant_e1d0>,
        );
    }

    #[inline]
    pub unsafe fn ctor_1911(this: *mut Self, u: *mut variant_e1d0) { Self::ctor_6678(this, in_place, u); }

    pub unsafe fn ctor_6678(this: *mut Self, p1: in_place_t, args: *mut variant_e1d0) {
        internal_statusor_StatusOrData_c3f43::<variant_e1d0>::ctor_9c65(
            this as *mut internal_statusor_StatusOrData_c3f43<variant_e1d0>,
            in_place,
            args,
        );
    }
}

impl rt::Destroy for StatusOr<variant_ElementOfImplCorpusType_u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<variant_ElementOfImplCorpusType_u32>) {
        <StatusOr<variant_ElementOfImplCorpusType_u32>>::absl_dtor_4c959(this)
    }
}

impl rt::Destroy for StatusOr<variant_09ab> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<variant_09ab>) { <StatusOr<variant_09ab>>::absl_dtor_4c959(this) }
}

impl rt::Destroy for StatusOr<variant_00fe> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<variant_00fe>) { <StatusOr<variant_00fe>>::absl_dtor_f0811(this) }
}

impl StatusOr<variant_00fe> {
    #[inline]
    pub unsafe fn absl_dtor_f0811(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<variant_00fe>::internal_statusor_dtor_d6430(
            this as *mut internal_statusor_StatusOrData_c3f43<variant_00fe>,
        );
    }

    #[inline]
    pub unsafe fn ctor_c076(this: *mut Self, u: *mut variant_00fe) { Self::ctor_39c8(this, in_place, u); }

    pub unsafe fn ctor_39c8(this: *mut Self, p1: in_place_t, args: *mut variant_00fe) {
        internal_statusor_StatusOrData_c3f43::<variant_00fe>::ctor_ef7f(
            this as *mut internal_statusor_StatusOrData_c3f43<variant_00fe>,
            in_place,
            args,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_068a {
    pub base: internal_statusor_StatusOrData_c3f43<variant_37e9>,
}

impl rt::Destroy for StatusOr_068a {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_068a) { StatusOr_068a::dtor(this) }
}

impl StatusOr_068a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<variant_37e9>::internal_statusor_dtor_f043d(
            this as *mut internal_statusor_StatusOrData_c3f43<variant_37e9>,
        );
    }

    /// Constructs a new `absl::StatusOr<T>` with a non-ok status. After calling
    /// this constructor, `this->ok()` will be `false` and calls to `value()` will
    /// crash, or produce an exception if exceptions are enabled.
    ///
    /// The constructor also takes any type `U` that is convertible to
    /// `absl::Status`. This constructor is explicit if an only if `U` is not of
    /// type `absl::Status` and the conversion from `U` to `Status` is explicit.
    ///
    /// REQUIRES: !Status(std::forward<U>(v)).ok(). This requirement is DCHECKed.
    /// In optimized builds, passing absl::OkStatus() here will have the effect
    /// of passing absl::StatusCode::kInternal as a fallback.
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        internal_statusor_StatusOrData_c3f43::<variant_37e9>::internal_statusor_ctor_Status_ref_338_c1c07(
            this as *mut internal_statusor_StatusOrData_c3f43<variant_37e9>,
            v,
        );
    }

    #[inline]
    pub unsafe fn ctor_53d0(this: *mut Self, u: *mut variant_37e9) { Self::ctor_a183(this, in_place, u); }

    /// StatusOr<T>::ok()
    ///
    /// Returns whether or not this `absl::StatusOr<T>` holds a `T` value. This
    /// member function is analogous to `absl::Status::ok()` and should be used
    /// similarly to check the status of return values.
    ///
    /// Example:
    ///
    /// StatusOr<Foo> result = DoBigCalculationThatCouldFail();
    /// if (result.ok()) {
    ///    // Handle result
    /// else {
    ///    // Handle error
    /// }
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }

    pub unsafe fn ctor_a183(this: *mut Self, p1: in_place_t, args: *mut variant_37e9) {
        internal_statusor_StatusOrData_c3f43::<variant_37e9>::ctor_b94b(
            this as *mut internal_statusor_StatusOrData_c3f43<variant_37e9>,
            in_place,
            args,
        );
    }

    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl rt::Destroy for StatusOr<variant_1f78> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<variant_1f78>) { <StatusOr<variant_1f78>>::absl_dtor_4c959(this) }
}

impl rt::Destroy for StatusOr<variant_ExitCodeT_SignalT> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<variant_ExitCodeT_SignalT>) {
        <StatusOr<variant_ExitCodeT_SignalT>>::absl_dtor_4c959(this)
    }
}

impl rt::Destroy for StatusOr<__Cr_vector_Edge_d92ad> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<__Cr_vector_Edge_d92ad>) {
        <StatusOr<__Cr_vector_Edge_d92ad>>::absl_dtor_7dba5(this)
    }
}

impl rt::Destroy for StatusOr<vector_i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<vector_i32>) { <StatusOr<vector_i32>>::absl_dtor_7dba5(this) }
}

impl rt::Destroy for StatusOr<vector_string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<vector_string>) { <StatusOr<vector_string>>::absl_dtor_14629(this) }
}

impl StatusOr<vector_string> {
    #[inline]
    pub unsafe fn absl_dtor_14629(this: *mut Self) {
        internal_statusor_StatusOrData_c3f43::<vector_string>::internal_statusor_dtor_c96c0(
            this as *mut internal_statusor_StatusOrData_c3f43<vector_string>,
        );
    }
}

impl rt::Destroy for StatusOr<vector_JsType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<vector_JsType>) { <StatusOr<vector_JsType>>::absl_dtor_7dba5(this) }
}

impl rt::Destroy for StatusOr<vector_u16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<vector_u16>) { <StatusOr<vector_u16>>::absl_dtor_7dba5(this) }
}

impl rt::Destroy for StatusOr<u8, StatusOrData_u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<u8, StatusOrData_u8>) {
        StatusOr::<u8, StatusOrData_u8>::absl_dtor_96a91(this)
    }
}

impl StatusOr<u8, StatusOrData_u8> {
    #[inline]
    pub unsafe fn absl_dtor_96a91(this: *mut Self) { StatusOrData_u8::dtor(this as *mut StatusOrData_u8); }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_u8::ctor_const_Status_0(this as *mut StatusOrData_u8, v);
    }

    #[inline]
    pub unsafe fn ctor_u8_0(this: *mut Self, u: u8) { Self::ctor_u8(this, in_place, u); }

    #[inline]
    pub unsafe fn absl_ok_const_265d6(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }

    pub unsafe fn ctor_u8(this: *mut Self, p1: in_place_t, args: u8) {
        StatusOrData_u8::ctor_u8(this as *mut StatusOrData_u8, in_place, args);
    }

    pub unsafe fn absl_status_526c4(ret: *mut Status, this: *mut Self) {
        if Self::absl_ok_const_265d6(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl rt::Destroy for StatusOr<u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<u32>) { <StatusOr<u32>>::absl_dtor_4c959(this) }
}

impl rt::Destroy for StatusOr<u16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<u16>) { <StatusOr<u16>>::absl_dtor_4c959(this) }
}

impl StatusOr<*mut RemoteFile> {
    #[inline]
    pub unsafe fn ctor_LocalRemoteFile_ptr_0(this: *mut Self, other: *mut StatusOr<*mut LocalRemoteFile>) {
        internal_statusor_StatusOrData_c3f43::<*mut RemoteFile>::ctor_LocalRemoteFile_ptr(
            this as *mut internal_statusor_StatusOrData_c3f43<*mut RemoteFile>,
            other as *mut internal_statusor_StatusOrData_c3f43<*mut LocalRemoteFile>,
        );
    }
}

impl StatusOr_bool {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        internal_statusor_StatusOrData_af54d::<bool>::ctor_Status_0(
            this as *mut internal_statusor_StatusOrData_af54d<bool>,
            v,
        );
    }
}

impl StatusOr<Configuration> {
    #[inline]
    pub unsafe fn ctor_Configuration_0(this: *mut Self, u: *mut Configuration) {
        Self::ctor_Configuration(this, in_place, u);
    }

    pub unsafe fn ctor_Configuration(this: *mut Self, p1: in_place_t, args: *mut Configuration) {
        internal_statusor_StatusOrData_c3f43::<Configuration>::ctor_Configuration(
            this as *mut internal_statusor_StatusOrData_c3f43<Configuration>,
            in_place,
            args,
        );
    }
}

impl StatusOr_string_view {
    #[inline]
    pub unsafe fn ctor_i8_array_ref_0(this: *mut Self, u: *const [i8; 12]) {
        Self::ctor_i8_array_ref(this, in_place, u);
    }

    /// StatusOr<T>::value_or()
    ///
    /// Returns the current value if `this->ok() == true`. Otherwise constructs a
    /// value using the provided `default_value`.
    ///
    /// Unlike `value`, this function returns by value, copying the current value
    /// if necessary. If the value type supports an efficient move, it can be used
    /// as follows:
    ///
    ///   T value = std::move(statusor).value_or(def);
    ///
    /// Unlike with `value`, calling `std::move()` on the result of `value_or` will
    /// still trigger a copy.
    #[inline]
    pub unsafe fn value_or_i8_array_ref_0(
        this: *const Self,
        default_value: *const [i8; 16],
    ) -> basic_string_view<i8, char_traits_i8> {
        StatusOrData_string_view::ValueOrImpl_i8_array_ref(this as *const StatusOrData_string_view, default_value)
    }

    pub unsafe fn ctor_i8_array_ref(this: *mut Self, p1: in_place_t, args: *const [i8; 12]) {
        StatusOrData_string_view::ctor_i8_array_ref(this as *mut StatusOrData_string_view, in_place, args);
    }
}
