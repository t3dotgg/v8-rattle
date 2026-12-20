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
use crate::lib::__iterator::distance::distance_const_FormatArgImpl_ptr;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::arg::FormatArgImpl;
use crate::src::copies::lib::__memory::allocator::allocator_FormatArgImpl;
use crate::src::copies::lib::__memory::allocator_traits::allocator_traits_allocator_FormatArgImpl;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::inlined_vector::{
    IteratorValueAdapter_7d5f, Storage_FormatArgImpl_4_d87f,
};

// -----------------------------------------------------------------------------
// InlinedVector
// -----------------------------------------------------------------------------
//
// An `absl::InlinedVector` is designed to be a drop-in replacement for
// `std::vector` for use cases where the vector's size is sufficiently small
// that it can be inlined. If the inlined vector does grow beyond its estimated
// capacity, it will trigger an initial allocation on the heap, and will behave
// as a `std::vector`. The API of the `absl::InlinedVector` within this file is
// designed to cover the same API footprint as covered by `std::vector`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InlinedVector_FormatArgImpl_4 {
    pub storage_: Storage_FormatArgImpl_4_d87f,
}

impl InlinedVector_FormatArgImpl_4 {
    // Creates an inlined vector with elements constructed from the provided
    // forward iterator range [`first`, `last`).
    //
    // NOTE: the `enable_if` prevents ambiguous interpretation between a call to
    // this constructor with two integral arguments and a call to the above
    // `InlinedVector(size_type, const_reference)` constructor.
    #[inline]
    pub unsafe fn ctor_const_FormatArgImpl_ptr_0(
        this: *mut Self,
        first: *const FormatArgImpl,
        last: *const FormatArgImpl,
        allocator: allocator_FormatArgImpl,
    ) {
        (*this).storage_ = Storage_FormatArgImpl_4_d87f::new(allocator);
        let s = distance_const_FormatArgImpl_ptr(first, last) as usize;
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
    pub unsafe fn dtor(this: *mut Self) { Storage_FormatArgImpl_4_d87f::dtor(&raw mut (*this).storage_); }

    // `InlinedVector::max_size()`
    //
    // Returns the maximum number of elements the inlined vector can hold.
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        // One bit of the size storage is used to indicate whether the inlined
        // vector contains allocated memory. As a result, the maximum size that the
        // inlined vector can express is the minimum of the limit of how many
        // objects we can allocate and std::numeric_limits<size_type>::max() / 2.
        allocator_traits_allocator_FormatArgImpl::max_size_allocator_FormatArgImpl_0(
            *Storage_FormatArgImpl_4_d87f::GetAllocator_const(&raw const (*this).storage_),
        )
        .min(usize::MAX / 2)
    }
}
