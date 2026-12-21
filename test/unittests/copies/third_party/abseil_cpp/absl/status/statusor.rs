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
use crate::lib::array::array;
use crate::lib::list::{ListElementOfImplCorpusType, __list_node, list};
use crate::lib::memory::allocator;
use crate::lib::optional::{OptionalStringBasicString, nullopt_t};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleArray, TupleCopyableAnyTupleCopyableAny, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleElementOfImplCorpusTypeVariantList, TupleFlagVariant,
    TupleI32I32U8, TupleI32I32U8Allocator, TupleI8Variant, TupleTuple, TupleU8ListTupleU8, TupleU8ListU8, tuple,
    tuple_13, tuple_1_2, tuple_1_3, tuple_1_4,
};
use crate::lib::utility::{IN_PLACE, in_place_t};
use crate::lib::variant::{
    CopyAssignmentElementOfImplCorpusType, CopyAssignmentElementOfImplCorpusTypeTuple,
    CopyConstructorElementOfImplCorpusType, CopyConstructorStringTuple, TraitsElementOfImplCorpusType, TraitsString,
    VariantCopyableAny, VariantElementOfImplCorpusType, VariantI8TupleU16, VariantI8TupleU8, VariantVariant, variant,
    variant_2,
};
use crate::lib::vector::vector;
use crate::src::copies::lib::tuple::TupleBool;
use crate::test_::unittests::copies::lib::tuple::{
    TupleCopyableAny, TupleCopyableAnyCopyableAny, TupleElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeTuple, TupleElementOfImplCorpusTypeU8, TupleElementOfImplCorpusTypeVariant,
    TupleElementOfImplCorpusTypeVariantVariant, TupleF64, TupleI32VectorI32, TupleI8,
    TupleStringBasicStringCopyableAny, TupleStringBasicStringI8, TupleStringBasicStringString,
    TupleU8ElementOfImplCorpusType, TupleU8Tuple, TupleVariant,
};
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::{StatusOrData, StatusOrData_2};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::statusor::{
    StatusOr, StatusOrCopyableAnyList, StatusOrCopyableAnyTuple, StatusOrElementOfImplCorpusTypeTupleCopyableAny,
    StatusOrElementOfImplCorpusTypeTupleElementOfImplCorpusType, StatusOrElementOfImplCorpusTypeTupleVariant,
    StatusOrElementOfImplCorpusTypeVariantI32, StatusOrElementOfImplCorpusTypeVariantU32, StatusOrFlag, StatusOrI32,
    StatusOrI8, StatusOrString, StatusOrTuple, StatusOrVariant,
};
use crate::third_party::fuzztest::src::common::crashing_input_filename::InputFileComponents;
use crate::third_party::fuzztest::src::common::remote_file::RemoteFile;
use crate::third_party::fuzztest::src::common::remote_file_oss::LocalRemoteFile;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::{Configuration, TimeBudgetType};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFAEdge;
use rt::{Place as _, Ptr, Text as _};

impl StatusOr<bool, StatusOrData_2<bool>> {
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
    /// of passing absl::StatusCode::INTERNAL as a fallback.
    #[inline]
    pub unsafe fn construct_from_status_bool(&self, v: Ptr<Status>) {
        StatusOrData_2::<bool>::construct_from_status(self, v);
    }
}

impl StatusOr<CopyableAny> {
    /// Constructs the inner value `T` in-place using the provided args, using the
    /// `T(U)` (direct-initialization) constructor. This constructor is only valid
    /// if `T` can be constructed from a `U`. Can accept move or copy constructors.
    ///
    /// This constructor is explicit if `U` is not convertible to `T`. To avoid
    /// ambiguity, this constructor is disabled if `U` is a `StatusOr<J>`, where
    /// `J` is convertible to `T`.
    #[inline]
    pub unsafe fn construct_from_value_copyable_any(&self, u: Ptr<CopyableAny>) {
        self.construct_in_place_t_copyable_any_ref(IN_PLACE, u);
    }

    /// Constructs the inner value `T` in-place using the provided args, using the
    /// `T(args...)` constructor.
    pub unsafe fn construct_in_place_t_copyable_any_ref(&self, p1: in_place_t, args: Ptr<CopyableAny>) {
        StatusOrData::<CopyableAny>::construct_in_place_t_copyable_any_ref(self, IN_PLACE, args);
    }
}

impl StatusOr<OptionalStringBasicString> {
    #[inline]
    pub unsafe fn construct_from_value_nullopt_t(&self, u: nullopt_t) { self.construct_in_place_t_2(IN_PLACE, u); }
}

impl StatusOr<string_view> {
    #[inline]
    pub unsafe fn construct_from_value_i8(&self, u: Ptr<[i8; 12]>) { self.construct_in_place_t_i8(IN_PLACE, u); }

    #[inline]
    pub unsafe fn construct_from_value_string_view(&self, u: string_view) { self.construct_in_place_t(IN_PLACE, u); }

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
    pub unsafe fn value_or(&self, default_value: Ptr<[i8; 16]>) -> string_view { self.value_or_impl(default_value) }

    pub unsafe fn construct_in_place_t_i8(&self, p1: in_place_t, args: Ptr<[i8; 12]>) {
        StatusOrData::<string_view>::construct_in_place_t_i8(self, IN_PLACE, args);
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
/// `absl::StatusCode::OK` value); instead, the presence of an object of type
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
///      return absl::Status(absl::StatusCode::INVALID_ARGUMENT,
///                          "Arg must be positive");
///    }
///    return Foo(arg);
///  }
impl rt::Destroy for StatusOr<Duration> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<Duration>) { <StatusOr<Duration>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<bool, StatusOrData_2<bool>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<bool, StatusOrData_2<bool>>) {
        StatusOr::<bool, StatusOrData_2<bool>>::destroy(&*this)
    }
}

impl rt::Destroy for StatusOr<i8, StatusOrData_2<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<i8, StatusOrData_2<i8>>) {
        StatusOr::<i8, StatusOrData_2<i8>>::destroy(&*this)
    }
}

impl rt::Destroy for StatusOr<f64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<f64>) { <StatusOr<f64>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<Ptr<LocalRemoteFile>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<Ptr<LocalRemoteFile>>) {
        <StatusOr<Ptr<LocalRemoteFile>>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<CopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<CopyableAny>) { <StatusOr<CopyableAny>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<usize>) { <StatusOr<usize>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<InputFileComponents> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<InputFileComponents>) {
        <StatusOr<InputFileComponents>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<Ptr<RemoteFile>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<Ptr<RemoteFile>>) { <StatusOr<Ptr<RemoteFile>>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<TimeBudgetType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TimeBudgetType>) { <StatusOr<TimeBudgetType>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<ASTNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<ASTNode>) { <StatusOr<ASTNode>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<i32>) { <StatusOr<i32>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<array<i32, 4>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<array<i32, 4>>) { <StatusOr<array<i32, 4>>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<array<u8, 16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<array<u8, 16>>) { <StatusOr<array<u8, 16>>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<list<CopyableAny, allocator<CopyableAny>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<list<CopyableAny, allocator<CopyableAny>>>) {
        <StatusOr<list<CopyableAny, allocator<CopyableAny>>>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<list<ElementOfImplCorpusType, allocator<usize>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<list<ElementOfImplCorpusType, allocator<usize>>>) {
        <StatusOr<list<ElementOfImplCorpusType, allocator<usize>>>>::destroy::<allocator<__list_node<usize>>>(&*this)
    }
}

impl rt::Destroy for StatusOr<list<i32, allocator<i32>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<list<i32, allocator<i32>>>) {
        <StatusOr<list<i32, allocator<i32>>>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<list<TupleI8, allocator<TupleI8>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<list<TupleI8, allocator<TupleI8>>>) {
        <StatusOr<list<TupleI8, allocator<TupleI8>>>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<ListElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<ListElementOfImplCorpusType>) {
        <StatusOr<ListElementOfImplCorpusType>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut StatusOr<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>,
    ) {
        <StatusOr<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>>::destroy::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for StatusOr<list<TupleU8ListU8, allocator<TupleU8ListU8>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<list<TupleU8ListU8, allocator<TupleU8ListU8>>>) {
        <StatusOr<list<TupleU8ListU8, allocator<TupleU8ListU8>>>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut StatusOr<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>,
    ) {
        <StatusOr<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>>>::destroy::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for StatusOr<list<TupleI8Variant, allocator<TupleI8Variant>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<list<TupleI8Variant, allocator<TupleI8Variant>>>) {
        <StatusOr<list<TupleI8Variant, allocator<TupleI8Variant>>>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy
    for StatusOr<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut StatusOr<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
    ) {
        <StatusOr<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>>::destroy::<
            (),
        >(&*this)
    }
}

impl rt::Destroy
    for StatusOr<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut StatusOr<
            list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
        >,
    ) {
        <StatusOr<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy
    for StatusOr<
        list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut StatusOr<
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
        >,
    ) {
        <StatusOr<
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
        >>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut StatusOr<list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>>,
    ) {
        <StatusOr<list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>>>::destroy::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for StatusOr<list<VariantVariant, allocator<VariantVariant>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<list<VariantVariant, allocator<VariantVariant>>>) {
        <StatusOr<list<VariantVariant, allocator<VariantVariant>>>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<OptionalStringBasicString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<OptionalStringBasicString>) {
        <StatusOr<OptionalStringBasicString>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<string>) { <StatusOr<string>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<string_view> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<string_view>) { <StatusOr<string_view>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<TupleBool, StatusOrData_2<TupleBool>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleBool, StatusOrData_2<TupleBool>>) {
        StatusOr::<TupleBool, StatusOrData_2<TupleBool>>::destroy(&*this)
    }
}

impl rt::Destroy for StatusOr<TupleI8, StatusOrData_2<TupleI8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleI8, StatusOrData_2<TupleI8>>) {
        StatusOr::<TupleI8, StatusOrData_2<TupleI8>>::destroy(&*this)
    }
}

impl rt::Destroy for StatusOr<TupleF64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleF64>) { <StatusOr<TupleF64>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOrCopyableAnyTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrCopyableAnyTuple) { StatusOrCopyableAnyTuple::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<tuple<CopyableAny, CopyableAny, CopyableAny>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple<CopyableAny, CopyableAny, CopyableAny>>) {
        <StatusOr<tuple<CopyableAny, CopyableAny, CopyableAny>>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<TupleCopyableAnyCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleCopyableAnyCopyableAny>) {
        <StatusOr<TupleCopyableAnyCopyableAny>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<TupleCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleCopyableAny>) { <StatusOr<TupleCopyableAny>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>) {
        <StatusOr<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<TupleElementOfImplCorpusTypeCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleElementOfImplCorpusTypeCopyableAny>) {
        <StatusOr<TupleElementOfImplCorpusTypeCopyableAny>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOrElementOfImplCorpusTypeTupleCopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrElementOfImplCorpusTypeTupleCopyableAny) {
        StatusOrElementOfImplCorpusTypeTupleCopyableAny::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>) {
        <StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>) {
        <StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOrElementOfImplCorpusTypeTupleElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrElementOfImplCorpusTypeTupleElementOfImplCorpusType) {
        StatusOrElementOfImplCorpusTypeTupleElementOfImplCorpusType::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<tuple_13<ElementOfImplCorpusType, u8, bool>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_13<ElementOfImplCorpusType, u8, bool>>) {
        <StatusOr<tuple_13<ElementOfImplCorpusType, u8, bool>>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>) {
        <StatusOr<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>) {
        <StatusOr<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<TupleElementOfImplCorpusTypeU8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleElementOfImplCorpusTypeU8>) {
        <StatusOr<TupleElementOfImplCorpusTypeU8>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<tuple_1_3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_1_3>) { <StatusOr<tuple_1_3>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<tuple<ASTNode, CopyableAny, CopyableAny>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple<ASTNode, CopyableAny, CopyableAny>>) {
        <StatusOr<tuple<ASTNode, CopyableAny, CopyableAny>>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<tuple<i32, i32, tuple_1_2>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple<i32, i32, tuple_1_2>>) {
        <StatusOr<tuple<i32, i32, tuple_1_2>>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<TupleI32I32U8Allocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleI32I32U8Allocator>) {
        <StatusOr<TupleI32I32U8Allocator>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<TupleI32I32U8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleI32I32U8>) { <StatusOr<TupleI32I32U8>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<tuple_1_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_1_2>) { <StatusOr<tuple_1_2>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<TupleArray<array<i32, 4>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleArray<array<i32, 4>>>) {
        <StatusOr<TupleArray<array<i32, 4>>>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOrCopyableAnyList {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrCopyableAnyList) { StatusOrCopyableAnyList::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOrI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrI32) { StatusOrI32::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<TupleU8ListTupleU8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleU8ListTupleU8>) { <StatusOr<TupleU8ListTupleU8>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOrString {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrString) { StatusOrString::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOrElementOfImplCorpusTypeTupleVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrElementOfImplCorpusTypeTupleVariant) {
        StatusOrElementOfImplCorpusTypeTupleVariant::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<TupleVariant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleVariant>) { <StatusOr<TupleVariant>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOrTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrTuple) { StatusOrTuple::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<TupleU8ListU8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleU8ListU8>) { <StatusOr<TupleU8ListU8>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOrVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrVariant) { StatusOrVariant::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<TupleStringBasicStringCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleStringBasicStringCopyableAny>) {
        <StatusOr<TupleStringBasicStringCopyableAny>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<TupleStringBasicStringString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleStringBasicStringString>) {
        <StatusOr<TupleStringBasicStringString>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<TupleStringBasicStringI8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleStringBasicStringI8>) {
        <StatusOr<TupleStringBasicStringI8>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<TupleCopyableAnyTupleCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleCopyableAnyTupleCopyableAny>) {
        <StatusOr<TupleCopyableAnyTupleCopyableAny>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<TupleTuple<TupleCopyableAny>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleTuple<TupleCopyableAny>>) {
        <StatusOr<TupleTuple<TupleCopyableAny>>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<TupleTuple<tuple_1_3>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleTuple<tuple_1_3>>) {
        <StatusOr<TupleTuple<tuple_1_3>>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<TupleU8Tuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleU8Tuple>) { <StatusOr<TupleU8Tuple>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<TupleElementOfImplCorpusTypeTuple> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleElementOfImplCorpusTypeTuple>) {
        <StatusOr<TupleElementOfImplCorpusTypeTuple>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<TupleI8Variant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleI8Variant>) { <StatusOr<TupleI8Variant>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>) {
        <StatusOr<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<TupleElementOfImplCorpusTypeVariant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleElementOfImplCorpusTypeVariant>) {
        <StatusOr<TupleElementOfImplCorpusTypeVariant>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<TupleElementOfImplCorpusTypeVariantList> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleElementOfImplCorpusTypeVariantList>) {
        <StatusOr<TupleElementOfImplCorpusTypeVariantList>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<TupleElementOfImplCorpusTypeVariantVariant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleElementOfImplCorpusTypeVariantVariant>) {
        <StatusOr<TupleElementOfImplCorpusTypeVariantVariant>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<TupleFlagVariant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleFlagVariant>) { <StatusOr<TupleFlagVariant>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<TupleI32VectorI32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleI32VectorI32>) { <StatusOr<TupleI32VectorI32>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<TupleU8ElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<TupleU8ElementOfImplCorpusType>) {
        <StatusOr<TupleU8ElementOfImplCorpusType>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<tuple_1_4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<tuple_1_4>) { <StatusOr<tuple_1_4>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOrI8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrI8) { StatusOrI8::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<VariantCopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<VariantCopyableAny>) { <StatusOr<VariantCopyableAny>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<variant<TraitsString, CopyConstructorStringTuple>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<variant<TraitsString, CopyConstructorStringTuple>>) {
        <StatusOr<variant<TraitsString, CopyConstructorStringTuple>>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut StatusOr<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>,
    ) {
        <StatusOr<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>>>::destroy::<()>(
            &*this,
        )
    }
}

impl rt::Destroy for StatusOrElementOfImplCorpusTypeVariantI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrElementOfImplCorpusTypeVariantI32) {
        StatusOrElementOfImplCorpusTypeVariantI32::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<VariantI8TupleU8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<VariantI8TupleU8>) { <StatusOr<VariantI8TupleU8>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<VariantI8TupleU16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<VariantI8TupleU16>) { <StatusOr<VariantI8TupleU16>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOrElementOfImplCorpusTypeVariantU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrElementOfImplCorpusTypeVariantU32) {
        StatusOrElementOfImplCorpusTypeVariantU32::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<variant_2<8, CopyAssignmentElementOfImplCorpusType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<variant_2<8, CopyAssignmentElementOfImplCorpusType>>) {
        <StatusOr<variant_2<8, CopyAssignmentElementOfImplCorpusType>>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<VariantElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<VariantElementOfImplCorpusType>) {
        <StatusOr<VariantElementOfImplCorpusType>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<VariantVariant> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<VariantVariant>) { <StatusOr<VariantVariant>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>) {
        <StatusOr<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOrFlag {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOrFlag) { StatusOrFlag::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>) {
        <StatusOr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<vector<i32, allocator<i32>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<vector<i32, allocator<i32>>>) {
        <StatusOr<vector<i32, allocator<i32>>>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<vector<string, allocator<string>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<vector<string, allocator<string>>>) {
        <StatusOr<vector<string, allocator<string>>>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<vector<u8, allocator<u8>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<vector<u8, allocator<u8>>>) {
        <StatusOr<vector<u8, allocator<u8>>>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<vector<u16, allocator<u16>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<vector<u16, allocator<u16>>>) {
        <StatusOr<vector<u16, allocator<u16>>>>::destroy::<()>(&*this)
    }
}

impl rt::Destroy for StatusOr<u8, StatusOrData_2<u8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<u8, StatusOrData_2<u8>>) {
        StatusOr::<u8, StatusOrData_2<u8>>::destroy(&*this)
    }
}

impl rt::Destroy for StatusOr<u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<u32>) { <StatusOr<u32>>::destroy::<()>(&*this) }
}

impl rt::Destroy for StatusOr<u16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr<u16>) { <StatusOr<u16>>::destroy::<()>(&*this) }
}

impl StatusOr<Configuration> {
    pub unsafe fn construct_in_place_t_configuration(&self, p1: in_place_t, args: Ptr<Configuration>) {
        StatusOrData::<Configuration>::construct_in_place_t_configuration(self, IN_PLACE, args);
    }
}

impl StatusOr<ASTNode> {
    pub unsafe fn construct_in_place_t_ast_node(&self, p1: in_place_t, args: Ptr<ASTNode>) {
        StatusOrData::<ASTNode>::construct_in_place_t_ast_node(self, IN_PLACE, args);
    }
}

impl StatusOr<TupleCopyableAnyCopyableAny> {
    pub unsafe fn construct_in_place_t_copyable_any_tuple(
        &self,
        p1: in_place_t,
        args: Ptr<TupleCopyableAnyCopyableAny>,
    ) {
        StatusOrData::<TupleCopyableAnyCopyableAny>::construct_in_place_t_copyable_any_tuple(self, IN_PLACE, args);
    }
}

impl StatusOr<TupleCopyableAny> {
    pub unsafe fn construct_in_place_t_copyable_any_tuple(&self, p1: in_place_t, args: Ptr<TupleCopyableAny>) {
        StatusOrData::<TupleCopyableAny>::construct_in_place_t_copyable_any_tuple(self, IN_PLACE, args);
    }
}

impl StatusOr<TupleElementOfImplCorpusTypeCopyableAny> {
    pub unsafe fn construct_in_place_t_element_of_impl_corpus_type(
        &self,
        p1: in_place_t,
        args: Ptr<TupleElementOfImplCorpusTypeCopyableAny>,
    ) {
        StatusOrData::<TupleElementOfImplCorpusTypeCopyableAny>::construct_in_place_t_element_of_impl_corpus_type(
            self, IN_PLACE, args,
        );
    }
}

impl StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny> {
    pub unsafe fn construct_in_place_t_element_of_impl_corpus_type(
        &self,
        p1: in_place_t,
        args: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
    ) {
        StatusOrData::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>::construct_in_place_t_element_of_impl_corpus_type(self, IN_PLACE, args);
    }
}

impl StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2> {
    pub unsafe fn construct_in_place_t_element_of_impl_corpus_type(
        &self,
        p1: in_place_t,
        args: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
    ) {
        StatusOrData::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>::construct_in_place_t_element_of_impl_corpus_type(self, IN_PLACE, args);
    }
}

impl StatusOr<TupleVariant> {
    pub unsafe fn construct_in_place_t_tuple(&self, p1: in_place_t, args: Ptr<TupleVariant>) {
        StatusOrData::<TupleVariant>::construct_in_place_t_tuple(self, IN_PLACE, args);
    }
}

impl StatusOr<TupleU8ListU8> {
    pub unsafe fn construct_in_place_t_u8(&self, p1: in_place_t, args: Ptr<TupleU8ListU8>) {
        StatusOrData::<TupleU8ListU8>::construct_in_place_t_u8(self, IN_PLACE, args);
    }
}

impl StatusOr<TupleStringBasicStringCopyableAny> {
    pub unsafe fn construct_in_place_t_string(&self, p1: in_place_t, args: Ptr<TupleStringBasicStringCopyableAny>) {
        StatusOrData::<TupleStringBasicStringCopyableAny>::construct_in_place_t_string(self, IN_PLACE, args);
    }
}

impl StatusOr<TupleStringBasicStringString> {
    pub unsafe fn construct_in_place_t_string(&self, p1: in_place_t, args: Ptr<TupleStringBasicStringString>) {
        StatusOrData::<TupleStringBasicStringString>::construct_in_place_t_string(self, IN_PLACE, args);
    }
}

impl StatusOr<TupleStringBasicStringI8> {
    pub unsafe fn construct_in_place_t_string(&self, p1: in_place_t, args: Ptr<TupleStringBasicStringI8>) {
        StatusOrData::<TupleStringBasicStringI8>::construct_in_place_t_string(self, IN_PLACE, args);
    }
}

impl StatusOr<TupleTuple<TupleCopyableAny>> {
    pub unsafe fn construct_in_place_t_copyable_any_tuple_tuple(
        &self,
        p1: in_place_t,
        args: Ptr<TupleTuple<TupleCopyableAny>>,
    ) {
        StatusOrData::<TupleTuple<TupleCopyableAny>>::construct_in_place_t_copyable_any_tuple_tuple(
            self, IN_PLACE, args,
        );
    }
}

impl StatusOr<TupleU8Tuple> {
    pub unsafe fn construct_in_place_t_u8_list(&self, p1: in_place_t, args: Ptr<TupleU8Tuple>) {
        StatusOrData::<TupleU8Tuple>::construct_in_place_t_u8_list(self, IN_PLACE, args);
    }
}

impl StatusOr<TupleI32VectorI32> {
    pub unsafe fn construct_in_place_t_i32(&self, p1: in_place_t, args: Ptr<TupleI32VectorI32>) {
        StatusOrData::<TupleI32VectorI32>::construct_in_place_t_i32(self, IN_PLACE, args);
    }
}

impl StatusOr<VariantElementOfImplCorpusType> {
    pub unsafe fn construct_in_place_t_element_of_impl_corpus_type_variant(
        &self,
        p1: in_place_t,
        args: Ptr<VariantElementOfImplCorpusType>,
    ) {
        StatusOrData::<VariantElementOfImplCorpusType>::construct_in_place_t_element_of_impl_corpus_type_variant(
            self, IN_PLACE, args,
        );
    }
}
