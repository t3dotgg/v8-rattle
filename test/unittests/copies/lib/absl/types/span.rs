//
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
// span.h
// -----------------------------------------------------------------------------
//
// This header file defines a `Span<T>` type for holding a reference to existing
// array data. The `Span` object, much like the `absl::string_view` object,
// does not own such data itself, and the data being referenced by the span must
// outlive the span itself. Unlike `view` type references, a span can hold a
// reference to mutable data (and can mutate it for underlying types of
// non-const T.) A span provides a lightweight way to pass a reference to such
// data.
//
// Additionally, this header file defines `MakeSpan()` and `MakeConstSpan()`
// factory functions, for clearly creating spans of type `Span<T>` or read-only
// `Span<const T>` when such types may be difficult to identify due to issues
// with implicit conversion.
//
// The C++20 standard includes a `std::span` type. As of January 2026, the
// differences between `absl::Span` and `std::span` are:
//    * `absl::Span` has `operator==` (which is likely a design bug,
//       per https://abseil.io/blog/20180531-regular-types)
//    * `absl::Span` has the factory functions `MakeSpan()` and
//      `MakeConstSpan()`
//    * bounds-checked access to `absl::Span` is accomplished with `at()`
//      however `std::span` now supports the same as of the draft C++26 standard
//    * `absl::Span` has compiler-provided move and copy constructors and
//      assignment.
//    * `absl::Span` has no `bytes()`, `size_bytes()`, `as_bytes()`, or
//      `as_writable_bytes()` methods
//    * `absl::Span` has no static extent template parameter, nor constructors
//      which exist only because of the static extent parameter.
//    * `absl::Span` has an explicit mutable-reference constructor
//    * `absl::Span::subspan(pos, len)` always truncates `len` to
//      `size() - pos`, whereas `std::span::subspan()` only truncates when the
//      `len` parameter is defaulted.
//
// For more information, see the class comments below.
//
// From third_party/abseil-cpp/absl/types/span.h

use crate::lib::absl::base::internal::hardening::{hardening_assert_le, hardening_assert_lt_usize};
use crate::lib::absl::types::internal::span::get_data;
use crate::lib::absl::types::span::Span;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::regexp::regexp_flags::Flag;
use crate::test_::unittests::copies::lib::absl::base::internal::hardening::{hardening_assert_ge, hardening_assert_gt};
use crate::test_::unittests::copies::lib::absl::types::internal::span::equal_impl;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{HashStateBase, MixingHashState};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;

impl Span<string> {
    /// Implicit reference constructor for a read-only `Span<const T>` type
    #[inline]
    pub unsafe fn from_vector_string(v: *const vector<string, allocator<string>>) -> Self {
        Self::with_array(get_data(v), vector::<string, allocator<string>>::size_string(v))
    }
}

impl Span<u32> {
    #[inline]
    pub unsafe fn from_vector_u32(v: *const vector<u32, allocator<u32>>) -> Self {
        Self::with_array(get_data(v), vector::<u32, allocator<u32>>::size_u32(v))
    }
}

impl Span<u8, *mut u8> {
    /// Span::operator[]
    ///
    /// Returns a reference to the i'th element of this span.
    #[inline]
    pub unsafe fn index(self, i: usize) -> *mut u8 {
        hardening_assert_lt_usize(i, self.size());
        self.ptr.add(i)
    }
}

impl Span<IRObject> {
    /// Span::front()
    ///
    /// Returns a reference to the first element of this span. The span must not
    /// be empty.
    #[inline]
    pub unsafe fn front(self) -> *const IRObject {
        hardening_assert_gt(self.size(), 0);
        self.data()
    }
}

impl Span<u8> {
    // Span mutations

    /// Span::remove_prefix()
    ///
    /// Removes the first `n` elements from the span.
    #[inline]
    pub unsafe fn remove_prefix(this: *mut Self, n: usize) {
        hardening_assert_ge((*this).size(), n);
        (*this).ptr = (*this).ptr.add(n);
        (*this).len = (*this).len.wrapping_sub(n);
    }
}

/// Support for absl::Hash.
#[inline]
pub unsafe fn absl_hash_value(h: MixingHashState, v: Span<i32>) -> MixingHashState {
    HashStateBase::combine_contiguous(h, v.data(), v.size())
}

// Span relationals

// Equality is compared element-by-element, while ordering is lexicographical.
// We provide three overloads for each operator to cover any combination on the
// left or right hand side of mutable Span<T>, read-only Span<const T>, and
// convertible-to-read-only Span<T>.
// TODO(zhangxy): Due to MSVC overload resolution bug with partial ordering
// template functions, 5 overloads per operator is needed as a workaround. We
// should update them to 3 overloads per operator using non-deduced context like
// string_view, i.e.
// - (Span<T>, Span<T>)
// - (Span<T>, non_deduced<Span<const T>>)
// - (non_deduced<Span<const T>>, Span<T>)

/// operator==
#[inline]
pub unsafe fn eq(a: Span<i32>, b: Span<i32>) -> bool { equal_impl(a, b) }

pub unsafe fn make_span(begin: *const Flag, end: *const Flag) -> Span<i32> {
    hardening_assert_le(begin, end);
    Span::with_array(begin, rt::ptr_diff(end, begin) as usize)
}
