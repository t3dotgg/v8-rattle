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
// File: flag.h
// -----------------------------------------------------------------------------
//
// This header file defines the `absl::Flag<T>` type for holding command-line
// flag data, and abstractions to create, get and set such flag data.
//
// It is important to note that this type is **unspecified** (an implementation
// detail) and you do not construct or manipulate actual `absl::Flag<T>`
// instances. Instead, you define and declare flags using the
// `ABSL_FLAG()` and `ABSL_DECLARE_FLAG()` macros, and get and set flag values
// using the `absl::GetFlag()` and `absl::SetFlag()` functions.
//
// From third_party/abseil-cpp/absl/flags/flag.h

use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_string_0};
use crate::lib::string::string;
use crate::lib::third_party::abseil_cpp::absl::flags::internal::flag::{
    Flag, FlagImplPeer, FlagValue_usize_1, Flag_TimeBudgetType, Flag_bool, Flag_optional_bool, Flag_optional_string,
    Flag_string, flags_internal_FlagValue_62d6b,
};
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::TimeBudgetType;

/// GetFlag()
///
/// Returns the value (of type `T`) of an `absl::Flag<T>` instance, by value. Do
/// not construct an `absl::Flag<T>` directly and call `absl::GetFlag()`;
/// instead, refer to flag's constructed variable name (e.g. `FLAGS_name`).
/// Because this function returns by value and not by reference, it is
/// thread-safe, but note that the operation may be expensive; as a result, avoid
/// `absl::GetFlag()` within any tight loops.
///
/// Example:
///
///   // FLAGS_count is a Flag of type `int`
///   int my_count = absl::GetFlag(FLAGS_count);
///
///   // FLAGS_firstname is a Flag of type `std::string`
///   std::string first_name = absl::GetFlag(FLAGS_firstname);
pub unsafe fn GetFlag<T: Copy>(flag: *const Flag<T, flags_internal_FlagValue_62d6b<T>>) -> T {
    FlagImplPeer::InvokeGet::<T>(flag)
}

pub unsafe fn GetFlag_bool(flag: *const Flag_bool) -> bool { FlagImplPeer::InvokeGet_bool_Flag_bool(flag) }

pub unsafe fn GetFlag_TimeBudgetType(flag: *const Flag_TimeBudgetType) -> TimeBudgetType {
    FlagImplPeer::InvokeGet_TimeBudgetType_23db(flag)
}

pub unsafe fn GetFlag_optional_bool(flag: *const Flag_optional_bool) -> __Cr_optional_15d95<bool> {
    FlagImplPeer::InvokeGet_optional_bool_Flag_optional_bool(flag)
}

pub unsafe fn GetFlag_optional_string(
    ret: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
    flag: *const Flag_optional_string,
) {
    FlagImplPeer::InvokeGet_optional_string_6f18(ret, flag);
}

pub unsafe fn GetFlag_string(ret: *mut string, flag: *const Flag_string) {
    FlagImplPeer::InvokeGet_string_Flag_string(ret, flag);
}

pub unsafe fn GetFlag_usize(flag: *const Flag<usize, FlagValue_usize_1>) -> usize {
    FlagImplPeer::InvokeGet_usize_Flag_usize(flag)
}
