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
use crate::lib::memory::{ConstructAt, allocator, allocator_traits};
use crate::lib::string_view::string_view;
use crate::third_party::abseil_cpp::absl::container::internal::compressed_tuple::CompressedTuple;
use crate::third_party::re2::src::re2::onepass::InstCond;
use rt::{Place as _, Ptr, Text as _};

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonEmptyInlinedStorage<T, const N: usize> {
    pub buff: rt::Room<[T; N]>,
}

impl<T: Copy, const N: usize> NonEmptyInlinedStorage<T, N> {
    #[inline]
    pub unsafe fn data(&self) -> Ptr<T> { self.buff.p().cast() }
}

/// Storage
///
/// An instance of Storage manages the inline and out-of-line memory for
/// instances of FixedArray. This guarantees that even when construction of
/// individual elements fails in the FixedArray constructor body, the
/// destructor for Storage will still be called and out-of-line memory will be
/// properly deallocated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArrayStorage<T, const N: usize> {
    pub base: NonEmptyInlinedStorage<T, N>,
    /// `CompressedTuple` takes advantage of EBCO for stateless `allocator_type`s
    pub size_alloc: CompressedTuple<usize, allocator<T>, usize, 0>,
    pub data: Ptr<T>,
}

rt::derives!([T: Copy, const N: usize] FixedArrayStorage<T, N>, base: NonEmptyInlinedStorage<T, N>);

impl<T: Copy, const N: usize> FixedArrayStorage<T, N> {
    #[inline]
    pub unsafe fn construct<const M: usize>(&self, n: usize, a: allocator<T>) {
        self.m().size_alloc =
            CompressedTuple::<usize, allocator<T>, usize, 0>::new::<Ptr<usize>, Ptr<allocator<T>>, _>(n, a);
        self.m().data = self.initialize_data::<M>();
    }

    #[inline]
    pub unsafe fn destroy<const M: usize>(&self) {
        if !Self::using_inlined_storage::<M>(self.size()) {
            allocator_traits::<allocator<T>>::deallocate(self.alloc(), self.begin(), self.size());
        }
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { *self.size_alloc.get() }

    #[inline]
    pub unsafe fn begin(&self) -> Ptr<T> { self.data }

    #[inline]
    pub unsafe fn end(&self) -> Ptr<T> { self.begin().add(self.size()) }

    #[inline]
    pub unsafe fn alloc(&self) -> Ptr<allocator<T>> { self.size_alloc.get_mut::<T, 1>() }

    #[inline]
    pub unsafe fn using_inlined_storage<const M: usize>(n: usize) -> bool { n <= M }

    #[inline]
    pub unsafe fn initialize_data<const M: usize>(&self) -> Ptr<T> {
        if Self::using_inlined_storage::<M>(self.size()) {
            self.data()
        } else {
            allocator_traits::<allocator<T>>::allocate(self.alloc(), self.size())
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
    pub unsafe fn construct<const M: usize, const K: bool>(&self, n: usize, a: allocator<T>)
    where
        Ptr<T>: ConstructAt,
    {
        self.storage.construct::<M>(n, a);
        if Self::default_constructor_is_non_trivial::<K>() {
            construct_range::<T>(self.storage.alloc(), self.storage.begin(), self.storage.end());
        }
    }

    #[inline]
    pub unsafe fn destroy<const M: usize>(&self) { self.storage.destroy::<M>(); }

    /// Overload of FixedArray::data() to return a T* pointer to elements of the
    /// fixed array. This pointer can be used to access and modify the contained
    /// elements.
    #[inline]
    pub unsafe fn data(&self) -> Ptr<T> { self.storage.begin() }
}

impl FixedArray<i32, 128> {
    pub const INLINE_ELEMENTS: usize =
        if 128 == FIXED_ARRAY_USE_DEFAULT { INLINE_BYTES_DEFAULT / size_of::<i32>() } else { 128 };

    /// Creates an array initialized with `n` copies of `val`.
    #[inline]
    pub unsafe fn construct_with_val(&self, n: usize, val: Ptr<i32>, a: allocator<i32>) {
        self.storage.construct::<{ Self::INLINE_ELEMENTS }>(n, a);
        construct_range_i32(self.storage.alloc(), self.storage.begin(), self.storage.end(), val);
    }
}

impl FixedArray<InstCond, 64> {
    pub const INLINE_ELEMENTS: usize =
        if 64 == FIXED_ARRAY_USE_DEFAULT { INLINE_BYTES_DEFAULT / size_of::<InstCond>() } else { 64 };
}

impl FixedArray<string_view, 17> {
    pub const INLINE_ELEMENTS: usize =
        if 17 == FIXED_ARRAY_USE_DEFAULT { INLINE_BYTES_DEFAULT / size_of::<string_view>() } else { 17 };
}

impl rt::Destroy for FixedArray<i32, 128> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FixedArray<i32, 128>) {
        FixedArray::<i32, 128>::destroy::<{ FixedArray::<i32, 128>::INLINE_ELEMENTS }>(&*this)
    }
}

impl rt::Destroy for FixedArray<InstCond, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FixedArray<InstCond, 64>) {
        FixedArray::<InstCond, 64>::destroy::<{ FixedArray::<InstCond, 64>::INLINE_ELEMENTS }>(&*this)
    }
}

impl rt::Destroy for FixedArray<string_view, 17> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FixedArray<string_view, 17>) {
        FixedArray::<string_view, 17>::destroy::<{ FixedArray::<string_view, 17>::INLINE_ELEMENTS }>(&*this)
    }
}
