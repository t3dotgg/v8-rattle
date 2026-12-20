// Copyright 2017 The Abseil Authors.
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
// File: string_view.h
// -----------------------------------------------------------------------------
//
// Historical note: Abseil once provided an implementation of
// `absl::string_view` as a polyfill for `std::string_view` prior to C++17. Now
// that C++17 is required, `absl::string_view` is an alias for
// `std::string_view`
//
// From third_party/abseil-cpp/absl/strings/string_view.h

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;

/// NullSafeStringView()
///
/// Creates an `absl::string_view` from a pointer `p` even if it's null-valued.
/// This function should be used where an `absl::string_view` can be created from
/// a possibly-null pointer.
#[inline]
pub unsafe fn NullSafeStringView(p: *const i8) -> basic_string_view<i8, char_traits_i8> {
    if !p.is_null() {
        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(p)
    } else {
        basic_string_view::<i8, char_traits_i8>::new()
    }
}
