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
use crate::lib::third_party::abseil_cpp::absl::base::internal::hardening::{HardeningAssertGE, HardeningAssertLE};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::inlined_vector::CopyValueAdapter_allocator_u8;
use crate::third_party::abseil_cpp::absl::container::inlined_vector::InlinedVector_u8_2048;
use crate::third_party::abseil_cpp::absl::container::internal::inlined_vector::Storage_u8_2048_allocator_u8;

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
impl rt::Destroy for InlinedVector_u8_2048 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InlinedVector_u8_2048) { InlinedVector_u8_2048::absl_dtor_81c44(this) }
}

impl InlinedVector_u8_2048 {
    // ---------------------------------------------------------------------------
    // InlinedVector Constructors and Destructor
    // ---------------------------------------------------------------------------

    /// Creates an empty inlined vector with a value-initialized allocator.
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { Storage_u8_2048_allocator_u8::ctor(&raw mut (*this).storage_); }

    #[inline]
    pub unsafe fn absl_dtor_81c44(this: *mut Self) {
        Storage_u8_2048_allocator_u8::inlined_vector_internal_dtor_c9d83(&raw mut (*this).storage_);
    }

    /// `InlinedVector::data()`
    ///
    /// Returns a `pointer` to the elements of the inlined vector. This pointer
    /// can be used to access and modify the contained elements.
    ///
    /// NOTE: only elements within [`data()`, `data() + size()`) are valid.
    #[inline]
    pub unsafe fn absl_data_95da2(this: *mut Self) -> *mut u8 {
        if Storage_u8_2048_allocator_u8::GetIsAllocated(&raw const (*this).storage_) {
            Storage_u8_2048_allocator_u8::inlined_vector_internal_GetAllocatedData_d7f68(&raw mut (*this).storage_)
        } else {
            Storage_u8_2048_allocator_u8::inlined_vector_internal_GetInlinedData_65ff0(&raw mut (*this).storage_)
        }
    }

    /// Overload of `InlinedVector::data()` that returns a `const_pointer` to the
    /// elements of the inlined vector. This pointer can be used to access but not
    /// modify the contained elements.
    ///
    /// NOTE: only elements within [`data()`, `data() + size()`) are valid.
    #[inline]
    pub unsafe fn absl_data_const_0912e(this: *const Self) -> *const u8 {
        if Storage_u8_2048_allocator_u8::GetIsAllocated(&raw const (*this).storage_) {
            Storage_u8_2048_allocator_u8::inlined_vector_internal_GetAllocatedData_const_7798c(
                &raw const (*this).storage_,
            )
        } else {
            Storage_u8_2048_allocator_u8::inlined_vector_internal_GetInlinedData_const_85d83(
                &raw const (*this).storage_,
            )
        }
    }

    /// Overload of `InlinedVector::begin()` that returns a `const_iterator` to
    /// the beginning of the inlined vector.
    #[inline]
    pub unsafe fn absl_begin_const_61a41(this: *const Self) -> *const u8 { Self::absl_data_const_0912e(this) }

    /// `InlinedVector::end()`
    ///
    /// Returns an `iterator` to the end of the inlined vector.
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut u8 { Self::absl_data_95da2(this).add(Self::size(this)) }

    /// Overload of `InlinedVector::end()` that returns a `const_iterator` to the
    /// end of the inlined vector.
    #[inline]
    pub unsafe fn absl_end_const_7c2b0(this: *const Self) -> *const u8 {
        Self::absl_data_const_0912e(this).add(Self::size(this))
    }

    /// `InlinedVector::cbegin()`
    ///
    /// Returns a `const_iterator` to the beginning of the inlined vector.
    #[inline]
    pub unsafe fn absl_cbegin_const_a1196(this: *const Self) -> *const u8 { Self::absl_begin_const_61a41(this) }

    /// `InlinedVector::cend()`
    ///
    /// Returns a `const_iterator` to the end of the inlined vector.
    #[inline]
    pub unsafe fn absl_cend_const_84de5(this: *const Self) -> *const u8 { Self::absl_end_const_7c2b0(this) }

    /// Overload of `InlinedVector::insert(...)` that inserts `n` contiguous copies
    /// of `v` starting at `pos`, returning an `iterator` pointing to the first of
    /// the newly inserted elements.
    #[inline]
    pub unsafe fn insert(this: *mut Self, pos: *const u8, n: usize, v: *const u8) -> *mut u8 {
        HardeningAssertGE::<u8>(pos, Self::absl_cbegin_const_a1196(this));
        HardeningAssertLE::<u8>(pos, Self::absl_cend_const_84de5(this));
        if n > Self::max_size(this).wrapping_sub(Self::size(this)) {
            ThrowStdLengthError(c"InlinedVector::insert failed length check".as_ptr());
        }
        if n != 0 {
            let dealias = *v;
            // https://gcc.gnu.org/bugzilla/show_bug.cgi?id=102329#c2
            // It appears that GCC thinks that since `pos` is a const pointer and may
            // point to uninitialized memory at this point, a warning should be
            // issued. But `pos` is actually only used to compute an array index to
            // write to.

            Storage_u8_2048_allocator_u8::Insert_CopyValueAdapter_allocator_u8(
                &raw mut (*this).storage_,
                pos,
                CopyValueAdapter_allocator_u8::new(&raw const dealias),
                n,
            )
        } else {
            pos as *mut u8
        }
    }
}
