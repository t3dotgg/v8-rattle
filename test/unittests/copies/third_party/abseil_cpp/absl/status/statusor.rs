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

use crate::lib::absl::time::time::Duration;
use crate::lib::list::{
    ListCopyableAny, ListElementOfImplCorpusTypeAllocator,
    ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType, ListElementOfImplCorpusTypeTupleAllocatorU8,
    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator, ListI32Allocator, ListI8TupleAllocator,
    ListI8VariantTupleAllocator, ListString, ListU8TupleAllocator, ListU8TupleListTupleAllocator, ListVariant,
};
use crate::lib::optional::{OptionalStringBasicString, nullopt_t};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{
    TupleBoolElementOfImplCorpusType, TupleCopyableAnyASTNode_2, TupleCopyableAnyCopyableAnyCopyableAny_2,
    TupleCopyableAnyCopyableAnyTupleCopyableAny, TupleCopyableAnyCopyableAny_2,
    TupleCopyableAnyElementOfImplCorpusType_2, TupleCopyableAnyStringBasicString, TupleCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny, TupleElementOfImplCorpusTypeCopyableAny_2,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
    TupleElementOfImplCorpusTypeListU8,
    TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
    TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2, TupleElementOfImplCorpusTypeU8U8, TupleI32Array,
    TupleI32I32Tuple, TupleI32U8U8, TupleI32U8U8Allocator, TupleStringBasicStringString, tuple,
};
use crate::lib::utility::{IN_PLACE, in_place_t};
use crate::lib::variant::{
    VariantCopyableAny, VariantCopyableAnyListTuple, VariantElementOfImplCorpusTypeElementOfImplCorpusType,
    VariantElementOfImplCorpusTypeI8, VariantFlag, VariantI32, VariantI8U16, VariantI8U8,
    VariantTupleListTupleVariantTupleListTuple, VariantTupleVariantTupleVariantTupleListTuple,
    VariantU32ElementOfImplCorpusType,
};
use crate::lib::vector::{
    VectorI32Allocator, VectorRegexpDFAEdgeAllocator, VectorStringAllocator, VectorU16Allocator, VectorWasmType,
};
use crate::test_::unittests::copies::lib::list::ListTuple;
use crate::test_::unittests::copies::lib::variant::{
    VariantElementOfImplCorpusTypeTupleTuple, VariantElementOfImplCorpusTypeVariantTuple,
};
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::{
    StatusOrData, StatusOrDataElementOfImplCorpusTypeTupleCopyableAny, StatusOrDataStringView,
};
use crate::third_party::abseil_cpp::absl::status::status::{Status, ok_status};
use crate::third_party::abseil_cpp::absl::status::statusor::{
    StatusOr, StatusOrBool, StatusOrBoolTuple, StatusOrCopyableAnyTuple, StatusOrCopyableAnyTupleTuple,
    StatusOrElementOfImplCorpusTypeTupleCopyableAny, StatusOrElementOfImplCorpusTypeTupleTuple,
    StatusOrElementOfImplCorpusTypeTupleU8, StatusOrElementOfImplCorpusTypeTupleVariantTupleListTuple,
    StatusOrElementOfImplCorpusTypeTupleVariantTupleVariantTuple, StatusOrI32Array, StatusOrI32ListTuple,
    StatusOrI32VectorTuple, StatusOrI8, StatusOrI8Tuple, StatusOrString, StatusOrStringView, StatusOrTuple, StatusOrU8,
    StatusOrU8Array, StatusOrU8Tuple,
};
use crate::third_party::fuzztest::src::common::crashing_input_filename::InputFileComponents;
use crate::third_party::fuzztest::src::common::remote_file::RemoteFile;
use crate::third_party::fuzztest::src::common::remote_file_oss::LocalRemoteFile;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::TimeBudgetType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;

impl StatusOr<TupleCopyableAnyElementOfImplCorpusType_2> {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        StatusOrData::<TupleCopyableAnyElementOfImplCorpusType_2>::destroy_copyable_any(
            this as *mut StatusOrData<TupleCopyableAnyElementOfImplCorpusType_2>,
        );
    }
}

impl StatusOrElementOfImplCorpusTypeTupleCopyableAny {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        StatusOrDataElementOfImplCorpusTypeTupleCopyableAny::destroy_copyable_any(
            this as *mut StatusOrDataElementOfImplCorpusTypeTupleCopyableAny,
        );
    }
}

impl StatusOr<TupleElementOfImplCorpusTypeCopyableAny_2> {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type(this: *mut Self) {
        StatusOrData::<TupleElementOfImplCorpusTypeCopyableAny_2>::destroy_element_of_impl_corpus_type(
            this as *mut StatusOrData<TupleElementOfImplCorpusTypeCopyableAny_2>,
        );
    }
}

impl StatusOr<TupleCopyableAnyTupleCopyableAny> {
    #[inline]
    pub unsafe fn destroy_copyable_any_tuple(this: *mut Self) {
        StatusOrData::<TupleCopyableAnyTupleCopyableAny>::destroy_copyable_any_tuple(
            this as *mut StatusOrData<TupleCopyableAnyTupleCopyableAny>,
        );
    }
}

impl StatusOr<TupleI32U8U8> {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        StatusOrData::<TupleI32U8U8>::destroy_i32(this as *mut StatusOrData<TupleI32U8U8>);
    }
}

impl StatusOr<TupleI32U8U8Allocator> {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        StatusOrData::<TupleI32U8U8Allocator>::destroy_i32(this as *mut StatusOrData<TupleI32U8U8Allocator>);
    }
}

impl StatusOr<TupleElementOfImplCorpusTypeListU8> {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type_list(this: *mut Self) {
        StatusOrData::<TupleElementOfImplCorpusTypeListU8>::destroy_element_of_impl_corpus_type_list(
            this as *mut StatusOrData<TupleElementOfImplCorpusTypeListU8>,
        );
    }
}

impl StatusOr<tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>> {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type_tuple_variant_tuple_variant_tuple(this: *mut Self) {
        StatusOrData::<tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>>::destroy_element_of_impl_corpus_type_tuple_variant_tuple_variant_tuple(this as *mut StatusOrData<tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>>);
    }
}

impl StatusOr<TupleCopyableAnyCopyableAnyTupleCopyableAny> {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        StatusOrData::<TupleCopyableAnyCopyableAnyTupleCopyableAny>::destroy_copyable_any(
            this as *mut StatusOrData<TupleCopyableAnyCopyableAnyTupleCopyableAny>,
        );
    }
}

impl StatusOr<tuple<TupleElementOfImplCorpusTypeListU8>> {
    #[inline]
    pub unsafe fn destroy_u8(this: *mut Self) {
        StatusOrData::<tuple<TupleElementOfImplCorpusTypeListU8>>::destroy_u8(
            this as *mut StatusOrData<tuple<TupleElementOfImplCorpusTypeListU8>>,
        );
    }
}

impl StatusOr<TupleBoolElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn destroy_bool(this: *mut Self) {
        StatusOrData::<TupleBoolElementOfImplCorpusType>::destroy_bool(
            this as *mut StatusOrData<TupleBoolElementOfImplCorpusType>,
        );
    }
}

/// absl::StatusOr<T>
///
/// The `absl::StatusOr<T>` class template is a union of an `absl::Status` object
/// and an object of type `T`. The `absl::StatusOr<T>` models an object that is
/// either a usable object, or an error (of type `absl::Status`) explaining why
/// such an object is not present. An `absl::StatusOr<T>` is typically the return
/// value of a function which may fail.
///
/// An `absl::StatusOr<T>` can never hold an "OK" status (an
/// `absl::StatusCode::Ok` value); instead, the presence of an object of type
/// `T` indicates success. Instead of checking for a `Ok` value, use the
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
///   absl::StatusOr<int> i = get_count();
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
///      return absl::Status(absl::StatusCode::InvalidArgument,
///                          "Arg must be positive");
///    }
///    return Foo(arg);
///  }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrList {
    pub base: StatusOrData<VariantTupleListTupleVariantTupleListTuple>,
}

impl StatusOrList {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        StatusOrData::<VariantTupleListTupleVariantTupleListTuple>::destroy(
            this as *mut StatusOrData<VariantTupleListTupleVariantTupleListTuple>,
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
    /// In optimized builds, passing absl::ok_status() here will have the effect
    /// of passing absl::StatusCode::kInternal as a fallback.
    #[inline]
    pub unsafe fn construct(this: *mut Self, v: *const Status) {
        StatusOrData::<VariantTupleListTupleVariantTupleListTuple>::construct_from_status::<*const Status>(
            this as *mut StatusOrData<VariantTupleListTupleVariantTupleListTuple>,
            v,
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
    pub unsafe fn construct_from_tuple(this: *mut Self, u: *mut VariantTupleListTupleVariantTupleListTuple) {
        Self::construct_in_place_t(this, IN_PLACE, u);
    }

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
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status) }

    /// Constructs the inner value `T` in-place using the provided args, using the
    /// `T(args...)` constructor.
    pub unsafe fn construct_in_place_t(
        this: *mut Self,
        p1: in_place_t,
        args: *mut VariantTupleListTupleVariantTupleListTuple,
    ) {
        StatusOrData::<VariantTupleListTupleVariantTupleListTuple>::construct_in_place_t(
            this as *mut StatusOrData<VariantTupleListTupleVariantTupleListTuple>,
            IN_PLACE,
            args,
        );
    }

    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            ok_status(ret);
        } else {
            *ret = Status::new_move(&raw mut (*this).base.status);
        }
    }
}

impl StatusOr<VectorStringAllocator> {
    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) {
        StatusOrData::<VectorStringAllocator>::destroy_string(this as *mut StatusOrData<VectorStringAllocator>);
    }
}

impl StatusOr<CopyableAny> {
    #[inline]
    pub unsafe fn construct_from_u_copyable_any(this: *mut Self, u: *mut CopyableAny) {
        Self::construct_in_place_t_2(this, IN_PLACE, u);
    }

    pub unsafe fn construct_in_place_t_2(this: *mut Self, p1: in_place_t, args: *mut CopyableAny) {
        StatusOrData::<CopyableAny>::construct_in_place_t_copyable_any(
            this as *mut StatusOrData<CopyableAny>,
            IN_PLACE,
            args,
        );
    }
}

impl StatusOr<OptionalStringBasicString> {
    #[inline]
    pub unsafe fn construct_from_u_string(this: *mut Self, u: nullopt_t) {
        Self::construct_in_place_t::<nullopt_t>(this, IN_PLACE, u);
    }
}

impl StatusOrStringView {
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
    pub unsafe fn value_or(this: *const Self, default_value: *const [i8; 16]) -> basic_string_view<i8, CharTraitsI8> {
        StatusOrDataStringView::value_or_impl(this as *const StatusOrDataStringView, default_value)
    }
}

impl rt::Destroy for StatusOr<Duration> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<Duration>) { <StatusOr<Duration>>::destroy_2(this) }
}

impl rt::Destroy for StatusOrBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrBool) { StatusOrBool::destroy(this) }
}

impl rt::Destroy for StatusOrI8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrI8) { StatusOrI8::destroy(this) }
}

impl rt::Destroy for StatusOr<f64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<f64>) { <StatusOr<f64>>::destroy_2(this) }
}

impl rt::Destroy for StatusOr<*mut LocalRemoteFile> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<*mut LocalRemoteFile>) { <StatusOr<*mut LocalRemoteFile>>::destroy_2(this) }
}

impl rt::Destroy for StatusOr<CopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<CopyableAny>) { <StatusOr<CopyableAny>>::destroy(this) }
}

impl rt::Destroy for StatusOr<usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<usize>) { <StatusOr<usize>>::destroy_2(this) }
}

impl rt::Destroy for StatusOr<InputFileComponents> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<InputFileComponents>) { <StatusOr<InputFileComponents>>::destroy(this) }
}

impl rt::Destroy for StatusOr<*mut RemoteFile> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<*mut RemoteFile>) { <StatusOr<*mut RemoteFile>>::destroy_2(this) }
}

impl rt::Destroy for StatusOr<TimeBudgetType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TimeBudgetType>) { <StatusOr<TimeBudgetType>>::destroy_2(this) }
}

impl rt::Destroy for StatusOr<ASTNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<ASTNode>) { <StatusOr<ASTNode>>::destroy(this) }
}

impl rt::Destroy for StatusOr<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<i32>) { <StatusOr<i32>>::destroy_2(this) }
}

impl rt::Destroy for StatusOrI32Array {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrI32Array) { StatusOrI32Array::destroy_2(this) }
}

impl rt::Destroy for StatusOrU8Array {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrU8Array) { StatusOrU8Array::destroy_2(this) }
}

impl rt::Destroy for StatusOr<ListCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<ListCopyableAny>) { <StatusOr<ListCopyableAny>>::destroy(this) }
}

impl rt::Destroy for StatusOr<ListElementOfImplCorpusTypeAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<ListElementOfImplCorpusTypeAllocator>) {
        <StatusOr<ListElementOfImplCorpusTypeAllocator>>::destroy_3(this)
    }
}

impl rt::Destroy for StatusOr<ListI32Allocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<ListI32Allocator>) { <StatusOr<ListI32Allocator>>::destroy_3(this) }
}

impl rt::Destroy for StatusOr<ListI8TupleAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<ListI8TupleAllocator>) { <StatusOr<ListI8TupleAllocator>>::destroy_3(this) }
}

impl rt::Destroy for StatusOr<ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType>) {
        <StatusOr<ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType>>::destroy_3(this)
    }
}

impl rt::Destroy for StatusOr<ListElementOfImplCorpusTypeTupleAllocatorU8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<ListElementOfImplCorpusTypeTupleAllocatorU8>) {
        <StatusOr<ListElementOfImplCorpusTypeTupleAllocatorU8>>::destroy_3(this)
    }
}

impl rt::Destroy for StatusOr<ListU8TupleListTupleAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<ListU8TupleListTupleAllocator>) {
        <StatusOr<ListU8TupleListTupleAllocator>>::destroy(this)
    }
}

impl rt::Destroy for StatusOr<ListString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<ListString>) { <StatusOr<ListString>>::destroy(this) }
}

impl rt::Destroy for StatusOr<ListI8VariantTupleAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<ListI8VariantTupleAllocator>) {
        <StatusOr<ListI8VariantTupleAllocator>>::destroy_3(this)
    }
}

impl rt::Destroy for StatusOr<ListElementOfImplCorpusTypeTupleVariantTupleAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<ListElementOfImplCorpusTypeTupleVariantTupleAllocator>) {
        <StatusOr<ListElementOfImplCorpusTypeTupleVariantTupleAllocator>>::destroy_3(this)
    }
}

impl rt::Destroy for StatusOr<ListVariant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<ListVariant>) { <StatusOr<ListVariant>>::destroy(this) }
}

impl rt::Destroy for StatusOr<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>) {
        <StatusOr<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>>::destroy_3(this)
    }
}

impl rt::Destroy for StatusOr<ListU8TupleAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<ListU8TupleAllocator>) { <StatusOr<ListU8TupleAllocator>>::destroy_3(this) }
}

impl rt::Destroy for StatusOr<ListTuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<ListTuple>) { <StatusOr<ListTuple>>::destroy(this) }
}

impl rt::Destroy for StatusOr<OptionalStringBasicString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<OptionalStringBasicString>) {
        <StatusOr<OptionalStringBasicString>>::destroy(this)
    }
}

impl rt::Destroy for StatusOr<basic_string<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<basic_string<i8>>) { <StatusOr<basic_string<i8>>>::destroy(this) }
}

impl rt::Destroy for StatusOrStringView {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrStringView) { StatusOrStringView::destroy_2(this) }
}

impl rt::Destroy for StatusOrBoolTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrBoolTuple) { StatusOrBoolTuple::destroy(this) }
}

impl rt::Destroy for StatusOrI8Tuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrI8Tuple) { StatusOrI8Tuple::destroy(this) }
}

impl rt::Destroy for StatusOr<tuple<f64>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple<f64>>) { <StatusOr<tuple<f64>>>::destroy_2(this) }
}

impl rt::Destroy for StatusOr<TupleCopyableAnyCopyableAnyCopyableAny_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleCopyableAnyCopyableAnyCopyableAny_2>) {
        <StatusOr<TupleCopyableAnyCopyableAnyCopyableAny_2>>::destroy(this)
    }
}

impl rt::Destroy for StatusOr<TupleCopyableAnyCopyableAny_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleCopyableAnyCopyableAny_2>) {
        <StatusOr<TupleCopyableAnyCopyableAny_2>>::destroy(this)
    }
}

impl rt::Destroy for StatusOrCopyableAnyTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrCopyableAnyTuple) { StatusOrCopyableAnyTuple::destroy(this) }
}

impl rt::Destroy for StatusOr<tuple<CopyableAny>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple<CopyableAny>>) { <StatusOr<tuple<CopyableAny>>>::destroy(this) }
}

impl rt::Destroy for StatusOr<TupleCopyableAnyElementOfImplCorpusType_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleCopyableAnyElementOfImplCorpusType_2>) {
        <StatusOr<TupleCopyableAnyElementOfImplCorpusType_2>>::destroy_copyable_any(this)
    }
}

impl rt::Destroy for StatusOrElementOfImplCorpusTypeTupleCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrElementOfImplCorpusTypeTupleCopyableAny) {
        StatusOrElementOfImplCorpusTypeTupleCopyableAny::destroy_copyable_any(this)
    }
}

impl rt::Destroy for StatusOr<TupleElementOfImplCorpusTypeCopyableAny_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleElementOfImplCorpusTypeCopyableAny_2>) {
        <StatusOr<TupleElementOfImplCorpusTypeCopyableAny_2>>::destroy_element_of_impl_corpus_type(this)
    }
}

impl rt::Destroy for StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>) {
        <StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>>::destroy(this)
    }
}

impl rt::Destroy for StatusOr<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>) {
        <StatusOr<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>>::destroy(this)
    }
}

impl rt::Destroy for StatusOr<TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2>) {
        <StatusOr<TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2>>::destroy_2(this)
    }
}

impl rt::Destroy for StatusOr<TupleElementOfImplCorpusTypeU8U8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleElementOfImplCorpusTypeU8U8>) {
        <StatusOr<TupleElementOfImplCorpusTypeU8U8>>::destroy_2(this)
    }
}

impl rt::Destroy for StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusType_3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusType_3>) {
        <StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusType_3>>::destroy_2(this)
    }
}

impl rt::Destroy for StatusOr<TupleCopyableAnyTupleCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleCopyableAnyTupleCopyableAny>) {
        <StatusOr<TupleCopyableAnyTupleCopyableAny>>::destroy_copyable_any_tuple(this)
    }
}

impl rt::Destroy for StatusOrElementOfImplCorpusTypeTupleU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrElementOfImplCorpusTypeTupleU8) {
        StatusOrElementOfImplCorpusTypeTupleU8::destroy_2(this)
    }
}

impl rt::Destroy for StatusOr<tuple<usize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple<usize>>) { <StatusOr<tuple<usize>>>::destroy_2(this) }
}

impl rt::Destroy for StatusOr<TupleCopyableAnyASTNode_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleCopyableAnyASTNode_2>) {
        <StatusOr<TupleCopyableAnyASTNode_2>>::destroy(this)
    }
}

impl rt::Destroy for StatusOr<TupleI32I32Tuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleI32I32Tuple>) { <StatusOr<TupleI32I32Tuple>>::destroy_2(this) }
}

impl rt::Destroy for StatusOr<TupleI32U8U8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleI32U8U8>) { <StatusOr<TupleI32U8U8>>::destroy_i32(this) }
}

impl rt::Destroy for StatusOr<TupleI32U8U8Allocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleI32U8U8Allocator>) {
        <StatusOr<TupleI32U8U8Allocator>>::destroy_i32(this)
    }
}

impl rt::Destroy for StatusOr<tuple<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple<i32>>) { <StatusOr<tuple<i32>>>::destroy_2(this) }
}

impl rt::Destroy for StatusOr<TupleI32Array> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleI32Array>) { <StatusOr<TupleI32Array>>::destroy_2(this) }
}

impl rt::Destroy for StatusOr<tuple<ListCopyableAny>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple<ListCopyableAny>>) { <StatusOr<tuple<ListCopyableAny>>>::destroy(this) }
}

impl rt::Destroy for StatusOrI32ListTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrI32ListTuple) { StatusOrI32ListTuple::destroy_4(this) }
}

impl rt::Destroy for StatusOr<TupleElementOfImplCorpusTypeListU8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleElementOfImplCorpusTypeListU8>) {
        <StatusOr<TupleElementOfImplCorpusTypeListU8>>::destroy_element_of_impl_corpus_type_list(this)
    }
}

impl rt::Destroy for StatusOr<tuple<ListString>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple<ListString>>) { <StatusOr<tuple<ListString>>>::destroy(this) }
}

impl rt::Destroy for StatusOrElementOfImplCorpusTypeTupleVariantTupleListTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrElementOfImplCorpusTypeTupleVariantTupleListTuple) {
        StatusOrElementOfImplCorpusTypeTupleVariantTupleListTuple::destroy_4(this)
    }
}

impl rt::Destroy for StatusOrTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrTuple) { StatusOrTuple::destroy_5(this) }
}

impl rt::Destroy for StatusOr<tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>>) {
        <StatusOr<tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>>>::destroy_element_of_impl_corpus_type_tuple_variant_tuple_variant_tuple(this)
    }
}

impl rt::Destroy for StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8>) {
        <StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8>>::destroy(this)
    }
}

impl rt::Destroy for StatusOr<tuple<ListTuple>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple<ListTuple>>) { <StatusOr<tuple<ListTuple>>>::destroy(this) }
}

impl rt::Destroy for StatusOr<TupleCopyableAnyStringBasicString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleCopyableAnyStringBasicString>) {
        <StatusOr<TupleCopyableAnyStringBasicString>>::destroy(this)
    }
}

impl rt::Destroy for StatusOr<TupleStringBasicStringString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleStringBasicStringString>) {
        <StatusOr<TupleStringBasicStringString>>::destroy(this)
    }
}

impl rt::Destroy for StatusOrString {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrString) { StatusOrString::destroy(this) }
}

impl rt::Destroy for StatusOr<TupleCopyableAnyCopyableAnyTupleCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleCopyableAnyCopyableAnyTupleCopyableAny>) {
        <StatusOr<TupleCopyableAnyCopyableAnyTupleCopyableAny>>::destroy_copyable_any(this)
    }
}

impl rt::Destroy for StatusOrCopyableAnyTupleTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrCopyableAnyTupleTuple) { StatusOrCopyableAnyTupleTuple::destroy(this) }
}

impl rt::Destroy for StatusOrElementOfImplCorpusTypeTupleTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrElementOfImplCorpusTypeTupleTuple) {
        StatusOrElementOfImplCorpusTypeTupleTuple::destroy_2(this)
    }
}

impl rt::Destroy for StatusOr<tuple<TupleElementOfImplCorpusTypeListU8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple<TupleElementOfImplCorpusTypeListU8>>) {
        <StatusOr<tuple<TupleElementOfImplCorpusTypeListU8>>>::destroy_u8(this)
    }
}

impl rt::Destroy for StatusOr<TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut StatusOr<TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType>,
    ) {
        <StatusOr<TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType>>::destroy_2(this)
    }
}

impl rt::Destroy for StatusOr<tuple<VariantElementOfImplCorpusTypeI8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple<VariantElementOfImplCorpusTypeI8>>) {
        <StatusOr<tuple<VariantElementOfImplCorpusTypeI8>>>::destroy_2(this)
    }
}

impl rt::Destroy for StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant>) {
        <StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant>>::destroy_2(this)
    }
}

impl rt::Destroy for StatusOr<tuple<VariantElementOfImplCorpusTypeVariantTuple>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple<VariantElementOfImplCorpusTypeVariantTuple>>) {
        <StatusOr<tuple<VariantElementOfImplCorpusTypeVariantTuple>>>::destroy_2(this)
    }
}

impl rt::Destroy for StatusOr<TupleBoolElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleBoolElementOfImplCorpusType>) {
        <StatusOr<TupleBoolElementOfImplCorpusType>>::destroy_bool(this)
    }
}

impl rt::Destroy for StatusOrElementOfImplCorpusTypeTupleVariantTupleVariantTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrElementOfImplCorpusTypeTupleVariantTupleVariantTuple) {
        StatusOrElementOfImplCorpusTypeTupleVariantTupleVariantTuple::destroy_2(this)
    }
}

impl rt::Destroy for StatusOr<tuple<VariantFlag>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple<VariantFlag>>) { <StatusOr<tuple<VariantFlag>>>::destroy_2(this) }
}

impl rt::Destroy for StatusOrI32VectorTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrI32VectorTuple) { StatusOrI32VectorTuple::destroy_5(this) }
}

impl rt::Destroy for StatusOrU8Tuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrU8Tuple) { StatusOrU8Tuple::destroy_2(this) }
}

impl rt::Destroy for StatusOr<tuple<u32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple<u32>>) { <StatusOr<tuple<u32>>>::destroy_2(this) }
}

impl rt::Destroy for StatusOr<VariantElementOfImplCorpusTypeI8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<VariantElementOfImplCorpusTypeI8>) {
        <StatusOr<VariantElementOfImplCorpusTypeI8>>::destroy_2(this)
    }
}

impl rt::Destroy for StatusOr<VariantCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<VariantCopyableAny>) { <StatusOr<VariantCopyableAny>>::destroy(this) }
}

impl rt::Destroy for StatusOr<VariantCopyableAnyListTuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<VariantCopyableAnyListTuple>) {
        <StatusOr<VariantCopyableAnyListTuple>>::destroy(this)
    }
}

impl rt::Destroy for StatusOr<VariantElementOfImplCorpusTypeElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<VariantElementOfImplCorpusTypeElementOfImplCorpusType>) {
        <StatusOr<VariantElementOfImplCorpusTypeElementOfImplCorpusType>>::destroy_2(this)
    }
}

impl rt::Destroy for StatusOr<VariantI32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<VariantI32>) { <StatusOr<VariantI32>>::destroy_2(this) }
}

impl rt::Destroy for StatusOr<VariantI8U8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<VariantI8U8>) { <StatusOr<VariantI8U8>>::destroy(this) }
}

impl rt::Destroy for StatusOr<VariantI8U16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<VariantI8U16>) { <StatusOr<VariantI8U16>>::destroy(this) }
}

impl rt::Destroy for StatusOr<VariantU32ElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<VariantU32ElementOfImplCorpusType>) {
        <StatusOr<VariantU32ElementOfImplCorpusType>>::destroy_2(this)
    }
}

impl rt::Destroy for StatusOr<VariantElementOfImplCorpusTypeVariantTuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<VariantElementOfImplCorpusTypeVariantTuple>) {
        <StatusOr<VariantElementOfImplCorpusTypeVariantTuple>>::destroy_2(this)
    }
}

impl rt::Destroy for StatusOr<VariantTupleVariantTupleVariantTupleListTuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<VariantTupleVariantTupleVariantTupleListTuple>) {
        <StatusOr<VariantTupleVariantTupleVariantTupleListTuple>>::destroy(this)
    }
}

impl rt::Destroy for StatusOrList {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrList) { StatusOrList::destroy(this) }
}

impl rt::Destroy for StatusOr<VariantElementOfImplCorpusTypeTupleTuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<VariantElementOfImplCorpusTypeTupleTuple>) {
        <StatusOr<VariantElementOfImplCorpusTypeTupleTuple>>::destroy_2(this)
    }
}

impl rt::Destroy for StatusOr<VariantFlag> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<VariantFlag>) { <StatusOr<VariantFlag>>::destroy_2(this) }
}

impl rt::Destroy for StatusOr<VectorRegexpDFAEdgeAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<VectorRegexpDFAEdgeAllocator>) {
        <StatusOr<VectorRegexpDFAEdgeAllocator>>::destroy(this)
    }
}

impl rt::Destroy for StatusOr<VectorI32Allocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<VectorI32Allocator>) { <StatusOr<VectorI32Allocator>>::destroy(this) }
}

impl rt::Destroy for StatusOr<VectorStringAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<VectorStringAllocator>) {
        <StatusOr<VectorStringAllocator>>::destroy_string(this)
    }
}

impl rt::Destroy for StatusOr<VectorWasmType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<VectorWasmType>) { <StatusOr<VectorWasmType>>::destroy(this) }
}

impl rt::Destroy for StatusOr<VectorU16Allocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<VectorU16Allocator>) { <StatusOr<VectorU16Allocator>>::destroy(this) }
}

impl rt::Destroy for StatusOrU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrU8) { StatusOrU8::destroy(this) }
}

impl rt::Destroy for StatusOr<u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<u32>) { <StatusOr<u32>>::destroy_2(this) }
}

impl rt::Destroy for StatusOr<u16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<u16>) { <StatusOr<u16>>::destroy_2(this) }
}
