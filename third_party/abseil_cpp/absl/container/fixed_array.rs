// Copyright 2018 The Abseil Authors.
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
// File: fixed_array.h
// -----------------------------------------------------------------------------
//
// A `FixedArray<T>` represents a non-resizable array of `T` where the length of
// the array can be determined at run-time. It is a good replacement for
// non-standard and deprecated uses of `alloca()` and variable length arrays
// within the GCC extension. (See
// https://gcc.gnu.org/onlinedocs/gcc/Variable-Length.html).
//
// `FixedArray` allocates small arrays inline, keeping performance fast by
// avoiding heap operations. It also helps reduce the chances of
// accidentally overflowing your stack if large input is passed to
// your function.
//
// From third_party/abseil-cpp/absl/container/fixed_array.h

use crate::lib::absl::memory::memory::{construct_range, construct_range_i32};
use crate::lib::memory::{Construct_3, allocator, allocator_traits};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::third_party::abseil_cpp::absl::container::internal::compressed_tuple::CompressedTuple;
use crate::third_party::re2::src::re2::onepass::InstCond;

pub const FIXED_ARRAY_USE_DEFAULT: usize = usize::MAX;

/// -----------------------------------------------------------------------------
/// FixedArray
/// -----------------------------------------------------------------------------
///
/// A `FixedArray` provides a run-time fixed-size array, allocating a small array
/// inline for efficiency.
///
/// Most users should not specify the `N` template parameter and let `FixedArray`
/// automatically determine the number of elements to store inline based on
/// `sizeof(T)`. If `N` is specified, the `FixedArray` implementation will use
/// inline storage for arrays with a length <= `N`.
///
/// Note that a `FixedArray` constructed with a `size_type` argument will
/// default-initialize its values by leaving trivially constructible types
/// uninitialized (e.g. int, int[4], double), and others default-constructed.
/// This matches the behavior of c-style arrays and `std::array`, but not
/// `std::vector`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArray<T, const N: usize> {
    pub storage: FixedArrayStorage<T, N>,
}

pub type FixedArrayStringView = FixedArray<basic_string_view<i8, CharTraitsI8>, 17>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArrayNonEmptyInlinedStorage<T, const N: usize> {
    pub buff: rt::Room<[T; N]>,
}

impl<T: Copy, const N: usize> FixedArrayNonEmptyInlinedStorage<T, N> {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut T { &raw mut (*this).buff as *mut T }
}

/// Storage
///
/// An instance of Storage manages the inline and out-of-line memory for
/// instances of FixedArray. This guarantees that even when construction of
/// individual elements fails in the FixedArray constructor body, the
/// destructor for Storage will still be called and out-of-line memory will be
/// properly deallocated.
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArrayStorage<T, const N: usize> {
    pub base: FixedArrayNonEmptyInlinedStorage<T, N>,
    /// `CompressedTuple` takes advantage of EBCO for stateless `allocator_type`s
    pub size_alloc: CompressedTuple<usize, allocator<T>, usize, 0>,
    pub data: *mut T,
}

impl<T: Copy, const N: usize> FixedArrayStorage<T, N> {
    #[inline]
    pub unsafe fn construct<const M: usize>(this: *mut Self, n: usize, a: allocator<T>) {
        (*this).size_alloc =
            CompressedTuple::<usize, allocator<T>, usize, 0>::new::<allocator<T>, *mut usize, *const allocator<T>>(
                n, a,
            );
        (*this).data = Self::initialize_data::<M>(this);
    }

    #[inline]
    pub unsafe fn destroy<const M: usize>(this: *mut Self) {
        if !Self::using_inlined_storage::<M>(Self::size(this)) {
            allocator_traits::<allocator<T>>::deallocate::<T>(Self::alloc(this), Self::begin(this), Self::size(this));
        }
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        *CompressedTuple::<usize, allocator<T>, usize, 0>::get_const(&raw const (*this).size_alloc)
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> *mut T { (*this).data }

    #[inline]
    pub unsafe fn end(this: *const Self) -> *mut T { Self::begin(this).add(Self::size(this)) }

    #[inline]
    pub unsafe fn alloc(this: *mut Self) -> *mut allocator<T> {
        CompressedTuple::<usize, allocator<T>, usize, 0>::get::<T, 1>(&raw mut (*this).size_alloc)
    }

    #[inline]
    pub unsafe fn using_inlined_storage<const M: usize>(n: usize) -> bool { n <= M }

    #[inline]
    pub unsafe fn initialize_data<const M: usize>(this: *mut Self) -> *mut T {
        if Self::using_inlined_storage::<M>(Self::size(this)) {
            FixedArrayNonEmptyInlinedStorage::<T, N>::data(this as *mut FixedArrayNonEmptyInlinedStorage<T, N>)
        } else {
            allocator_traits::<allocator<T>>::allocate::<T>(Self::alloc(this), Self::size(this))
        }
    }
}

/// 48 bytes of inline elements plus the size and data pointer keep a default
/// FixedArray with a stateless allocator within one 64-byte cache line.
/// Larger default buffers waste memory in heap-resident objects that hold few
/// elements or allocate out of line.
pub const INLINE_BYTES_DEFAULT: usize = 48;

impl<T: Copy, const N: usize> FixedArray<T, N> {
    #[inline]
    pub unsafe fn default_constructor_is_non_trivial<const M: bool>() -> bool { M }

    /// Creates an array object that can store `n` elements.
    /// Note that trivially constructible elements will be uninitialized.
    #[inline]
    pub unsafe fn construct<const M: usize, const K: bool>(this: *mut Self, n: usize, a: allocator<T>)
    where
        allocator_traits<allocator<T>>: Construct_3<allocator<T>, T>,
    {
        FixedArrayStorage::<T, N>::construct::<M>(&raw mut (*this).storage, n, a);
        if Self::default_constructor_is_non_trivial::<K>() {
            construct_range::<T>(
                FixedArrayStorage::<T, N>::alloc(&raw mut (*this).storage),
                FixedArrayStorage::<T, N>::begin(&raw const (*this).storage),
                FixedArrayStorage::<T, N>::end(&raw const (*this).storage),
            );
        }
    }

    #[inline]
    pub unsafe fn destroy<const M: usize>(this: *mut Self) {
        FixedArrayStorage::<T, N>::destroy::<M>(&raw mut (*this).storage);
    }

    /// Overload of FixedArray::data() to return a T* pointer to elements of the
    /// fixed array. This pointer can be used to access and modify the contained
    /// elements.
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut T { FixedArrayStorage::<T, N>::begin(&raw const (*this).storage) }
}

impl FixedArray<i32, 128> {
    pub const INLINE_ELEMENTS: usize =
        if 128 == FIXED_ARRAY_USE_DEFAULT { INLINE_BYTES_DEFAULT / size_of::<i32>() } else { 128 };

    /// Creates an array initialized with `n` copies of `val`.
    #[inline]
    pub unsafe fn construct_with_val(this: *mut Self, n: usize, val: *const i32, a: allocator<i32>) {
        FixedArrayStorage::<i32, 128>::construct::<{ Self::INLINE_ELEMENTS }>(&raw mut (*this).storage, n, a);
        construct_range_i32(
            FixedArrayStorage::<i32, 128>::alloc(&raw mut (*this).storage),
            FixedArrayStorage::<i32, 128>::begin(&raw const (*this).storage),
            FixedArrayStorage::<i32, 128>::end(&raw const (*this).storage),
            val,
        );
    }
}

impl FixedArray<InstCond, 64> {
    pub const INLINE_ELEMENTS: usize =
        if 64 == FIXED_ARRAY_USE_DEFAULT { INLINE_BYTES_DEFAULT / size_of::<InstCond>() } else { 64 };
}

impl FixedArrayStringView {
    pub const INLINE_ELEMENTS: usize = if 17 == FIXED_ARRAY_USE_DEFAULT {
        INLINE_BYTES_DEFAULT / size_of::<basic_string_view<i8, CharTraitsI8>>()
    } else {
        17
    };
}

impl rt::Destroy for FixedArray<i32, 128> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FixedArray<i32, 128>) {
        FixedArray::<i32, 128>::destroy::<{ FixedArray::<i32, 128>::INLINE_ELEMENTS }>(this)
    }
}

impl rt::Destroy for FixedArray<InstCond, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FixedArray<InstCond, 64>) {
        FixedArray::<InstCond, 64>::destroy::<{ FixedArray::<InstCond, 64>::INLINE_ELEMENTS }>(this)
    }
}

impl rt::Destroy for FixedArrayStringView {
    #[inline(always)]
    unsafe fn destroy(this: *mut FixedArrayStringView) {
        FixedArrayStringView::destroy::<{ FixedArrayStringView::INLINE_ELEMENTS }>(this)
    }
}

pub type FixedArrayNonEmptyInlinedStorageStringView =
    FixedArrayNonEmptyInlinedStorage<basic_string_view<i8, CharTraitsI8>, 17>;

pub type FixedArrayStorageStringView = FixedArrayStorage<basic_string_view<i8, CharTraitsI8>, 17>;
