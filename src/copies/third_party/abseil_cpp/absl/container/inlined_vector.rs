// Copyright 2019 The Abseil Authors.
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
// File: inlined_vector.h
// -----------------------------------------------------------------------------
//
// This header file contains the declaration and definition of an "inlined
// vector" which behaves in an equivalent fashion to a `std::vector`, except
// that storage for small sequences of the vector are provided inline without
// requiring any heap allocation.
//
// An `absl::InlinedVector<T, N>` specifies the default capacity `N` as one of
// its template parameters. Instances where `size() <= N` hold contained
// elements in inline space. Typically `N` is very small so that sequences that
// are expected to be short do not require allocations.
//
// An `absl::InlinedVector` does not usually require a specific allocator. If
// the inlined vector grows beyond its initial constraints, it will need to
// allocate (as any normal `std::vector` would). This is usually performed with
// the default allocator (defined as `std::allocator<T>`). Optionally, a custom
// allocator type may be specified as `A` in `absl::InlinedVector<T, N, A>`.
//
// From third_party/abseil-cpp/absl/container/inlined_vector.h

use crate::imports::ThrowStdLengthError;
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_8171f;
use crate::lib::__memory::allocator::allocator;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::arg::FormatArgImpl;
use crate::third_party::abseil_cpp::absl::container::inlined_vector::InlinedVector_FormatArgImpl_4;
use crate::third_party::abseil_cpp::absl::container::internal::inlined_vector::{
    IteratorValueAdapter_7d5f, Storage_FormatArgImpl_4_d87f,
};

impl InlinedVector_FormatArgImpl_4 {
    /// Creates an inlined vector with elements constructed from the provided
    /// forward iterator range [`first`, `last`).
    ///
    /// NOTE: the `enable_if` prevents ambiguous interpretation between a call to
    /// this constructor with two integral arguments and a call to the above
    /// `InlinedVector(size_type, const_reference)` constructor.
    #[inline]
    pub unsafe fn ctor_const_FormatArgImpl_ptr_0(
        this: *mut Self,
        first: *const FormatArgImpl,
        last: *const FormatArgImpl,
        allocator: allocator<FormatArgImpl>,
    ) {
        (*this).storage_ = Storage_FormatArgImpl_4_d87f::new_T(allocator);
        let s = __Cr_distance_T_T_73_8171f::<FormatArgImpl>(first, last) as usize;
        if s > Self::max_size(this) {
            ThrowStdLengthError(c"InlinedVector::InlinedVector failed length check".as_ptr());
        }
        Storage_FormatArgImpl_4_d87f::Initialize_e110(
            &raw mut (*this).storage_,
            IteratorValueAdapter_7d5f::new(first),
            s,
        );
    }

    #[inline]
    pub unsafe fn absl_dtor_9d215(this: *mut Self) {
        Storage_FormatArgImpl_4_d87f::inlined_vector_internal_dtor_7d47e(&raw mut (*this).storage_);
    }
}
