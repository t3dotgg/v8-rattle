// Copyright 2026 The Abseil Authors.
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
// File: optional_ref.h
// -----------------------------------------------------------------------------
//
// `optional_ref<T>` provides a `std::optional`-like interface around `T*`.
// It is similar to C++26's `std::optional<T&>`, but with slight enhancements,
// such as the fact that it permits construction from rvalues. That is, it
// relaxes the std::reference_constructs_from_temporary constraint. Its intent
// is to make it easier for functions to accept nullable object addresses,
// regardless of whether or not they point to temporaries.
//
// It can be constructed in the following ways:
//   * optional_ref<T> ref;
//   * optional_ref<T> ref = std::nullopt;
//   * T foo; optional_ref<T> ref = foo;
//   * std::optional<T> foo; optional_ref<T> ref = foo;
//   * T* foo = ...; optional_ref<T> ref = foo;
//   * optional_ref<T> foo; optional_ref<const T> ref = foo;
//
// Since it is trivially copyable and destructible, it should be passed by
// value.
//
// Other properties:
//   * Assignment is not allowed. Example:
//       optional_ref<int> ref;
//       // Compile error.
//       ref = 2;
//
//   * operator bool() is intentionally not defined, as it would be error prone
//     for optional_ref<bool>.
//
// Example usage, assuming some type `T` that is expensive to copy:
//   void ProcessT(optional_ref<const T> input) {
//     if (!input.has_value()) {
//       // Handle empty case.
//       return;
//     }
//     const T& val = *input;
//     // Do something with val.
//   }
//
//   ProcessT(std::nullopt);
//   ProcessT(BuildT());
//
// From third_party/abseil-cpp/absl/types/optional_ref.h

use crate::lib::__optional::nullopt_t::nullopt_t;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_ref_string_view {
    pub ptr_: *mut basic_string_view<i8, char_traits_i8>,
}

impl optional_ref_string_view {
    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self {
        Self { ptr_: std::ptr::null_mut::<basic_string_view<i8, char_traits_i8>>() }
    }

    /// Constructor given a concrete value.
    #[inline]
    pub unsafe fn new_string_view_ref(input: *mut basic_string_view<i8, char_traits_i8>) -> Self {
        Self { ptr_: input }
    }

    /// Determines whether the `optional_ref` contains a value. Returns `false` if
    /// and only if `*this` is empty.
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.ptr_.is_null() }

    /// Returns the value iff *this has a value, otherwise returns `default_value`.
    #[inline]
    pub unsafe fn value_or_string_ref(
        self,
        default_value: *const basic_string<i8>,
    ) -> basic_string_view<i8, char_traits_i8> {
        // Instantiate std::optional<T>::value_or(U) to trigger its static_asserts.
        if !self.ptr_.is_null() { *self.ptr_ } else { <basic_string<i8>>::to_string_view(default_value) }
    }
}
