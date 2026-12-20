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

use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::absl::flags::internal::flag::{
    Flag, FlagImpl, FlagImplPeer, FlagValueHeapAllocated, FlagValueSequenceLocked, Get, GetU, New, Read,
};

/// get_flag()
///
/// Returns the value (of type `T`) of an `absl::Flag<T>` instance, by value. Do
/// not construct an `absl::Flag<T>` directly and call `absl::get_flag()`;
/// instead, refer to flag's constructed variable name (e.g. `FLAGS_name`).
/// Because this function returns by value and not by reference, it is
/// thread-safe, but note that the operation may be expensive; as a result, avoid
/// `absl::get_flag()` within any tight loops.
///
/// Example:
///
///   // FLAGS_count is a Flag of type `int`
///   int my_count = absl::get_flag(FLAGS_count);
///
///   // FLAGS_firstname is a Flag of type `std::string`
///   std::string first_name = absl::get_flag(FLAGS_firstname);
pub unsafe fn get_flag_2<T: Copy>(flag: *const Flag<T, FlagValueSequenceLocked<T>>) -> T {
    FlagImplPeer::invoke_get_2::<T>(flag)
}

pub unsafe fn get_flag_bool(flag: *const Flag<bool>) -> bool { FlagImplPeer::invoke_get_bool(flag) }

pub unsafe fn get_flag_3<T: Copy, U: Copy>(flag: *const Flag<T, U>) -> T
where
    GetU<T>: New,
    U: Get<T>,
    FlagImpl: Read<T>,
{
    FlagImplPeer::invoke_get::<T, U>(flag)
}

pub unsafe fn get_flag<T: Copy>(ret: *mut T, flag: *const Flag<T, FlagValueHeapAllocated<T>>)
where
    GetU<T>: rt::Destroy,
    T: ConstructCopy<*const T, 0, (), (), (), (), (), (), (), (), (), (), 0>
        + ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    FlagImplPeer::invoke_get_3::<T>(ret, flag);
}
