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

use crate::imports::throw_std_length_error;
use crate::lib::absl::base::internal::hardening::{hardening_assert_ge, hardening_assert_le};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::inlined_vector::{
    CopyValueAdapter, StorageDataU8,
};
use crate::third_party::abseil_cpp::absl::container::inlined_vector::InlinedVector;
use crate::third_party::abseil_cpp::absl::container::internal::inlined_vector::Storage;

impl InlinedVector<u8, 2048, StorageDataU8> {
    // ---------------------------------------------------------------------------
    // InlinedVector Constructors and Destructor
    // ---------------------------------------------------------------------------

    /// Creates an empty inlined vector with a value-initialized allocator.
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Storage::<u8, 2048, StorageDataU8>::construct(&raw mut (*this).storage);
    }

    /// `InlinedVector::end()`
    ///
    /// Returns an `iterator` to the end of the inlined vector.
    #[inline]
    pub unsafe fn end_mut(this: *mut Self) -> *mut u8 { Self::data_mut(this).add(Self::size(this)) }

    /// Overload of `InlinedVector::insert(...)` that inserts `n` contiguous copies
    /// of `v` starting at `pos`, returning an `iterator` pointing to the first of
    /// the newly inserted elements.
    #[inline]
    pub unsafe fn insert(this: *mut Self, pos: *const u8, n: usize, v: *const u8) -> *mut u8 {
        hardening_assert_ge::<u8>(pos, Self::cbegin(this));
        hardening_assert_le::<u8>(pos, Self::cend(this));
        if n > Self::max_size(this).wrapping_sub(Self::size(this)) {
            throw_std_length_error(c"InlinedVector::insert failed length check".as_ptr());
        }
        if n != 0 {
            let dealias = *v;
            // https://gcc.gnu.org/bugzilla/show_bug.cgi?id=102329#c2
            // It appears that GCC thinks that since `pos` is a const pointer and may
            // point to uninitialized memory at this point, a warning should be
            // issued. But `pos` is actually only used to compute an array index to
            // write to.

            Storage::<u8, 2048, StorageDataU8>::insert(
                &raw mut (*this).storage,
                pos,
                CopyValueAdapter::new(&raw const dealias),
                n,
            )
        } else {
            pos as *mut u8
        }
    }
}

/// -----------------------------------------------------------------------------
/// InlinedVector
/// -----------------------------------------------------------------------------
///
/// An `absl::InlinedVector` is designed to be a drop-in replacement for
/// `std::vector` for use cases where the vector's size is sufficiently small
/// that it can be inlined. If the inlined vector does grow beyond its estimated
/// capacity, it will trigger an initial allocation on the heap, and will behave
/// as a `std::vector`. The API of the `absl::InlinedVector` within this file is
/// designed to cover the same API footprint as covered by `std::vector`.
impl rt::Destroy for InlinedVector<u8, 2048, StorageDataU8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut InlinedVector<u8, 2048, StorageDataU8>) {
        InlinedVector::<u8, 2048, StorageDataU8>::destroy(this)
    }
}
