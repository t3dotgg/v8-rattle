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

use crate::lib::__memory::allocator::{allocator, allocator_string_view};
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::memory::memory::{
    ConstructRange_53ac, ConstructRange_allocator_InstCond_InstCond_ptr, ConstructRange_allocator_i32_i32_ptr_i32,
};
use crate::third_party::abseil_cpp::absl::container::internal::compressed_tuple::{
    CompressedTuple, CompressedTuple_usize_allocator_string_view,
};
use crate::third_party::re2::src::re2::onepass::InstCond;

pub const kFixedArrayUseDefault: usize = usize::MAX;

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
pub struct FixedArray<T, const N: usize, U> {
    pub storage_: FixedArray_Storage<T, N, U>,
}

pub type FixedArray_i32_128 = FixedArray<i32, 128, FixedArray_NonEmptyInlinedStorage<i32, 128>>;

impl rt::Destroy for FixedArray_i32_128 {
    #[inline(always)]
    unsafe fn destroy(this: *mut FixedArray_i32_128) {
        FixedArray_i32_128::dtor::<{ FixedArray_i32_128::absl_inline_elements_251f3 }>(this)
    }
}

pub type FixedArray_InstCond_64 = FixedArray<InstCond, 64, FixedArray_NonEmptyInlinedStorage<InstCond, 64>>;

impl rt::Destroy for FixedArray_InstCond_64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut FixedArray_InstCond_64) {
        FixedArray_InstCond_64::dtor::<{ FixedArray_InstCond_64::absl_inline_elements_059b1 }>(this)
    }
}

pub type FixedArray_string_view_17 =
    FixedArray<basic_string_view<i8, char_traits_i8>, 17, FixedArray_string_view_17_NonEmptyInlinedStorage>;

impl rt::Destroy for FixedArray_string_view_17 {
    #[inline(always)]
    unsafe fn destroy(this: *mut FixedArray_string_view_17) {
        FixedArray_string_view_17::dtor::<{ FixedArray_string_view_17::absl_inline_elements_46eb5 }>(this)
    }
}

/// 48 bytes of inline elements plus the size and data pointer keep a default
/// FixedArray with a stateless allocator within one 64-byte cache line.
/// Larger default buffers waste memory in heap-resident objects that hold few
/// elements or allocate out of line.
pub const kInlineBytesDefault: usize = 48;

impl<T: Copy, const N: usize, U: Copy> FixedArray<T, N, U> {
    #[inline]
    pub unsafe fn DefaultConstructorIsNonTrivial<const M: bool>() -> bool { M }

    #[inline]
    pub unsafe fn dtor<const M: usize>(this: *mut Self) {
        FixedArray_Storage::<T, N, U>::dtor::<M>(&raw mut (*this).storage_);
    }

    /// Overload of FixedArray::data() to return a T* pointer to elements of the
    /// fixed array. This pointer can be used to access and modify the contained
    /// elements.
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut T { FixedArray_Storage::<T, N, U>::begin(&raw const (*this).storage_) }
}

impl FixedArray_i32_128 {
    pub const absl_inline_elements_251f3: usize =
        if 128 == kFixedArrayUseDefault { kInlineBytesDefault / size_of::<i32>() } else { 128 };

    /// Creates an array initialized with `n` copies of `val`.
    #[inline]
    pub unsafe fn ctor_i32_ref(this: *mut Self, n: usize, val: *const i32, a: allocator<i32>) {
        FixedArray_i32_128_Storage::ctor::<{ Self::absl_inline_elements_251f3 }>(&raw mut (*this).storage_, n, a);
        ConstructRange_allocator_i32_i32_ptr_i32(
            FixedArray_i32_128_Storage::alloc_(&raw mut (*this).storage_),
            FixedArray_i32_128_Storage::begin(&raw const (*this).storage_),
            FixedArray_i32_128_Storage::end(&raw const (*this).storage_),
            val,
        );
    }
}

impl FixedArray_InstCond_64 {
    pub const absl_inline_elements_059b1: usize =
        if 64 == kFixedArrayUseDefault { kInlineBytesDefault / size_of::<InstCond>() } else { 64 };

    /// Creates an array object that can store `n` elements.
    /// Note that trivially constructible elements will be uninitialized.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, n: usize, a: allocator<InstCond>) {
        FixedArray_InstCond_64_Storage::ctor::<{ Self::absl_inline_elements_059b1 }>(&raw mut (*this).storage_, n, a);
        if Self::DefaultConstructorIsNonTrivial::<false>() {
            ConstructRange_allocator_InstCond_InstCond_ptr(
                FixedArray_InstCond_64_Storage::alloc_(&raw mut (*this).storage_),
                FixedArray_InstCond_64_Storage::begin(&raw const (*this).storage_),
                FixedArray_InstCond_64_Storage::end(&raw const (*this).storage_),
            );
        }
    }
}

impl FixedArray_string_view_17 {
    pub const absl_inline_elements_46eb5: usize = if 17 == kFixedArrayUseDefault {
        kInlineBytesDefault / size_of::<basic_string_view<i8, char_traits_i8>>()
    } else {
        17
    };

    #[inline]
    pub unsafe fn ctor_allocator_string_view_ref(this: *mut Self, n: usize, a: allocator_string_view) {
        FixedArray_string_view_17_Storage::ctor_allocator_string_view_ref(&raw mut (*this).storage_, n, a);
        if Self::DefaultConstructorIsNonTrivial::<true>() {
            ConstructRange_53ac(
                FixedArray_string_view_17_Storage::alloc_(&raw mut (*this).storage_),
                FixedArray_string_view_17_Storage::begin(&raw const (*this).storage_),
                FixedArray_string_view_17_Storage::end(&raw const (*this).storage_),
            );
        }
    }
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct FixedArray_NonEmptyInlinedStorage<T, const N: usize> {
    pub buff_: [u8; 512],
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct FixedArray_string_view_17_NonEmptyInlinedStorage {
    pub buff_: [u8; 272],
}

impl<T: Copy, const N: usize> FixedArray_NonEmptyInlinedStorage<T, N> {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut T { &raw mut (*this).buff_ as *mut T }
}

impl FixedArray_string_view_17_NonEmptyInlinedStorage {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut basic_string_view<i8, char_traits_i8> {
        &raw mut (*this).buff_ as *mut basic_string_view<i8, char_traits_i8>
    }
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
pub struct FixedArray_Storage<T, const N: usize, U> {
    pub base: U,
    /// `CompressedTuple` takes advantage of EBCO for stateless `allocator_type`s
    pub size_alloc_: CompressedTuple<usize, allocator<T>, usize, 0>,
    pub data_: *mut T,
}

pub type FixedArray_i32_128_Storage = FixedArray_Storage<i32, 128, FixedArray_NonEmptyInlinedStorage<i32, 128>>;

pub type FixedArray_InstCond_64_Storage =
    FixedArray_Storage<InstCond, 64, FixedArray_NonEmptyInlinedStorage<InstCond, 64>>;

pub type FixedArray_string_view_17_Storage =
    FixedArray_Storage<basic_string_view<i8, char_traits_i8>, 17, FixedArray_string_view_17_NonEmptyInlinedStorage>;

impl<T: Copy, const N: usize> FixedArray_Storage<T, N, FixedArray_NonEmptyInlinedStorage<T, N>> {
    #[inline]
    pub unsafe fn ctor<const M: usize>(this: *mut Self, n: usize, a: allocator<T>) {
        (*this).size_alloc_ = CompressedTuple::<usize, allocator<T>, usize, 0>::new_usize_ref(n, a);
        (*this).data_ = Self::absl_InitializeData_2d6db::<M>(this);
    }

    #[inline]
    pub unsafe fn absl_InitializeData_2d6db<const M: usize>(this: *mut Self) -> *mut T {
        if Self::UsingInlinedStorage::<M>(Self::size(this)) {
            FixedArray_NonEmptyInlinedStorage::<T, N>::data(this as *mut FixedArray_NonEmptyInlinedStorage<T, N>)
        } else {
            allocator_traits::<allocator<T>>::__Cr_allocate_T_usize_1ae15(Self::alloc_(this), Self::size(this))
        }
    }
}

impl FixedArray_string_view_17_Storage {
    #[inline]
    pub unsafe fn ctor_allocator_string_view_ref(this: *mut Self, n: usize, a: allocator_string_view) {
        (*this).size_alloc_ = CompressedTuple_usize_allocator_string_view::new_usize_ref(n, a);
        (*this).data_ = Self::absl_InitializeData_fb38e(this);
    }

    #[inline]
    pub unsafe fn absl_InitializeData_fb38e(this: *mut Self) -> *mut basic_string_view<i8, char_traits_i8> {
        if Self::UsingInlinedStorage::<{ FixedArray_string_view_17::absl_inline_elements_46eb5 }>(Self::size(this)) {
            FixedArray_string_view_17_NonEmptyInlinedStorage::data(
                this as *mut FixedArray_string_view_17_NonEmptyInlinedStorage,
            )
        } else {
            allocator_traits::<allocator_string_view>::__Cr_allocate_T_usize_1ae15(Self::alloc_(this), Self::size(this))
        }
    }
}

impl<T: Copy, const N: usize, U: Copy> FixedArray_Storage<T, N, U> {
    #[inline]
    pub unsafe fn dtor<const M: usize>(this: *mut Self) {
        if !Self::UsingInlinedStorage::<M>(Self::size(this)) {
            allocator_traits::<allocator<T>>::__Cr_deallocate_T_T_usize_3a201(
                Self::alloc_(this),
                Self::begin(this),
                Self::size(this),
            );
        }
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        *CompressedTuple::<usize, allocator<T>, usize, 0>::container_internal_get_const_247_4569d(
            &raw const (*this).size_alloc_,
        )
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> *mut T { (*this).data_ }

    #[inline]
    pub unsafe fn end(this: *const Self) -> *mut T { Self::begin(this).add(Self::size(this)) }

    #[inline]
    pub unsafe fn alloc_(this: *mut Self) -> *mut allocator<T> {
        CompressedTuple::<usize, allocator<T>, usize, 0>::container_internal_get_242_a6bd5::<T, 1>(
            &raw mut (*this).size_alloc_,
        )
    }

    #[inline]
    pub unsafe fn UsingInlinedStorage<const M: usize>(n: usize) -> bool { n <= M }
}
