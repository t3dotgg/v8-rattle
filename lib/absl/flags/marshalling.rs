//
//  Copyright 2019 The Abseil Authors.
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
// File: marshalling.h
// -----------------------------------------------------------------------------
//
// This header file defines the API for extending Abseil flag support to
// custom types, and defines the set of overloads for fundamental types.
//
// Out of the box, the Abseil flags library supports the following types:
//
// * `bool`
// * `int16_t`
// * `uint16_t`
// * `int32_t`
// * `uint32_t`
// * `int64_t`
// * `uint64_t`
// * `float`
// * `double`
// * `std::string`
// * `std::vector<std::string>`
// * `std::optional<T>`
// * `absl::LogSeverity` (provided natively for layering reasons)
//
// Note that support for integral types is implemented using overloads for
// variable-width fundamental types (`short`, `int`, `long`, etc.). However,
// you should prefer the fixed-width integral types (`int32_t`, `uint64_t`,
// etc.) we've noted above within flag definitions.
//
// In addition, several Abseil libraries provide their own custom support for
// Abseil flags. Documentation for these formats is provided in the type's
// `AbslParseFlag()` definition.
//
// The Abseil time library provides the following support for civil time values:
//
// * `absl::CivilSecond`
// * `absl::CivilMinute`
// * `absl::CivilHour`
// * `absl::CivilDay`
// * `absl::CivilMonth`
// * `absl::CivilYear`
//
// and also provides support for the following absolute time values:
//
// * `absl::Duration`
// * `absl::Time`
//
// Additional support for Abseil types will be noted here as it is added.
//
// You can also provide your own custom flags by adding overloads for
// `AbslParseFlag()` and `AbslUnparseFlag()` to your type definitions. (See
// below.)
//
// -----------------------------------------------------------------------------
// Optional Flags
// -----------------------------------------------------------------------------
//
// The Abseil flags library supports flags of type `std::optional<T>` where
// `T` is a type of one of the supported flags. We refer to this flag type as
// an "optional flag." An optional flag is either "valueless", holding no value
// of type `T` (indicating that the flag has not been set) or a value of type
// `T`. The valueless state in C++ code is represented by a value of
// `std::nullopt` for the optional flag.
//
// Using `std::nullopt` as an optional flag's default value allows you to check
// whether such a flag was ever specified on the command line:
//
//   if (absl::GetFlag(FLAGS_foo).has_value()) {
//     // flag was set on command line
//   } else {
//     // flag was not passed on command line
//   }
//
// Using an optional flag in this manner avoids common workarounds for
// indicating such an unset flag (such as using sentinel values to indicate this
// state).
//
// An optional flag also allows a developer to pass a flag in an "unset"
// valueless state on the command line, allowing the flag to later be set in
// binary logic. An optional flag's valueless state is indicated by the special
// notation of passing the value as an empty string through the syntax `--flag=`
// or `--flag ""`.
//
//   $ binary_with_optional --flag_in_unset_state=
//   $ binary_with_optional --flag_in_unset_state ""
//
// Note: as a result of the above syntax requirements, an optional flag cannot
// be set to a `T` of any value which unparses to the empty string.
//
// -----------------------------------------------------------------------------
// Adding Type Support for Abseil Flags
// -----------------------------------------------------------------------------
//
// To add support for your user-defined type, add overloads of `AbslParseFlag()`
// and `AbslUnparseFlag()` as free (non-member) functions to your type. If `T`
// is a class type, these functions can be friend function definitions. These
// overloads must be added to the same namespace where the type is defined, so
// that they can be discovered by Argument-Dependent Lookup (ADL).
//
// Example:
//
//   namespace foo {
//
//   enum OutputMode { kPlainText, kHtml };
//
//   // AbslParseFlag converts from a string to OutputMode.
//   // Must be in same namespace as OutputMode.
//
//   // Parses an OutputMode from the command line flag value `text`. Returns
//   // `true` and sets `*mode` on success; returns `false` and sets `*error`
//   // on failure.
//   bool AbslParseFlag(absl::string_view text,
//                      OutputMode* mode,
//                      std::string* error) {
//     if (text == "plaintext") {
//       *mode = kPlainText;
//       return true;
//     }
//     if (text == "html") {
//       *mode = kHtml;
//      return true;
//     }
//     *error = "unknown value for enumeration";
//     return false;
//  }
//
//  // AbslUnparseFlag converts from an OutputMode to a string.
//  // Must be in same namespace as OutputMode.
//
//  // Returns a textual flag value corresponding to the OutputMode `mode`.
//  std::string AbslUnparseFlag(OutputMode mode) {
//    switch (mode) {
//      case kPlainText: return "plaintext";
//      case kHtml: return "html";
//    }
//    return absl::StrCat(mode);
//  }
//
// Notice that neither `AbslParseFlag()` nor `AbslUnparseFlag()` are class
// members, but free functions. `AbslParseFlag/AbslUnparseFlag()` overloads
// for a type should only be declared in the same file and namespace as said
// type. The proper `AbslParseFlag/AbslUnparseFlag()` implementations for a
// given type will be discovered via Argument-Dependent Lookup (ADL).
//
// `AbslParseFlag()` may need, in turn, to parse simpler constituent types
// using `absl::ParseFlag()`. For example, a custom struct `MyFlagType`
// consisting of a `std::pair<int, std::string>` would add an `AbslParseFlag()`
// overload for its `MyFlagType` like so:
//
// Example:
//
//   namespace my_flag_type {
//
//   struct MyFlagType {
//     std::pair<int, std::string> my_flag_data;
//   };
//
//   bool AbslParseFlag(absl::string_view text, MyFlagType* flag,
//                      std::string* err);
//
//   std::string AbslUnparseFlag(const MyFlagType&);
//
//   // Within the implementation, `AbslParseFlag()` will, in turn invoke
//   // `absl::ParseFlag()` on its constituent `int` and `std::string` types
//   // (which have built-in Abseil flag support).
//
//   bool AbslParseFlag(absl::string_view text, MyFlagType* flag,
//                      std::string* err) {
//     std::pair<absl::string_view, absl::string_view> tokens =
//         absl::StrSplit(text, ',');
//     if (!absl::ParseFlag(tokens.first, &flag->my_flag_data.first, err))
//         return false;
//     if (!absl::ParseFlag(tokens.second, &flag->my_flag_data.second, err))
//         return false;
//     return true;
//   }
//
//   // Similarly, for unparsing, we can simply invoke `absl::UnparseFlag()` on
//   // the constituent types.
//   std::string AbslUnparseFlag(const MyFlagType& flag) {
//     return absl::StrCat(absl::UnparseFlag(flag.my_flag_data.first),
//                         ",",
//                         absl::UnparseFlag(flag.my_flag_data.second));
//   }
//
// From third_party/abseil-cpp/absl/flags/marshalling.h

use crate::imports;
use crate::imports::{absl_parse_flag, absl_parse_flag_duration, absl_unparse_flag_duration, unparse_usize};
use crate::lib::absl::time::time::Duration;
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalStorageBaseStringBasicString, OptionalStringBasicString, optional};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::third_party::fuzztest::src::fuzztest::internal::configuration;
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::TimeBudgetType;

pub trait AbslParseFlag<T, T_2>: Sized {
    unsafe fn absl_parse_flag(text: basic_string_view<i8, CharTraitsI8>, f: *mut T, err: *mut basic_string<i8>)
    -> bool;
}

pub unsafe fn absl_parse_flag_bool(
    text: basic_string_view<i8, CharTraitsI8>,
    f: *mut optional<bool>,
    err: *mut basic_string<i8>,
) -> bool {
    if text.empty() {
        optional::<bool>::assign(f, NULLOPT);
        return true;
    }
    let mut value = false;
    if !parse_flag_bool(text, &raw mut value, err) {
        return false;
    }
    *f = optional::<bool>::from_v(value);
    true
}

pub unsafe fn absl_parse_flag_string(
    text: basic_string_view<i8, CharTraitsI8>,
    f: *mut OptionalStringBasicString,
    err: *mut basic_string<i8>,
) -> bool {
    if text.empty() {
        OptionalStringBasicString::assign(f, NULLOPT);
        return true;
    }
    rt::object!(basic_string<i8>, value = <basic_string<i8>>::construct());
    if !parse_flag_string(text, value, err) {
        return false;
    }
    OptionalStringBasicString::assign_v_string::<*mut basic_string<i8>>(f, value);
    true
}

pub unsafe fn absl_parse_flag_usize(
    text: basic_string_view<i8, CharTraitsI8>,
    f: *mut optional<usize>,
    err: *mut basic_string<i8>,
) -> bool {
    if text.empty() {
        optional::<usize>::assign(f, NULLOPT);
        return true;
    }
    let mut value: usize = 0;
    if !parse_flag_usize(text, &raw mut value, err) {
        return false;
    }
    optional::<usize>::assign_move(f, &mut optional::<usize>::from_v(value));
    true
}

impl AbslParseFlag<optional<bool>, bool> for basic_string_view<i8, CharTraitsI8> {
    #[inline(always)]
    unsafe fn absl_parse_flag(text: Self, f: *mut optional<bool>, err: *mut basic_string<i8>) -> bool {
        absl_parse_flag_bool(text, f, err)
    }
}

impl AbslParseFlag<OptionalStringBasicString, basic_string<i8>> for basic_string_view<i8, CharTraitsI8> {
    #[inline(always)]
    unsafe fn absl_parse_flag(text: Self, f: *mut OptionalStringBasicString, err: *mut basic_string<i8>) -> bool {
        absl_parse_flag_string(text, f, err)
    }
}

impl AbslParseFlag<optional<usize>, usize> for basic_string_view<i8, CharTraitsI8> {
    #[inline(always)]
    unsafe fn absl_parse_flag(text: Self, f: *mut optional<usize>, err: *mut basic_string<i8>) -> bool {
        absl_parse_flag_usize(text, f, err)
    }
}

pub unsafe fn invoke_parse_flag_duration(
    input: basic_string_view<i8, CharTraitsI8>,
    dst: *mut Duration,
    err: *mut basic_string<i8>,
) -> bool {
    // Comment on next line provides a good compiler error message if T
    // does not have AbslParseFlag(absl::string_view, T*, std::string*).
    // Is T missing AbslParseFlag?
    absl_parse_flag_duration(input, dst, err)
}

pub unsafe fn invoke_parse_flag_bool(
    input: basic_string_view<i8, CharTraitsI8>,
    dst: *mut bool,
    err: *mut basic_string<i8>,
) -> bool {
    // Comment on next line provides a good compiler error message if T
    // does not have AbslParseFlag(absl::string_view, T*, std::string*).
    // Is T missing AbslParseFlag?
    absl_parse_flag(input, dst, err)
}

pub unsafe fn invoke_parse_flag_time_budget_type(
    input: basic_string_view<i8, CharTraitsI8>,
    dst: *mut TimeBudgetType,
    err: *mut basic_string<i8>,
) -> bool {
    // Comment on next line provides a good compiler error message if T
    // does not have AbslParseFlag(absl::string_view, T*, std::string*).
    // Is T missing AbslParseFlag?
    configuration::absl_parse_flag(input, dst, err)
}

pub unsafe fn invoke_parse_flag<T: Copy, U: Copy>(
    input: basic_string_view<i8, CharTraitsI8>,
    dst: *mut T,
    err: *mut basic_string<i8>,
) -> bool
where
    basic_string_view<i8, CharTraitsI8>: AbslParseFlag<T, U>,
{
    // Comment on next line provides a good compiler error message if T
    // does not have AbslParseFlag(absl::string_view, T*, std::string*).
    // Is T missing AbslParseFlag?
    <basic_string_view<i8, CharTraitsI8> as AbslParseFlag<T, U>>::absl_parse_flag(input, dst, err)
}

pub unsafe fn invoke_parse_flag_string(
    input: basic_string_view<i8, CharTraitsI8>,
    dst: *mut basic_string<i8>,
    err: *mut basic_string<i8>,
) -> bool {
    // Comment on next line provides a good compiler error message if T
    // does not have AbslParseFlag(absl::string_view, T*, std::string*).
    // Is T missing AbslParseFlag?
    imports::absl_parse_flag_string(input, dst, err)
}

pub unsafe fn invoke_parse_flag_usize(
    input: basic_string_view<i8, CharTraitsI8>,
    dst: *mut usize,
    err: *mut basic_string<i8>,
) -> bool {
    // Comment on next line provides a good compiler error message if T
    // does not have AbslParseFlag(absl::string_view, T*, std::string*).
    // Is T missing AbslParseFlag?
    imports::absl_parse_flag_usize(input, dst, err)
}

pub unsafe fn absl_unparse_flag<T: Copy>(ret: *mut basic_string<i8>, f: *const optional<T>)
where
    *mut basic_string<i8>: UnparseFlag<T>,
{
    if (*f).base.base.base.base.base.has_value() {
        <*mut basic_string<i8> as UnparseFlag<T>>::unparse_flag(ret, *optional::<T>::deref(f));
    } else {
        <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
    }
}

pub trait AbslUnparseFlag<T, T_2>: Sized {
    unsafe fn absl_unparse_flag(ret: *mut basic_string<i8>, f: *const T);
}

pub unsafe fn absl_unparse_flag_string(ret: *mut basic_string<i8>, f: *const OptionalStringBasicString) {
    if OptionalStorageBaseStringBasicString::has_value_2(&raw const (*f).base.base.base.base.base) {
        unparse_flag_string(ret, OptionalStringBasicString::deref(f));
    } else {
        <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
    }
}

impl<T: Copy> AbslUnparseFlag<optional<T>, T> for *mut basic_string<i8>
where
    Self: UnparseFlag<T>,
{
    #[inline(always)]
    unsafe fn absl_unparse_flag(ret: Self, f: *const optional<T>) { absl_unparse_flag::<T>(ret, f) }
}

impl AbslUnparseFlag<OptionalStringBasicString, basic_string<i8>> for *mut basic_string<i8> {
    #[inline(always)]
    unsafe fn absl_unparse_flag(ret: Self, f: *const OptionalStringBasicString) { absl_unparse_flag_string(ret, f) }
}

pub trait Unparse<T, T_2, U>: Sized {
    unsafe fn unparse(ret: *mut basic_string<i8>, v: T);
}

pub unsafe fn unparse_duration(ret: *mut basic_string<i8>, v: Duration) {
    // Comment on next line provides a good compiler error message if T does not
    // have UnparseFlag.
    // Is T missing AbslUnparseFlag?
    absl_unparse_flag_duration(ret, v);
}

pub unsafe fn unparse_time_budget_type(ret: *mut basic_string<i8>, v: TimeBudgetType) {
    // Comment on next line provides a good compiler error message if T does not
    // have UnparseFlag.
    // Is T missing AbslUnparseFlag?
    configuration::absl_unparse_flag(ret, v);
}

pub unsafe fn unparse<T: Copy, U: Copy>(ret: *mut basic_string<i8>, v: *const T)
where
    *mut basic_string<i8>: AbslUnparseFlag<T, U>,
{
    // Comment on next line provides a good compiler error message if T does not
    // have UnparseFlag.
    // Is T missing AbslUnparseFlag?
    <*mut basic_string<i8> as AbslUnparseFlag<T, U>>::absl_unparse_flag(ret, v);
}

pub unsafe fn unparse_string(ret: *mut basic_string<i8>, v: *const basic_string<i8>) {
    // Comment on next line provides a good compiler error message if T does not
    // have UnparseFlag.
    // Is T missing AbslUnparseFlag?
    imports::absl_unparse_flag(ret, <basic_string<i8>>::to_string_view(v));
}

impl Unparse<Duration, Duration, ()> for *mut basic_string<i8> {
    #[inline(always)]
    unsafe fn unparse(ret: Self, v: Duration) { unparse_duration(ret, v) }
}

impl Unparse<TimeBudgetType, TimeBudgetType, ()> for *mut basic_string<i8> {
    #[inline(always)]
    unsafe fn unparse(ret: Self, v: TimeBudgetType) { unparse_time_budget_type(ret, v) }
}

impl<T: Copy, U: Copy> Unparse<*const T, T, U> for *mut basic_string<i8>
where
    Self: AbslUnparseFlag<T, U>,
{
    #[inline(always)]
    unsafe fn unparse(ret: Self, v: *const T) { unparse::<T, U>(ret, v) }
}

/// Forward declaration to be used inside composable flag parse/unparse
/// implementations
/// parse_flag()
///
/// Parses a string value into a flag value of type `T`. Do not add overloads of
/// this function for your type directly; instead, add an `AbslParseFlag()`
/// free function as documented above.
///
/// Some implementations of `AbslParseFlag()` for types which consist of other,
/// constituent types which already have Abseil flag support, may need to call
/// `absl::parse_flag()` on those consituent string values. (See above.)
#[inline]
pub unsafe fn parse_flag_duration(
    input: basic_string_view<i8, CharTraitsI8>,
    dst: *mut Duration,
    error: *mut basic_string<i8>,
) -> bool {
    invoke_parse_flag_duration(input, dst, error)
}

#[inline]
pub unsafe fn parse_flag_bool(
    input: basic_string_view<i8, CharTraitsI8>,
    dst: *mut bool,
    error: *mut basic_string<i8>,
) -> bool {
    invoke_parse_flag_bool(input, dst, error)
}

#[inline]
pub unsafe fn parse_flag_time_budget_type(
    input: basic_string_view<i8, CharTraitsI8>,
    dst: *mut TimeBudgetType,
    error: *mut basic_string<i8>,
) -> bool {
    invoke_parse_flag_time_budget_type(input, dst, error)
}

#[inline]
pub unsafe fn parse_flag<T: Copy, U: Copy>(
    input: basic_string_view<i8, CharTraitsI8>,
    dst: *mut T,
    error: *mut basic_string<i8>,
) -> bool
where
    basic_string_view<i8, CharTraitsI8>: AbslParseFlag<T, U>,
{
    invoke_parse_flag::<T, U>(input, dst, error)
}

#[inline]
pub unsafe fn parse_flag_string(
    input: basic_string_view<i8, CharTraitsI8>,
    dst: *mut basic_string<i8>,
    error: *mut basic_string<i8>,
) -> bool {
    invoke_parse_flag_string(input, dst, error)
}

#[inline]
pub unsafe fn parse_flag_usize(
    input: basic_string_view<i8, CharTraitsI8>,
    dst: *mut usize,
    error: *mut basic_string<i8>,
) -> bool {
    invoke_parse_flag_usize(input, dst, error)
}

/// UnparseFlag()
///
/// Unparses a flag value of type `T` into a string value. Do not add overloads
/// of this function for your type directly; instead, add an `AbslUnparseFlag()`
/// free function as documented above.
///
/// Some implementations of `AbslUnparseFlag()` for types which consist of other,
/// constituent types which already have Abseil flag support, may want to call
/// `absl::UnparseFlag()` on those constituent types. (See above.)
#[inline]
pub unsafe fn unparse_flag<T: Copy, T_2: Copy, U: Copy>(ret: *mut basic_string<i8>, v: T)
where
    *mut basic_string<i8>: Unparse<T, T_2, U>,
{
    <*mut basic_string<i8> as Unparse<T, T_2, U>>::unparse(ret, v);
}

pub trait UnparseFlag<T>: Sized {
    unsafe fn unparse_flag(ret: *mut basic_string<i8>, v: T);
}

#[inline]
pub unsafe fn unparse_flag_bool(ret: *mut basic_string<i8>, v: bool) { imports::unparse(ret, v); }

#[inline]
pub unsafe fn unparse_flag_string(ret: *mut basic_string<i8>, v: *const basic_string<i8>) { unparse_string(ret, v); }

#[inline]
pub unsafe fn unparse_flag_usize(ret: *mut basic_string<i8>, v: usize) { unparse_usize(ret, v); }

impl UnparseFlag<bool> for *mut basic_string<i8> {
    #[inline(always)]
    unsafe fn unparse_flag(ret: Self, v: bool) { unparse_flag_bool(ret, v) }
}

impl UnparseFlag<usize> for *mut basic_string<i8> {
    #[inline(always)]
    unsafe fn unparse_flag(ret: Self, v: usize) { unparse_flag_usize(ret, v) }
}
