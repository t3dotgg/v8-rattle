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

use crate::lib::third_party::abseil_cpp::absl::base::internal::hardening::{
    HardeningAssertLE, HardeningAssertLT_usize_usize,
};
use crate::lib::third_party::abseil_cpp::absl::types::internal::span::EqualImpl_Span_const_i32;
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;
use crate::src::regexp::regexp_flags::Flag;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::base::internal::hardening::{
    HardeningAssertGE_usize_usize, HardeningAssertGT_usize_usize,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{HashStateBase_MixingHashState, MixingHashState};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;

impl Span<u8, *mut u8> {
    /// Span::operator[]
    ///
    /// Returns a reference to the i'th element of this span.
    #[inline]
    pub unsafe fn absl_op_index_usize_const_7bb61(self, i: usize) -> *mut u8 {
        HardeningAssertLT_usize_usize(i, self.size());
        self.ptr_.add(i)
    }
}

impl Span<IRObject, *const IRObject> {
    /// Span::front()
    ///
    /// Returns a reference to the first element of this span. The span must not
    /// be empty.
    #[inline]
    pub unsafe fn front(self) -> *const IRObject {
        HardeningAssertGT_usize_usize(self.size(), 0);
        self.data()
    }
}

impl Span<u8, *const u8> {
    // Span mutations

    /// Span::remove_prefix()
    ///
    /// Removes the first `n` elements from the span.
    #[inline]
    pub unsafe fn remove_prefix(this: *mut Self, n: usize) {
        HardeningAssertGE_usize_usize((*this).size(), n);
        (*this).ptr_ = (*this).ptr_.add(n);
        (*this).len_ = (*this).len_.wrapping_sub(n);
    }
}

/// Support for absl::Hash.
#[inline]
pub unsafe fn AbslHashValue_MixingHashState(h: MixingHashState, v: Span<i32, *const i32>) -> MixingHashState {
    HashStateBase_MixingHashState::combine_contiguous::<i32>(h, v.data(), v.size())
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
pub unsafe fn op_eq_const_i32(a: Span<i32, *const i32>, b: Span<i32, *const i32>) -> bool {
    EqualImpl_Span_const_i32(a, b)
}

pub unsafe fn MakeSpan_const_Flag(begin: *const Flag, end: *const Flag) -> Span<i32, *const i32> {
    HardeningAssertLE::<Flag>(begin, end);
    Span::<i32, *const i32>::new_T_usize(begin, rt::ptr_diff(end, begin) as usize)
}
