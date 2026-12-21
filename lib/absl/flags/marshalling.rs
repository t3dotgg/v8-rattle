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
use crate::lib::optional::{
    NULLOPT, OptionalStringBasicString, __optional_destruct_base, __optional_storage_base, optional_2,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::third_party::fuzztest::src::fuzztest::internal::configuration;
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::TimeBudgetType;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn absl_parse_flag_bool(text: string_view, f: Ptr<optional_2<bool>>, err: Ptr<string>) -> bool {
    if text.empty() {
        f.assign(NULLOPT);
        return true;
    }
    let mut value = false;
    if !parse_flag(text, value.p(), err) {
        return false;
    }
    *f.m() = optional_2::from_value(value);
    true
}

pub unsafe fn absl_parse_flag_string(text: string_view, f: Ptr<OptionalStringBasicString>, err: Ptr<string>) -> bool {
    if text.empty() {
        f.assign(NULLOPT);
        return true;
    }
    rt::scoped!(string, value = string::new());
    if !parse_flag(text, value.p(), err) {
        return false;
    }
    f.assign_value_string_basic_string_2(value.p());
    true
}

pub unsafe fn absl_parse_flag_usize(text: string_view, f: Ptr<optional_2<usize>>, err: Ptr<string>) -> bool {
    if text.empty() {
        f.assign(NULLOPT);
        return true;
    }
    let mut value: usize = 0;
    if !parse_flag(text, value.p(), err) {
        return false;
    }
    f.assign_move(Ptr::to(&mut optional_2::from_value(value)));
    true
}

rt::forward!(string_view as AbslParseFlag<optional_2<bool>, bool>: absl_parse_flag(text: Self, f: Ptr<optional_2<bool>>, err: Ptr<string>) -> bool = absl_parse_flag_bool);
rt::forward!(string_view as AbslParseFlag<OptionalStringBasicString, string>: absl_parse_flag(text: Self, f: Ptr<OptionalStringBasicString>, err: Ptr<string>) -> bool = absl_parse_flag_string);
rt::forward!(string_view as AbslParseFlag<optional_2<usize>, usize>: absl_parse_flag(text: Self, f: Ptr<optional_2<usize>>, err: Ptr<string>) -> bool = absl_parse_flag_usize);

pub trait AbslParseFlag<T, T_2>: Sized {
    unsafe fn absl_parse_flag(text: string_view, f: Ptr<T>, err: Ptr<string>) -> bool;
}

pub unsafe fn invoke_parse_flag_duration(input: string_view, dst: Ptr<Duration>, err: Ptr<string>) -> bool {
    // Comment on next line provides a good compiler error message if T
    // does not have AbslParseFlag(absl::string_view, T*, std::string*).
    // Is T missing AbslParseFlag?
    absl_parse_flag_duration(rt::same_bytes(input), dst.raw(), err.raw())
}

pub unsafe fn invoke_parse_flag_bool(input: string_view, dst: Ptr<bool>, err: Ptr<string>) -> bool {
    // Comment on next line provides a good compiler error message if T
    // does not have AbslParseFlag(absl::string_view, T*, std::string*).
    // Is T missing AbslParseFlag?
    absl_parse_flag(rt::same_bytes(input), dst.raw(), err.raw())
}

pub unsafe fn invoke_parse_flag_time_budget_type(
    input: string_view,
    dst: Ptr<TimeBudgetType>,
    err: Ptr<string>,
) -> bool {
    // Comment on next line provides a good compiler error message if T
    // does not have AbslParseFlag(absl::string_view, T*, std::string*).
    // Is T missing AbslParseFlag?
    configuration::absl_parse_flag(input, dst, err)
}

pub unsafe fn invoke_parse_flag<T: Copy, U: Copy>(input: string_view, dst: Ptr<T>, err: Ptr<string>) -> bool
where
    string_view: AbslParseFlag<T, U>,
{
    // Comment on next line provides a good compiler error message if T
    // does not have AbslParseFlag(absl::string_view, T*, std::string*).
    // Is T missing AbslParseFlag?
    <string_view as AbslParseFlag<T, U>>::absl_parse_flag(input, dst, err)
}

pub unsafe fn invoke_parse_flag_string(input: string_view, dst: Ptr<string>, err: Ptr<string>) -> bool {
    // Comment on next line provides a good compiler error message if T
    // does not have AbslParseFlag(absl::string_view, T*, std::string*).
    // Is T missing AbslParseFlag?
    imports::absl_parse_flag_string(rt::same_bytes(input), dst.raw(), err.raw())
}

pub unsafe fn invoke_parse_flag_usize(input: string_view, dst: Ptr<usize>, err: Ptr<string>) -> bool {
    // Comment on next line provides a good compiler error message if T
    // does not have AbslParseFlag(absl::string_view, T*, std::string*).
    // Is T missing AbslParseFlag?
    imports::absl_parse_flag_usize(rt::same_bytes(input), dst.raw(), err.raw())
}

rt::forward!(string_view as InvokeParseFlag<Duration>: invoke_parse_flag(input: Self, dst: Ptr<Duration>, err: Ptr<string>) -> bool = invoke_parse_flag_duration);
rt::forward!(string_view as InvokeParseFlag<bool>: invoke_parse_flag(input: Self, dst: Ptr<bool>, err: Ptr<string>) -> bool = invoke_parse_flag_bool);
rt::forward!(string_view as InvokeParseFlag<TimeBudgetType>: invoke_parse_flag(input: Self, dst: Ptr<TimeBudgetType>, err: Ptr<string>) -> bool = invoke_parse_flag_time_budget_type);

impl<T: Copy> InvokeParseFlag<optional_2<T>> for string_view
where
    Self: AbslParseFlag<optional_2<T>, T>,
{
    #[inline(always)]
    unsafe fn invoke_parse_flag(input: Self, dst: Ptr<optional_2<T>>, err: Ptr<string>) -> bool {
        invoke_parse_flag::<optional_2<T>, T>(input, dst, err)
    }
}

rt::forward!(string_view as InvokeParseFlag<OptionalStringBasicString>: invoke_parse_flag(input: Self, dst: Ptr<OptionalStringBasicString>, err: Ptr<string>) -> bool = invoke_parse_flag::<OptionalStringBasicString, string>);
rt::forward!(string_view as InvokeParseFlag<string>: invoke_parse_flag(input: Self, dst: Ptr<string>, err: Ptr<string>) -> bool = invoke_parse_flag_string);
rt::forward!(string_view as InvokeParseFlag<usize>: invoke_parse_flag(input: Self, dst: Ptr<usize>, err: Ptr<string>) -> bool = invoke_parse_flag_usize);

pub unsafe fn absl_unparse_flag<T: Copy>(ret: Ptr<string>, f: Ptr<optional_2<T>>)
where
    Ptr<string>: UnparseFlag<T>,
{
    if f.has_value() {
        <Ptr<string> as UnparseFlag<T>>::unparse_flag(ret, *(*f).deref());
    } else {
        *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
    }
}

pub unsafe fn absl_unparse_flag_string(ret: Ptr<string>, f: Ptr<OptionalStringBasicString>) {
    if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(&f.base) {
        unparse_flag_string(ret, (*f).deref());
    } else {
        *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
    }
}

pub trait UnparseFlag<T>: Sized {
    unsafe fn unparse_flag(ret: Ptr<string>, v: T);
}

impl<T: Copy> AbslUnparseFlag<optional_2<T>, T> for Ptr<string>
where
    Self: UnparseFlag<T>,
{
    #[inline(always)]
    unsafe fn absl_unparse_flag(ret: Self, f: Ptr<optional_2<T>>) { absl_unparse_flag::<T>(ret, f) }
}

rt::forward!(Ptr<string> as AbslUnparseFlag<OptionalStringBasicString, string>: absl_unparse_flag(ret: Self, f: Ptr<OptionalStringBasicString>) = absl_unparse_flag_string);

pub trait AbslUnparseFlag<T, T_2>: Sized {
    unsafe fn absl_unparse_flag(ret: Ptr<string>, f: Ptr<T>);
}

pub unsafe fn unparse_duration(ret: Ptr<string>, v: Duration) {
    // Comment on next line provides a good compiler error message if T does not
    // have UnparseFlag.
    // Is T missing AbslUnparseFlag?
    absl_unparse_flag_duration(ret.raw(), v);
}

pub unsafe fn unparse_time_budget_type(ret: Ptr<string>, v: TimeBudgetType) {
    // Comment on next line provides a good compiler error message if T does not
    // have UnparseFlag.
    // Is T missing AbslUnparseFlag?
    configuration::absl_unparse_flag(ret, v);
}

pub unsafe fn unparse<T: Copy, U: Copy>(ret: Ptr<string>, v: Ptr<T>)
where
    Ptr<string>: AbslUnparseFlag<T, U>,
{
    // Comment on next line provides a good compiler error message if T does not
    // have UnparseFlag.
    // Is T missing AbslUnparseFlag?
    <Ptr<string> as AbslUnparseFlag<T, U>>::absl_unparse_flag(ret, v);
}

pub unsafe fn unparse_string(ret: Ptr<string>, v: Ptr<string>) {
    // Comment on next line provides a good compiler error message if T does not
    // have UnparseFlag.
    // Is T missing AbslUnparseFlag?
    imports::absl_unparse_flag(ret.raw(), rt::same_bytes(v.to_basic_string_view()));
}

rt::forward!(Ptr<string> as Unparse<Duration, Duration, ()>: unparse(ret: Self, v: Duration) = unparse_duration);
rt::forward!(Ptr<string> as Unparse<TimeBudgetType, TimeBudgetType, ()>: unparse(ret: Self, v: TimeBudgetType) = unparse_time_budget_type);

impl<T: Copy, U: Copy> Unparse<Ptr<T>, T, U> for Ptr<string>
where
    Self: AbslUnparseFlag<T, U>,
{
    #[inline(always)]
    unsafe fn unparse(ret: Self, v: Ptr<T>) { unparse::<T, U>(ret, v) }
}

pub trait InvokeParseFlag<T>: Sized {
    unsafe fn invoke_parse_flag(input: string_view, dst: Ptr<T>, err: Ptr<string>) -> bool;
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
pub unsafe fn parse_flag<T: Copy>(input: string_view, dst: Ptr<T>, error: Ptr<string>) -> bool
where
    string_view: InvokeParseFlag<T>,
{
    <string_view as InvokeParseFlag<T>>::invoke_parse_flag(input, dst, error)
}

pub trait Unparse<T, T_2, U>: Sized {
    unsafe fn unparse(ret: Ptr<string>, v: T);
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
pub unsafe fn unparse_flag<T_2: Copy, T: Copy, U: Copy>(ret: Ptr<string>, v: T)
where
    Ptr<string>: Unparse<T, T_2, U>,
{
    <Ptr<string> as Unparse<T, T_2, U>>::unparse(ret, v);
}

#[inline]
pub unsafe fn unparse_flag_bool(ret: Ptr<string>, v: bool) { imports::unparse(ret.raw(), v); }

#[inline]
pub unsafe fn unparse_flag_string(ret: Ptr<string>, v: Ptr<string>) { unparse_string(ret, v); }

#[inline]
pub unsafe fn unparse_flag_usize(ret: Ptr<string>, v: usize) { unparse_usize(ret.raw(), v); }

rt::forward!(Ptr<string> as UnparseFlag<bool>: unparse_flag(ret: Self, v: bool) = unparse_flag_bool);
rt::forward!(Ptr<string> as UnparseFlag<usize>: unparse_flag(ret: Self, v: usize) = unparse_flag_usize);
