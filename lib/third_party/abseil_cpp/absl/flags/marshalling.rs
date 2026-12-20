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

use crate::imports::{
    AbslParseFlag, AbslParseFlag_Duration_ptr, AbslParseFlag_string_ptr, AbslParseFlag_usize_ptr, AbslUnparseFlag,
    AbslUnparseFlag_string_view, Unparse, Unparse_usize,
};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__optional_storage_base_string, optional_string, optional_usize};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::time::time::Duration;
use crate::src::copies::lib::__optional::optional::optional_bool;
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::TimeBudgetType;

pub unsafe fn AbslParseFlag_bool(text: string_view, f: *mut optional_bool, err: *mut string) -> bool {
    if text.__Cr_empty_const_13357() {
        optional_bool::op_assign(f, nullopt);
        return true;
    }
    let mut value = false;
    if !ParseFlag_bool(text, &raw mut value, err) {
        return false;
    }
    *f = optional_bool::new_bool_0(value);
    true
}

pub unsafe fn AbslParseFlag_string(text: string_view, f: *mut optional_string, err: *mut string) -> bool {
    if text.__Cr_empty_const_13357() {
        optional_string::__Cr_op_assign_nullopt_t_4202e(f, nullopt);
        return true;
    }
    let mut value = rt::room!(string);
    string::ctor(&raw mut value);
    let _value = rt::guard(&raw mut value);
    if !ParseFlag_string(text, &raw mut value, err) {
        return false;
    }
    optional_string::__Cr_op_assign_string_0_string_ref_444_a15a3(f, &raw mut value);
    true
}

pub unsafe fn AbslParseFlag_usize(text: string_view, f: *mut optional_usize, err: *mut string) -> bool {
    if text.__Cr_empty_const_13357() {
        optional_usize::op_assign(f, nullopt);
        return true;
    }
    let mut value: usize = 0;
    if !ParseFlag_usize(text, &raw mut value, err) {
        return false;
    }
    optional_usize::__Cr_op_assign_optional_usize_ref_3a44f(
        f,
        &mut optional_usize::__Cr_new_usize_0_usize_ref_389_5c79b(value),
    );
    true
}

pub unsafe fn InvokeParseFlag_Duration(input: string_view, dst: *mut Duration, err: *mut string) -> bool {
    // Comment on next line provides a good compiler error message if T
    // does not have AbslParseFlag(absl::string_view, T*, std::string*).
    AbslParseFlag_Duration_ptr(input, dst, err)
}

pub unsafe fn InvokeParseFlag_bool(input: string_view, dst: *mut bool, err: *mut string) -> bool {
    // Comment on next line provides a good compiler error message if T
    // does not have AbslParseFlag(absl::string_view, T*, std::string*).
    AbslParseFlag(input, dst, err)
}

pub unsafe fn InvokeParseFlag_TimeBudgetType(input: string_view, dst: *mut TimeBudgetType, err: *mut string) -> bool {
    // Comment on next line provides a good compiler error message if T
    // does not have AbslParseFlag(absl::string_view, T*, std::string*).
    crate::third_party::fuzztest::src::fuzztest::internal::configuration::AbslParseFlag(input, dst, err)
}

pub unsafe fn InvokeParseFlag_optional_bool(input: string_view, dst: *mut optional_bool, err: *mut string) -> bool {
    // Comment on next line provides a good compiler error message if T
    // does not have AbslParseFlag(absl::string_view, T*, std::string*).
    AbslParseFlag_bool(input, dst, err)
}

pub unsafe fn InvokeParseFlag_optional_string(input: string_view, dst: *mut optional_string, err: *mut string) -> bool {
    // Comment on next line provides a good compiler error message if T
    // does not have AbslParseFlag(absl::string_view, T*, std::string*).
    AbslParseFlag_string(input, dst, err)
}

pub unsafe fn InvokeParseFlag_optional_usize(input: string_view, dst: *mut optional_usize, err: *mut string) -> bool {
    // Comment on next line provides a good compiler error message if T
    // does not have AbslParseFlag(absl::string_view, T*, std::string*).
    AbslParseFlag_usize(input, dst, err)
}

pub unsafe fn InvokeParseFlag_string(input: string_view, dst: *mut string, err: *mut string) -> bool {
    // Comment on next line provides a good compiler error message if T
    // does not have AbslParseFlag(absl::string_view, T*, std::string*).
    AbslParseFlag_string_ptr(input, dst, err)
}

pub unsafe fn InvokeParseFlag_usize(input: string_view, dst: *mut usize, err: *mut string) -> bool {
    // Comment on next line provides a good compiler error message if T
    // does not have AbslParseFlag(absl::string_view, T*, std::string*).
    AbslParseFlag_usize_ptr(input, dst, err)
}

pub unsafe fn AbslUnparseFlag_bool(ret: *mut string, f: *const optional_bool) {
    if (*f).base.base.base.base.base.has_value() {
        UnparseFlag_bool(ret, *optional_bool::op_deref_const(f));
    } else {
        string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
    }
}

pub unsafe fn AbslUnparseFlag_string(ret: *mut string, f: *const optional_string) {
    if __optional_storage_base_string::__Cr_has_value_const_df46b(&raw const (*f).base.base.base.base.base) {
        UnparseFlag_string(ret, optional_string::__Cr_op_deref_const_87e88(f));
    } else {
        string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
    }
}

pub unsafe fn AbslUnparseFlag_usize(ret: *mut string, f: *const optional_usize) {
    if (*f).base.base.base.base.base.__Cr_has_value_const_914d6() {
        UnparseFlag_usize(ret, *optional_usize::__Cr_op_deref_const_fee27(f));
    } else {
        string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
    }
}

pub unsafe fn Unparse_Duration(ret: *mut string, v: Duration) {
    // Comment on next line provides a good compiler error message if T does not
    // have UnparseFlag.
    AbslUnparseFlag(ret, v);
}

pub unsafe fn Unparse_TimeBudgetType(ret: *mut string, v: TimeBudgetType) {
    // Comment on next line provides a good compiler error message if T does not
    // have UnparseFlag.
    crate::third_party::fuzztest::src::fuzztest::internal::configuration::AbslUnparseFlag(ret, v);
}

pub unsafe fn Unparse_optional_bool(ret: *mut string, v: *const optional_bool) {
    // Comment on next line provides a good compiler error message if T does not
    // have UnparseFlag.
    AbslUnparseFlag_bool(ret, v);
}

pub unsafe fn Unparse_optional_string(ret: *mut string, v: *const optional_string) {
    // Comment on next line provides a good compiler error message if T does not
    // have UnparseFlag.
    AbslUnparseFlag_string(ret, v);
}

pub unsafe fn Unparse_optional_usize(ret: *mut string, v: *const optional_usize) {
    // Comment on next line provides a good compiler error message if T does not
    // have UnparseFlag.
    AbslUnparseFlag_usize(ret, v);
}

pub unsafe fn Unparse_string(ret: *mut string, v: *const string) {
    // Comment on next line provides a good compiler error message if T does not
    // have UnparseFlag.
    AbslUnparseFlag_string_view(ret, string::to_string_view(v));
}

// ParseFlag()
//
// Parses a string value into a flag value of type `T`. Do not add overloads of
// this function for your type directly; instead, add an `AbslParseFlag()`
// free function as documented above.
//
// Some implementations of `AbslParseFlag()` for types which consist of other,
// constituent types which already have Abseil flag support, may need to call
// `absl::ParseFlag()` on those consituent string values. (See above.)
#[inline]
pub unsafe fn ParseFlag_Duration(input: string_view, dst: *mut Duration, error: *mut string) -> bool {
    InvokeParseFlag_Duration(input, dst, error)
}

#[inline]
pub unsafe fn ParseFlag_bool(input: string_view, dst: *mut bool, error: *mut string) -> bool {
    InvokeParseFlag_bool(input, dst, error)
}

#[inline]
pub unsafe fn ParseFlag_TimeBudgetType(input: string_view, dst: *mut TimeBudgetType, error: *mut string) -> bool {
    InvokeParseFlag_TimeBudgetType(input, dst, error)
}

#[inline]
pub unsafe fn ParseFlag_optional_bool(input: string_view, dst: *mut optional_bool, error: *mut string) -> bool {
    InvokeParseFlag_optional_bool(input, dst, error)
}

#[inline]
pub unsafe fn ParseFlag_optional_string(input: string_view, dst: *mut optional_string, error: *mut string) -> bool {
    InvokeParseFlag_optional_string(input, dst, error)
}

#[inline]
pub unsafe fn ParseFlag_optional_usize(input: string_view, dst: *mut optional_usize, error: *mut string) -> bool {
    InvokeParseFlag_optional_usize(input, dst, error)
}

#[inline]
pub unsafe fn ParseFlag_string(input: string_view, dst: *mut string, error: *mut string) -> bool {
    InvokeParseFlag_string(input, dst, error)
}

#[inline]
pub unsafe fn ParseFlag_usize(input: string_view, dst: *mut usize, error: *mut string) -> bool {
    InvokeParseFlag_usize(input, dst, error)
}

// UnparseFlag()
//
// Unparses a flag value of type `T` into a string value. Do not add overloads
// of this function for your type directly; instead, add an `AbslUnparseFlag()`
// free function as documented above.
//
// Some implementations of `AbslUnparseFlag()` for types which consist of other,
// constituent types which already have Abseil flag support, may want to call
// `absl::UnparseFlag()` on those constituent types. (See above.)
#[inline]
pub unsafe fn UnparseFlag_Duration(ret: *mut string, v: Duration) { Unparse_Duration(ret, v); }

#[inline]
pub unsafe fn UnparseFlag_bool(ret: *mut string, v: bool) { Unparse(ret, v); }

#[inline]
pub unsafe fn UnparseFlag_TimeBudgetType(ret: *mut string, v: TimeBudgetType) { Unparse_TimeBudgetType(ret, v); }

#[inline]
pub unsafe fn UnparseFlag_optional_bool(ret: *mut string, v: *const optional_bool) { Unparse_optional_bool(ret, v); }

#[inline]
pub unsafe fn UnparseFlag_optional_string(ret: *mut string, v: *const optional_string) {
    Unparse_optional_string(ret, v);
}

#[inline]
pub unsafe fn UnparseFlag_optional_usize(ret: *mut string, v: *const optional_usize) { Unparse_optional_usize(ret, v); }

#[inline]
pub unsafe fn UnparseFlag_string(ret: *mut string, v: *const string) { Unparse_string(ret, v); }

#[inline]
pub unsafe fn UnparseFlag_usize(ret: *mut string, v: usize) { Unparse_usize(ret, v); }
